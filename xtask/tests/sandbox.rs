//! The mutation sandbox, run for real: bubblewrap from devbox, on layouts
//! under the temporary directory cargo gives integration tests.
//!
//! The real home of the person running the tests is never named: every
//! layout gets a stand-in "real home", a directory the test created beside
//! the sandbox root. No test writes into that stand-in either: the probe only
//! asks whether it is writable. A leak is injected by the test itself, as
//! bubblewrap options added to those of the plan, so that the self-check
//! alone stands between the leak and the command; each leak is caught by its
//! own fact, named in the refusal. Nothing is deleted.

use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::sandbox::{self, Caller, Layout, Plan};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A fresh directory holding `root/`, where the sandbox lays itself out,
/// `real-home/`, the stand-in for the caller's home, and `tree/`, the
/// directory bound read-only.
fn base(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after the epoch")
        .as_nanos();
    let unique = format!(
        "sandbox-{name}-{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    );
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(unique);
    fs::create_dir_all(base.parent().expect("a parent")).expect("target tmp dir");
    fs::create_dir(&base).expect("a scratch directory that does not exist yet");
    fs::create_dir(base.join("real-home")).expect("the stand-in home");
    fs::create_dir(base.join("tree")).expect("the tree bound read-only");
    base.canonicalize().expect("scratch path")
}

fn layout(base: &Path) -> Layout {
    sandbox::prepare(&base.join("root"), &base.join("real-home")).expect("a layout")
}

/// The project root devbox names, whose profile holds the tools.
fn project() -> OsString {
    std::env::var_os(sandbox::PROJECT_ROOT).expect("the tests run through `devbox run --`")
}

fn caller(base: &Path) -> Caller {
    Caller {
        tree: base.join("tree"),
        probe: PathBuf::from(env!("CARGO_BIN_EXE_xtask")),
        tools: sandbox::tools(Path::new(&project())).expect("the tools of the devbox profile"),
        path: path_variable(),
        namespaces: sandbox::namespaces().expect("the namespaces of the test"),
        filters: sandbox::own_seccomp_filters().expect("the filters of the test"),
    }
}

fn words(command: &[&str]) -> Vec<OsString> {
    command.iter().map(OsString::from).collect()
}

/// A command run by `/bin/sh -c`, with the given arguments as `$1`...
fn shell(script: &str, arguments: &[&Path]) -> Vec<OsString> {
    let mut command = words(&["/bin/sh", "-c", script, "sh"]);
    command.extend(arguments.iter().map(|path| path.as_os_str().to_os_string()));
    command
}

fn path_variable() -> OsString {
    std::env::var_os("PATH").expect("PATH: the tests run through `devbox run --`")
}

/// The plan of the sandbox, with `leak` inserted before the root is made
/// read-only, so that a leak can bind a path the sandbox did not create.
fn leaky_plan(base: &Path, layout: &Layout, command: &[OsString], leak: &[&Path]) -> Plan {
    let mut plan = sandbox::plan(layout, &caller(base), command);
    let at = plan
        .options
        .windows(2)
        .position(|pair| pair[0] == "--remount-ro" && pair[1] == "/")
        .expect("the plan makes the root read-only");
    let leak = leak.iter().map(|word| word.as_os_str().to_os_string());
    plan.options.splice(at..at, leak);
    plan
}

/// True when the run was refused with a message that starts with `prefix`.
fn refused_with(outcome: &Result<i32, String>, prefix: &str) -> bool {
    matches!(outcome, Err(message) if message.starts_with(prefix))
}

fn entries(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(directory)
        .expect("a directory the test created")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Writes `started` in the working directory, the scratch: the witness that
/// the command ran.
const STARTED: &str = "echo started > started";

/// Runs a plan whose leak must be refused with `prefix`, and checks that the
/// command did not run.
fn assert_refused(base: &Path, layout: &Layout, leak: &[&Path], prefix: &str) {
    let plan = leaky_plan(base, layout, &shell(STARTED, &[]), leak);
    let outcome = sandbox::execute(layout, &plan);
    assert!(refused_with(&outcome, prefix), "{outcome:?}");
    assert!(
        !layout.scratch.join("started").exists(),
        "the command did not run"
    );
}

/// The variables the sandbox sets, and those the shell adds itself.
const SET_INSIDE: [&str; 11] = [
    "HOME",
    "PATH",
    "DEVBOX_PROJECT_ROOT",
    "TMPDIR",
    "XDG_CONFIG_HOME",
    "XDG_CACHE_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "PWD",
    "OLDPWD",
    "SHLVL",
];

#[test]
fn the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment() {
    let base = base("confined");
    let layout = layout(&base);
    let script = "echo ran > out; \
                  (echo leaked > \"$1/leak\") 2>/dev/null; \
                  printf '%s\\n' \"$HOME\" \"$TMPDIR\" \"$PWD\" \"$XDG_CONFIG_HOME\" \
                    \"$XDG_CACHE_HOME\" \"$XDG_DATA_HOME\" \"$XDG_STATE_HOME\" > env; \
                  env | cut -d= -f1 | sort > names; \
                  for name in user mnt net pid ipc uts; do readlink /proc/self/ns/$name; done > ns; \
                  readlink /proc/self/fd/0 > stdin; \
                  if test -d /tmp && ! test -w /tmp; then echo read-only > tmp-state; fi";
    let plan = sandbox::plan(&layout, &caller(&base), &shell(script, &[&layout.decoy]));
    assert_eq!(sandbox::execute(&layout, &plan), Ok(0));
    assert_eq!(
        entries(&layout.decoy),
        Vec::<String>::new(),
        "the decoy holds nothing"
    );
    let read = |name: &str| fs::read_to_string(layout.scratch.join(name)).ok();
    assert_eq!(
        read("out").as_deref(),
        Some("ran\n"),
        "written in the scratch"
    );
    let home = &layout.home;
    let expected = [
        home.clone(),
        layout.tmp.clone(),
        layout.scratch.clone(),
        home.join(".config"),
        home.join(".cache"),
        home.join(".local/share"),
        home.join(".local/state"),
    ]
    .iter()
    .map(|path| format!("{}\n", path.display()))
    .collect::<String>();
    assert_eq!(
        read("env"),
        Some(expected),
        "the environment of the command"
    );
    assert!(
        std::env::vars_os().any(|(name, _)| !SET_INSIDE.contains(&name.to_string_lossy().as_ref())),
        "the test process holds a variable the sandbox must not pass on"
    );
    let names = read("names").unwrap_or_default();
    let inherited: Vec<&str> = names
        .lines()
        .filter(|name| !SET_INSIDE.contains(name))
        .collect();
    assert_eq!(inherited, Vec::<&str>::new(), "variables passed on");
    assert_eq!(
        read("stdin").as_deref(),
        Some("/dev/null\n"),
        "the report channel is not the command's"
    );
    assert_eq!(
        read("tmp-state").as_deref(),
        Some("read-only\n"),
        "an empty /tmp, where a nested sandbox mounts its root"
    );
    assert!(names.lines().any(|name| name == "HOME"), "the names listed");
    let inside = read("ns").unwrap_or_default();
    let inside: Vec<&str> = inside.lines().collect();
    let outside = sandbox::namespaces().expect("the namespaces of the test");
    let outside: Vec<&str> = outside.split(' ').collect();
    assert_eq!(inside.len(), outside.len(), "{inside:?}");
    for (inside, outside) in inside.iter().zip(&outside) {
        assert_ne!(inside, outside, "a namespace of the caller");
    }
}

#[test]
fn a_decoy_writable_inside_is_refused_before_the_command() {
    let base = base("decoy");
    let layout = layout(&base);
    let decoy = layout.decoy.as_path();
    let leak = [Path::new("--bind"), decoy, decoy];
    assert_refused(&base, &layout, &leak, "sandbox: refused: the decoy ");
}

#[test]
fn a_decoy_that_refuses_a_write_otherwise_than_read_only_is_refused() {
    let base = base("decoy-mode");
    let layout = layout(&base);
    // A directory where the probe writes its file: the open fails with
    // EISDIR, before the file system is asked to write.
    fs::create_dir(layout.decoy.join(xtask::sandbox_probe::DECOY_PROBE))
        .expect("a directory in the decoy of the test");
    assert_refused(
        &base,
        &layout,
        &[],
        "sandbox: refused: a write to the decoy ",
    );
}

#[test]
fn a_directory_mounted_on_the_decoy_path_is_refused() {
    let base = base("decoy-identity");
    let layout = layout(&base);
    let other = base.join("other");
    fs::create_dir(&other).expect("a directory of the test");
    let leak = [Path::new("--ro-bind"), &other, &layout.decoy];
    let prefix = format!(
        "sandbox: refused: the decoy `{}` is not the directory the launcher prepared",
        layout.decoy.display()
    );
    assert_refused(&base, &layout, &leak, &prefix);
}

/// Mounts `source` writable on the scratch's path and checks that the run is
/// refused before anything is written into `source`.
fn assert_scratch_impostor_refused(base: &Path, layout: &Layout, source: &Path) {
    let leak = [Path::new("--bind"), source, &layout.scratch];
    let plan = leaky_plan(base, layout, &shell("echo escaped > escaped", &[]), &leak);
    let outcome = sandbox::execute(layout, &plan);
    let prefix = format!(
        "sandbox: refused: the scratch `{}` is not the directory the launcher prepared",
        layout.scratch.display()
    );
    assert!(refused_with(&outcome, &prefix), "{outcome:?}");
    assert_eq!(
        entries(source),
        Vec::<String>::new(),
        "nothing written into the directory mounted on the scratch's path"
    );
}

#[test]
fn a_foreign_directory_mounted_on_the_scratch_path_is_refused() {
    let base = base("scratch-identity");
    let layout = layout(&base);
    let foreign = base.join("foreign");
    fs::create_dir(&foreign).expect("a directory of the test");
    assert_scratch_impostor_refused(&base, &layout, &foreign);
}

#[test]
fn the_real_home_mounted_on_the_scratch_path_is_refused() {
    let base = base("scratch-home");
    let layout = layout(&base);
    assert_scratch_impostor_refused(&base, &layout, &layout.real_home);
}

#[test]
fn a_writable_real_home_is_refused_before_the_command() {
    let base = base("home");
    let layout = layout(&base);
    let home = layout.real_home.as_path();
    let leak = [Path::new("--bind"), home, home];
    assert_refused(&base, &layout, &leak, "sandbox: refused: the real home ");
}

#[test]
fn a_writable_subdirectory_of_the_real_home_is_refused_before_the_command() {
    let base = base("cache");
    let layout = layout(&base);
    let cache = layout.real_home.join(".cache");
    fs::create_dir(&cache).expect("a subdirectory of the stand-in home");
    let leak = [Path::new("--bind"), &cache, &cache];
    let prefix = format!("sandbox: refused: the mount `{}` ", cache.display());
    assert_refused(&base, &layout, &leak, &prefix);
}

#[test]
fn a_scratch_that_refuses_a_write_is_refused() {
    let base = base("scratch");
    let layout = layout(&base);
    let scratch = layout.scratch.as_path();
    let leak = [Path::new("--ro-bind"), scratch, scratch];
    assert_refused(&base, &layout, &leak, "sandbox: refused: the scratch ");
}

#[test]
fn a_namespace_shared_with_the_caller_is_refused() {
    let base = base("namespace");
    let layout = layout(&base);
    let leak = [Path::new("--share-net")];
    assert_refused(
        &base,
        &layout,
        &leak,
        "sandbox: refused: the namespace `net` is the caller's",
    );
}

#[test]
fn a_sandbox_without_the_seccomp_filter_is_refused() {
    let base = base("seccomp");
    let layout = layout(&base);
    let mut plan = leaky_plan(&base, &layout, &shell(STARTED, &[]), &[]);
    let at = plan
        .options
        .windows(2)
        .position(|pair| pair[0] == "--seccomp" && pair[1] == sandbox::SECCOMP_FD)
        .expect("the plan loads the filter");
    plan.options.drain(at..at + 2);
    let outcome = sandbox::execute(&layout, &plan);
    assert!(
        refused_with(
            &outcome,
            "sandbox: refused: the seccomp filter of the sandbox is not loaded"
        ),
        "{outcome:?}"
    );
    assert!(!layout.scratch.join("started").exists());
}

/// A classic BPF program of `instructions`, each `(code, if true, if false,
/// value)`, as bubblewrap reads it.
fn bpf(instructions: &[(u16, u8, u8, u32)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for &(code, if_true, if_false, value) in instructions {
        bytes.extend(code.to_le_bytes());
        bytes.extend([if_true, if_false]);
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

const RETURN: u16 = 0x06;
const ERRNO_EPERM: u32 = 0x0005_0001;

/// Runs the plan with `program` as the filter and checks the refusal.
fn assert_filter_refused(name: &str, program: &[u8], prefix: &str) {
    let base = base(name);
    let layout = layout(&base);
    let plan = sandbox::plan(&layout, &caller(&base), &shell(STARTED, &[]));
    let outcome = sandbox::execute_with_filter(&layout, &plan, program);
    assert!(refused_with(&outcome, prefix), "{outcome:?}");
    assert!(!layout.scratch.join("started").exists());
}

#[test]
fn a_filter_that_allows_a_unix_socket_is_refused() {
    assert_filter_refused(
        "filter-allow",
        &bpf(&[(RETURN, 0, 0, sandbox::ALLOW)]),
        "sandbox: refused: the seccomp filter of the sandbox does not refuse \
         socket(AF_UNIX, SOCK_DGRAM): it succeeded",
    );
}

#[test]
fn a_filter_that_refuses_a_unix_socket_with_another_answer_is_refused() {
    // `socket` refused with EPERM, as an outer filter or the kernel may.
    let socket = match std::env::consts::ARCH {
        "x86_64" => 41,
        "aarch64" => 198,
        other => panic!("no socket number for `{other}`"),
    };
    let program = bpf(&[
        (0x20, 0, 0, 0),
        (0x15, 0, 1, socket),
        (RETURN, 0, 0, ERRNO_EPERM),
        (RETURN, 0, 0, sandbox::ALLOW),
    ]);
    assert_filter_refused(
        "filter-eperm",
        &program,
        "sandbox: refused: the seccomp filter of the sandbox does not refuse \
         socket(AF_UNIX, SOCK_DGRAM): it failed otherwise",
    );
}

#[test]
fn a_filter_that_allows_a_unix_datagram_pair_is_refused() {
    let socket = match std::env::consts::ARCH {
        "x86_64" => 41,
        "aarch64" => 198,
        other => panic!("no socket number for `{other}`"),
    };
    let program = bpf(&[
        (0x20, 0, 0, 0),
        (0x15, 0, 1, socket),
        (RETURN, 0, 0, sandbox::DENY_FAMILY),
        (RETURN, 0, 0, sandbox::ALLOW),
    ]);
    assert_filter_refused(
        "filter-pair",
        &program,
        "sandbox: refused: the seccomp filter of the sandbox does not refuse \
         socketpair(AF_UNIX, SOCK_DGRAM): it succeeded",
    );
}

/// Sends, from inside, to the datagram socket `listener.sock` bound outside
/// in the directory `$ARGV[0]`, bound read-only: for each pair type given
/// after it, by name from a socket of a unix pair of that type, then
/// connected. Writes `<type> <errno>` per type into `out`, or `<type>
/// paired`, then whether a stream and a seqpacket pair open. The name is
/// relative: a socket address holds at most 108 bytes.
const DATAGRAM_SENDER: &str = r#"use Socket;
open(my $out, '>', 'out') or die "out: $!";
my ($directory, @types) = @ARGV;
chdir($directory) or die "chdir: $!";
my $sock = pack_sockaddr_un("listener.sock");
for my $type (@types) {
  if (socketpair(my $x, my $y, 1, $type, 0)) {
    send($x, "by-name $type\n", 0, $sock);
    connect($x, $sock) and send($x, "connected $type\n", 0);
    print $out "$type paired\n";
  } else {
    print $out "$type ", ($! + 0), "\n";
  }
}
for my $type (1, 5) {
  print $out "$type ", (socketpair(my $x, my $y, 1, $type, 0) ? "connected" : $! + 0), "\n";
}
"#;

/// Binds a datagram listener in the tree bound read-only, sends to it from
/// unix pairs of each of `types` inside, and checks that nothing arrives and
/// that each pair is refused with the filter's answer, while a stream and a
/// seqpacket pair open.
fn assert_listener_receives_nothing(name: &str, types: &[u32]) {
    let base = base(name);
    let layout = layout(&base);
    let tree = base.join("tree");
    // Through the descriptor of the directory: its path is longer than a
    // socket address holds.
    let directory = fs::File::open(&tree).expect("the tree of the test");
    let socket = PathBuf::from(format!(
        "/proc/self/fd/{}/listener.sock",
        directory.as_raw_fd()
    ));
    let listener = UnixDatagram::bind(&socket).expect("a listener of the test");
    listener
        .set_nonblocking(true)
        .expect("a non-blocking listener");
    let mut buffer = [0u8; 64];
    // The valid twin: from outside, the listener receives.
    UnixDatagram::unbound()
        .expect("a socket outside")
        .send_to(b"outside\n", &socket)
        .expect("a datagram sent from outside");
    assert_eq!(
        listener.recv(&mut buffer).ok(),
        Some(8),
        "the listener works"
    );

    let script = tree.join("sender.pl");
    fs::write(&script, DATAGRAM_SENDER).expect("the script of the test");
    let mut command = vec![
        OsString::from("perl"),
        script.into_os_string(),
        tree.into_os_string(),
    ];
    command.extend(types.iter().map(|kind| OsString::from(kind.to_string())));
    let plan = sandbox::plan(&layout, &caller(&base), &command);
    assert_eq!(sandbox::execute(&layout, &plan), Ok(0), "perl ran inside");
    let received = listener.recv(&mut buffer);
    assert!(
        matches!(&received, Err(error) if error.kind() == ErrorKind::WouldBlock),
        "the listener received {received:?}"
    );
    let out = fs::read_to_string(layout.scratch.join("out")).unwrap_or_default();
    let mut expected: String = types
        .iter()
        .map(|kind| format!("{kind} {}\n", sandbox::EAFNOSUPPORT))
        .collect();
    expected.push_str("1 connected\n5 connected\n");
    assert_eq!(
        out, expected,
        "each pair refused with the filter's answer, a stream and a seqpacket pair allowed"
    );
}

#[test]
fn a_datagram_listener_in_a_bound_tree_receives_nothing_from_inside() {
    assert_listener_receives_nothing("datagram", &[2]);
}

/// The kernel turns a unix pair of type `SOCK_RAW` into a datagram pair.
#[test]
fn a_datagram_listener_receives_nothing_from_a_raw_or_any_other_pair() {
    assert_listener_receives_nothing("raw", &[3, 0, 4, 6, 7, 8, 9, 10]);
}

/// The filter of the sandbox, without the rule `keyring` or the rule `pair`
/// that the probe must find missing.
fn filter_without(rule: &str) -> Vec<u8> {
    let (socket, socketpair) = match std::env::consts::ARCH {
        "x86_64" => (41, 53),
        "aarch64" => (198, 199),
        other => panic!("no socket number for `{other}`"),
    };
    let mut program = vec![
        (0x20, 0, 0, 0),
        (0x15, 0, 1, socket),
        (RETURN, 0, 0, sandbox::DENY_FAMILY),
    ];
    match rule {
        // Every pair refused but a raw one, as a filter that lists the
        // datagram type leaves it.
        "pair" => program.extend([
            (0x15, 0, 4, socketpair),
            (0x20, 0, 0, 24),
            (0x54, 0, 0, 0xf),
            (0x15, 1, 0, 3),
            (RETURN, 0, 0, sandbox::DENY_FAMILY),
        ]),
        // Every pair refused, the keyring calls allowed.
        "keyring" => program.extend([
            (0x15, 0, 1, socketpair),
            (RETURN, 0, 0, sandbox::DENY_FAMILY),
        ]),
        other => panic!("no rule `{other}`"),
    }
    program.push((RETURN, 0, 0, sandbox::ALLOW));
    bpf(&program)
}

#[test]
fn a_filter_that_allows_a_unix_raw_pair_is_refused() {
    assert_filter_refused(
        "filter-raw",
        &filter_without("pair"),
        "sandbox: refused: the seccomp filter of the sandbox does not refuse \
         socketpair(1, 0x3): it succeeded",
    );
}

#[test]
fn a_filter_that_allows_the_keyring_calls_is_refused() {
    assert_filter_refused(
        "filter-keyring",
        &filter_without("keyring"),
        "sandbox: refused: the seccomp filter of the sandbox does not refuse keyctl: it succeeded",
    );
}

fn socket_numbers() -> (u32, u32) {
    sandbox::socket_calls(std::env::consts::ARCH).expect("the socket calls")
}

/// Every pair refused, a socket refused for `AF_UNIX` alone: the rule that
/// lists the forbidden family, which leaves `AF_VSOCK` and the others open.
#[test]
fn a_filter_that_allows_a_socket_of_another_family_is_refused() {
    let (socket, socketpair) = socket_numbers();
    let program = bpf(&[
        (0x20, 0, 0, 0),
        (0x15, 0, 1, socketpair),
        (RETURN, 0, 0, sandbox::DENY_FAMILY),
        (0x15, 0, 3, socket),
        (0x20, 0, 0, 16),
        (0x15, 0, 1, sandbox::AF_UNIX),
        (RETURN, 0, 0, sandbox::DENY_FAMILY),
        (RETURN, 0, 0, sandbox::ALLOW),
    ]);
    assert_filter_refused(
        "filter-family",
        &program,
        "sandbox: refused: the seccomp filter of the sandbox does not refuse socket(17, 0x3): ",
    );
}

/// Every socket refused, a unix pair allowed for the stream and seqpacket
/// types and for a datagram or raw type with `SOCK_NONBLOCK` alone, which
/// no call made with `perl`'s own `socketpair` tries: it adds `SOCK_CLOEXEC`.
#[test]
fn a_filter_that_allows_a_flagged_unix_datagram_pair_is_refused() {
    let (socket, socketpair) = socket_numbers();
    let program = bpf(&[
        (0x20, 0, 0, 0),
        (0x15, 0, 1, socket),
        (RETURN, 0, 0, sandbox::DENY_FAMILY),
        (0x15, 0, 7, socketpair),
        (0x20, 0, 0, 24),
        (0x15, 5, 0, 0x802),
        (0x15, 4, 0, 0x803),
        (0x54, 0, 0, 0xf),
        (0x15, 2, 0, 1),
        (0x15, 1, 0, 5),
        (RETURN, 0, 0, sandbox::DENY_FAMILY),
        (RETURN, 0, 0, sandbox::ALLOW),
    ]);
    assert_filter_refused(
        "filter-flagged",
        &program,
        "sandbox: refused: the seccomp filter of the sandbox does not refuse \
         socketpair(1, 0x802): it succeeded",
    );
}

/// Run inside: for each family given, writes `<family> ok` or `<family>
/// <errno>` into `out`, after a socket of that family and its type.
const FAMILY_SOCKETS: &str = r#"open(my $out, '>', 'out') or die "out: $!";
for (@ARGV) {
  my ($family, $type) = map { $_ + 0 } split /,/;
  print $out "$family ", (socket(my $s, $family, $type, 0) ? "ok" : $! + 0), "\n";
}
"#;

#[test]
fn a_socket_of_a_family_outside_the_allowlist_is_refused_inside() {
    let base = base("families");
    let layout = layout(&base);
    let script = base.join("tree/families.pl");
    fs::write(&script, FAMILY_SOCKETS).expect("the script of the test");
    // `AF_INET`, `AF_INET6`, `AF_NETLINK`: the valid twins; then `AF_PACKET`,
    // `AF_ALG`, `AF_VSOCK`, `AF_BLUETOOTH`, `AF_XDP`.
    let families = [
        "2,1", "10,2", "16,3", "17,3", "38,5", "40,1", "31,1", "44,3",
    ];
    let mut command = vec![OsString::from("perl"), script.into_os_string()];
    command.extend(families.iter().map(OsString::from));
    let plan = sandbox::plan(&layout, &caller(&base), &command);
    assert_eq!(sandbox::execute(&layout, &plan), Ok(0), "perl ran inside");
    let refused = sandbox::EAFNOSUPPORT;
    assert_eq!(
        fs::read_to_string(layout.scratch.join("out")).ok(),
        Some(format!(
            "2 ok\n10 ok\n16 ok\n17 {refused}\n38 {refused}\n40 {refused}\n31 {refused}\n44 {refused}\n"
        )),
        "the families of the allowlist open, the others are refused with the filter's answer"
    );
}

/// A shell script at `path` that writes `ran` into `mark` and fails.
fn decoy(path: &Path, mark: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let script = format!("#!/bin/sh\necho ran > '{}'\nexit 1\n", mark.display());
    // The executed file is never opened for writing in this process: a thread
    // forking meanwhile would hand its child a copy of the write descriptor
    // and starting the decoy would fail with ETXTBSY. A short-lived child
    // copies the text, written elsewhere, into place.
    let source = path.with_extension("txt");
    fs::write(&source, script).expect("the text of a decoy");
    let copied = Command::new("cp")
        .arg(&source)
        .arg(path)
        .stdin(std::process::Stdio::null())
        .status()
        .expect("cp starts");
    assert!(copied.success(), "the decoy is copied into place");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("an executable decoy");
}

#[test]
fn a_bwrap_or_perl_earlier_on_the_path_is_never_run() {
    let base = base("decoy-path");
    let home = base.join("real-home");
    let tree = base.join("tree");
    let marks = base.join("marks");
    fs::create_dir(&marks).expect("a directory of the test");
    // In the tree, bound read-only: the decoy `perl` is first on the `PATH`
    // inside as well, and writes its mark into the scratch.
    let bin = tree.join("decoy-bin");
    fs::create_dir(&bin).expect("a directory of the test");
    let scratch = tree.join("root/scratch");
    decoy(&bin.join("bwrap"), &marks.join("bwrap"));
    decoy(&bin.join("perl"), &scratch.join("perl-ran"));
    let mut path = bin.clone().into_os_string();
    path.push(":");
    path.push(path_variable());
    let args = [
        "sandbox",
        "--root",
        "root",
        "--",
        "/bin/sh",
        "-c",
        "{ command -v bwrap; command -v perl; } > found",
    ];
    let mut command = started(XTASK, &tree, &args, Some(&home));
    command.env("PATH", &path);
    let (code, said) = outcome(&mut command);
    assert_eq!(
        entries(&marks),
        Vec::<String>::new(),
        "no decoy bwrap ran: {said}"
    );
    assert!(
        !scratch.join("perl-ran").exists(),
        "no decoy perl ran: {said}"
    );
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(
        fs::read_to_string(scratch.join("found")).ok(),
        Some(format!(
            "{}\n{}\n",
            bin.join("bwrap").display(),
            bin.join("perl").display()
        )),
        "the decoys come first on the PATH inside"
    );
}

/// A project root whose profile holds `bwrap` and `perl` as given: a link
/// to the tool of the real profile, or a decoy writing into `marks`.
fn project_with(base: &Path, name: &str, decoys: &[&str], marks: &Path) -> PathBuf {
    let root = base.join(name);
    let bin = root.join(sandbox::PROFILE_BIN);
    fs::create_dir_all(&bin).expect("a profile of the test");
    let real = Path::new(&project()).join(sandbox::PROFILE_BIN);
    for tool in [sandbox::BWRAP, sandbox::PERL] {
        if decoys.contains(&tool) {
            decoy(&bin.join(tool), &marks.join(format!("{name}-{tool}")));
        } else {
            std::os::unix::fs::symlink(real.join(tool), bin.join(tool)).expect("a link");
        }
    }
    root
}

#[test]
fn a_tool_outside_the_store_is_refused_and_never_run() {
    let base = base("store");
    let home = base.join("real-home");
    let tree = base.join("tree");
    let marks = base.join("marks");
    fs::create_dir(&marks).expect("a directory of the test");
    let args = ["sandbox", "--root", "root", "--", "/bin/sh", "-c", "exit 0"];
    let twin = project_with(&base, "twin", &[], &marks);
    let mut command = started(XTASK, &tree, &args, Some(&home));
    let (code, said) = outcome(command.env(sandbox::PROJECT_ROOT, &twin));
    assert_eq!(
        code,
        Some(0),
        "the valid twin, its tools linked into the store: {said}"
    );
    for tool in [sandbox::BWRAP, sandbox::PERL] {
        let project = project_with(&base, tool, &[tool], &marks);
        let mut command = started(XTASK, &tree, &args, Some(&home));
        let (code, said) = outcome(command.env(sandbox::PROJECT_ROOT, &project));
        assert_eq!(code, Some(125), "{tool}: {said}");
        let expected = format!(
            "sandbox: refused: `{}` resolves to `{0}`, which is not under /nix/store",
            project.join(sandbox::PROFILE_BIN).join(tool).display()
        );
        assert!(said.contains(&expected), "{tool}: {said}");
    }
    assert_eq!(entries(&marks), Vec::<String>::new(), "no decoy ran");
}

/// Run outside, by `perl`, given the numbers of `keyctl` and `add_key`, the
/// directory of the run, a name, then a command: joins a fresh session
/// keyring of that name, the decoy, and dies unless it is the session
/// keyring now, before anything runs; adds the key `twin` and finds it, the
/// valid twin; runs the command; then reports whether the key `planted` is in
/// the decoy. The caller's own session keyring is never named.
const DECOY_KEYRING: &str = r#"my ($keyctl, $add_key, $directory, $name) = @ARGV[0 .. 3];
my @command = @ARGV[4 .. $#ARGV];
($keyctl, $add_key) = map { $_ + 0 } ($keyctl, $add_key);
my $ring = syscall($keyctl, 1, $name);
die "join: $!" if $ring == -1;
my $session = syscall($keyctl, 0, -3, 0);
die "the decoy is not the session keyring" unless $session == $ring;
# `syscall` writes through a string argument: none is a literal.
my ($user, $twin, $planted) = ("user", "twin", "planted");
syscall($add_key, $user, $twin, $twin, length $twin, $ring) != -1 or die "twin: $!";
print "twin ", (syscall($keyctl, 10, $ring, $user, $twin, 0) == -1 ? $! + 0 : "found"), "\n";
chdir($directory) or die "chdir: $!";
print "sandbox ", system(@command) >> 8, "\n";
print "planted ", (syscall($keyctl, 10, $ring, $user, $planted, 0) == -1 ? $! + 0 : "found"), "\n";
"#;

/// Run inside: adds the key `planted` to the session keyring, then writes
/// the errno into `out`, or `added`.
const KEY_PLANTER: &str = r#"my $add_key = $ARGV[0] + 0;
my ($user, $planted, $value) = ("user", "planted", "written-inside");
my $key = syscall($add_key, $user, $planted, $value, length $value, -3);
my $answer = $key == -1 ? $! + 0 : "added";
open(my $out, '>', 'out') or die "out: $!";
print $out "$answer\n";
"#;

/// `ENOKEY`, the answer of a search that finds nothing.
const ENOKEY: i32 = 126;

#[test]
fn a_key_written_inside_does_not_reach_the_session_keyring() {
    let base = base("keyring");
    let home = base.join("real-home");
    let tree = base.join("tree");
    let [add_key, _, keyctl] =
        sandbox::keyring_calls(std::env::consts::ARCH).expect("the keyring calls");
    let planter = tree.join("planter.pl");
    fs::write(&planter, KEY_PLANTER).expect("the script of the test");
    let name = base
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let mut command = started("perl", &tree, &["-e", DECOY_KEYRING], Some(&home));
    command
        .args([keyctl.to_string(), add_key.to_string()])
        .arg(&tree)
        .arg(format!("decoy-{name}"))
        .args([XTASK, "sandbox", "--root", "root", "--", "perl"])
        .arg(&planter)
        .arg(add_key.to_string());
    let output = command.output().expect("perl runs");
    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{said}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("twin found\nsandbox 0\nplanted {ENOKEY}\n"),
        "the decoy keyring holds no key written inside: {said}"
    );
    assert_eq!(
        fs::read_to_string(tree.join("root/scratch/out")).ok(),
        Some(format!("{}\n", sandbox::EPERM)),
        "add_key refused with the filter's answer"
    );
}

#[test]
fn a_descriptor_that_is_not_a_pipe_is_refused() {
    let base = base("not-a-pipe");
    let layout = layout(&base);
    let mut plan = sandbox::plan(&layout, &caller(&base), &shell(STARTED, &[]));
    let mut inner = words(&["/bin/sh", "-c", "exec 1>/dev/null; exec \"$@\"", "sh"]);
    inner.append(&mut plan.inner);
    plan.inner = inner;
    let outcome = sandbox::execute(&layout, &plan);
    assert!(
        refused_with(&outcome, "sandbox: refused: descriptor 1 is not a pipe"),
        "{outcome:?}"
    );
    assert!(!layout.scratch.join("started").exists());
}

#[test]
fn a_run_without_the_report_of_the_probe_is_refused() {
    let base = base("unreported");
    let layout = layout(&base);
    let mut plan = sandbox::plan(
        &layout,
        &caller(&base),
        &words(&["/bin/sh", "-c", "exit 0"]),
    );
    plan.inner = words(&["/bin/sh", "-c", "exit 0"]);
    let outcome = sandbox::execute(&layout, &plan);
    assert!(
        refused_with(&outcome, "sandbox: refused: the probe did not report"),
        "{outcome:?}"
    );
}

/// Each run gets its own root: a test thread that starts a program holds a
/// copy of the lock of a run that has just ended, until its `exec`.
#[test]
fn the_code_of_a_started_command_is_passed_through() {
    for code in [0, 2, 7, 125] {
        let base = base("codes");
        let layout = layout(&base);
        let command = words(&["/bin/sh", "-c", &format!("exit {code}")]);
        let plan = sandbox::plan(&layout, &caller(&base), &command);
        assert_eq!(sandbox::execute(&layout, &plan), Ok(code));
    }
    let base = base("codes");
    let layout = layout(&base);
    let missing = words(&["/nonexistent/program"]);
    let plan = sandbox::plan(&layout, &caller(&base), &missing);
    assert_eq!(
        sandbox::execute(&layout, &plan),
        Ok(127),
        "as a shell answers"
    );
}

#[test]
fn a_second_run_on_a_held_root_is_refused() {
    let base = base("held");
    let layout = layout(&base);
    let held = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(layout.root.join(sandbox::LOCK))
        .expect("the lock file, before any run");
    held.try_lock().expect("the lock, held by the test");
    let plan = sandbox::plan(&layout, &caller(&base), &shell(STARTED, &[]));
    let outcome = sandbox::execute(&layout, &plan);
    assert!(
        refused_with(&outcome, "sandbox: refused: another run holds the root "),
        "{outcome:?}"
    );
    assert!(!layout.scratch.join("started").exists());
}

#[test]
fn prepare_refuses_what_it_did_not_create_and_a_home_inside_the_scratch() {
    let base = base("prepare");
    let root = base.join("root");
    let home = base.join("real-home");
    let relative = sandbox::prepare(&root, Path::new("real-home"));
    assert!(
        matches!(&relative, Err(message) if message.ends_with("is not an absolute path")),
        "{relative:?}"
    );

    let layout = sandbox::prepare(&root, &home).expect("a layout");
    let inside = sandbox::prepare(&root, &layout.home);
    assert!(
        matches!(&inside, Err(message) if message.contains("is inside the scratch")),
        "{inside:?}"
    );

    for name in ["scratch", "decoy"] {
        let other = base.join(format!("linked-{name}"));
        fs::create_dir_all(&other).expect("a root of the test");
        std::os::unix::fs::symlink(&home, other.join(name)).expect("a symbolic link");
        let linked = sandbox::prepare(&other, &home);
        assert!(
            matches!(&linked, Err(message)
                if message.ends_with("exists and is not a directory the sandbox created")),
            "{name}: {linked:?}"
        );
    }
}

/// A program run from `directory` with an emptied environment: the `PATH`
/// and the project root devbox gives, and `HOME` when given.
fn started(program: &str, directory: &Path, args: &[&str], home: Option<&Path>) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(directory)
        .env_clear()
        .env("PATH", path_variable())
        .env(sandbox::PROJECT_ROOT, project());
    if let Some(home) = home {
        command.env("HOME", home);
    }
    command
}

fn outcome(command: &mut Command) -> (Option<i32>, String) {
    let output = command.output().expect("the program runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

#[test]
fn the_command_line_exits_with_the_command_code_or_125_on_a_refusal() {
    let base = base("binary");
    let home = base.join("real-home");
    let tree = base.join("tree");
    let sandbox = ["sandbox", "--root", "root", "--", "/bin/sh", "-c"];
    let run = |script: &str, directory: &Path, home: Option<&Path>| {
        let args: Vec<&str> = sandbox.iter().copied().chain([script]).collect();
        outcome(&mut started(XTASK, directory, &args, home))
    };
    let (code, said) = run("exit 3", &tree, Some(&home));
    assert_eq!(code, Some(3), "{said}");
    assert!(tree.join("root/scratch/home").is_dir());

    let (code, said) = run("exit 2", &tree, Some(&home));
    assert_eq!(code, Some(2), "a command's 2 is not a refusal: {said}");

    let (code, said) = run("exit 0", &tree, None);
    assert_eq!(code, Some(125));
    assert!(said.contains("sandbox: HOME is not set"), "{said}");

    let (code, said) = run("exit 0", &base, Some(&home));
    assert_eq!(code, Some(125));
    assert!(said.contains("holds the real home"), "{said}");

    let (code, said) = outcome(&mut started(
        XTASK,
        &tree,
        &["sandbox", "--root", "root", "--"],
        Some(&home),
    ));
    assert_eq!(code, Some(125), "a usage error never started: {said}");
}

#[test]
fn the_output_of_the_command_is_relayed() {
    let base = base("relay");
    let home = base.join("real-home");
    let tree = base.join("tree");
    let args = [
        "sandbox",
        "--root",
        "root",
        "--",
        "/bin/sh",
        "-c",
        "if test -p /proc/self/fd/1 && test -p /proc/self/fd/2; then echo pipes > fds; fi; \
         echo to-out; echo to-err >&2",
    ];
    let output = started(XTASK, &tree, &args, Some(&home))
        .output()
        .expect("the program runs");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "to-out\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "to-err\n");
    assert_eq!(
        fs::read_to_string(tree.join("root/scratch/fds"))
            .ok()
            .as_deref(),
        Some("pipes\n"),
        "the command holds pipes, never the caller's descriptors"
    );
}

#[test]
fn the_relayed_output_moves_the_position_the_caller_shares() {
    let base = base("relay-file");
    let home = base.join("real-home");
    let tree = base.join("tree");
    let log = base.join("log");
    // The caller's standard output and error are one file; what the caller
    // writes after the run must land after what the command wrote.
    let script = "exec > \"$1\" 2>&1; \"$2\" sandbox --root root -- /bin/sh -c \
                  'echo inside-out; echo inside-err >&2'; echo after";
    let args = ["-c", script, "sh"];
    let mut command = started("/bin/sh", &tree, &args, Some(&home));
    command.arg(&log).arg(XTASK);
    let (code, said) = outcome(&mut command);
    assert_eq!(code, Some(0), "{said}");
    let written = fs::read_to_string(&log).unwrap_or_default();
    let mut lines: Vec<&str> = written.lines().collect();
    assert_eq!(lines.pop(), Some("after"), "{written:?}");
    lines.sort_unstable();
    assert_eq!(lines, ["inside-err", "inside-out"], "{written:?}");
}

/// Runs `run` as a caller that leaves the decoy open across `exec` as
/// descriptors 9 and 142, as a CI runner may leave its own: `perl` opens it
/// with `$^F` raised and duplicates it there, which no close-on-exec flag
/// follows.
fn holding_the_decoy(decoy: &Path, run: &[&OsStr]) -> Vec<OsString> {
    let tools = sandbox::tools(Path::new(&project())).expect("the tools of the devbox profile");
    let wrapper = "use POSIX (); $^F = 1000; my ($decoy, @run) = @ARGV; \
                   open(my $held, '<', $decoy) or die \"open: $!\"; \
                   for my $fd (9, 142) { defined POSIX::dup2(fileno($held), $fd) or die \"dup2: $!\" } \
                   exec { $run[0] } @run; die \"exec: $!\"";
    let mut command = vec![
        tools.perl.into_os_string(),
        OsString::from("-e"),
        OsString::from(wrapper),
        OsString::from("--"),
        decoy.as_os_str().to_os_string(),
    ];
    command.extend(run.iter().map(|word| word.to_os_string()));
    command
}

/// Writes into `fds` which of the caller's descriptors the shell holds.
const HELD: &str = "for fd in 9 142; do if test -e /proc/self/fd/$fd; then echo held-$fd; \
                    else echo closed-$fd; fi; done > fds";

#[test]
fn an_inherited_descriptor_never_reaches_the_command() {
    let base = base("descriptor");
    let home = base.join("real-home");
    let tree = base.join("tree");
    let root = tree.join("root");
    let decoy = sandbox::prepare(&root, &home).expect("a layout").decoy;
    // Outside the sandbox, the wrapper's descriptors reach its child.
    let witness = base.join("witness");
    fs::create_dir(&witness).expect("a directory of the test");
    let plain = holding_the_decoy(&decoy, &["/bin/sh".as_ref(), "-c".as_ref(), HELD.as_ref()]);
    let mut command = started(plain[0].to_str().expect("a path"), &witness, &[], None);
    let (code, said) = outcome(command.args(&plain[1..]));
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(
        fs::read_to_string(witness.join("fds")).ok().as_deref(),
        Some("held-9\nheld-142\n"),
        "the wrapper leaves both descriptors to its child"
    );
    // Inside, the command then writes through `/proc` into what descriptor
    // 142 would name.
    let script = format!("{HELD}; echo leaked > /proc/self/fd/142/leak; exit 0");
    let xtask: &OsStr = XTASK.as_ref();
    let run = [
        xtask,
        "sandbox".as_ref(),
        "--root".as_ref(),
        "root".as_ref(),
        "--".as_ref(),
        "/bin/sh".as_ref(),
        "-c".as_ref(),
        script.as_ref(),
    ];
    let wrapped = holding_the_decoy(&decoy, &run);
    let mut command = started(
        wrapped[0].to_str().expect("a path"),
        &tree,
        &[],
        Some(&home),
    );
    let (code, said) = outcome(command.args(&wrapped[1..]));
    assert_eq!(code, Some(0), "the run starts: {said}");
    assert_eq!(
        fs::read_to_string(root.join("scratch/fds")).ok().as_deref(),
        Some("closed-9\nclosed-142\n"),
        "the command holds neither descriptor: {said}"
    );
    assert_eq!(
        entries(&decoy),
        Vec::<String>::new(),
        "the decoy holds nothing"
    );
}

#[test]
fn a_descriptor_open_before_the_probe_is_refused() {
    let base = base("extra-descriptor");
    let layout = layout(&base);
    let mut plan = sandbox::plan(&layout, &caller(&base), &shell(STARTED, &[]));
    // Opened inside, between bubblewrap and the probe: the trampoline cannot
    // close it, the probe alone stands in its way.
    let mut inner = words(&["/bin/sh", "-c", "exec 9<\"$1\"; shift; exec \"$@\"", "sh"]);
    inner.push(layout.decoy.clone().into_os_string());
    inner.append(&mut plan.inner);
    plan.inner = inner;
    let outcome = sandbox::execute(&layout, &plan);
    assert!(
        refused_with(&outcome, "sandbox: refused: descriptor 9 is open"),
        "{outcome:?}"
    );
    assert!(!layout.scratch.join("started").exists());
}

#[test]
fn the_standard_output_of_the_caller_is_never_the_command_s() {
    let base = base("stdout");
    let home = base.join("real-home");
    let tree = base.join("tree");
    let root = tree.join("root");
    let decoy = sandbox::prepare(&root, &home).expect("a layout").decoy;
    let target = base.join("read-only-target");
    fs::write(&target, "original\n").expect("a file of the test");
    // The caller opens a file read-only as standard output, then the decoy
    // directory: reopened through `/proc`, a descriptor the command held
    // would be written with a fresh access mode, or written into.
    // The command runs on the launcher's pipes: the first ends in a relay
    // that cannot write, the second in the shell's own failure.
    for (open, write, said_first) in [
        (
            "exec 1<\"$1\"",
            "echo overwritten > /proc/self/fd/1",
            "but its standard output could not be relayed",
        ),
        (
            "exec 1<\"$3\"",
            "echo leaked > /proc/self/fd/1/leak",
            "/proc/self/fd/1/leak",
        ),
    ] {
        let script = format!("{open}; exec \"$2\" sandbox --root root -- /bin/sh -c '{write}'");
        let args = ["-c", script.as_str(), "sh"];
        let mut command = started("/bin/sh", &tree, &args, Some(&home));
        command.arg(&target).arg(XTASK).arg(&decoy);
        let (code, said) = outcome(&mut command);
        assert_eq!(
            fs::read_to_string(&target).ok().as_deref(),
            Some("original\n"),
            "the caller's file is unchanged: {said}"
        );
        assert_eq!(
            entries(&decoy),
            Vec::<String>::new(),
            "the decoy holds nothing"
        );
        assert!(said.contains(said_first), "{said}");
        assert_ne!(code, Some(0), "{said}");
    }
}

/// The repository's Taskfile, copied into `directory`.
fn taskfile_copy(directory: &Path) {
    let taskfile = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Taskfile.yml");
    fs::copy(taskfile, directory.join("Taskfile.yml")).expect("a copy of the Taskfile");
}

#[test]
fn the_documented_task_passes_the_command_code_through() {
    let base = base("task");
    let home = base.join("real-home");
    let tree = base.join("tree");
    taskfile_copy(&tree);
    let xtask = format!("XTASK={XTASK}");
    let args = [
        "-x",
        xtask.as_str(),
        "sandbox:run",
        "--",
        "/bin/sh",
        "-c",
        "exit 3",
    ];
    let (code, said) = outcome(&mut started("task", &tree, &args, Some(&home)));
    assert_eq!(code, Some(3), "{said}");
    assert!(tree.join("target/sandbox/scratch/home").is_dir());

    let (code, said) = outcome(&mut started("task", &tree, &args, None));
    assert_eq!(code, Some(125), "{said}");
    assert!(said.contains("sandbox: HOME is not set"), "{said}");
}

#[test]
fn the_task_runs_the_sandbox_under_target_sandbox_outside_the_gate() {
    let taskfile =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../Taskfile.yml"))
            .expect("the Taskfile");
    assert_eq!(taskfile.matches("\n  sandbox:run:\n").count(), 1);
    assert_eq!(
        taskfile.matches("sandbox:run").count(),
        1,
        "the task is defined and no other task calls it"
    );
    assert_eq!(
        taskfile
            .matches("\n      - '{{.XTASK}} sandbox --root target/sandbox -- {{.CLI_ARGS}}'\n")
            .count(),
        1
    );
}
