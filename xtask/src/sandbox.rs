//! The sandbox of the testing discipline: a command started by bubblewrap
//! with one writable directory, the scratch, after a self-check inside the
//! same sandbox.
//!
//! The layout lives under a root the caller names: `<root>/scratch`, the one
//! directory the command may write, holding `home/` and `tmp/`; and
//! `<root>/decoy`, beside it, which the command must not be able to write.
//!
//! The sandbox sees an empty root, made read-only once built, onto which a
//! few trees are bound read-only: the system directories, the caller's
//! working directory (where devbox keeps its tools), the decoy, and the
//! probe program. The scratch alone is bound writable. `/dev` and `/proc`
//! are the sandbox's own, `/dev` read-only. Every namespace is a new one,
//! the environment is emptied, and a seccomp filter allows a socket of the
//! families of [`SOCKET_FAMILIES`] alone, which the new network namespace
//! confines, and of the unix family only a stream or seqpacket pair; it
//! refuses the io_uring calls. So no listener of the caller's session can be
//! reached from inside: a read-only mount stops a write, not a connection or
//! a datagram sent to a socket, and a family such as `AF_VSOCK` has no
//! namespace. A stream or seqpacket pair is connected to its twin and cannot
//! be pointed at another socket. The filter allows what it names, never
//! refuses what it lists: a list of the forbidden misses the family or the
//! type it forgot, as the kernel turns a unix `SOCK_RAW` pair into a
//! datagram one. It also refuses the keyring calls: keyrings have no
//! namespace, and `--new-session` keeps the caller's session keyring.
//!
//! Bubblewrap and the probe's `perl` are never looked up on the `PATH`:
//! [`tools`] resolves them once, from the devbox profile of the project, to
//! files of the Nix store the user cannot write, run by absolute path.
//!
//! The command's standard output and error are pipes the launcher relays:
//! the command never holds a descriptor of the caller, which `/proc/self/fd`
//! would reopen for writing.
//!
//! Nor does it hold a descriptor the caller left open across `exec`, as a CI
//! runner or a shell may: the launcher starts bubblewrap through the
//! profile's `perl` ([`trampoline`]), which closes every descriptor but 0, 1
//! and 2, opens the seccomp filter as [`SECCOMP_FD`], and only then runs
//! bubblewrap by its absolute path. The crate forbids `unsafe`, so the
//! launcher cannot close them itself between `fork` and `exec`.
//!
//! Before the command starts, the probe ([`crate::sandbox_probe`]) checks the
//! sandbox from inside and reports on a pipe the command never holds: one
//! line, `started` or `refused <reason>`. It starts the command only after
//! writing `started`, so a run without that line is a refusal, never an exit
//! code of the command.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

/// The program that builds the sandbox, by its name in the devbox profile.
pub const BWRAP: &str = "bwrap";

/// The program the probe makes its calls with, by its name in the profile.
pub const PERL: &str = "perl";

/// The directory of the devbox profile's programs, under the project root.
pub const PROFILE_BIN: &str = ".devbox/nix/profile/default/bin";

/// The variable devbox sets to the project root, passed on to the command
/// so that a sandbox nested in this one finds the same profile.
pub const PROJECT_ROOT: &str = "DEVBOX_PROJECT_ROOT";

/// The tree every program the sandbox starts outside the command lives in.
pub const STORE: &str = "/nix/store";

/// The shell the probe checks the real home with.
pub const SHELL: &str = "/bin/sh";

/// The descriptor bubblewrap reads the seccomp filter from.
pub const SECCOMP_FD: &str = "3";

/// Where the probe program is bound inside the sandbox.
pub const PROBE: &str = "/sandbox-probe";

/// The trees of the system bound read-only when they exist.
pub const SYSTEM_TREES: [&str; 7] = [
    "/usr",
    "/bin",
    "/sbin",
    "/lib",
    "/lib64",
    "/etc",
    "/nix/store",
];

/// The namespaces the probe finds different from the caller's.
pub const NAMESPACES: [&str; 6] = ["user", "mnt", "net", "pid", "ipc", "uts"];

/// The report of a probe that starts the command.
pub const STARTED: &str = "started";

/// The start of the report of a probe that refuses, before its reason.
pub const REFUSED: &str = "refused ";

/// The file of the root a run holds locked while it lasts.
pub const LOCK: &str = "lock";

/// The longest report read from the probe.
const REPORT_LIMIT: u64 = 4096;

/// The exit code of `xtask sandbox` when the sandbox fails: refused, the
/// command never started (`sandbox: refused:` on standard error), or the
/// command ran and its output could not be relayed. As `env` and `timeout`
/// answer, so that it is not the code of a common tool; a command that exits
/// 125 itself is told apart only by that line.
pub const EXIT_SANDBOX: u8 = 125;

/// The directories of one sandbox, every path absolute and resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// The directory holding the scratch, the decoy and the lock.
    pub root: PathBuf,
    /// The one directory the command may write.
    pub scratch: PathBuf,
    /// The home of the command, inside the scratch.
    pub home: PathBuf,
    /// The temporary directory of the command, inside the scratch.
    pub tmp: PathBuf,
    /// A directory beside the scratch that must refuse a write.
    pub decoy: PathBuf,
    /// The home of the caller, which must not be writable.
    pub real_home: PathBuf,
    /// The [`identity`] of the scratch when it was prepared.
    pub scratch_id: String,
    /// The [`identity`] of the decoy when it was prepared.
    pub decoy_id: String,
}

/// A directory as the kernel names it, `<device>:<inode>`. A bind mount
/// keeps both, so the probe finds the same pair at the same path inside, and
/// another pair when something else is mounted there.
pub fn identity(metadata: &fs::Metadata) -> String {
    format!("{}:{}", metadata.dev(), metadata.ino())
}

/// Creates the directories of the layout under `root` and resolves every
/// path. Refuses a scratch or a decoy that exists as anything but a
/// directory, a real home that is not an absolute directory, and a real home
/// inside the scratch.
pub fn prepare(root: &Path, real_home: &Path) -> Result<Layout, String> {
    if !real_home.is_absolute() {
        return Err(format!(
            "the real home `{}` is not an absolute path",
            real_home.display()
        ));
    }
    let real_home = real_home.canonicalize().map_err(|error| {
        format!(
            "cannot resolve the real home `{}`: {error}",
            real_home.display()
        )
    })?;
    if !real_home.is_dir() {
        return Err(format!(
            "the real home `{}` is not a directory",
            real_home.display()
        ));
    }
    fs::create_dir_all(root).map_err(|error| {
        format!(
            "cannot create the sandbox root `{}`: {error}",
            root.display()
        )
    })?;
    let root = root.canonicalize().map_err(|error| {
        format!(
            "cannot resolve the sandbox root `{}`: {error}",
            root.display()
        )
    })?;
    let scratch = root.join("scratch");
    let scratch_id = own_directory(&scratch)?;
    let decoy = root.join("decoy");
    let decoy_id = own_directory(&decoy)?;
    if real_home.starts_with(&scratch) {
        return Err(format!(
            "the real home `{}` is inside the scratch `{}`",
            real_home.display(),
            scratch.display()
        ));
    }
    let home = scratch.join("home");
    own_directory(&home)?;
    let tmp = scratch.join("tmp");
    own_directory(&tmp)?;
    Ok(Layout {
        root,
        scratch,
        home,
        tmp,
        decoy,
        real_home,
        scratch_id,
        decoy_id,
    })
}

/// Creates `path` as a directory unless it is one already, and returns its
/// [`identity`]. A symbolic link or a file there is an error: the sandbox
/// only binds what it created.
fn own_directory(path: &Path) -> Result<String, String> {
    match fs::create_dir(path) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(error) => return Err(format!("cannot create `{}`: {error}", path.display())),
    }
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot read `{}`: {error}", path.display()))?;
    if !metadata.file_type().is_dir() {
        return Err(format!(
            "`{}` exists and is not a directory the sandbox created",
            path.display()
        ));
    }
    Ok(identity(&metadata))
}

/// The programs the sandbox starts besides the command, each an absolute
/// path into the Nix store, resolved once before the launch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tools {
    /// The project root whose devbox profile they come from.
    pub project: PathBuf,
    pub bwrap: PathBuf,
    pub perl: PathBuf,
}

/// Resolves [`BWRAP`] and [`PERL`] in the devbox profile of `project`, with
/// [`store_program`]. The `PATH` plays no part: a program found earlier on
/// it is never run. The caller names the project, and so the profile: the
/// sandbox guards against the command it runs, never against its caller,
/// who could as well run that command without it.
pub fn tools(project: &Path) -> Result<Tools, String> {
    let bin = project.join(PROFILE_BIN);
    Ok(Tools {
        project: project.to_path_buf(),
        bwrap: store_program(&bin.join(BWRAP))?,
        perl: store_program(&bin.join(PERL))?,
    })
}

/// The file `path` resolves to, through its symbolic links, refused unless
/// it is under [`STORE`], a regular file, executable, and not writable by
/// the user ([`writable_by`]).
pub fn store_program(path: &Path) -> Result<PathBuf, String> {
    let resolved = path
        .canonicalize()
        .map_err(|error| format!("cannot resolve `{}`: {error}", path.display()))?;
    let named = || format!("`{}` resolves to `{}`", path.display(), resolved.display());
    if !resolved.starts_with(STORE) || resolved == Path::new(STORE) {
        return Err(format!("{}, which is not under {STORE}", named()));
    }
    let metadata = fs::metadata(&resolved)
        .map_err(|error| format!("cannot read `{}`: {error}", resolved.display()))?;
    if !metadata.file_type().is_file() {
        return Err(format!("{}, which is not a regular file", named()));
    }
    if metadata.mode() & 0o111 == 0 {
        return Err(format!("{}, which is not executable", named()));
    }
    let user = fs::metadata("/proc/self")
        .map_err(|error| format!("cannot read `/proc/self`: {error}"))?
        .uid();
    if writable_by(metadata.mode(), metadata.uid(), user) {
        return Err(format!("{}, which the user can write", named()));
    }
    Ok(resolved)
}

/// True when a file of `mode`, owned by `owner`, is writable by `user` or
/// can be made so: a write bit is set, or the user owns it and may set one.
pub fn writable_by(mode: u32, owner: u32, user: u32) -> bool {
    mode & 0o222 != 0 || owner == user
}

/// What the caller brings to a run, besides the layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    /// A directory bound read-only, for the tools found under it.
    pub tree: PathBuf,
    /// The program that runs the probe: this crate's binary.
    pub probe: PathBuf,
    /// Bubblewrap and the probe's `perl`.
    pub tools: Tools,
    /// The `PATH` of the command.
    pub path: OsString,
    /// The caller's namespaces, as [`namespaces`] words them.
    pub namespaces: String,
    /// The number of seccomp filters in force on the caller.
    pub filters: u32,
}

/// The caller's namespaces: `<name>:[<inode>]` for each of [`NAMESPACES`],
/// separated by spaces, as `/proc/self/ns` names them.
pub fn namespaces() -> Result<String, String> {
    let mut words = Vec::new();
    for name in NAMESPACES {
        let link = Path::new("/proc/self/ns").join(name);
        let target = fs::read_link(&link)
            .map_err(|error| format!("cannot read `{}`: {error}", link.display()))?;
        words.push(target.to_string_lossy().into_owned());
    }
    Ok(words.join(" "))
}

/// The number of seccomp filters in force, from the text of
/// `/proc/<pid>/status`.
pub fn seccomp_filters(status: &str) -> Result<u32, String> {
    let value = status
        .lines()
        .find_map(|line| line.strip_prefix("Seccomp_filters:"))
        .ok_or("`/proc/self/status` has no `Seccomp_filters` line")?;
    value
        .trim()
        .parse()
        .map_err(|error| format!("`/proc/self/status` gives `Seccomp_filters:{value}`: {error}"))
}

/// The number of seccomp filters in force on this process.
pub fn own_seccomp_filters() -> Result<u32, String> {
    let status = fs::read_to_string("/proc/self/status")
        .map_err(|error| format!("cannot read `/proc/self/status`: {error}"))?;
    seccomp_filters(&status)
}

/// What bubblewrap is given: its options, then after `--` the probe and the
/// command it hands over to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Bubblewrap, by the absolute path [`tools`] resolved.
    pub bwrap: PathBuf,
    /// The `perl` that starts bubblewrap ([`trampoline`]), by the absolute
    /// path [`tools`] resolved.
    pub perl: PathBuf,
    pub options: Vec<OsString>,
    pub inner: Vec<OsString>,
}

/// The options and the inner command of one run. Mount options apply in
/// order: the read-only trees, the writable scratch, the sandbox's own
/// `/dev` and `/proc`, then the root made read-only.
pub fn plan(layout: &Layout, caller: &Caller, command: &[OsString]) -> Plan {
    let mut options: Vec<OsString> = Vec::new();
    let mut add = |words: &[&OsStr]| options.extend(words.iter().map(|word| word.to_os_string()));
    add(&[
        "--unshare-all".as_ref(),
        "--die-with-parent".as_ref(),
        "--new-session".as_ref(),
        "--clearenv".as_ref(),
    ]);
    for tree in SYSTEM_TREES {
        add(&["--ro-bind-try".as_ref(), tree.as_ref(), tree.as_ref()]);
    }
    let tree = caller.tree.as_os_str();
    let decoy = layout.decoy.as_os_str();
    let scratch = layout.scratch.as_os_str();
    add(&["--ro-bind".as_ref(), tree, tree]);
    add(&["--ro-bind".as_ref(), decoy, decoy]);
    add(&["--bind".as_ref(), scratch, scratch]);
    add(&[
        "--ro-bind".as_ref(),
        caller.probe.as_os_str(),
        PROBE.as_ref(),
    ]);
    // An empty, read-only `/tmp`: bubblewrap mounts its own root there, so
    // a sandbox nested in this one needs the directory to exist.
    add(&["--dir".as_ref(), "/tmp".as_ref()]);
    add(&["--dev".as_ref(), "/dev".as_ref()]);
    add(&["--remount-ro".as_ref(), "/dev".as_ref()]);
    add(&["--proc".as_ref(), "/proc".as_ref()]);
    add(&["--remount-ro".as_ref(), "/".as_ref()]);
    add(&["--seccomp".as_ref(), SECCOMP_FD.as_ref()]);
    let config = layout.home.join(".config");
    let cache = layout.home.join(".cache");
    let data = layout.home.join(".local/share");
    let state = layout.home.join(".local/state");
    for (name, value) in [
        ("PATH", caller.path.as_os_str()),
        (PROJECT_ROOT, caller.tools.project.as_os_str()),
        ("HOME", layout.home.as_os_str()),
        ("TMPDIR", layout.tmp.as_os_str()),
        ("XDG_CONFIG_HOME", config.as_os_str()),
        ("XDG_CACHE_HOME", cache.as_os_str()),
        ("XDG_DATA_HOME", data.as_os_str()),
        ("XDG_STATE_HOME", state.as_os_str()),
    ] {
        add(&["--setenv".as_ref(), name.as_ref(), value]);
    }
    add(&["--chdir".as_ref(), scratch]);

    let filters = caller.filters.to_string();
    let mut inner: Vec<OsString> = [
        PROBE.as_ref(),
        "sandbox-probe".as_ref(),
        scratch,
        layout.scratch_id.as_ref(),
        decoy,
        layout.decoy_id.as_ref(),
        layout.real_home.as_os_str(),
        caller.namespaces.as_ref(),
        filters.as_ref(),
        caller.tools.perl.as_os_str(),
        "--".as_ref(),
    ]
    .iter()
    .map(|word: &&OsStr| word.to_os_string())
    .collect();
    inner.extend(command.iter().cloned());
    Plan {
        bwrap: caller.tools.bwrap.clone(),
        perl: caller.tools.perl.clone(),
        options,
        inner,
    }
}

// Classic BPF, as the kernel runs a seccomp filter over `struct seccomp_data`:
// the call number at offset 0, the architecture at 4, the first argument at
// 16, the second at 24, their low half first on these little-endian
// architectures.
const LOAD_WORD: u16 = 0x20;
const AND: u16 = 0x54;
const JUMP_EQUAL: u16 = 0x15;
const JUMP_AT_LEAST: u16 = 0x35;
const RETURN: u16 = 0x06;
const OFFSET_NUMBER: u32 = 0;
const OFFSET_ARCH: u32 = 4;
const OFFSET_FIRST_ARGUMENT: u32 = 16;
const OFFSET_SECOND_ARGUMENT: u32 = 24;
/// `SECCOMP_RET_ALLOW`.
pub const ALLOW: u32 = 0x7fff_0000;
/// `EPERM`.
pub const EPERM: i32 = 1;
/// `SECCOMP_RET_ERRNO` with [`EPERM`].
pub const DENY: u32 = 0x0005_0000 | EPERM as u32;
/// `EAFNOSUPPORT`, the same number on both architectures.
pub const EAFNOSUPPORT: i32 = 97;
/// `SECCOMP_RET_ERRNO` with [`EAFNOSUPPORT`]: the answer to a socket of a
/// family the filter does not allow. No other filter and no kernel answers a
/// unix socket so, which lets the probe tell this filter at work: the kernel
/// keeps the answer of the newest filter over an older one of the same
/// action.
pub const DENY_FAMILY: u32 = 0x0005_0000 | EAFNOSUPPORT as u32;
/// The bit of an x32 call number on x86_64.
const X32_BIT: u32 = 0x4000_0000;
/// `AF_UNIX`, allowed for a stream or seqpacket pair alone.
pub const AF_UNIX: u32 = 1;
/// The families of a socket the filter allows, the same numbers on both
/// architectures: `AF_INET`, `AF_INET6` and `AF_NETLINK`, each confined by
/// the new network namespace, which holds a loopback alone. Every other
/// family, of `socket` and of `socketpair` alike, is refused with
/// [`EAFNOSUPPORT`].
pub const SOCKET_FAMILIES: [u32; 3] = [2, 10, 16];
/// The type of a socket, without `SOCK_CLOEXEC` and `SOCK_NONBLOCK`.
const SOCK_TYPE_MASK: u32 = 0xf;
/// The two types of a unix pair the filter allows.
const SOCK_STREAM: u32 = 1;
const SOCK_SEQPACKET: u32 = 5;
/// `io_uring_setup`, `io_uring_enter`, `io_uring_register`, the same numbers
/// on both architectures: a ring can create a socket the filter never sees.
const IO_URING_FIRST: u32 = 425;
const IO_URING_END: u32 = 428;

enum Step {
    Load(u32),
    And(u32),
    Jump(u16, u32, &'static str, &'static str),
    Return(u32),
}

/// The seccomp filter of the sandbox for `arch` (a value of
/// `std::env::consts::ARCH`), as the bytes bubblewrap reads: it refuses with
/// `EPERM` a call of another architecture, an x32 call, the io_uring calls
/// and the keyring calls ([`keyring_calls`]); allows `socket` and
/// `socketpair` for a family of [`SOCKET_FAMILIES`], and `socketpair` for
/// `AF_UNIX` when its type is `SOCK_STREAM` or `SOCK_SEQPACKET`, since any
/// other unix pair the kernel makes is a datagram one, which can send to any
/// socket file it names; refuses every other `socket` and `socketpair` with
/// [`EAFNOSUPPORT`]; and allows the rest.
pub fn seccomp_program(arch: &str) -> Result<Vec<u8>, String> {
    let (audit_arch, x32) = match arch {
        "x86_64" => (0xc000_003e, true),
        "aarch64" => (0xc000_00b7, false),
        other => {
            return Err(format!(
                "no seccomp filter is written for the architecture `{other}`"
            ));
        }
    };
    let (socket, socketpair) = socket_calls(arch)?;
    let mut steps: Vec<(&str, Step)> = vec![
        ("", Step::Load(OFFSET_ARCH)),
        ("", Step::Jump(JUMP_EQUAL, audit_arch, "", "deny")),
        ("", Step::Load(OFFSET_NUMBER)),
    ];
    if x32 {
        steps.push(("", Step::Jump(JUMP_AT_LEAST, X32_BIT, "deny", "")));
    }
    steps.extend([
        ("", Step::Jump(JUMP_EQUAL, socket, "family", "")),
        ("", Step::Jump(JUMP_EQUAL, socketpair, "pair", "")),
    ]);
    for number in keyring_calls(arch)? {
        steps.push(("", Step::Jump(JUMP_EQUAL, number, "deny", "")));
    }
    steps.extend([
        ("", Step::Jump(JUMP_AT_LEAST, IO_URING_FIRST, "", "allow")),
        ("", Step::Jump(JUMP_AT_LEAST, IO_URING_END, "allow", "deny")),
        ("pair", Step::Load(OFFSET_FIRST_ARGUMENT)),
        ("", Step::Jump(JUMP_EQUAL, AF_UNIX, "", "family")),
        ("", Step::Load(OFFSET_SECOND_ARGUMENT)),
        ("", Step::And(SOCK_TYPE_MASK)),
        ("", Step::Jump(JUMP_EQUAL, SOCK_STREAM, "allow", "")),
        (
            "",
            Step::Jump(JUMP_EQUAL, SOCK_SEQPACKET, "allow", "deny family"),
        ),
        ("family", Step::Load(OFFSET_FIRST_ARGUMENT)),
    ]);
    for family in SOCKET_FAMILIES {
        steps.push(("", Step::Jump(JUMP_EQUAL, family, "allow", "")));
    }
    steps.extend([
        ("deny family", Step::Return(DENY_FAMILY)),
        ("allow", Step::Return(ALLOW)),
        ("deny", Step::Return(DENY)),
    ]);
    let target = |from: usize, label: &str| -> Result<u8, String> {
        if label.is_empty() {
            return Ok(0);
        }
        let to = steps
            .iter()
            .position(|(name, _)| *name == label)
            .ok_or_else(|| format!("the seccomp filter has no label `{label}`"))?;
        to.checked_sub(from + 1)
            .and_then(|distance| u8::try_from(distance).ok())
            .ok_or_else(|| format!("the seccomp filter cannot jump to `{label}`"))
    };
    let mut bytes = Vec::with_capacity(steps.len() * 8);
    for (index, (_, step)) in steps.iter().enumerate() {
        let (code, if_true, if_false, value) = match step {
            Step::Load(offset) => (LOAD_WORD, 0, 0, *offset),
            Step::And(mask) => (AND, 0, 0, *mask),
            Step::Jump(code, value, yes, no) => {
                (*code, target(index, yes)?, target(index, no)?, *value)
            }
            Step::Return(action) => (RETURN, 0, 0, *action),
        };
        bytes.extend(code.to_le_bytes());
        bytes.push(if_true);
        bytes.push(if_false);
        bytes.extend(value.to_le_bytes());
    }
    Ok(bytes)
}

/// `socket` and `socketpair` for `arch`, in that order.
pub fn socket_calls(arch: &str) -> Result<(u32, u32), String> {
    match arch {
        "x86_64" => Ok((41, 53)),
        "aarch64" => Ok((198, 199)),
        other => Err(format!(
            "no seccomp filter is written for the architecture `{other}`"
        )),
    }
}

/// `add_key`, `request_key` and `keyctl` for `arch`, in that order.
pub fn keyring_calls(arch: &str) -> Result<[u32; 3], String> {
    match arch {
        "x86_64" => Ok([248, 249, 250]),
        "aarch64" => Ok([217, 218, 219]),
        other => Err(format!(
            "no seccomp filter is written for the architecture `{other}`"
        )),
    }
}

/// Holds `<root>/lock` locked for the life of the returned file: a second
/// run on the same root is refused while the first lasts.
///
/// The lock belongs to the open file, and a child forked by another thread
/// of the process holds a copy of it until its `exec` closes it: a process
/// that starts programs from several threads, such as a test harness, may
/// find its own root held for that instant. Such a process gives each run
/// its own root; the refusal is never a run started on a held root.
fn lock(root: &Path) -> Result<File, String> {
    let path = root.join(LOCK);
    let file = match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            let metadata = fs::symlink_metadata(&path)
                .map_err(|error| format!("sandbox: cannot read `{}`: {error}", path.display()))?;
            if !metadata.file_type().is_file() {
                return Err(format!(
                    "sandbox: `{}` exists and is not a lock file the sandbox created",
                    path.display()
                ));
            }
            OpenOptions::new()
                .write(true)
                .open(&path)
                .map_err(|error| format!("sandbox: cannot open `{}`: {error}", path.display()))?
        }
        Err(error) => {
            return Err(format!(
                "sandbox: cannot create `{}`: {error}",
                path.display()
            ));
        }
    };
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(format!(
            "sandbox: refused: another run holds the root `{}`",
            root.display()
        )),
        Err(TryLockError::Error(error)) => Err(format!(
            "sandbox: cannot lock `{}`: {error}",
            path.display()
        )),
    }
}

/// A name for the files of one run: the process and the time.
fn run_name() -> Result<String, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("sandbox: the clock is before the epoch: {error}"))?
        .as_nanos();
    Ok(format!("{}-{nanos}", std::process::id()))
}

/// Starts bubblewrap on the plan, reads the report of the probe, waits, and
/// returns the exit code of the command when the probe reported its start.
/// A command killed by a signal answers 128 plus the signal.
pub fn execute(layout: &Layout, plan: &Plan) -> Result<i32, String> {
    let program =
        seccomp_program(std::env::consts::ARCH).map_err(|error| format!("sandbox: {error}"))?;
    execute_with_filter(layout, plan, &program)
}

/// [`execute`] with the seccomp filter given as the bytes bubblewrap reads.
/// The probe refuses a filter that does not answer a unix socket as
/// [`seccomp_program`]'s does.
pub fn execute_with_filter(layout: &Layout, plan: &Plan, program: &[u8]) -> Result<i32, String> {
    let _held = lock(&layout.root)?;
    let filter = layout.root.join(format!("seccomp-{}.bpf", run_name()?));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&filter)
        .map_err(|error| format!("sandbox: cannot create `{}`: {error}", filter.display()))?;
    let written = file
        .write_all(program)
        .map_err(|error| format!("sandbox: cannot write `{}`: {error}", filter.display()));
    drop(file);
    let outcome = written.and_then(|()| launch(plan, &filter));
    // The filter is this run's own file, created above under the root.
    let removed = fs::remove_file(&filter)
        .map_err(|error| format!("sandbox: cannot remove `{}`: {error}", filter.display()));
    let (report, code, unrelayed) = outcome?;
    removed?;
    if report == STARTED {
        return match unrelayed {
            None => Ok(code),
            Some(failure) => Err(format!(
                "sandbox: the command ran and exited {code}, but {failure}"
            )),
        };
    }
    if let Some(reason) = report.strip_prefix(REFUSED) {
        return Err(format!("sandbox: refused: {reason}"));
    }
    Err(format!(
        "sandbox: refused: the probe did not report (`{BWRAP}` exited {code}, report {report:?}); \
         the probe starts the command only after reporting `{STARTED}`"
    ))
}

/// The program `perl` runs to start bubblewrap, given the filter, bubblewrap
/// and its arguments: it closes every descriptor above 2, as
/// `/proc/self/fd` lists them, then opens the filter as [`SECCOMP_FD`]
/// without close-on-exec (`$^F`), and runs bubblewrap by its absolute path.
/// Any failure exits [`EXIT_SANDBOX`] before bubblewrap starts, so the probe
/// never reports.
pub fn trampoline() -> String {
    format!(
        r#"use strict;
use POSIX ();
my ($filter, $bwrap, @arguments) = @ARGV;
sub fail {{ print STDERR "sandbox-launch: $_[0]\n"; exit {EXIT_SANDBOX}; }}
opendir(my $listing, "/proc/self/fd") or fail("cannot list /proc/self/fd: $!");
my $own = fileno($listing);
defined $own or fail("the listing of /proc/self/fd has no descriptor");
my @inherited = grep {{ /\A[0-9]+\z/ && $_ > 2 && $_ != $own }} readdir($listing);
closedir($listing) or fail("cannot close the listing of /proc/self/fd: $!");
for my $fd (@inherited) {{
    defined POSIX::close($fd) or fail("cannot close descriptor $fd: $!");
}}
$^F = {SECCOMP_FD};
open(my $seccomp, "<", $filter) or fail("cannot open $filter: $!");
fileno($seccomp) == {SECCOMP_FD} or fail("the filter is descriptor " . fileno($seccomp) . ", not {SECCOMP_FD}");
exec {{ $bwrap }} $bwrap, @arguments;
fail("cannot start $bwrap: $!");
"#
    )
}

/// Runs bubblewrap through `perl` and the [`trampoline`], which leaves it
/// descriptors 0 to 2 and the filter as [`SECCOMP_FD`] alone, with the write
/// end of the report pipe as its standard input and pipes as
/// its standard output and error, relayed to the launcher's own. Returns the
/// first line of the report, the exit code, and what could not be relayed.
fn launch(plan: &Plan, filter: &Path) -> Result<(String, i32, Option<String>), String> {
    let (reader, writer) =
        std::io::pipe().map_err(|error| format!("sandbox: cannot create a pipe: {error}"))?;
    let duplicate = |name: &str, fd: std::os::fd::BorrowedFd<'_>| {
        fd.try_clone_to_owned()
            .map_err(|error| format!("sandbox: cannot relay to the {name}: {error}"))
    };
    let out = duplicate("standard output", std::io::stdout().as_fd())?;
    let err = duplicate("standard error", std::io::stderr().as_fd())?;
    // The command, and the write end it holds, end with this statement: the
    // probe and bubblewrap are then the only holders.
    let mut child = Command::new(&plan.perl)
        .arg("-e")
        .arg(trampoline())
        .arg("--")
        .arg(filter)
        .arg(&plan.bwrap)
        .args(&plan.options)
        .arg("--")
        .args(&plan.inner)
        .stdin(writer)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("sandbox: cannot start `{}`: {error}", plan.perl.display()))?;
    let relays = [
        (
            "standard output",
            child.stdout.take().map(|from| relay(from, out)),
        ),
        (
            "standard error",
            child.stderr.take().map(|from| relay(from, err)),
        ),
    ];
    let report = first_line(reader);
    let status = child
        .wait()
        .map_err(|error| format!("sandbox: cannot wait for `{BWRAP}`: {error}"))?;
    let code = status
        .code()
        .or_else(|| status.signal().map(|signal| 128 + signal))
        .ok_or_else(|| format!("sandbox: `{BWRAP}` ended without a status: {status}"))?;
    let mut unrelayed = Vec::new();
    for (name, handle) in relays {
        let failure = match handle.map(JoinHandle::join) {
            Some(Ok(Ok(_))) => continue,
            Some(Ok(Err(error))) => error.to_string(),
            Some(Err(_)) => "the relay panicked".to_string(),
            None => "no pipe was opened".to_string(),
        };
        unrelayed.push(format!("its {name} could not be relayed: {failure}"));
    }
    let unrelayed = (!unrelayed.is_empty()).then(|| unrelayed.join("; "));
    Ok((report?, code, unrelayed))
}

/// Copies what the command writes to `to`, a descriptor of the launcher. On
/// a failed write it stops reading: the command's next write then fails as
/// it would on the launcher's own descriptor.
///
/// A plain read and write: `std::io::copy` splices into a file at an offset
/// of its own, which leaves the position the launcher shares with the
/// caller's other writers behind, and their next write overwrites the
/// command's output.
fn relay(mut from: impl Read + Send + 'static, to: OwnedFd) -> JoinHandle<std::io::Result<u64>> {
    std::thread::spawn(move || {
        let mut to = File::from(to);
        let mut buffer = [0u8; 8192];
        let mut total = 0;
        loop {
            let read = match from.read(&mut buffer) {
                Ok(0) => return Ok(total),
                Ok(read) => read,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            };
            to.write_all(&buffer[..read])?;
            total += read as u64;
        }
    })
}

/// The bytes before the first newline, or all of them at the end of the
/// pipe, up to [`REPORT_LIMIT`]. Stops at the newline: the command may keep
/// running long after the report.
fn first_line(reader: impl Read) -> Result<String, String> {
    let mut line = Vec::new();
    BufReader::new(reader.take(REPORT_LIMIT))
        .read_until(b'\n', &mut line)
        .map_err(|error| format!("sandbox: cannot read the report: {error}"))?;
    if line.last() == Some(&b'\n') {
        line.pop();
    }
    Ok(String::from_utf8_lossy(&line).into_owned())
}

/// Resolves the [`tools`] of `project`, prepares the layout under `root`,
/// then runs `command` in the sandbox and returns its exit code. Refuses a tree that holds the real home: every
/// socket and pipe of the caller's session would be bound with it.
pub fn run(
    root: &Path,
    real_home: &Path,
    tree: &Path,
    probe: &Path,
    project: &Path,
    path: &OsStr,
    command: &[OsString],
) -> Result<i32, String> {
    if command.is_empty() {
        return Err("sandbox: no command to run".to_string());
    }
    let tools = tools(project).map_err(|error| format!("sandbox: refused: {error}"))?;
    let layout = prepare(root, real_home).map_err(|error| format!("sandbox: {error}"))?;
    let tree = tree
        .canonicalize()
        .map_err(|error| format!("sandbox: cannot resolve `{}`: {error}", tree.display()))?;
    if layout.real_home.starts_with(&tree) {
        return Err(format!(
            "sandbox: the directory `{}` holds the real home `{}`: it cannot be bound",
            tree.display(),
            layout.real_home.display()
        ));
    }
    let caller = Caller {
        tree,
        probe: probe.to_path_buf(),
        tools,
        path: path.to_os_string(),
        namespaces: namespaces().map_err(|error| format!("sandbox: {error}"))?,
        filters: own_seccomp_filters().map_err(|error| format!("sandbox: {error}"))?,
    };
    execute(&layout, &plan(&layout, &caller, command))
}

#[cfg(test)]
mod tests {
    use super::*;

    const X86_64: u32 = 0xc000_003e;
    const AARCH64: u32 = 0xc000_00b7;
    const I386: u32 = 0x4000_0003;

    /// Runs a classic BPF program over a `struct seccomp_data` holding the
    /// call number, the architecture and the first two arguments.
    fn evaluate(program: &[u8], arch: u32, number: u32, first: u64, second: u64) -> u32 {
        let mut data = [0u8; 64];
        data[0..4].copy_from_slice(&number.to_le_bytes());
        data[4..8].copy_from_slice(&arch.to_le_bytes());
        data[16..24].copy_from_slice(&first.to_le_bytes());
        data[24..32].copy_from_slice(&second.to_le_bytes());
        let (mut accumulator, mut counter) = (0u32, 0usize);
        loop {
            let step = &program[counter * 8..counter * 8 + 8];
            let code = u16::from_le_bytes([step[0], step[1]]);
            let (if_true, if_false) = (usize::from(step[2]), usize::from(step[3]));
            let value = u32::from_le_bytes([step[4], step[5], step[6], step[7]]);
            let jump = |taken: bool| counter + 1 + if taken { if_true } else { if_false };
            counter = match code {
                LOAD_WORD => {
                    let at = value as usize;
                    accumulator =
                        u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
                    counter + 1
                }
                AND => {
                    accumulator &= value;
                    counter + 1
                }
                JUMP_EQUAL => jump(accumulator == value),
                JUMP_AT_LEAST => jump(accumulator >= value),
                RETURN => return value,
                other => panic!("an instruction the filter does not use: {other:#x}"),
            };
        }
    }

    // `socket` and `socketpair` take the domain first, then the type, which
    // may carry `SOCK_CLOEXEC` (0x80000) and `SOCK_NONBLOCK` (0x800).
    const STREAM: u64 = 1;
    const DGRAM: u64 = 2;
    const SEQPACKET: u64 = 5;
    const CLOEXEC: u64 = 0x8_0000;
    const NONBLOCK: u64 = 0x800;

    #[test]
    fn the_filter_refuses_a_unix_socket_io_uring_and_foreign_calls_on_x86_64() {
        let program = seccomp_program("x86_64").expect("a filter");
        let verdict =
            |arch, number, first| evaluate(&program, arch, number, first, DGRAM | CLOEXEC);
        assert_eq!(verdict(X86_64, 41, 1), DENY_FAMILY, "socket(AF_UNIX)");
        assert_eq!(
            verdict(X86_64, 41, 0x1_0000_0001),
            DENY_FAMILY,
            "the kernel reads an int"
        );
        assert_eq!(verdict(X86_64, 41, 2), ALLOW, "socket(AF_INET)");
        assert_eq!(verdict(X86_64, 41, 16), ALLOW, "socket(AF_NETLINK)");
        assert_eq!(verdict(X86_64, X32_BIT | 41, 2), DENY, "an x32 call");
        for number in [425, 426, 427] {
            assert_eq!(verdict(X86_64, number, 0), DENY, "io_uring {number}");
        }
        for number in [0, 1, 59, 424, 428] {
            assert_eq!(verdict(X86_64, number, 1), ALLOW, "call {number}");
        }
        assert_eq!(verdict(I386, 3, 0), DENY, "a call of another architecture");
        assert_eq!(
            verdict(AARCH64, 0, 0),
            DENY,
            "a call of another architecture"
        );
    }

    /// The verdicts on `socket` and `socketpair`, whose numbers are `socket`
    /// and `socketpair` for `arch`: every type from 0 to 10, with and without
    /// the flags; a unix pair is allowed for the stream and seqpacket types
    /// alone, a unix socket for none.
    fn assert_pairs(program: &[u8], arch: u32, socket: u32, socketpair: u32) {
        let pair = |domain, kind| evaluate(program, arch, socketpair, domain, kind);
        for kind in 0..=10 {
            let expected = if kind == STREAM || kind == SEQPACKET {
                ALLOW
            } else {
                DENY_FAMILY
            };
            for flags in [0, CLOEXEC, NONBLOCK, CLOEXEC | NONBLOCK] {
                let typed = kind | flags;
                assert_eq!(pair(1, typed), expected, "socketpair(AF_UNIX, {typed:#x})");
                assert_eq!(
                    evaluate(program, arch, socket, 1, typed),
                    DENY_FAMILY,
                    "socket(AF_UNIX, {typed:#x})"
                );
            }
        }
        assert_eq!(
            pair(0x1_0000_0001, DGRAM),
            DENY_FAMILY,
            "the kernel reads an int"
        );
        for kind in [STREAM, SEQPACKET, STREAM | CLOEXEC, SEQPACKET | NONBLOCK] {
            assert_eq!(pair(1, kind), ALLOW, "a connected pair, {kind:#x}");
        }
        assert_eq!(pair(2, DGRAM), ALLOW, "socketpair(AF_INET), which fails");
    }

    #[test]
    fn the_filter_refuses_a_unix_datagram_pair_and_allows_a_connected_one() {
        let x86_64 = seccomp_program("x86_64").expect("a filter");
        assert_pairs(&x86_64, X86_64, 41, 53);
        let aarch64 = seccomp_program("aarch64").expect("a filter");
        assert_pairs(&aarch64, AARCH64, 198, 199);
        assert_eq!(
            evaluate(&aarch64, AARCH64, 53, 1, DGRAM),
            ALLOW,
            "call 53 is no socketpair on aarch64"
        );
    }

    #[test]
    fn the_filter_refuses_a_unix_socket_and_io_uring_on_aarch64() {
        let program = seccomp_program("aarch64").expect("a filter");
        let verdict = |arch, number, first| evaluate(&program, arch, number, first, DGRAM);
        assert_eq!(verdict(AARCH64, 198, 1), DENY_FAMILY, "socket(AF_UNIX)");
        assert_eq!(verdict(AARCH64, 198, 2), ALLOW, "socket(AF_INET)");
        assert_eq!(verdict(AARCH64, 41, 1), ALLOW, "call 41 is no socket here");
        assert_eq!(verdict(AARCH64, 426, 0), DENY, "io_uring_enter");
        assert_eq!(
            verdict(X86_64, 0, 0),
            DENY,
            "a call of another architecture"
        );
        assert!(seccomp_program("riscv64").is_err());
    }

    /// The verdicts on `socket` and `socketpair` for every family from 0 to
    /// 63, `AF_MAX` being 46 today, and for numbers the kernel reads as an
    /// int: only the families of the allowlist pass, by a literal list.
    fn assert_families(program: &[u8], arch: u32, socket: u32, socketpair: u32) {
        const ALLOWED: [u64; 3] = [2, 10, 16];
        let families = (0..=63).chain([255, 0xffff, 0xffff_ffff, 0x1_0000_0028]);
        for family in families {
            let low = family & 0xffff_ffff;
            for kind in [STREAM, DGRAM, 3, SEQPACKET | CLOEXEC] {
                let expected = if ALLOWED.contains(&low) {
                    ALLOW
                } else {
                    DENY_FAMILY
                };
                assert_eq!(
                    evaluate(program, arch, socket, family, kind),
                    expected,
                    "socket({family:#x}, {kind:#x})"
                );
                if low == 1 {
                    continue;
                }
                assert_eq!(
                    evaluate(program, arch, socketpair, family, kind),
                    expected,
                    "socketpair({family:#x}, {kind:#x})"
                );
            }
        }
        for (name, family) in [("AF_PACKET", 17), ("AF_ALG", 38), ("AF_VSOCK", 40)] {
            assert_eq!(
                evaluate(program, arch, socket, family, STREAM),
                DENY_FAMILY,
                "{name}"
            );
        }
        assert_eq!(
            evaluate(program, arch, socket, 0x1_0000_0002, STREAM),
            ALLOW,
            "the kernel reads an int: AF_INET"
        );
    }

    #[test]
    fn the_filter_allows_the_socket_families_of_its_allowlist_alone() {
        let x86_64 = seccomp_program("x86_64").expect("a filter");
        assert_families(&x86_64, X86_64, 41, 53);
        let aarch64 = seccomp_program("aarch64").expect("a filter");
        assert_families(&aarch64, AARCH64, 198, 199);
        assert_eq!(SOCKET_FAMILIES, [2, 10, 16]);
    }

    #[test]
    fn a_file_the_user_owns_or_that_has_a_write_bit_is_writable() {
        assert!(!writable_by(0o555, 0, 1000));
        assert!(!writable_by(0o444, 0, 1000));
        for mode in [0o755, 0o575, 0o557, 0o200, 0o020, 0o002] {
            assert!(writable_by(mode, 0, 1000), "{mode:o}");
        }
        assert!(writable_by(0o555, 1000, 1000), "the owner may chmod");
    }

    #[test]
    fn a_program_is_refused_outside_the_store_or_as_no_regular_executable() {
        let outside = std::env::current_exe().expect("the test binary");
        let refused = store_program(&outside);
        assert!(
            matches!(&refused, Err(message) if message.ends_with("which is not under /nix/store")),
            "{refused:?}"
        );
        let store = store_program(Path::new(STORE));
        assert!(
            matches!(&store, Err(message) if message.ends_with("which is not under /nix/store")),
            "{store:?}"
        );
        let project = std::env::var_os(PROJECT_ROOT).expect("the tests run through devbox");
        let tools = tools(Path::new(&project)).expect("the tools of the devbox profile");
        assert!(tools.bwrap.starts_with(STORE) && tools.bwrap.ends_with("bin/bwrap"));
        assert!(tools.perl.starts_with(STORE) && tools.perl.ends_with("bin/perl"));
        assert_eq!(store_program(&tools.perl), Ok(tools.perl.clone()));
        let package = tools
            .perl
            .parent()
            .and_then(Path::parent)
            .expect("a package");
        let directory = store_program(&package.join("bin"));
        assert!(
            matches!(&directory, Err(message) if message.ends_with("which is not a regular file")),
            "{directory:?}"
        );
        let module = package.join(format!("lib/perl5/{}/strict.pm", perl_version(package)));
        let plain = store_program(&module);
        assert!(
            matches!(&plain, Err(message) if message.ends_with("which is not executable")),
            "{plain:?}"
        );
    }

    /// The version directory of the perl package `package`, from its name.
    fn perl_version(package: &Path) -> String {
        let name = package.file_name().expect("a name").to_string_lossy();
        name.rsplit('-').next().expect("a version").to_string()
    }

    #[test]
    fn the_filter_refuses_the_keyring_calls_with_eperm() {
        for (name, arch, neighbours) in [
            ("x86_64", X86_64, [247, 251]),
            ("aarch64", AARCH64, [216, 220]),
        ] {
            let program = seccomp_program(name).expect("a filter");
            for number in keyring_calls(name).expect("the keyring calls") {
                assert_eq!(
                    evaluate(&program, arch, number, 0, 0),
                    DENY,
                    "{name} {number}"
                );
            }
            for number in neighbours {
                assert_eq!(
                    evaluate(&program, arch, number, 0, 0),
                    ALLOW,
                    "{name} {number}"
                );
            }
        }
        assert_eq!(socket_calls("x86_64"), Ok((41, 53)));
        assert_eq!(socket_calls("aarch64"), Ok((198, 199)));
        assert!(socket_calls("riscv64").is_err());
        assert_eq!(keyring_calls("x86_64"), Ok([248, 249, 250]));
        assert_eq!(keyring_calls("aarch64"), Ok([217, 218, 219]));
        assert!(keyring_calls("riscv64").is_err());
    }

    #[test]
    fn the_filter_count_is_read_from_the_process_status() {
        assert_eq!(
            seccomp_filters("Name:\tx\nSeccomp:\t2\nSeccomp_filters:\t3\n"),
            Ok(3)
        );
        assert!(seccomp_filters("Seccomp:\t0\n").is_err());
        assert!(seccomp_filters("Seccomp_filters:\tmany\n").is_err());
    }
}
