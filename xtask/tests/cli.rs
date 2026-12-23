//! The guards as a caller runs them: the built binary, against scratch
//! repositories made with the real git.
//!
//! Each test creates one scratch repository of its own, uniquely named,
//! under the temporary directory cargo gives integration tests
//! (`CARGO_TARGET_TMPDIR`). Nothing is ever deleted, by a test or by cargo
//! between runs: the directory grows with every run and `cargo clean`
//! reclaims it. Git runs with an emptied environment, a scratch home and an
//! explicit `--git-dir`, so it reads no user configuration and can reach no
//! other repository.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const ALLOW_LIST: &str = "# hosts\nexample.org\nmail:@example.org\n";
const AGENTS: &str = "# Agents\n\nRead the pages under docs/agents.\n";
const CLAUDE: &str = "@AGENTS.md\n";
const INDEX: &str = "# Agent rules\n\n- [Page](page.md): read when in doubt.\n";
const PAGE: &str = "# Page\n\n## Part One\n";
const README: &str =
    "# Project\n\nSee [the page](docs/agents/page.md#part-one) and <https://example.org/x>.\n";

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// What one run of the binary gave back.
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// A scratch repository and the directory that holds it.
struct Scratch {
    base: PathBuf,
    repo: PathBuf,
    home: PathBuf,
}

impl Scratch {
    /// Creates a fresh directory holding an initialised, empty repository.
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after the epoch")
            .as_nanos();
        let unique = format!(
            "{name}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        );
        let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(unique);
        fs::create_dir_all(base.parent().expect("a parent")).expect("target tmp dir");
        fs::create_dir(&base).expect("a scratch directory that does not exist yet");
        let base = base.canonicalize().expect("scratch path");
        let scratch = Self {
            repo: base.join("repo"),
            home: base.join("home"),
            base,
        };
        fs::create_dir(&scratch.home).expect("scratch home");
        fs::create_dir(&scratch.repo).expect("scratch repository directory");
        let init = scratch
            .isolated(Command::new("git"))
            .arg("init")
            .arg("--quiet")
            // No hook samples: a scratch stays small, since none is removed.
            .arg("--template=")
            .arg(&scratch.repo)
            .output()
            .expect("git runs");
        assert!(
            init.status.success(),
            "git init: {}",
            String::from_utf8_lossy(&init.stderr)
        );
        // Every later git command names this directory: it must be a
        // repository of its own before anything is staged or committed.
        assert!(
            scratch.repo.join(".git").join("HEAD").is_file(),
            "scratch repository"
        );
        assert_eq!(
            scratch.git(&["rev-parse", "--show-toplevel"]).trim(),
            scratch.repo.to_string_lossy()
        );
        scratch
    }

    /// Empties the environment of a command and points it at the scratch.
    fn isolated(&self, mut command: Command) -> Command {
        command
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("PATH"))
            .env("HOME", &self.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CEILING_DIRECTORIES", &self.base)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.org")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.org");
        command
    }

    /// Runs git on the scratch repository, named explicitly, and returns
    /// its standard output.
    fn git(&self, args: &[&str]) -> String {
        self.git_as(args, &[])
    }

    /// As [`Scratch::git`], with environment variables of its own.
    fn git_as(&self, args: &[&str], variables: &[(&str, &str)]) -> String {
        let mut command = Command::new("git");
        command
            .arg(format!("--git-dir={}", self.repo.join(".git").display()))
            .arg(format!("--work-tree={}", self.repo.display()))
            .args(args)
            .current_dir(&self.repo);
        let mut command = self.isolated(command);
        command.envs(variables.iter().copied());
        let output = command.output().expect("git runs");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("UTF-8 from git")
    }

    fn write(&self, path: &str, content: impl AsRef<[u8]>) {
        let full = self.repo.join(path);
        fs::create_dir_all(full.parent().expect("a parent")).expect("directories");
        fs::write(full, content).expect("file written");
    }

    /// Writes the miniature tree that satisfies every guard.
    fn write_clean_tree(&self) {
        self.write("xtask/public-hosts.txt", ALLOW_LIST);
        self.write("AGENTS.md", AGENTS);
        self.write("CLAUDE.md", CLAUDE);
        self.write("docs/agents/README.md", INDEX);
        self.write("docs/agents/page.md", PAGE);
        self.write("README.md", README);
    }

    fn commit_all(&self, message: &str) {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "-m", message]);
    }

    /// The first twelve characters of the commit `name` resolves to: how a
    /// report names a commit other than `HEAD`.
    fn abbreviated(&self, name: &str) -> String {
        self.git(&["rev-parse", name])[..12].to_string()
    }

    /// The full name of the branch `HEAD` is on.
    fn branch(&self) -> String {
        self.git(&["symbolic-ref", "HEAD"]).trim().to_string()
    }

    /// Gives the current branch an upstream, as a fetch from a remote named
    /// `origin` leaves it, pointing at `commit`. `None` configures the
    /// upstream without storing its reference.
    fn track(&self, commit: Option<&str>) -> String {
        let branch = self.branch();
        let short = self.short_branch();
        let upstream = format!("refs/remotes/origin/{short}");
        if let Some(commit) = commit {
            self.git(&["update-ref", &upstream, commit]);
        }
        self.git(&["config", "remote.origin.url", "https://example.org/x.git"]);
        self.git(&[
            "config",
            "remote.origin.fetch",
            "+refs/heads/*:refs/remotes/origin/*",
        ]);
        self.git(&["config", &format!("branch.{short}.remote"), "origin"]);
        self.git(&["config", &format!("branch.{short}.merge"), &branch]);
        upstream
    }

    /// The short name of the branch `HEAD` is on.
    fn short_branch(&self) -> String {
        let branch = self.branch();
        branch
            .strip_prefix("refs/heads/")
            .expect("a branch")
            .to_string()
    }

    /// Creates an empty bare repository next to the scratch one, declares
    /// it as the remote `origin` and pushes the current branch to it: what
    /// the remote holds is then what git itself recorded.
    fn publish_to_a_new_origin(&self) {
        let remote = self.base.join("origin.git");
        let init = self
            .isolated(Command::new("git"))
            .args(["init", "--quiet", "--bare", "--template="])
            .arg(&remote)
            .output()
            .expect("git runs");
        assert!(
            init.status.success(),
            "git init --bare: {}",
            String::from_utf8_lossy(&init.stderr)
        );
        assert!(remote.join("HEAD").is_file(), "scratch remote");
        self.git(&["remote", "add", "origin", &remote.to_string_lossy()]);
        self.git(&["push", "--quiet", "origin", &self.short_branch()]);
    }

    /// Runs the built binary from `cwd`, relative to the scratch base.
    fn xtask_in(&self, cwd: &str, args: &[&str]) -> Run {
        self.xtask_with(cwd, args, &[])
    }

    /// As [`Scratch::xtask_in`], with environment variables of its own.
    fn xtask_with(&self, cwd: &str, args: &[&str], variables: &[(&str, &Path)]) -> Run {
        let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
        command.args(args).current_dir(self.base.join(cwd));
        let mut command = self.isolated(command);
        command.envs(variables.iter().copied());
        let output = command.output().expect("xtask runs");
        Run {
            code: output.status.code(),
            stdout: String::from_utf8(output.stdout).expect("UTF-8 report"),
            stderr: String::from_utf8(output.stderr).expect("UTF-8 messages"),
        }
    }

    fn xtask(&self, args: &[&str]) -> Run {
        self.xtask_in("repo", args)
    }

    /// Writes a deny-list outside the repository and returns its path.
    fn deny_list(&self, content: &str) -> String {
        let path = self.base.join("denylist.txt");
        fs::write(&path, content).expect("deny-list written");
        path.to_string_lossy().into_owned()
    }
}

/// Builds a URL at run time: this source holds no URL of a refused host.
fn refused_url() -> String {
    ["https", "://", "intranet.corp.test", "/x"].concat()
}

/// An address the scratch allow-list refuses, built at run time.
fn refused_address() -> String {
    ["alice", "@", "corp.test"].concat()
}

/// A path under a home directory, built at run time.
fn home_path() -> String {
    ["/home", "/alice", "/notes"].concat()
}

/// One line that breaks P1, P3 and P2.
fn three_rules_line() -> String {
    format!(
        "see {}, {}, {}",
        refused_url(),
        refused_address(),
        home_path()
    )
}

/// The three reports of [`three_rules_line`] at `place` (`path:line`).
fn three_rules_report(place: &str) -> String {
    format!(
        "{place}: P1: URL host `intranet.corp.test` is not in xtask/public-hosts.txt\n\
         {place}: P2: path under a home directory `{}`\n\
         {place}: P3: e-mail address `{}` is not in xtask/public-hosts.txt\n",
        ["/home", "/alice"].concat(),
        refused_address()
    )
}

fn utf16le(text: &str) -> Vec<u8> {
    std::iter::once(0xfeff)
        .chain(text.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[test]
fn every_guard_passes_on_a_clean_tree_from_a_sub_directory() {
    let scratch = Scratch::new("clean");
    scratch.write_clean_tree();
    scratch.commit_all("first");
    for guard in ["agents-tree", "links", "public"] {
        let run = scratch.xtask_in("repo/docs/agents", &[guard]);
        assert_eq!(run.code, Some(0), "{guard}: {}{}", run.stdout, run.stderr);
        assert_eq!(run.stdout, "", "{guard}");
        assert_eq!(
            run.stderr,
            format!("{guard}: ok (6 tracked files of repo)\n")
        );
        // The scope names the repository, never where it lies on the machine.
        assert!(!run.stderr.contains('/'), "{guard}: {}", run.stderr);
    }
}

#[test]
fn a_violation_exits_1_with_one_line_on_stdout_and_a_count_on_stderr() {
    let scratch = Scratch::new("violation");
    scratch.write_clean_tree();
    scratch.write(
        "README.md",
        "# Project\n\nSee [the page](docs/agents/gone.md).\n",
    );
    scratch.commit_all("first");
    let run = scratch.xtask(&["links"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        "README.md:3: L1: target `docs/agents/gone.md` is not among the listed files\n"
    );
    assert_eq!(
        run.stderr,
        "links: 1 violation(s) (6 tracked files of repo)\n"
    );
}

#[test]
fn contract_sources_names_its_rule_and_exits_1_through_the_binary() {
    let scratch = Scratch::new("contract-sources");
    scratch.write_clean_tree();
    scratch.write(
        "crates/equipage-contract/src/lib.rs",
        "#![no_std]\nextern crate alloc;\npub mod wire;\n",
    );
    scratch.write(
        "crates/equipage-contract/src/wire.rs",
        "pub struct WireEndpoint;\n",
    );
    scratch.commit_all("first");
    let run = scratch.xtask(&["contract-sources"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(
        run.stderr,
        "contract-sources: ok (2 file(s) under crates/equipage-contract/ among the 8 tracked files of repo)\n"
    );
    scratch.write(
        "crates/equipage-contract/src/wire.rs",
        "pub struct WireEndpoint;\n\npub struct Destination;\n",
    );
    scratch.commit_all("second");
    let run = scratch.xtask(&["contract-sources"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        "crates/equipage-contract/src/wire.rs:3: C4: a type named `Destination`: the runtime type is written in lot 2, with the function that builds it\n"
    );
    assert_eq!(
        run.stderr,
        "contract-sources: 1 violation(s) (2 file(s) under crates/equipage-contract/ among the 8 tracked files of repo)\n"
    );
}

#[test]
fn conformance_sources_names_its_rule_and_exits_1_through_the_binary() {
    let scratch = Scratch::new("conformance-sources");
    scratch.write_clean_tree();
    scratch.write(
        "crates/equipage-conformance/src/reader.rs",
        "use serde_json::Deserializer;\npub enum Role { Vector, Registry, Recipe, Triple, HeaderLiteral, Payload, Schema, FormatFixture, HostTable }\n",
    );
    scratch.write(
        "crates/equipage-conformance/src/lint.rs",
        "use crate::reader::Role;\n",
    );
    scratch.commit_all("first");
    let run = scratch.xtask(&["conformance-sources"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(
        run.stderr,
        "conformance-sources: ok (2 Rust file(s) under crates/equipage-conformance/ among the 8 tracked files of repo)\n"
    );
    scratch.write(
        "crates/equipage-conformance/src/lint.rs",
        "use crate::reader::Role;\n\nfn bundle(t: &str) { let _ = serde_json::from_str::<u8>(t); }\n",
    );
    scratch.commit_all("second");
    let run = scratch.xtask(&["conformance-sources"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        "crates/equipage-conformance/src/lint.rs:3: S1: `serde_json` outside the reader module crates/equipage-conformance/src/reader.rs: the reader alone parses a clear file\n"
    );
    assert_eq!(
        run.stderr,
        "conformance-sources: 1 violation(s) (2 Rust file(s) under crates/equipage-conformance/ among the 8 tracked files of repo)\n"
    );
}

#[test]
fn an_untracked_file_is_judged_only_with_the_flag_and_an_ignored_one_never() {
    let scratch = Scratch::new("untracked");
    scratch.write_clean_tree();
    scratch.write(".gitignore", "/ignored/\n");
    scratch.commit_all("first");
    scratch.write("notes/draft.md", "[x](gone.md)\n");
    scratch.write("ignored/draft.md", "[x](gone.md)\n");

    let tracked_only = scratch.xtask(&["links"]);
    assert_eq!(tracked_only.code, Some(0), "{}", tracked_only.stdout);
    assert_eq!(tracked_only.stderr, "links: ok (7 tracked files of repo)\n");

    let with_untracked = scratch.xtask(&["links", "--untracked"]);
    assert_eq!(with_untracked.code, Some(1), "{}", with_untracked.stderr);
    assert_eq!(
        with_untracked.stdout,
        "notes/draft.md:1: L1: target `gone.md` is not among the listed files\n"
    );
    assert_eq!(
        with_untracked.stderr,
        "links: 1 violation(s) (8 tracked and untracked files of repo)\n"
    );
}

#[test]
fn the_guards_run_before_the_first_commit_with_the_flag() {
    let scratch = Scratch::new("unborn");
    scratch.write_clean_tree();
    for guard in ["agents-tree", "links", "public"] {
        let run = scratch.xtask(&[guard, "--untracked"]);
        assert_eq!(run.code, Some(0), "{guard}: {}{}", run.stdout, run.stderr);
        assert_eq!(
            run.stderr,
            format!("{guard}: ok (6 tracked and untracked files of repo)\n")
        );
    }
}

#[test]
fn a_listing_without_any_file_is_an_error_not_a_pass() {
    let scratch = Scratch::new("empty-listing");
    for guard in ["agents-tree", "links", "public"] {
        let nothing = scratch.xtask(&[guard, "--untracked"]);
        assert_eq!(nothing.code, Some(2), "{guard}");
        assert_eq!(nothing.stdout, "", "{guard}");
        assert_eq!(
            nothing.stderr,
            "xtask: error: git lists no file among the tracked and untracked files of repo: nothing would be judged\n",
            "{guard}"
        );
    }
    // Files exist, none is tracked yet: the tracked listing is empty.
    scratch.write_clean_tree();
    for guard in ["agents-tree", "links", "public"] {
        let tracked_only = scratch.xtask(&[guard]);
        assert_eq!(tracked_only.code, Some(2), "{guard}");
        assert_eq!(tracked_only.stdout, "", "{guard}");
        assert_eq!(
            tracked_only.stderr,
            "xtask: error: git lists no file among the tracked files of repo: nothing would be judged; before the first commit, pass --untracked\n",
            "{guard}"
        );
    }
}

#[test]
fn a_repository_named_by_the_environment_is_not_the_one_judged() {
    let here = Scratch::new("environment-here");
    let deny = here.deny_list("nebula-realm\n");
    here.write_clean_tree();
    here.write(
        "README.md",
        "# Project\n\nLogin on nebula-realm, see [the page](gone.md).\n",
    );
    here.commit_all("first");
    // Another repository: clean, with one more file and one more commit.
    let elsewhere = Scratch::new("environment-elsewhere");
    elsewhere.write_clean_tree();
    elsewhere.commit_all("first");
    elsewhere.write("only-elsewhere.md", "# Elsewhere\n");
    elsewhere.commit_all("second");

    let git_dir = elsewhere.repo.join(".git");
    let variables = [
        ("GIT_DIR", git_dir.as_path()),
        ("GIT_WORK_TREE", elsewhere.repo.as_path()),
        ("GIT_INDEX_FILE", Path::new("no-such-index")),
        ("GIT_OBJECT_DIRECTORY", Path::new("no-such-objects")),
        ("GIT_COMMON_DIR", git_dir.as_path()),
    ];
    let mut cases: Vec<Vec<(&str, &Path)>> = variables.iter().map(|one| vec![*one]).collect();
    cases.push(variables.to_vec());
    for case in cases {
        let names: Vec<&str> = case.iter().map(|(name, _)| *name).collect();
        let links = here.xtask_with("repo", &["links"], &case);
        assert_eq!(
            (links.code, links.stdout.as_str(), links.stderr.as_str()),
            (
                Some(1),
                "README.md:3: L1: target `gone.md` is not among the listed files\n",
                "links: 1 violation(s) (6 tracked files of repo)\n"
            ),
            "{names:?}"
        );
        let publish = here.xtask_with("repo", &["publish-check", "--denylist", &deny], &case);
        assert_eq!(
            (publish.code, publish.stdout.as_str()),
            (
                Some(1),
                "README.md:3: deny-list: entry #1 (line 1 of the deny-list)\n"
            ),
            "{names:?}: {}",
            publish.stderr
        );
        assert!(
            publish
                .stderr
                .contains("repo: 1 commit(s) reachable from HEAD")
                && publish.stderr.contains(", 6 file(s), "),
            "{names:?}: {}",
            publish.stderr
        );
    }
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_utf8_is_a_usage_error() {
    use std::os::unix::ffi::OsStrExt;
    let scratch = Scratch::new("argument");
    scratch.write_clean_tree();
    scratch.commit_all("first");
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command
        .arg("links")
        .arg(std::ffi::OsStr::from_bytes(b"--untrack\xffed"))
        .current_dir(&scratch.repo);
    let output = scratch.isolated(command).output().expect("xtask runs");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).expect("UTF-8 messages"),
        "xtask: error: argument is not UTF-8: --untrack\u{fffd}ed\n"
    );
}

#[test]
fn a_path_with_a_space_or_a_letter_outside_ascii_is_listed_whole() {
    let scratch = Scratch::new("paths");
    scratch.write_clean_tree();
    scratch.write(
        "README.md",
        "# Project\n\n[a](<docs/my page.md>) [b](docs/my%20page.md) [c](docs/été.md)\n",
    );
    scratch.write("docs/my page.md", "[x](gone.md)\n");
    scratch.write("docs/été.md", "# Summer\n");
    scratch.commit_all("first");
    let run = scratch.xtask(&["links"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        "docs/my page.md:1: L1: target `gone.md` is not among the listed files\n"
    );
}

const INDEX_WITH_ALIAS: &str =
    "# Agent rules\n\n- [Page](page.md): one.\n- [Alias](alias.md): two.\n";
const ALIAS_REPORT: &str = "docs/agents/alias.md: A4: symbolic link in the agent-rules tree\n";

#[test]
fn a_link_recorded_by_git_is_reported_by_a4_even_when_checked_out_as_a_file() {
    let scratch = Scratch::new("symlink-mode");
    scratch.write_clean_tree();
    scratch.write("docs/agents/README.md", INDEX_WITH_ALIAS);
    scratch.git(&["add", "--all"]);
    // What a checkout without link support leaves: a regular file holding
    // the target, recorded with the mode of a link.
    scratch.write("docs/agents/alias.md", "page.md");
    let blob = scratch.git(&["hash-object", "-w", "docs/agents/alias.md"]);
    let record = format!("120000,{},docs/agents/alias.md", blob.trim());
    scratch.git(&["update-index", "--add", "--cacheinfo", &record]);

    let run = scratch.xtask(&["agents-tree"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(run.stdout, ALIAS_REPORT);
}

#[cfg(unix)]
#[test]
fn an_untracked_link_is_reported_by_a4() {
    let scratch = Scratch::new("symlink-untracked");
    scratch.write_clean_tree();
    scratch.write("docs/agents/README.md", INDEX_WITH_ALIAS);
    std::os::unix::fs::symlink("page.md", scratch.repo.join("docs/agents/alias.md")).expect("link");

    let run = scratch.xtask(&["agents-tree", "--untracked"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(run.stdout, ALIAS_REPORT);
}

#[cfg(unix)]
#[test]
fn a_link_is_never_followed_out_of_the_repository() {
    let scratch = Scratch::new("symlink-leak");
    scratch.write_clean_tree();
    // A link leaving the repository, to a file the public rule would refuse.
    fs::write(scratch.base.join("outside.txt"), refused_url()).expect("outside file");
    std::os::unix::fs::symlink("../outside.txt", scratch.repo.join("leak.txt")).expect("link");

    let untracked = scratch.xtask(&["public", "--untracked"]);
    assert_eq!(
        untracked.code,
        Some(0),
        "{}{}",
        untracked.stdout,
        untracked.stderr
    );
    scratch.commit_all("first");
    let tracked = scratch.xtask(&["public"]);
    assert_eq!(
        tracked.code,
        Some(0),
        "{}{}",
        tracked.stdout,
        tracked.stderr
    );
    assert_eq!(tracked.stderr, "public: ok (7 tracked files of repo)\n");
}

#[cfg(unix)]
#[test]
fn an_allow_list_that_is_a_link_is_an_error_in_the_working_tree_and_in_the_commit() {
    let scratch = Scratch::new("symlink-allow-list");
    let deny = scratch.deny_list("nebula-realm\n");
    scratch.write("README.md", "# Project\n");
    scratch.write("hosts.txt", ALLOW_LIST);
    fs::create_dir(scratch.repo.join("xtask")).expect("directory");
    std::os::unix::fs::symlink("../hosts.txt", scratch.repo.join("xtask/public-hosts.txt"))
        .expect("link");
    scratch.commit_all("first");
    let expected = "xtask: error: xtask/public-hosts.txt is a symbolic link: the allow-list is a regular file\n";

    let public = scratch.xtask(&["public"]);
    assert_eq!(public.code, Some(2));
    assert_eq!(public.stderr, expected);
    let publish = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(publish.code, Some(2));
    assert_eq!(publish.stderr, expected);
}

#[test]
fn a_tracked_file_absent_from_the_working_tree_is_skipped_with_a_note() {
    let scratch = Scratch::new("absent");
    scratch.write_clean_tree();
    scratch.commit_all("first");
    fs::rename(
        scratch.repo.join("docs/agents/page.md"),
        scratch.base.join("moved-page.md"),
    )
    .expect("page moved out of the repository");
    let run = scratch.xtask(&["links"]);
    assert_eq!(run.code, Some(1));
    assert_eq!(
        run.stdout,
        "README.md:3: L1: target `docs/agents/page.md#part-one` is not among the listed files\n\
         docs/agents/README.md:3: L1: target `page.md` is not among the listed files\n"
    );
    assert_eq!(
        run.stderr,
        "note: docs/agents/page.md: skipped, tracked but absent from the working tree\n\
         links: 2 violation(s) (5 tracked files of repo)\n"
    );
}

#[test]
fn no_file_is_skipped_whatever_bytes_it_holds() {
    let scratch = Scratch::new("no-file-skipped");
    let deny = scratch.deny_list("nebula-realm\n");
    scratch.write_clean_tree();
    let mut with_nul = format!("first\n{} on nebula-realm\n", three_rules_line()).into_bytes();
    with_nul.push(0);
    scratch.write("notes.md", with_nul);
    scratch.write(
        "utf16.txt",
        utf16le(&format!(
            "first\nsecond\n{} on nebula-realm\n",
            three_rules_line()
        )),
    );
    scratch.commit_all("first");

    let expected = format!(
        "{}{}",
        three_rules_report("notes.md:2"),
        three_rules_report("utf16.txt:3")
    );
    let public = scratch.xtask(&["public"]);
    assert_eq!(public.code, Some(1));
    assert_eq!(public.stdout, expected);
    assert_eq!(
        public.stderr,
        "public: 6 violation(s) (8 tracked files of repo)\n"
    );

    let publish = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(publish.code, Some(1), "{}", publish.stderr);
    let mut lines: Vec<String> = expected.lines().map(str::to_string).collect();
    lines.push("notes.md:2: deny-list: entry #1 (line 1 of the deny-list)".to_string());
    lines.push("utf16.txt:3: deny-list: entry #1 (line 1 of the deny-list)".to_string());
    lines.sort();
    let mut reported: Vec<&str> = publish.stdout.lines().collect();
    reported.sort_unstable();
    assert_eq!(reported, lines);
}

#[test]
fn an_allow_list_wildcard_over_a_top_level_domain_is_an_error() {
    let scratch = Scratch::new("wildcard");
    scratch.write_clean_tree();
    scratch.write("xtask/public-hosts.txt", "example.org\n\n*.org\n");
    scratch.commit_all("first");
    let run = scratch.xtask(&["public"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "xtask: error: xtask/public-hosts.txt: line 3: `*.org` covers a whole top-level domain: a wildcard over one label is accepted only for example, test, invalid, localhost\n"
    );
}

#[test]
fn the_public_guard_without_its_allow_list_is_an_error() {
    let scratch = Scratch::new("no-allow-list");
    scratch.write("README.md", "# Project\n");
    scratch.commit_all("first");
    let run = scratch.xtask(&["public"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "xtask: error: xtask/public-hosts.txt is not among the listed files: the public guard needs its allow-list\n"
    );
}

#[test]
fn outside_a_repository_every_guard_is_an_error() {
    let scratch = Scratch::new("outside");
    fs::create_dir(scratch.base.join("elsewhere")).expect("directory outside the repository");
    for guard in ["agents-tree", "links", "public", "publish-check"] {
        let run = scratch.xtask_in("elsewhere", &[guard]);
        assert_eq!(run.code, Some(2), "{guard}");
        assert_eq!(run.stdout, "", "{guard}");
        assert!(
            run.stderr
                .starts_with("xtask: error: not inside a git working tree: "),
            "{guard}: {}",
            run.stderr
        );
    }
}

#[test]
fn a_usage_error_exits_2() {
    let scratch = Scratch::new("usage");
    for args in [&["links", "--untrack"][..], &["nothing"], &[]] {
        let run = scratch.xtask(args);
        assert_eq!(run.code, Some(2), "{args:?}");
        assert_eq!(run.stdout, "", "{args:?}");
        assert!(
            run.stderr.starts_with("xtask: error: "),
            "{args:?}: {}",
            run.stderr
        );
        assert!(run.stderr.contains("usage: xtask <command>"), "{args:?}");
    }
}

#[test]
fn publish_check_reads_the_commit_not_the_working_tree() {
    let scratch = Scratch::new("publish-head");
    let deny = scratch.deny_list("# private\nNebula-Realm\n");
    scratch.write_clean_tree();
    scratch.commit_all("first");

    // Dirty working tree, clean commit: nothing private is about to be published.
    scratch.write(
        "README.md",
        format!("{README}\nLogin on nebula-realm, see {}.\n", refused_url()),
    );
    let clean_commit = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(
        clean_commit.code,
        Some(0),
        "{}{}",
        clean_commit.stdout,
        clean_commit.stderr
    );
    assert_eq!(clean_commit.stdout, "");
    assert_eq!(
        clean_commit.stderr,
        format!(
            "publish-check: ok (repo: 1 commit(s) reachable from HEAD, no remote-tracking ref of origin being known, HEAD {}, 6 file(s), 0 text(s), 1 deny-list entries)\n",
            scratch.abbreviated("HEAD")
        )
    );
    assert!(
        !clean_commit.stderr.contains('/'),
        "{}",
        clean_commit.stderr
    );

    // Dirty commit, cleaned working tree: the commit is what a push publishes.
    scratch.commit_all("second");
    scratch.write("README.md", README);
    let dirty_commit = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(dirty_commit.code, Some(1), "{}", dirty_commit.stderr);
    assert_eq!(
        dirty_commit.stdout,
        "README.md:5: P1: URL host `intranet.corp.test` is not in xtask/public-hosts.txt\n\
         README.md:5: deny-list: entry #1 (line 2 of the deny-list)\n"
    );
    assert!(!dirty_commit.stdout.to_lowercase().contains("nebula"));
    assert!(!dirty_commit.stderr.to_lowercase().contains("nebula"));
}

#[test]
fn publish_check_judges_every_commit_when_its_remote_has_no_ref() {
    let scratch = Scratch::new("publish-history");
    let deny = scratch.deny_list("Nebula-Realm\n");
    scratch.write_clean_tree();
    scratch.write(
        "leak.md",
        format!("login on nebula-realm at {}\n", refused_url()),
    );
    scratch.commit_all("first");
    let first = scratch.abbreviated("HEAD");
    scratch.write("leak.md", "nothing here\n");
    scratch.commit_all("second");

    // The value is gone from the tree at HEAD and still in what a push sends.
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!(
            "{first}:leak.md:1: P1: URL host `intranet.corp.test` is not in xtask/public-hosts.txt\n\
             {first}:leak.md:1: deny-list: entry #1 (line 1 of the deny-list)\n"
        )
    );
    assert_eq!(
        run.stderr,
        format!(
            "publish-check: 2 violation(s) (repo: 2 commit(s) reachable from HEAD, no remote-tracking ref of origin being known, HEAD {}, 8 file(s), 0 text(s), 1 deny-list entries)\n",
            scratch.abbreviated("HEAD")
        )
    );

    // A detached HEAD is counted against `origin` too: nothing is known of
    // it yet, then one of its references holds the first commit.
    let head = scratch.git(&["rev-parse", "HEAD"]);
    scratch.git(&["checkout", "--quiet", "--detach", head.trim()]);
    let detached = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(detached.code, Some(1), "{}", detached.stderr);
    assert_eq!(detached.stdout, run.stdout);
    assert_eq!(detached.stderr, run.stderr);

    scratch.git(&["update-ref", "refs/remotes/origin/published", "HEAD~1"]);
    let bounded = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(
        bounded.code,
        Some(0),
        "{}{}",
        bounded.stdout,
        bounded.stderr
    );
    assert_eq!(
        bounded.stderr,
        format!(
            "publish-check: ok (repo: 1 commit(s) ahead of the 1 remote-tracking ref(s) of origin, HEAD {}, 7 file(s), 0 text(s), 1 deny-list entries)\n",
            scratch.abbreviated("HEAD")
        )
    );

    // Without a branch, only the default push remote names another remote.
    scratch.git(&["update-ref", "refs/remotes/fork/published", "HEAD"]);
    scratch.git(&["config", "remote.pushDefault", "fork"]);
    let elsewhere = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(elsewhere.code, Some(2), "{}", elsewhere.stdout);
    assert_eq!(
        elsewhere.stderr,
        "xtask: error: nothing to judge: 0 commit(s) ahead of the 1 remote-tracking ref(s) of fork and no --text file is given\n"
    );
}

#[test]
fn publish_check_judges_the_commits_its_remote_lacks_and_no_other() {
    let scratch = Scratch::new("publish-upstream");
    let deny = scratch.deny_list("Nebula-Realm\n");
    scratch.write_clean_tree();
    scratch.write("published.md", "published long ago on nebula-realm\n");
    scratch.commit_all("first");
    let published = scratch.git(&["rev-parse", "HEAD"]);
    scratch.track(Some(published.trim()));
    let remote = "the 1 remote-tracking ref(s) of origin";

    // Nothing ahead of the remote and no text: nothing would be judged.
    let nothing = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(nothing.code, Some(2));
    assert_eq!(nothing.stdout, "");
    assert_eq!(
        nothing.stderr,
        format!(
            "xtask: error: nothing to judge: 0 commit(s) ahead of {remote} and no --text file is given\n"
        )
    );

    // Nothing ahead of the remote, one text: the text is judged, with the
    // allow-list of HEAD.
    let text = scratch.base.join("issue.md");
    fs::write(&text, format!("{}\n", three_rules_line())).expect("issue text");
    let text = text.to_string_lossy().into_owned();
    let only_text = scratch.xtask(&["publish-check", "--denylist", &deny, "--text", &text]);
    assert_eq!(only_text.code, Some(1), "{}", only_text.stderr);
    assert_eq!(only_text.stdout, three_rules_report(&format!("{text}:1")));
    assert!(
        only_text
            .stderr
            .contains(&format!("0 commit(s) ahead of {remote}, HEAD ")),
        "{}",
        only_text.stderr
    );

    scratch.write("leak.md", format!("see {}\n", refused_url()));
    scratch.commit_all("second");
    let second = scratch.abbreviated("HEAD");
    scratch.write("leak.md", "nothing here\n");
    scratch.commit_all("third");

    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    // The commit the remote holds is not judged again: its file is, as a
    // file of the tree at HEAD.
    assert_eq!(
        run.stdout,
        format!(
            "{second}:leak.md:1: P1: URL host `intranet.corp.test` is not in xtask/public-hosts.txt\n\
             published.md:1: deny-list: entry #1 (line 1 of the deny-list)\n"
        )
    );
    assert_eq!(
        run.stderr,
        format!(
            "publish-check: 2 violation(s) (repo: 2 commit(s) ahead of {remote}, HEAD {}, 9 file(s), 0 text(s), 1 deny-list entries)\n",
            scratch.abbreviated("HEAD")
        )
    );
}

#[test]
fn publish_check_judges_every_commit_when_the_upstream_was_never_fetched() {
    let scratch = Scratch::new("publish-upstream-missing");
    let deny = scratch.deny_list("Nebula-Realm\n");
    scratch.write_clean_tree();
    scratch.write("leak.md", "login on nebula-realm\n");
    scratch.commit_all("first");
    let first = scratch.abbreviated("HEAD");
    scratch.write("leak.md", "nothing here\n");
    scratch.commit_all("second");
    // An upstream is configured and its reference does not exist.
    scratch.track(None);

    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!("{first}:leak.md:1: deny-list: entry #1 (line 1 of the deny-list)\n")
    );
    assert!(
        run.stderr.contains(
            "2 commit(s) reachable from HEAD, no remote-tracking ref of origin being known"
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn publish_check_judges_a_commit_that_sits_only_on_a_local_upstream() {
    let scratch = Scratch::new("publish-local-upstream");
    let deny = scratch.deny_list("Nebula-Realm\n");
    scratch.write_clean_tree();
    scratch.commit_all("first");
    scratch.publish_to_a_new_origin();
    let main = scratch.short_branch();

    // A commit on the local branch only, then a task branch that takes that
    // local branch as its upstream and removes the file again.
    scratch.write(
        "leak.md",
        format!("login on nebula-realm at {}\n", refused_url()),
    );
    scratch.commit_all("work in progress");
    let unpushed = scratch.abbreviated("HEAD");
    scratch.git(&["switch", "--quiet", "-c", "feat", "--track", &main]);
    scratch.git(&["rm", "--quiet", "leak.md"]);
    scratch.git(&["commit", "--quiet", "-m", "remove the file"]);
    assert_eq!(
        scratch.git(&["rev-parse", "--symbolic-full-name", "@{upstream}"]),
        format!("refs/heads/{main}\n")
    );

    // A push of `feat` sends both commits: the remote holds neither.
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!(
            "{unpushed}:leak.md:1: P1: URL host `intranet.corp.test` is not in xtask/public-hosts.txt\n\
             {unpushed}:leak.md:1: deny-list: entry #1 (line 1 of the deny-list)\n"
        )
    );
    assert_eq!(
        run.stderr,
        format!(
            "publish-check: 2 violation(s) (repo: 2 commit(s) ahead of the 1 remote-tracking ref(s) of origin, HEAD {}, 7 file(s), 0 text(s), 1 deny-list entries)\n",
            scratch.abbreviated("HEAD")
        )
    );
}

#[test]
fn publish_check_judges_only_the_new_commit_of_a_branch_created_without_tracking() {
    let scratch = Scratch::new("publish-no-track");
    let deny = scratch.deny_list("Nebula-Realm\n");
    scratch.write_clean_tree();
    // Published long ago: a host the allow-list named then, and a word the
    // deny-list has gained since.
    scratch.write(
        "xtask/public-hosts.txt",
        format!("{ALLOW_LIST}legacy.example.net\n"),
    );
    scratch.write(
        "old.md",
        "see <https://legacy.example.net/x> on nebula-realm\n",
    );
    scratch.commit_all("first");
    scratch.write("old.md", "nothing here\n");
    scratch.commit_all("second");
    scratch.publish_to_a_new_origin();
    let main = scratch.short_branch();

    // A task branch from the remote's branch, without an upstream, and one
    // clean commit that drops the entry nothing cites any more.
    let start = format!("origin/{main}");
    scratch.git(&["switch", "--quiet", "--no-track", "-c", "fix/1-x", &start]);
    scratch.write("xtask/public-hosts.txt", ALLOW_LIST);
    scratch.commit_all("drop an entry nothing cites");
    let unset = scratch.git(&["for-each-ref", "--format=%(upstream)", "refs/heads/fix/1-x"]);
    assert_eq!(unset, "\n");

    // The published commits are not judged again with today's lists.
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        format!(
            "publish-check: ok (repo: 1 commit(s) ahead of the 1 remote-tracking ref(s) of origin, HEAD {}, 7 file(s), 0 text(s), 1 deny-list entries)\n",
            scratch.abbreviated("HEAD")
        )
    );

    // Once pushed, the branch has nothing left to publish: its reference
    // lies two levels under the remote's name and still counts.
    scratch.git(&["push", "--quiet", "origin", "fix/1-x"]);
    let pushed = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(pushed.code, Some(2), "{}", pushed.stdout);
    assert_eq!(
        pushed.stderr,
        "xtask: error: nothing to judge: 0 commit(s) ahead of the 2 remote-tracking ref(s) of origin and no --text file is given\n"
    );
}

#[test]
fn publish_check_counts_against_the_push_remote_of_the_branch_and_no_other() {
    let scratch = Scratch::new("publish-push-remote");
    let deny = scratch.deny_list("Nebula-Realm\n");
    scratch.write_clean_tree();
    scratch.commit_all("first");
    let first = scratch.git(&["rev-parse", "HEAD"]);
    scratch.write("leak.md", "login on nebula-realm\n");
    scratch.commit_all("second");
    let second = scratch.abbreviated("HEAD");
    scratch.write("leak.md", "nothing here\n");
    scratch.commit_all("third");
    let main = scratch.short_branch();

    // `origin` holds every commit and `fork` the first one only. A third
    // remote, whose name starts with the name of the fork, holds them all.
    scratch.git(&["update-ref", &format!("refs/remotes/origin/{main}"), "HEAD"]);
    scratch.git(&[
        "update-ref",
        &format!("refs/remotes/fork/{main}"),
        first.trim(),
    ]);
    scratch.git(&[
        "update-ref",
        &format!("refs/remotes/fork-mirror/{main}"),
        "HEAD",
    ]);
    let to_origin = "xtask: error: nothing to judge: 0 commit(s) ahead of the 1 remote-tracking ref(s) of origin and no --text file is given\n";
    let to_fork = format!("{second}:leak.md:1: deny-list: entry #1 (line 1 of the deny-list)\n");
    let push_remote = format!("branch.{main}.pushRemote");
    let upstream_remote = format!("branch.{main}.remote");

    // Nothing configured: the push goes to `origin`.
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!((run.code, run.stderr.as_str()), (Some(2), to_origin));

    // Each setting that sends the push to the fork, alone.
    for setting in [&push_remote, "remote.pushDefault", &upstream_remote] {
        scratch.git(&["config", setting, "fork"]);
        let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
        assert_eq!(run.code, Some(1), "{setting}: {}", run.stderr);
        assert_eq!(run.stdout, to_fork, "{setting}");
        assert!(
            run.stderr
                .contains("repo: 2 commit(s) ahead of the 1 remote-tracking ref(s) of fork, "),
            "{setting}: {}",
            run.stderr
        );
        scratch.git(&["config", "--unset", setting]);
    }

    // The push remote of the branch wins over the default one, which wins
    // over the remote of the upstream.
    scratch.git(&["config", &upstream_remote, "fork"]);
    scratch.git(&["config", "remote.pushDefault", "origin"]);
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!((run.code, run.stderr.as_str()), (Some(2), to_origin));
    scratch.git(&["config", &push_remote, "fork"]);
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(run.stdout, to_fork);
}

#[test]
fn publish_check_keeps_a_private_word_of_an_old_file_name_after_a_rename() {
    let scratch = Scratch::new("publish-rename");
    let deny = scratch.deny_list("Nebula-Realm\n");
    scratch.write_clean_tree();
    scratch.write("nebula-realm/notes.md", "# Notes\n");
    scratch.commit_all("first");
    let first = scratch.abbreviated("HEAD");
    scratch.git(&["mv", "nebula-realm/notes.md", "notes.md"]);
    scratch.git(&["commit", "--quiet", "-m", "second"]);

    // The same content under two names is two files: the old name is still
    // in what a push sends.
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!(
            "{first}:nebula-realm/notes.md: deny-list: entry #1 (line 1 of the deny-list) in the path\n"
        )
    );
    assert!(run.stderr.contains(", 8 file(s), "), "{}", run.stderr);
}

#[test]
fn publish_check_reports_a_file_once_however_many_commits_hold_it() {
    let scratch = Scratch::new("publish-once");
    let deny = scratch.deny_list("Nebula-Realm\n");
    scratch.write_clean_tree();
    scratch.write("leak.md", "login on nebula-realm\n");
    scratch.commit_all("first");
    scratch.write("CHANGES.md", "# Changes\n");
    scratch.commit_all("second");
    scratch.write("MORE.md", "# More\n");
    scratch.commit_all("third");

    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        "leak.md:1: deny-list: entry #1 (line 1 of the deny-list)\n"
    );
    assert!(
        run.stderr.contains("3 commit(s) reachable from HEAD")
            && run.stderr.contains(", 9 file(s), "),
        "{}",
        run.stderr
    );
}

#[test]
fn publish_check_applies_the_three_rules_and_the_deny_list_to_a_commit_message() {
    let scratch = Scratch::new("publish-message");
    let deny = scratch.deny_list("Nebula-Realm\nteam orion\n");
    scratch.write_clean_tree();
    scratch.commit_all(&format!("first\n\n{}\nfor team\norion", three_rules_line()));
    let first = scratch.abbreviated("HEAD");

    let at_head = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(at_head.code, Some(1), "{}", at_head.stderr);
    assert_eq!(
        at_head.stdout,
        format!(
            "{}(HEAD commit message):4: deny-list: entry #2 (line 2 of the deny-list)\n",
            three_rules_report("(HEAD commit message):3")
        )
    );

    scratch.write("CHANGES.md", "# Changes\n");
    scratch.commit_all("second");
    let behind_head = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(behind_head.code, Some(1), "{}", behind_head.stderr);
    assert_eq!(
        behind_head.stdout,
        format!(
            "{}{first}:(commit message):4: deny-list: entry #2 (line 2 of the deny-list)\n",
            three_rules_report(&format!("{first}:(commit message):3"))
        )
    );
}

#[test]
fn publish_check_applies_the_deny_list_alone_to_the_identities_of_a_commit() {
    let scratch = Scratch::new("publish-identity");
    let deny = scratch.deny_list("Nebula-Realm\nteam orion\n");
    scratch.write_clean_tree();
    scratch.git(&["add", "--all"]);
    // Addresses the allow-list does not name: an identity is not judged by P3.
    let author = refused_address();
    let committer = ["bob", "@", "intranet.corp.test"].concat();
    scratch.git_as(
        &["commit", "--quiet", "-m", "first"],
        &[
            ("GIT_AUTHOR_NAME", "Team  Orion"),
            ("GIT_AUTHOR_EMAIL", &author),
            ("GIT_COMMITTER_NAME", "Nebula_Realm bot"),
            ("GIT_COMMITTER_EMAIL", &committer),
        ],
    );
    let first = scratch.abbreviated("HEAD");
    let at_head = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(at_head.code, Some(1), "{}", at_head.stderr);
    assert_eq!(
        at_head.stdout,
        "(HEAD commit author):1: deny-list: entry #2 (line 2 of the deny-list)\n\
         (HEAD commit committer):1: deny-list: entry #1 (line 1 of the deny-list)\n"
    );

    scratch.write("CHANGES.md", "# Changes\n");
    scratch.git(&["add", "--all"]);
    scratch.git_as(
        &["commit", "--quiet", "-m", "second"],
        &[
            ("GIT_AUTHOR_EMAIL", &author),
            ("GIT_COMMITTER_EMAIL", &committer),
        ],
    );
    let behind_head = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(behind_head.code, Some(1), "{}", behind_head.stderr);
    assert_eq!(
        behind_head.stdout,
        format!(
            "{first}:(commit author):1: deny-list: entry #2 (line 2 of the deny-list)\n\
             {first}:(commit committer):1: deny-list: entry #1 (line 1 of the deny-list)\n"
        )
    );
}

#[test]
fn publish_check_applies_the_three_rules_and_the_deny_list_to_each_text() {
    let scratch = Scratch::new("publish-texts");
    let deny = scratch.deny_list("Nebula-Realm\nteam orion\n");
    scratch.write_clean_tree();
    scratch.commit_all("first");
    let issue = scratch.base.join("issue.md");
    fs::write(
        &issue,
        format!("Title\n\nAsk Team Orion.\n{}\n", three_rules_line()),
    )
    .expect("issue text");
    let pr = scratch.base.join("pr body.md");
    fs::write(&pr, "Nothing private, see <https://example.org/x>.\n").expect("pull request text");
    let issue = issue.to_string_lossy().into_owned();
    let pr = pr.to_string_lossy().into_owned();

    let run = scratch.xtask(&[
        "publish-check",
        "--denylist",
        &deny,
        "--text",
        &issue,
        "--text",
        &pr,
    ]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!(
            "{issue}:3: deny-list: entry #2 (line 2 of the deny-list)\n{}",
            three_rules_report(&format!("{issue}:4"))
        )
    );
    assert!(run.stderr.contains(", 2 text(s), "), "{}", run.stderr);

    let clean = scratch.xtask(&["publish-check", "--denylist", &deny, "--text", &pr]);
    assert_eq!(clean.code, Some(0), "{}{}", clean.stdout, clean.stderr);
}

#[test]
fn publish_check_notes_a_submodule_and_reads_the_rest() {
    let scratch = Scratch::new("publish-submodule");
    let deny = scratch.deny_list("nebula-realm\n");
    scratch.write_clean_tree();
    scratch.git(&["add", "--all"]);
    let record = format!("160000,{},vendor/module", "1".repeat(40));
    scratch.git(&["update-index", "--add", "--cacheinfo", &record]);
    scratch.git(&["commit", "--quiet", "-m", "first"]);
    scratch.write("CHANGES.md", "# Changes\n");
    scratch.git(&["add", "CHANGES.md"]);
    scratch.git(&["commit", "--quiet", "-m", "second"]);
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    // Both commits hold the submodule: it is noted once.
    assert!(
        run.stderr
            .starts_with("note: vendor/module: skipped, a submodule\npublish-check: ok (")
            && run.stderr.contains(", 7 file(s), "),
        "{}",
        run.stderr
    );
}

#[test]
fn a_path_in_a_merge_conflict_is_listed_once() {
    let scratch = Scratch::new("conflict");
    scratch.write_clean_tree();
    scratch.git(&["add", "--all"]);
    // A conflicted path has one index record per side and none at stage 0.
    let blob = scratch.git(&["hash-object", "-w", "README.md"]);
    let blob = blob.trim();
    scratch.git(&["update-index", "--force-remove", "README.md"]);
    for stage in ["1", "2", "3"] {
        let record = format!("100644 {blob} {stage}\tREADME.md\n");
        let mut child = scratch
            .isolated({
                let mut command = Command::new("git");
                command
                    .arg(format!("--git-dir={}", scratch.repo.join(".git").display()))
                    .arg(format!("--work-tree={}", scratch.repo.display()))
                    .args(["update-index", "--index-info"])
                    .current_dir(&scratch.repo)
                    .stdin(std::process::Stdio::piped());
                command
            })
            .spawn()
            .expect("git runs");
        std::io::Write::write_all(
            child.stdin.as_mut().expect("standard input"),
            record.as_bytes(),
        )
        .expect("index record");
        assert!(child.wait().expect("git ends").success());
    }
    let stages = scratch.git(&["ls-files", "-s", "README.md"]);
    assert_eq!(stages.lines().count(), 3, "{stages}");

    let run = scratch.xtask(&["links"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stderr, "links: ok (6 tracked files of repo)\n");
}

#[test]
fn publish_check_never_passes_without_a_usable_deny_list() {
    let scratch = Scratch::new("publish-deny");
    scratch.write_clean_tree();
    scratch.write(".gitignore", "/.private/\n");
    scratch.commit_all("first");

    let missing = scratch.xtask(&["publish-check"]);
    assert_eq!(missing.code, Some(2));
    assert_eq!(missing.stdout, "");
    assert!(
        missing
            .stderr
            .starts_with("xtask: error: cannot read the deny-list ")
            && missing.stderr.contains(".private/denylist.txt")
            && missing
                .stderr
                .contains("publish-check never passes without one"),
        "{}",
        missing.stderr
    );

    scratch.write(".private/denylist.txt", "# nothing yet\n\n");
    let empty = scratch.xtask(&["publish-check"]);
    assert_eq!(empty.code, Some(2));
    assert!(
        empty
            .stderr
            .ends_with("it holds no entry: nothing would be checked\n"),
        "{}",
        empty.stderr
    );

    let absent = scratch.base.join("no-such-list.txt");
    let named = scratch.xtask(&["publish-check", "--denylist", &absent.to_string_lossy()]);
    assert_eq!(named.code, Some(2));
    assert!(
        named.stderr.contains("no-such-list.txt"),
        "{}",
        named.stderr
    );

    for (list, line) in [("nebula\u{ad}realm\n", 1), ("# c\nok\nteam\torion\n", 3)] {
        scratch.write(".private/denylist.txt", list);
        let unreadable = scratch.xtask(&["publish-check"]);
        assert_eq!(unreadable.code, Some(2), "{list:?}");
        assert!(
            unreadable.stderr.ends_with(&format!(
                ": line {line}: the entry holds a control or an invisible format character\n"
            )) && !unreadable.stderr.to_lowercase().contains("nebula")
                && !unreadable.stderr.to_lowercase().contains("orion"),
            "{}",
            unreadable.stderr
        );
    }

    // A byte-order mark before the first entry is not part of it.
    scratch.write(".private/denylist.txt", "\u{feff}Agent rules\n");
    let marked = scratch.xtask(&["publish-check"]);
    assert_eq!(marked.code, Some(1), "{}", marked.stderr);
    assert_eq!(
        marked.stdout,
        "docs/agents/README.md:1: deny-list: entry #1 (line 1 of the deny-list)\n"
    );

    scratch.write(".private/denylist.txt", "nebula-realm\n");
    let default_path = scratch.xtask_in("repo/docs", &["publish-check"]);
    assert_eq!(
        default_path.code,
        Some(0),
        "{}{}",
        default_path.stdout,
        default_path.stderr
    );
}

#[test]
fn publish_check_before_the_first_commit_is_an_error() {
    let scratch = Scratch::new("publish-unborn");
    let deny = scratch.deny_list("nebula-realm\n");
    scratch.write_clean_tree();
    let run = scratch.xtask(&["publish-check", "--denylist", &deny]);
    assert_eq!(run.code, Some(2));
    assert_eq!(
        run.stderr,
        "xtask: error: HEAD names no commit: publish-check reads committed trees, commit first\n"
    );
}

#[test]
fn publish_check_with_a_text_that_cannot_be_read_is_an_error() {
    let scratch = Scratch::new("publish-text-missing");
    let deny = scratch.deny_list("nebula-realm\n");
    scratch.write_clean_tree();
    scratch.commit_all("first");
    let absent = scratch.base.join("no-such-text.md");
    let run = scratch.xtask(&[
        "publish-check",
        "--denylist",
        &deny,
        "--text",
        &absent.to_string_lossy(),
    ]);
    assert_eq!(run.code, Some(2));
    assert!(
        run.stderr
            .starts_with("xtask: error: cannot read the text "),
        "{}",
        run.stderr
    );
}
