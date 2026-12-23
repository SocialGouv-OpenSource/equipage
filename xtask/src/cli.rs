//! The command line: arguments in, report and exit code out.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::git::{Loaded, Repo, TreeRecord, Unpublished};
use crate::tree::{Entry, Violation, one_line};
use crate::{
    agents_tree, board, conformance_sources, contract_sources, denylist, deps, links, public,
    sandbox, sandbox_probe,
};

pub const EXIT_CLEAN: u8 = 0;
pub const EXIT_VIOLATIONS: u8 = 1;
pub const EXIT_ERROR: u8 = 2;

/// Where `publish-check` reads its deny-list unless `--denylist` names one.
pub const DEFAULT_DENYLIST: &str = ".private/denylist.txt";

/// The names under which the parts of a commit that are no file are
/// reported: its message and the identities of its author and committer.
/// The commit at `HEAD` says so; any other is named by its abbreviated id.
const COMMIT_PARTS: [&str; 3] = ["commit message", "commit author", "commit committer"];

pub const USAGE: &str = "\
usage: xtask <command>

  agents-tree [--untracked]    check the agent-rules tree (A1..A6)
  links [--untracked]          check relative links and fragments of markdown files (L1, L2)
  public [--untracked]         check the public-repository rule (P1..P3)
  contract-sources [--untracked]
                               check the sources of the contract crate: no_std,
                               no catch-all, no runtime type, no host wording (C1..C8)
  conformance-sources [--untracked]
                               check the source rule of the conformance crate:
                               serde_json in the reader alone, its closed roles,
                               no assembled bytes in its signatures (S1..S3)
  deps [--write-listings]      measure the dependency sets of the contract and
                               conformance crates with cargo and compare each
                               with its deps.allow (D1..D10); --write-listings
                               also writes the normalised listings beside them
  publish-check [--denylist <path>] [--text <file>]...
                               check every commit a push would publish, and each
                               text about to be posted, against the public rule
                               and the deny-list
  board-sync [--apply]         compare the field Epic of the project board with
                               the sub-issue parents; --apply writes the epic
                               above on the divergent and unset items
  sandbox --root <dir> -- <command> [<argument>]...
                               run a command in bubblewrap with <dir>/scratch as
                               its home and its only writable directory of the
                               host, after a self-check inside the sandbox; the
                               working directory is bound read-only; exits with the
                               command's code, or 125 when the sandbox fails, with
                               `sandbox: refused` when the command never started
  sandbox-probe <scratch> <scratch id> <decoy> <decoy id> <real home> <namespaces>
                <filters> <perl> -- <command>...
                               the self-check `sandbox` runs inside the sandbox;
                               it reports on its standard input

--untracked adds the files that are neither tracked nor ignored.
exit codes: 0 clean, 1 violations or findings (standard output), 2 usage, I/O
or gh error, or a board that cannot be judged; board-sync also exits 1 after
it wrote a fix; sandbox exits as above, 125 on its own usage error too";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    AgentsTree {
        untracked: bool,
    },
    Links {
        untracked: bool,
    },
    Public {
        untracked: bool,
    },
    ContractSources {
        untracked: bool,
    },
    ConformanceSources {
        untracked: bool,
    },
    Deps {
        write_listings: bool,
    },
    PublishCheck {
        denylist: Option<PathBuf>,
        texts: Vec<PathBuf>,
    },
    BoardSync {
        apply: bool,
    },
    Sandbox {
        root: PathBuf,
        command: Vec<String>,
    },
    SandboxProbe {
        expected: sandbox_probe::Expected,
        command: Vec<String>,
    },
}

/// Parses the arguments after the program name. An argument a command does
/// not know is an error: a mistyped option never silently changes what is
/// checked.
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    let Some((command, rest)) = args.split_first() else {
        return Err("no command given".to_string());
    };
    match command.as_str() {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "agents-tree" => Ok(Command::AgentsTree {
            untracked: parse_untracked(command, rest)?,
        }),
        "links" => Ok(Command::Links {
            untracked: parse_untracked(command, rest)?,
        }),
        "public" => Ok(Command::Public {
            untracked: parse_untracked(command, rest)?,
        }),
        "contract-sources" => Ok(Command::ContractSources {
            untracked: parse_untracked(command, rest)?,
        }),
        "conformance-sources" => Ok(Command::ConformanceSources {
            untracked: parse_untracked(command, rest)?,
        }),
        "deps" => match rest {
            [] => Ok(Command::Deps {
                write_listings: false,
            }),
            [flag] if flag == "--write-listings" => Ok(Command::Deps {
                write_listings: true,
            }),
            _ => Err(format!(
                "deps accepts only `--write-listings`, got `{}`",
                rest.join(" ")
            )),
        },
        "publish-check" => parse_publish_check(rest),
        "board-sync" => match rest {
            [] => Ok(Command::BoardSync { apply: false }),
            [flag] if flag == "--apply" => Ok(Command::BoardSync { apply: true }),
            _ => Err(format!(
                "board-sync accepts only `--apply`, got `{}`",
                rest.join(" ")
            )),
        },
        "sandbox" => parse_sandbox(rest),
        "sandbox-probe" => match rest {
            [
                scratch,
                scratch_id,
                decoy,
                decoy_id,
                real_home,
                namespaces,
                filters,
                perl,
                separator,
                command @ ..,
            ] if separator == "--" && !command.is_empty() => Ok(Command::SandboxProbe {
                expected: sandbox_probe::Expected {
                    scratch: scratch.clone(),
                    scratch_id: scratch_id.clone(),
                    decoy: decoy.clone(),
                    decoy_id: decoy_id.clone(),
                    real_home: real_home.clone(),
                    namespaces: namespaces.clone(),
                    filters: filters.clone(),
                    perl: perl.clone(),
                },
                command: command.to_vec(),
            }),
            _ => Err(format!(
                "sandbox-probe expects `<scratch> <scratch id> <decoy> <decoy id> <real home> <namespaces> <filters> <perl> -- <command>...`, got `{}`",
                rest.join(" ")
            )),
        },
        other => Err(format!("unknown command `{other}`")),
    }
}

/// `--root <dir> -- <command>...`: the root first, the command after `--`,
/// taken word for word.
fn parse_sandbox(rest: &[String]) -> Result<Command, String> {
    match rest {
        [flag, root, separator, command @ ..] if flag == "--root" && separator == "--" => {
            if root.is_empty() {
                return Err("sandbox: --root needs a directory".to_string());
            }
            if command.is_empty() {
                return Err("sandbox: no command after `--`".to_string());
            }
            Ok(Command::Sandbox {
                root: PathBuf::from(root),
                command: command.to_vec(),
            })
        }
        _ => Err(format!(
            "sandbox expects `--root <dir> -- <command>...`, got `{}`",
            rest.join(" ")
        )),
    }
}

fn parse_untracked(command: &str, rest: &[String]) -> Result<bool, String> {
    match rest {
        [] => Ok(false),
        [flag] if flag == "--untracked" => Ok(true),
        _ => Err(format!(
            "{command} accepts only `--untracked`, got `{}`",
            rest.join(" ")
        )),
    }
}

fn parse_publish_check(rest: &[String]) -> Result<Command, String> {
    let mut denylist = None;
    let mut texts = Vec::new();
    let mut args = rest.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--denylist" => {
                let path = args.next().ok_or("--denylist needs a path")?;
                if denylist.replace(PathBuf::from(path)).is_some() {
                    return Err("--denylist is given twice".to_string());
                }
            }
            "--text" => {
                let path = args.next().ok_or("--text needs a file")?;
                texts.push(PathBuf::from(path));
            }
            other => return Err(format!("publish-check does not accept `{other}`")),
        }
    }
    Ok(Command::PublishCheck { denylist, texts })
}

/// Runs the command line from the current directory and returns the exit
/// code.
pub fn run(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> u8 {
    let command = match parse_args(args) {
        Ok(command) => command,
        Err(message) => {
            // Nothing more can be said when standard error itself is closed.
            let _ = writeln!(stderr, "xtask: error: {message}\n\n{USAGE}");
            return exit_code_of_error(args);
        }
    };
    match execute(&command, stdout, stderr) {
        Ok(code) => code,
        Err(message) => {
            let _ = writeln!(stderr, "xtask: error: {message}");
            exit_code_of_error(args)
        }
    }
}

/// The code of an error: [`sandbox::EXIT_SANDBOX`] for `sandbox`, whose own
/// codes are the command's, [`EXIT_ERROR`] for every other command.
fn exit_code_of_error(args: &[String]) -> u8 {
    match args.first().map(String::as_str) {
        Some("sandbox") => sandbox::EXIT_SANDBOX,
        _ => EXIT_ERROR,
    }
}

fn execute(
    command: &Command,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<u8, String> {
    match command {
        Command::Help => {
            writeln!(stdout, "{USAGE}").map_err(output_error)?;
            Ok(EXIT_CLEAN)
        }
        Command::AgentsTree { untracked } => {
            let (loaded, scope) = load(*untracked, stderr)?;
            let found = agents_tree::check(&loaded.tree);
            report("agents-tree", &found, &scope, stdout, stderr)
        }
        Command::Links { untracked } => {
            let (loaded, scope) = load(*untracked, stderr)?;
            report("links", &links::check(&loaded.tree), &scope, stdout, stderr)
        }
        Command::Public { untracked } => {
            let (loaded, scope) = load(*untracked, stderr)?;
            let found = public::check(&loaded.tree)?;
            report("public", &found, &scope, stdout, stderr)
        }
        Command::ContractSources { untracked } => {
            let (loaded, scope) = load(*untracked, stderr)?;
            let found = contract_sources::check(&loaded.tree)?;
            let judged = loaded
                .tree
                .entries()
                .iter()
                .filter(|entry| entry.path.starts_with(contract_sources::CRATE_DIR))
                .count();
            let scope = format!(
                "{judged} file(s) under {} among the {scope}",
                contract_sources::CRATE_DIR
            );
            report("contract-sources", &found, &scope, stdout, stderr)
        }
        Command::ConformanceSources { untracked } => {
            let (loaded, scope) = load(*untracked, stderr)?;
            let found = conformance_sources::check(&loaded.tree)?;
            let judged = loaded
                .tree
                .entries()
                .iter()
                .filter(|entry| {
                    entry.path.starts_with(conformance_sources::CRATE_DIR)
                        && entry.path.ends_with(".rs")
                })
                .count();
            let scope = format!(
                "{judged} Rust file(s) under {} among the {scope}",
                conformance_sources::CRATE_DIR
            );
            report("conformance-sources", &found, &scope, stdout, stderr)
        }
        Command::Deps { write_listings } => run_deps(*write_listings, stdout, stderr),
        Command::PublishCheck { denylist, texts } => {
            publish_check(denylist.as_deref(), texts, stdout, stderr)
        }
        Command::BoardSync { apply } => board::sync(*apply, &mut board::RealGh, stdout, stderr),
        Command::Sandbox { root, command } => run_sandbox(root, command),
        Command::SandboxProbe { expected, command } => sandbox_probe::run(expected, command),
    }
}

/// Runs the sandbox with the caller's home as the real home, the caller's
/// working directory bound read-only, this binary as the probe, the tools of
/// the devbox profile of the project devbox names, and the caller's `PATH`
/// for the command alone. Its exit code is the command's; a code above 255
/// cannot be one.
fn run_sandbox(root: &Path, command: &[String]) -> Result<u8, String> {
    let real_home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .ok_or("sandbox: HOME is not set: the real home to protect is unknown")?;
    let path = std::env::var_os("PATH")
        .filter(|path| !path.is_empty())
        .ok_or("sandbox: PATH is not set")?;
    let project = std::env::var_os(sandbox::PROJECT_ROOT)
        .filter(|project| !project.is_empty())
        .ok_or_else(|| {
            format!(
                "sandbox: {} is not set: run through `devbox run`, whose profile holds the tools",
                sandbox::PROJECT_ROOT
            )
        })?;
    let tree = std::env::current_dir()
        .map_err(|error| format!("sandbox: cannot read the current directory: {error}"))?;
    let probe = std::env::current_exe()
        .map_err(|error| format!("sandbox: cannot find this program: {error}"))?;
    let command: Vec<std::ffi::OsString> = command.iter().map(Into::into).collect();
    let code = sandbox::run(
        root,
        Path::new(&real_home),
        &tree,
        &probe,
        Path::new(&project),
        &path,
        &command,
    )?;
    u8::try_from(code).map_err(|_| format!("sandbox: the command ended with code {code}"))
}

/// Measures the dependency set of each crate of lot 1 from the workspace of
/// the current directory, and writes the normalised listings first when
/// asked: they are written only from a measure that holds no path.
fn run_deps(
    write_listings: bool,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<u8, String> {
    let dir = std::env::current_dir()
        .map_err(|error| format!("cannot read the current directory: {error}"))?;
    let mut cargo = deps::RealCargo { dir };
    let mut read = |path: &Path| {
        std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))
    };
    let measure = deps::measure(&mut cargo, &mut read, &deps::SUBJECTS)?;
    if write_listings {
        let files = deps::listings_to_write(&measure)?;
        for (path, text) in files {
            let full = measure.workspace_root.join(&path);
            if let Some(dir) = full.parent() {
                std::fs::create_dir_all(dir)
                    .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
            }
            std::fs::write(&full, text)
                .map_err(|error| format!("cannot write {}: {error}", full.display()))?;
            writeln!(stderr, "note: wrote {path}").map_err(output_error)?;
        }
    }
    let crates: Vec<String> = measure
        .judged
        .iter()
        .map(|(krate, judged)| format!("{judged} measured entries of {krate}"))
        .collect();
    let scope = format!(
        "{} over {} listings",
        crates.join(", "),
        deps::LISTINGS.len() * measure.judged.len()
    );
    report("deps", &measure.violations, &scope, stdout, stderr)
}

/// The repository holding the current directory.
fn repository() -> Result<Repo, String> {
    let cwd = std::env::current_dir()
        .map_err(|error| format!("cannot read the current directory: {error}"))?;
    Repo::discover(&cwd)
}

fn output_error(error: std::io::Error) -> String {
    format!("cannot write the report: {error}")
}

/// Loads the files git lists and words the scope of the report: how many
/// files, of which listing, of which repository. A listing without any file
/// is an error: a guard that judged nothing must not say "ok".
fn load(untracked: bool, stderr: &mut dyn Write) -> Result<(Loaded, String), String> {
    let repo = repository()?;
    let loaded = repo.worktree(untracked)?;
    for note in &loaded.notes {
        writeln!(stderr, "note: {note}").map_err(output_error)?;
    }
    let name = one_line(&repo.name());
    let (listing, hint) = if untracked {
        ("tracked and untracked files", "")
    } else {
        (
            "tracked files",
            "; before the first commit, pass --untracked",
        )
    };
    if loaded.tree.is_empty() {
        return Err(format!(
            "git lists no file among the {listing} of {name}: nothing would be judged{hint}"
        ));
    }
    let scope = format!("{} {listing} of {name}", loaded.tree.len());
    Ok((loaded, scope))
}

/// Prints the violations on standard output and the count on standard error.
fn report(
    guard: &str,
    violations: &[Violation],
    scope: &str,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<u8, String> {
    for violation in violations {
        writeln!(stdout, "{violation}").map_err(output_error)?;
    }
    if violations.is_empty() {
        writeln!(stderr, "{guard}: ok ({scope})").map_err(output_error)?;
        Ok(EXIT_CLEAN)
    } else {
        writeln!(
            stderr,
            "{guard}: {} violation(s) ({scope})",
            violations.len()
        )
        .map_err(output_error)?;
        Ok(EXIT_VIOLATIONS)
    }
}

/// The first characters of a commit id: enough to name it in a report.
fn abbreviate(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

/// Words how many commits are judged and against which remote.
fn describe(range: &Unpublished) -> String {
    let count = range.commits.len();
    let remote = one_line(&range.remote);
    match range.remote_refs {
        0 => format!(
            "{count} commit(s) reachable from HEAD, no remote-tracking ref of {remote} being known"
        ),
        refs => format!("{count} commit(s) ahead of the {refs} remote-tracking ref(s) of {remote}"),
    }
}

/// Judges what a push and a post make public: every commit the push would
/// publish, read from git, and each text file given. The allow-list is the
/// one the commit at `HEAD` carries, for every commit and every text.
fn publish_check(
    denylist: Option<&Path>,
    texts: &[PathBuf],
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<u8, String> {
    let repo = repository()?;
    let deny_path = denylist.map_or_else(|| repo.top().join(DEFAULT_DENYLIST), Path::to_path_buf);
    let deny_text = std::fs::read_to_string(&deny_path).map_err(|error| {
        format!(
            "cannot read the deny-list {}: {error}; publish-check never passes without one",
            deny_path.display()
        )
    })?;
    let deny = denylist::DenyList::parse(&deny_text)
        .map_err(|error| format!("deny-list {}: {error}", deny_path.display()))?;

    let mut posted = Vec::new();
    for path in texts {
        let bytes = std::fs::read(path)
            .map_err(|error| format!("cannot read the text {}: {error}", path.display()))?;
        posted.push(Entry::file(path.to_string_lossy(), bytes));
    }

    let head = repo
        .head()?
        .ok_or("HEAD names no commit: publish-check reads committed trees, commit first")?;
    let range = repo.unpublished(&head)?;
    if range.commits.is_empty() && posted.is_empty() {
        return Err(format!(
            "nothing to judge: {} and no --text file is given",
            describe(&range)
        ));
    }

    let (head_blobs, head_notes) = repo.listing(&head)?;
    let allow_record: Vec<TreeRecord> = head_blobs
        .iter()
        .filter(|record| record.path == public::ALLOW_LIST_PATH)
        .cloned()
        .collect();
    let allow = public::allow_list(&repo.tree_of(allow_record)?)?;

    let mut violations = Vec::new();
    // A blob already judged at the same path in a newer commit is not read
    // again: commits are taken from `HEAD` back.
    let mut judged: HashSet<(String, String)> = HashSet::new();
    let mut noted: HashSet<String> = HashSet::new();
    for commit in &range.commits {
        let at_head = *commit == head;
        let (blobs, notes) = if at_head {
            (head_blobs.clone(), head_notes.clone())
        } else {
            repo.listing(commit)?
        };
        let prefix = if at_head {
            String::new()
        } else {
            format!("{}:", abbreviate(commit))
        };
        for note in notes {
            if noted.insert(note.clone()) {
                writeln!(stderr, "note: {prefix}{note}").map_err(output_error)?;
            }
        }
        let fresh: Vec<TreeRecord> = blobs
            .into_iter()
            .filter(|record| judged.insert((record.object.clone(), record.path.clone())))
            .collect();
        let tree = repo.tree_of(fresh)?;
        let parts = repo.commit(commit)?;
        let [message, author, committer] = COMMIT_PARTS.map(|part| {
            if at_head {
                format!("(HEAD {part})")
            } else {
                format!("({part})")
            }
        });
        let message = Entry::file(message, parts.message);
        let mut found = public::check_with(&tree, &allow);
        found.extend(public::scan(&message, &allow));
        found.extend(denylist::check(&tree, &[message], &deny));
        // An identity is public by nature: only the deny-list judges it.
        for identity in [
            Entry::file(author, parts.author),
            Entry::file(committer, parts.committer),
        ] {
            found.extend(denylist::scan_content(&identity, &deny));
        }
        violations.extend(found.into_iter().map(|mut violation| {
            violation.path.insert_str(0, &prefix);
            violation
        }));
    }
    for text in &posted {
        violations.extend(public::scan(text, &allow));
        violations.extend(denylist::scan_content(text, &deny));
    }
    violations.sort();

    let scope = format!(
        "{}: {}, HEAD {}, {} file(s), {} text(s), {} deny-list entries",
        one_line(&repo.name()),
        describe(&range),
        abbreviate(&head),
        judged.len(),
        texts.len(),
        deny.len()
    );
    report("publish-check", &violations, &scope, stdout, stderr)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn each_guard_parses_with_and_without_untracked() {
        assert_eq!(
            parse_args(&args(&["agents-tree"])),
            Ok(Command::AgentsTree { untracked: false })
        );
        assert_eq!(
            parse_args(&args(&["agents-tree", "--untracked"])),
            Ok(Command::AgentsTree { untracked: true })
        );
        assert_eq!(
            parse_args(&args(&["links"])),
            Ok(Command::Links { untracked: false })
        );
        assert_eq!(
            parse_args(&args(&["links", "--untracked"])),
            Ok(Command::Links { untracked: true })
        );
        assert_eq!(
            parse_args(&args(&["public"])),
            Ok(Command::Public { untracked: false })
        );
        assert_eq!(
            parse_args(&args(&["public", "--untracked"])),
            Ok(Command::Public { untracked: true })
        );
        assert_eq!(
            parse_args(&args(&["contract-sources"])),
            Ok(Command::ContractSources { untracked: false })
        );
        assert_eq!(
            parse_args(&args(&["contract-sources", "--untracked"])),
            Ok(Command::ContractSources { untracked: true })
        );
        assert_eq!(
            parse_args(&args(&["conformance-sources"])),
            Ok(Command::ConformanceSources { untracked: false })
        );
        assert_eq!(
            parse_args(&args(&["conformance-sources", "--untracked"])),
            Ok(Command::ConformanceSources { untracked: true })
        );
    }

    #[test]
    fn deps_parses_with_and_without_write_listings() {
        assert_eq!(
            parse_args(&args(&["deps"])),
            Ok(Command::Deps {
                write_listings: false
            })
        );
        assert_eq!(
            parse_args(&args(&["deps", "--write-listings"])),
            Ok(Command::Deps {
                write_listings: true
            })
        );
        for refused in [
            &["deps", "--untracked"][..],
            &["deps", "--write-listings", "--write-listings"],
            &["deps", "x"],
        ] {
            assert!(parse_args(&args(refused)).is_err(), "{refused:?}");
        }
    }

    #[test]
    fn board_sync_parses_with_and_without_apply() {
        assert_eq!(
            parse_args(&args(&["board-sync"])),
            Ok(Command::BoardSync { apply: false })
        );
        assert_eq!(
            parse_args(&args(&["board-sync", "--apply"])),
            Ok(Command::BoardSync { apply: true })
        );
    }

    #[test]
    fn sandbox_takes_its_root_then_the_command_word_for_word() {
        assert_eq!(
            parse_args(&args(&[
                "sandbox",
                "--root",
                "target/sandbox",
                "--",
                "sh",
                "-c",
                "a b"
            ])),
            Ok(Command::Sandbox {
                root: PathBuf::from("target/sandbox"),
                command: args(&["sh", "-c", "a b"]),
            })
        );
        assert_eq!(
            parse_args(&args(&["sandbox", "--root", "r", "--", "--root"])),
            Ok(Command::Sandbox {
                root: PathBuf::from("r"),
                command: args(&["--root"]),
            })
        );
        for refused in [
            &["sandbox"][..],
            &["sandbox", "--root", "r", "--"],
            &["sandbox", "--root", "", "--", "true"],
            &["sandbox", "--root", "r", "true"],
            &["sandbox", "--", "true"],
            &["sandbox", "-r", "r", "--", "true"],
        ] {
            assert!(parse_args(&args(refused)).is_err(), "{refused:?}");
        }
    }

    #[test]
    fn a_sandbox_error_exits_125_and_another_command_2() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(
            run(&args(&["sandbox", "--root", "r", "--"]), &mut out, &mut err),
            125
        );
        assert_eq!(
            run(&args(&["sandbox-probe", "s", "--"]), &mut out, &mut err),
            EXIT_ERROR
        );
        assert_eq!(
            run(&args(&["links", "--x"]), &mut out, &mut err),
            EXIT_ERROR
        );
    }

    #[test]
    fn sandbox_probe_takes_eight_words_then_the_command() {
        assert_eq!(
            parse_args(&args(&[
                "sandbox-probe",
                "s",
                "1:2",
                "d",
                "1:3",
                "h",
                "net:[1]",
                "0",
                "/nix/store/p/bin/perl",
                "--",
                "sh",
                "-c",
                "a b"
            ])),
            Ok(Command::SandboxProbe {
                expected: sandbox_probe::Expected {
                    scratch: "s".to_string(),
                    scratch_id: "1:2".to_string(),
                    decoy: "d".to_string(),
                    decoy_id: "1:3".to_string(),
                    real_home: "h".to_string(),
                    namespaces: "net:[1]".to_string(),
                    filters: "0".to_string(),
                    perl: "/nix/store/p/bin/perl".to_string(),
                },
                command: args(&["sh", "-c", "a b"]),
            })
        );
        for refused in [
            &[
                "sandbox-probe",
                "s",
                "1:2",
                "d",
                "1:3",
                "h",
                "n",
                "0",
                "p",
                "--",
            ][..],
            &[
                "sandbox-probe",
                "s",
                "1:2",
                "d",
                "1:3",
                "h",
                "n",
                "0",
                "--",
                "true",
            ],
            &[
                "sandbox-probe",
                "s",
                "1:2",
                "d",
                "1:3",
                "h",
                "n",
                "--",
                "true",
            ],
            &[
                "sandbox-probe",
                "s",
                "1:2",
                "d",
                "1:3",
                "h",
                "n",
                "0",
                "true",
            ],
            &["sandbox-probe", "s", "d", "h", "n", "0", "--", "true"],
        ] {
            assert!(parse_args(&args(refused)).is_err(), "{refused:?}");
        }
    }

    #[test]
    fn publish_check_collects_one_denylist_and_every_text() {
        assert_eq!(
            parse_args(&args(&["publish-check"])),
            Ok(Command::PublishCheck {
                denylist: None,
                texts: Vec::new()
            })
        );
        assert_eq!(
            parse_args(&args(&[
                "publish-check",
                "--text",
                "a.md",
                "--denylist",
                "d.txt",
                "--text",
                "b c.md"
            ])),
            Ok(Command::PublishCheck {
                denylist: Some(PathBuf::from("d.txt")),
                texts: vec![PathBuf::from("a.md"), PathBuf::from("b c.md")]
            })
        );
    }

    #[test]
    fn an_unknown_or_incomplete_argument_is_an_error() {
        for words in [
            &[][..],
            &["check"],
            &["links", "--untrack"],
            &["links", "--untracked", "--untracked"],
            &["public", "docs"],
            &["agents-tree", "--denylist", "x"],
            &["publish-check", "--untracked"],
            &["publish-check", "--denylist"],
            &["publish-check", "--text"],
            &["publish-check", "--denylist", "a", "--denylist", "b"],
            &["publish-check", "a.md"],
            &["board-sync", "--untracked"],
            &["board-sync", "--apply", "--apply"],
            &["board-sync", "apply"],
            &["board-sync", "--apply=0"],
            &["board-sync", "--applyx"],
        ] {
            assert!(parse_args(&args(words)).is_err(), "{words:?}");
        }
    }

    #[test]
    fn a_usage_error_exits_2_with_the_usage_on_standard_error() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args(&["frobnicate"]), &mut out, &mut err);
        assert_eq!(code, EXIT_ERROR);
        assert!(out.is_empty());
        let err = String::from_utf8(err).expect("UTF-8");
        assert!(
            err.starts_with("xtask: error: unknown command `frobnicate`\n"),
            "{err}"
        );
        assert!(err.contains("usage: xtask <command>"), "{err}");
    }

    #[test]
    fn help_prints_the_usage_and_exits_0() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run(&args(&["--help"]), &mut out, &mut err), EXIT_CLEAN);
        assert!(
            String::from_utf8(out)
                .expect("UTF-8")
                .starts_with("usage: xtask <command>")
        );
        assert!(err.is_empty());
    }

    /// A stream whose reader is gone.
    struct Closed;

    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("closed"))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_report_that_cannot_be_written_is_an_error_not_a_verdict() {
        let violations = vec![Violation::new("a.md", Some(3), "L1", "x".to_string())];
        let unwritten = Err("cannot write the report: closed".to_string());
        let mut sink = Vec::new();
        assert_eq!(
            report("links", &violations, "scope", &mut Closed, &mut sink),
            unwritten
        );
        assert_eq!(
            report("links", &violations, "scope", &mut sink, &mut Closed),
            unwritten
        );
        assert_eq!(
            report("links", &[], "scope", &mut sink, &mut Closed),
            unwritten
        );
        let mut err = Vec::new();
        assert_eq!(run(&args(&["--help"]), &mut Closed, &mut err), EXIT_ERROR);
        assert_eq!(
            String::from_utf8(err).expect("UTF-8"),
            "xtask: error: cannot write the report: closed\n"
        );
    }

    #[test]
    fn a_commit_range_is_worded_with_its_count_and_its_remote() {
        let range = |remote: &str, remote_refs, commits: &[&str]| Unpublished {
            head: "h".to_string(),
            remote: remote.to_string(),
            remote_refs,
            commits: commits.iter().map(|id| id.to_string()).collect(),
        };
        assert_eq!(
            describe(&range("origin", 3, &["a", "b"])),
            "2 commit(s) ahead of the 3 remote-tracking ref(s) of origin"
        );
        assert_eq!(
            describe(&range("fork", 1, &[])),
            "0 commit(s) ahead of the 1 remote-tracking ref(s) of fork"
        );
        assert_eq!(
            describe(&range("origin", 0, &["a", "b", "c"])),
            "3 commit(s) reachable from HEAD, no remote-tracking ref of origin being known"
        );
        // A remote name is the author's text: it stays on the scope line.
        assert_eq!(
            describe(&range("a\nb", 0, &["a"])),
            "1 commit(s) reachable from HEAD, no remote-tracking ref of a\\nb being known"
        );
        assert_eq!(abbreviate("0123456789abcdef0123"), "0123456789ab");
        assert_eq!(abbreviate("0123"), "0123");
    }

    #[test]
    fn a_report_prints_violations_then_a_count_and_exits_1() {
        let violations = vec![
            Violation::new(
                "a.md",
                Some(3),
                "L1",
                "target `x` is not among the listed files".to_string(),
            ),
            Violation::new("CLAUDE.md", None, "A2", "no import".to_string()),
        ];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = report("links", &violations, "2 tracked files", &mut out, &mut err);
        assert_eq!(code, Ok(EXIT_VIOLATIONS));
        assert_eq!(
            String::from_utf8(out).expect("UTF-8"),
            "a.md:3: L1: target `x` is not among the listed files\nCLAUDE.md: A2: no import\n"
        );
        assert_eq!(
            String::from_utf8(err).expect("UTF-8"),
            "links: 2 violation(s) (2 tracked files)\n"
        );
    }

    #[test]
    fn a_clean_report_prints_nothing_on_standard_output_and_exits_0() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(
            report("public", &[], "5 tracked files", &mut out, &mut err),
            Ok(EXIT_CLEAN)
        );
        assert!(out.is_empty());
        assert_eq!(
            String::from_utf8(err).expect("UTF-8"),
            "public: ok (5 tracked files)\n"
        );
    }
}
