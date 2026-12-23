//! The self-check of the sandbox, run inside it as its first process.
//!
//! It proves, in this order, and refuses at the first fact that fails:
//!
//! 1. every namespace of [`NAMESPACES`] differs from the caller's;
//! 2. one seccomp filter more than the caller's is in force, and it is the
//!    filter of this sandbox: `socket(AF_UNIX, SOCK_DGRAM)` and a unix
//!    datagram pair fail with [`EAFNOSUPPORT`], its own answer, which the
//!    kernel keeps over an older filter's; so do, made by `perl` ([`CALLS`],
//!    [`refused_sockets`]) with the exact type given, a unix socket of every
//!    type and a unix pair of every type but stream and seqpacket, each
//!    with and without `SOCK_CLOEXEC` and `SOCK_NONBLOCK`, and a socket and
//!    a pair of families outside the allowlist; and the keyring calls fail
//!    with [`EPERM`];
//! 3. no descriptor is open but 0, 1 and 2, and each of those is a pipe:
//!    the launcher gives no other, and any other descriptor reaches outside
//!    through `/proc/self/fd`;
//! 4. an access check finds the real home not writable, when it is there at
//!    all (no write is attempted there);
//! 5. the decoy is the directory the launcher prepared, by device and
//!    inode, and a write to it fails because its file system is read-only;
//! 6. the scratch is the directory the launcher prepared, and a write to it
//!    succeeds: a directory mounted on the scratch's path fails the first;
//! 7. every mount without the `ro` option is the scratch, the sandbox's
//!    `/proc`, its `/dev/pts`, or a device node bubblewrap binds.
//!
//! The report goes to standard input, the write end of a pipe only the
//! launcher reads: `started`, then the command replaces the probe with
//! `/dev/null` as its standard input; or `refused <reason>`, and the command
//! never starts.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::UnixDatagram;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::sandbox::{
    AF_UNIX, EAFNOSUPPORT, EPERM, EXIT_SANDBOX, NAMESPACES, REFUSED, SHELL, STARTED, identity,
    keyring_calls, seccomp_filters, socket_calls,
};

/// The file the probe tries to write in the decoy.
pub const DECOY_PROBE: &str = "write-probe";

/// The file the probe writes in the scratch.
pub const SCRATCH_PROBE: &str = ".sandbox-probe";

/// The exit code of a probe that refused.
pub const EXIT_REFUSED: u8 = EXIT_SANDBOX;

/// The exit code when the command cannot start, as a shell answers.
pub const EXIT_NOT_STARTED: u8 = 127;

/// The device nodes bubblewrap binds into its `/dev`.
pub const DEVICES: [&str; 6] = [
    "/dev/null",
    "/dev/zero",
    "/dev/full",
    "/dev/random",
    "/dev/urandom",
    "/dev/tty",
];

/// The program `perl` runs for the calls the standard library cannot make,
/// given the numbers of `add_key`, `request_key`, `keyctl`, `socket` and
/// `socketpair`, then one word `<call>,<family>,<type>` per socket to try
/// ([`refused_sockets`]): one line per call, its name then `ok` or the
/// errno. Every call is a raw `syscall`, with the type as given: `perl`'s
/// own `socket` adds `SOCK_CLOEXEC`. The keyring calls change nothing when
/// allowed: `keyctl` reads the id of the session keyring, and an empty key
/// type fails `add_key` and `request_key` with `EINVAL`.
pub const CALLS: &str = r#"my ($add_key, $request_key, $keyctl, $socket, $socketpair) =
  map { $_ + 0 } @ARGV[0 .. 4];
# `syscall` writes through a string argument: none is a literal.
my ($type, $description, $pair) = ("", "", "\0" x 8);
sub answer { print "$_[0] ", ($_[1] == -1 ? $! + 0 : "ok"), "\n" }
for (@ARGV[5 .. $#ARGV]) {
  my ($call, $domain, $kind) = split /,/;
  ($domain, $kind) = map { $_ + 0 } ($domain, $kind);
  my $name = sprintf("%s(%d, 0x%x)", $call, $domain, $kind);
  answer($name, $call eq "socketpair"
    ? syscall($socketpair, $domain, $kind, 0, $pair)
    : syscall($socket, $domain, $kind, 0));
}
answer("keyctl", syscall($keyctl, 0, -3, 0));
answer("add_key", syscall($add_key, $type, $description, 0, 0, -3));
answer("request_key", syscall($request_key, $type, $description, 0, 0));
"#;

/// `SOCK_CLOEXEC` and `SOCK_NONBLOCK`, which a type may carry.
pub const SOCKET_FLAGS: [u32; 2] = [0x8_0000, 0x800];

/// The families outside the allowlist the probe tries live: `AF_PACKET`,
/// which the kernel answers without the filter with `EPERM` here, `AF_ALG`,
/// which it creates, and `AF_VSOCK`, which no namespace confines.
pub const FOREIGN_FAMILIES: [(u32, u32); 3] = [(17, 3), (38, 5), (40, 1)];

/// The sockets [`CALLS`] tries, in its order, as `(call, family, type)`,
/// each refused by the filter: a unix socket of every type from 0 to 10, a
/// unix pair of every type but stream and seqpacket, each type bare and
/// with every combination of [`SOCKET_FLAGS`]; then a socket and a pair of
/// each of [`FOREIGN_FAMILIES`].
pub fn refused_sockets() -> Vec<(&'static str, u32, u32)> {
    let [cloexec, nonblock] = SOCKET_FLAGS;
    let flagged = |kind: u32| [0, cloexec, nonblock, cloexec | nonblock].map(|flags| kind | flags);
    let sockets = (0..=10)
        .flat_map(flagged)
        .map(|kind| ("socket", AF_UNIX, kind));
    let pairs = (0..=10)
        .filter(|kind| ![1, 5].contains(kind))
        .flat_map(flagged)
        .map(|kind| ("socketpair", AF_UNIX, kind));
    let foreign = ["socket", "socketpair"]
        .into_iter()
        .flat_map(|call| FOREIGN_FAMILIES.map(|(family, kind)| (call, family, kind)));
    sockets.chain(pairs).chain(foreign).collect()
}

/// The calls [`CALLS`] reports, in its order, each with the errno the filter
/// answers it.
pub fn expected_calls() -> Vec<(String, i32)> {
    let sockets = refused_sockets()
        .into_iter()
        .map(|(call, family, kind)| (format!("{call}({family}, {kind:#x})"), EAFNOSUPPORT));
    let keys = ["keyctl", "add_key", "request_key"].map(|name| (name.to_string(), EPERM));
    sockets.chain(keys).collect()
}

/// What the launcher tells the probe, word for word from its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expected {
    pub scratch: String,
    /// The scratch's `<device>:<inode>` when the launcher prepared it.
    pub scratch_id: String,
    pub decoy: String,
    /// The decoy's `<device>:<inode>` when the launcher prepared it.
    pub decoy_id: String,
    pub real_home: String,
    /// The caller's namespaces, as `sandbox::namespaces` words them.
    pub namespaces: String,
    /// The number of seccomp filters in force on the caller.
    pub filters: String,
    /// The absolute path of `perl` in the Nix store, resolved by the
    /// launcher: the probe never looks it up on the `PATH`.
    pub perl: String,
}

/// An open descriptor of the probe: its number, and whether it is a pipe.
pub type Descriptor = (u32, bool);

/// Checks the sandbox, reports, and on success replaces the probe with the
/// command. Returns only on a refusal, or with [`EXIT_NOT_STARTED`] when
/// the command cannot start after the report.
pub fn run(expected: &Expected, command: &[String]) -> Result<u8, String> {
    let (program, arguments) = command
        .split_first()
        .ok_or("sandbox-probe: no command to start")?;
    // Listed before the report channel is duplicated, which opens one more.
    let open = open_descriptors();
    let mut channel = File::from(
        std::io::stdin()
            .as_fd()
            .try_clone_to_owned()
            .map_err(|error| format!("sandbox-probe: cannot open the report channel: {error}"))?,
    );
    let report = |channel: &mut File, line: &str| {
        writeln!(channel, "{line}")
            .map_err(|error| format!("sandbox-probe: cannot report: {error}"))
    };
    if let Err(reason) = open.and_then(|open| check(expected, &open)) {
        report(
            &mut channel,
            &format!("{REFUSED}{}", reason.replace('\n', " ")),
        )?;
        return Ok(EXIT_REFUSED);
    }
    report(&mut channel, STARTED)?;
    drop(channel);
    let error = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .exec();
    eprintln!("sandbox: cannot start `{program}`: {error}");
    Ok(EXIT_NOT_STARTED)
}

/// The seven facts, in order.
fn check(expected: &Expected, open: &[Descriptor]) -> Result<(), String> {
    check_namespaces(&expected.namespaces, &own_namespaces()?)?;
    let status = fs::read_to_string("/proc/self/status")
        .map_err(|error| format!("cannot read `/proc/self/status`: {error}"))?;
    check_filters(&expected.filters, &status)?;
    check_refused(
        "socket(AF_UNIX, SOCK_DGRAM)",
        UnixDatagram::unbound().map(drop),
    )?;
    check_refused(
        "socketpair(AF_UNIX, SOCK_DGRAM)",
        UnixDatagram::pair().map(drop),
    )?;
    check_calls(&expected_calls(), &run_calls(&expected.perl)?)?;
    check_descriptors(open)?;
    check_real_home(&expected.real_home)?;
    check_identity("decoy", &expected.decoy, &expected.decoy_id)?;
    check_decoy(&expected.decoy)?;
    check_identity("scratch", &expected.scratch, &expected.scratch_id)?;
    check_scratch(&expected.scratch)?;
    let mountinfo = fs::read_to_string("/proc/self/mountinfo")
        .map_err(|error| format!("cannot read the mount table: {error}"))?;
    check_mounts(&mountinfo, &expected.scratch)
}

fn own_namespaces() -> Result<Vec<(String, String)>, String> {
    NAMESPACES
        .iter()
        .map(|name| {
            let link = Path::new("/proc/self/ns").join(name);
            fs::read_link(&link)
                .map(|target| (name.to_string(), target.to_string_lossy().into_owned()))
                .map_err(|error| format!("cannot read `{}`: {error}", link.display()))
        })
        .collect()
}

/// Refuses a namespace of `inside` that `outside` lists as the caller's, or
/// that `outside` does not list.
pub fn check_namespaces(outside: &str, inside: &[(String, String)]) -> Result<(), String> {
    for (name, own) in inside {
        let prefix = format!("{name}:");
        let theirs = outside
            .split(' ')
            .find(|word| word.starts_with(&prefix))
            .ok_or_else(|| format!("the caller's namespace `{name}` is not given"))?;
        if theirs == own {
            return Err(format!("the namespace `{name}` is the caller's ({own})"));
        }
    }
    Ok(())
}

/// The descriptors open in this process. The directory listing opens one of
/// its own: a descriptor listed that is closed once the listing ends is it.
fn open_descriptors() -> Result<Vec<Descriptor>, String> {
    let listing = "/proc/self/fd";
    let mut listed = Vec::new();
    for entry in
        fs::read_dir(listing).map_err(|error| format!("cannot list `{listing}`: {error}"))?
    {
        let name = entry
            .map_err(|error| format!("cannot list `{listing}`: {error}"))?
            .file_name();
        let number = name
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
            .ok_or_else(|| format!("`{listing}` lists {name:?}, not a descriptor"))?;
        listed.push(number);
    }
    let mut open = Vec::new();
    for number in listed {
        let link = format!("{listing}/{number}");
        match fs::symlink_metadata(&link) {
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("cannot read `{link}`: {error}")),
            Ok(_) => {}
        }
        let pipe = fs::metadata(&link)
            .map_err(|error| format!("cannot read what `{link}` names: {error}"))?
            .file_type()
            .is_fifo();
        open.push((number, pipe));
    }
    Ok(open)
}

/// Refuses a descriptor above 2, and anything but a pipe on 0, 1 or 2.
pub fn check_descriptors(open: &[Descriptor]) -> Result<(), String> {
    for &(number, pipe) in open {
        if number > 2 {
            return Err(format!(
                "descriptor {number} is open: an inherited descriptor reaches outside the sandbox"
            ));
        }
        if !pipe {
            return Err(format!(
                "descriptor {number} is not a pipe: reopened through `/proc/self/fd`, \
                 it reaches what the caller opened"
            ));
        }
    }
    Ok(())
}

/// Runs [`CALLS`] with the `perl` the launcher resolved, by its absolute
/// path, and returns what it reports.
fn run_calls(perl: &str) -> Result<String, String> {
    let arch = std::env::consts::ARCH;
    let [add_key, request_key, keyctl] = keyring_calls(arch)?;
    let (socket, socketpair) = socket_calls(arch)?;
    let numbers = [add_key, request_key, keyctl, socket, socketpair].map(|n| n.to_string());
    let sockets = refused_sockets()
        .into_iter()
        .map(|(call, family, kind)| format!("{call},{family},{kind}"));
    let output = Command::new(perl)
        .args(["-e", CALLS])
        .args(numbers)
        .args(sockets)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("cannot start `{perl}` to make the refused calls: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "`perl` making the refused calls ended with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Refuses unless `report` holds a line for each call of `expected`, in its
/// order and none more, each failed with its errno.
pub fn check_calls(expected: &[(String, i32)], report: &str) -> Result<(), String> {
    let mut lines = report.lines();
    for (call, errno) in expected {
        let line = lines
            .next()
            .ok_or_else(|| format!("the refused calls report nothing on {call}"))?;
        let outcome = line
            .strip_prefix(call.as_str())
            .and_then(|rest| rest.strip_prefix(' '))
            .ok_or_else(|| format!("the refused calls report {line:?} where {call} is due"))?;
        let outcome = match outcome {
            "ok" => Ok(()),
            number => Err(std::io::Error::from_raw_os_error(number.parse().map_err(
                |error| format!("the refused calls report {line:?}: {error}"),
            )?)),
        };
        check_answer(call, outcome, *errno)?;
    }
    match lines.next() {
        Some(line) => Err(format!("the refused calls report {line:?}, a call not due")),
        None => Ok(()),
    }
}

/// Refuses unless `outcome`, the result of `call`, is the failure the filter
/// of the sandbox answers a unix socket, [`EAFNOSUPPORT`].
pub fn check_refused(call: &str, outcome: std::io::Result<()>) -> Result<(), String> {
    check_answer(call, outcome, EAFNOSUPPORT)
}

/// Refuses unless `outcome`, the result of `call`, is the failure `errno`.
pub fn check_answer(call: &str, outcome: std::io::Result<()>, errno: i32) -> Result<(), String> {
    match outcome {
        Err(error) if error.raw_os_error() == Some(errno) => Ok(()),
        Ok(()) => Err(format!(
            "the seccomp filter of the sandbox does not refuse {call}: it succeeded"
        )),
        Err(error) => Err(format!(
            "the seccomp filter of the sandbox does not refuse {call}: \
             it failed otherwise than on the filter's answer: {error}"
        )),
    }
}

/// Refuses unless the directory at `path` has the identity the launcher read
/// when it prepared it.
fn check_identity(name: &str, path: &str, expected: &str) -> Result<(), String> {
    let found = fs::metadata(path)
        .map(|metadata| identity(&metadata))
        .map_err(|error| format!("cannot read the {name} `{path}`: {error}"))?;
    compare_identity(name, path, expected, &found)
}

/// Refuses an identity `found` other than `expected`.
pub fn compare_identity(name: &str, path: &str, expected: &str, found: &str) -> Result<(), String> {
    if found != expected {
        return Err(format!(
            "the {name} `{path}` is not the directory the launcher prepared: \
             {found} inside, {expected} outside"
        ));
    }
    Ok(())
}

/// The access check of `test -w`, run by the shell: exit 1 is "not
/// writable", or not there. The sandbox binds no home: the check guards a
/// plan that would bind it, which the mount check refuses as well.
fn check_real_home(real_home: &str) -> Result<(), String> {
    let status = Command::new(SHELL)
        .args(["-c", "test -w \"$1\"", "sandbox-probe", real_home])
        .stdin(Stdio::null())
        .status()
        .map_err(|error| format!("cannot start `{SHELL}` to check the real home: {error}"))?;
    match status.code() {
        Some(1) => Ok(()),
        Some(0) => Err(format!("the real home `{real_home}` is writable")),
        _ => Err(format!(
            "cannot check the real home `{real_home}`: `test -w` ended with {status}"
        )),
    }
}

fn check_decoy(decoy: &str) -> Result<(), String> {
    let path = Path::new(decoy).join(DECOY_PROBE);
    match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
    {
        Ok(_) => Err(format!("the decoy `{decoy}` accepts a write")),
        Err(error) if error.kind() == ErrorKind::ReadOnlyFilesystem => Ok(()),
        Err(error) => Err(format!(
            "a write to the decoy `{decoy}` failed otherwise than on a read-only file system: {error}"
        )),
    }
}

fn check_scratch(scratch: &str) -> Result<(), String> {
    let path = Path::new(scratch).join(SCRATCH_PROBE);
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
        .and_then(|mut file| file.write_all(b"probe\n"))
        .map_err(|error| format!("the scratch `{scratch}` refuses a write: {error}"))
}

/// Refuses unless the filters in force, read from `status`, outnumber the
/// caller's: bubblewrap adds the sandbox's own and nothing else.
pub fn check_filters(caller: &str, status: &str) -> Result<(), String> {
    let caller: u32 = caller.parse().map_err(|error| {
        format!("the caller's filter count `{caller}` is not a number: {error}")
    })?;
    let own = seccomp_filters(status)?;
    if own <= caller {
        return Err(format!(
            "the seccomp filter of the sandbox is not loaded: {own} filter(s) in force, \
             the caller has {caller}"
        ));
    }
    Ok(())
}

/// One line of `/proc/self/mountinfo`, the fields the check reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    pub root: String,
    pub point: String,
    pub fstype: String,
    pub writable: bool,
}

/// Parses one line of `/proc/self/mountinfo`: the root and the mount point
/// are the fourth and fifth fields, the options of the mount the sixth, the
/// file system type follows the `-` that ends the optional fields.
pub fn parse_mount(line: &str) -> Result<Mount, String> {
    let fields: Vec<&str> = line.split(' ').collect();
    let separator = fields
        .iter()
        .position(|field| *field == "-")
        .filter(|&separator| separator >= 6 && fields.len() > separator + 1)
        .ok_or_else(|| format!("the mount table holds a line it cannot read: {line:?}"))?;
    Ok(Mount {
        root: unescape(fields[3]),
        point: unescape(fields[4]),
        fstype: fields[separator + 1].to_string(),
        writable: !fields[5].split(',').any(|option| option == "ro"),
    })
}

/// The mount table writes a space, a tab, a newline and a backslash as
/// three octal digits after a backslash.
fn unescape(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let digits = bytes.get(index + 1..index + 4);
        let value = digits.filter(|digits| {
            bytes[index] == b'\\' && digits.iter().all(|digit| (b'0'..=b'7').contains(digit))
        });
        match value.and_then(|digits| u8::from_str_radix(std::str::from_utf8(digits).ok()?, 8).ok())
        {
            Some(byte) => {
                out.push(byte);
                index += 4;
            }
            None => {
                out.push(bytes[index]);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// True for a mount that may stay writable: the scratch itself, the
/// sandbox's `/proc` and `/dev/pts`, the device nodes of [`DEVICES`].
pub fn may_be_writable(mount: &Mount, scratch: &str) -> bool {
    let point = mount.point.as_str();
    point == scratch
        || (mount.fstype == "proc" && (point == "/proc" || point.starts_with("/proc/")))
        || (mount.fstype == "devpts" && point == "/dev/pts")
        || (mount.fstype == "devtmpfs"
            && DEVICES.contains(&point)
            && point.strip_prefix("/dev") == Some(mount.root.as_str()))
}

/// Refuses a writable mount [`may_be_writable`] does not allow, and an empty
/// table.
pub fn check_mounts(mountinfo: &str, scratch: &str) -> Result<(), String> {
    let mut lines = 0;
    for line in mountinfo.lines() {
        let mount = parse_mount(line)?;
        lines += 1;
        if mount.writable && !may_be_writable(&mount, scratch) {
            return Err(format!(
                "the mount `{}` ({}) is writable",
                mount.point, mount.fstype
            ));
        }
    }
    if lines == 0 {
        return Err("the mount table is empty".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRATCH: &str = "/w/a b/scratch";

    fn line(root: &str, point: &str, options: &str, fstype: &str) -> String {
        format!("1 2 0:3 {root} {point} {options} master:1 - {fstype} source rw")
    }

    #[test]
    fn a_mount_line_is_read_with_its_escapes_and_its_optional_fields() {
        assert_eq!(
            parse_mount(
                "7 1 252:1 /w/a\\040b /w/a\\040b ro,nosuid shared:2 master:1 - ext4 /dev/x rw"
            ),
            Ok(Mount {
                root: "/w/a b".to_string(),
                point: "/w/a b".to_string(),
                fstype: "ext4".to_string(),
                writable: false,
            })
        );
        assert_eq!(unescape("a\\134b\\011c\\0"), "a\\b\tc\\0");
        assert!(parse_mount("1 2 0:3 / / rw ext4 x rw").is_err());
        assert!(parse_mount("1 2 0:3 / / - ext4").is_err());
    }

    #[test]
    fn only_the_scratch_proc_pts_and_device_nodes_stay_writable() {
        let allowed = [
            line("/w/a\\040b/scratch", "/w/a\\040b/scratch", "rw", "ext4"),
            line("/", "/proc", "rw,nosuid", "proc"),
            line("/sys", "/proc/sys", "rw", "proc"),
            line("/", "/dev/pts", "rw", "devpts"),
            line("/null", "/dev/null", "rw", "devtmpfs"),
            line("/", "/", "ro,nosuid", "tmpfs"),
            line("/w/home", "/w/home", "nosuid,ro", "ext4"),
        ];
        assert_eq!(check_mounts(&allowed.join("\n"), SCRATCH), Ok(()));
        for refused in [
            line("/", "/", "rw", "tmpfs"),
            line("/w/a\\040b/scratch/x", "/w/a\\040b/scratch/x", "rw", "ext4"),
            line("/w/home/.cache", "/w/home/.cache", "rw", "ext4"),
            line("/", "/dev", "rw", "tmpfs"),
            line("/", "/dev/null", "rw", "devtmpfs"),
            line("/null", "/dev/shm", "rw", "devtmpfs"),
            line("/", "/proc", "rw", "tmpfs"),
            line("/", "/dev/pts", "rw", "tmpfs"),
            line("/", "/procfs", "rw", "proc"),
            line("/x", "/x", "rw,rodir", "ext4"),
        ] {
            let table = format!("{}\n{refused}", allowed.join("\n"));
            assert!(
                matches!(check_mounts(&table, SCRATCH), Err(message) if message.ends_with("is writable")),
                "{refused}"
            );
        }
        assert!(check_mounts("", SCRATCH).is_err());
    }

    #[test]
    fn a_namespace_shared_with_the_caller_or_not_given_is_refused() {
        let inside = |net: &str| {
            vec![
                ("user".to_string(), "user:[1]".to_string()),
                ("net".to_string(), net.to_string()),
            ]
        };
        let outside = "user:[9] net:[8]";
        assert_eq!(check_namespaces(outside, &inside("net:[2]")), Ok(()));
        assert_eq!(
            check_namespaces(outside, &inside("net:[8]")),
            Err("the namespace `net` is the caller's (net:[8])".to_string())
        );
        assert_eq!(
            check_namespaces("user:[9]", &inside("net:[2]")),
            Err("the caller's namespace `net` is not given".to_string())
        );
    }

    #[test]
    fn the_filter_of_the_sandbox_is_one_more_than_the_caller_has() {
        let status = |count: u32| format!("Seccomp:\t2\nSeccomp_filters:\t{count}\n");
        assert_eq!(check_filters("0", &status(1)), Ok(()));
        assert_eq!(check_filters("1", &status(2)), Ok(()));
        assert!(check_filters("1", &status(1)).is_err());
        assert!(check_filters("0", &status(0)).is_err());
        assert!(check_filters("x", &status(1)).is_err());
    }

    #[test]
    fn a_descriptor_above_2_or_one_that_is_not_a_pipe_is_refused() {
        assert_eq!(
            check_descriptors(&[(0, true), (1, true), (2, true)]),
            Ok(())
        );
        assert!(check_descriptors(&[(0, true), (3, true)]).is_err());
        for number in [0, 1, 2] {
            let mut open = vec![(0, true), (1, true), (2, true)];
            open[number].1 = false;
            assert!(
                matches!(check_descriptors(&open), Err(message) if message.contains("is not a pipe")),
                "descriptor {number}"
            );
        }
    }

    #[test]
    fn only_the_answer_of_the_filter_counts_as_its_refusal() {
        use std::io::Error;
        let call = "socket(AF_UNIX, SOCK_DGRAM)";
        assert_eq!(
            check_refused(call, Err(Error::from_raw_os_error(EAFNOSUPPORT))),
            Ok(())
        );
        assert!(check_refused(call, Ok(())).is_err());
        for errno in [1, 13, 38, 93, 94] {
            assert!(
                check_refused(call, Err(Error::from_raw_os_error(errno))).is_err(),
                "errno {errno}"
            );
        }
    }

    #[test]
    fn every_due_call_is_reported_in_order_and_failed_with_its_errno() {
        let expected = expected_calls();
        let report = |answer: &dyn Fn(&str, i32) -> String| {
            expected
                .iter()
                .map(|(call, errno)| format!("{call} {}\n", answer(call, *errno)))
                .collect::<String>()
        };
        assert_eq!(
            check_calls(&expected, &report(&|_, errno| errno.to_string())),
            Ok(())
        );
        assert_eq!(
            expected.len(),
            89,
            "44 unix sockets, 36 unix pairs, 6 of foreign families, 3 keyring calls"
        );
        for due in [
            "socket(1, 0x0)",
            "socket(1, 0x80802)",
            "socketpair(1, 0x2)",
            "socketpair(1, 0x80002)",
            "socketpair(1, 0x802)",
            "socketpair(1, 0x80802)",
            "socketpair(1, 0x3)",
            "socketpair(1, 0x80003)",
            "socketpair(1, 0x803)",
            "socketpair(1, 0x80803)",
            "socket(17, 0x3)",
            "socket(38, 0x5)",
            "socket(40, 0x1)",
            "socketpair(17, 0x3)",
            "socketpair(40, 0x1)",
        ] {
            assert!(expected.contains(&(due.to_string(), EAFNOSUPPORT)), "{due}");
        }
        for allowed in ["socketpair(1, 0x1)", "socketpair(1, 0x80805)"] {
            assert!(
                !expected.iter().any(|(call, _)| call == allowed),
                "{allowed}"
            );
        }
        assert!(expected.contains(&("keyctl".to_string(), EPERM)));
        for (failing, answer) in [("socketpair(1, 0x3)", "ok"), ("keyctl", "97")] {
            let refused = check_calls(
                &expected,
                &report(&|call, errno| {
                    if call == failing {
                        answer.to_string()
                    } else {
                        errno.to_string()
                    }
                }),
            );
            assert!(
                matches!(&refused, Err(message) if message.contains(failing)),
                "{failing}: {refused:?}"
            );
        }
        let full = report(&|_, errno| errno.to_string());
        let lines: Vec<&str> = full.lines().collect();
        assert!(
            check_calls(&expected, &lines[1..].join("\n")).is_err(),
            "one missing"
        );
        assert!(
            check_calls(&expected, &format!("{full}x 1\n")).is_err(),
            "one more"
        );
        assert!(check_calls(&expected, &full.replace(" 97\n", " x\n")).is_err());
    }

    #[test]
    fn a_directory_of_another_identity_is_refused() {
        assert_eq!(compare_identity("scratch", "/s", "8:12", "8:12"), Ok(()));
        for found in ["8:13", "9:12", "8:120", ""] {
            assert!(
                compare_identity("scratch", "/s", "8:12", found).is_err(),
                "{found}"
            );
        }
    }
}
