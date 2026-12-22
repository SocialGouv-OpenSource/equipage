//! The loader: the only code that talks to git and to the file system.
//!
//! It builds the [`Tree`] a guard judges, from the working tree (the files
//! git lists, read from disk) or from a commit (blobs exactly as git stores
//! them). Every listing uses `-z`, so a path is read byte for byte whatever
//! characters it holds.
//!
//! Every git child runs without the variables that name a repository
//! (see [`REPOSITORY_VARIABLES`]): the repository judged is the one that
//! holds the current directory, whatever the environment says.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::tree::{Entry, Tree};

const MODE_SYMLINK: &str = "120000";
const MODE_SUBMODULE: &str = "160000";

/// A tree and what the loader left out of it, each with its reason.
#[derive(Debug)]
pub struct Loaded {
    pub tree: Tree,
    pub notes: Vec<String>,
}

/// Environment variables that make git work on another repository than the
/// one holding the current directory. No git child inherits them.
pub const REPOSITORY_VARIABLES: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_COMMON_DIR",
];

/// What a commit object says besides its tree: all of it is published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    /// `name <address>` of the author, as recorded.
    pub author: Vec<u8>,
    /// `name <address>` of the committer, as recorded.
    pub committer: Vec<u8>,
    pub message: Vec<u8>,
}

/// The remote a push goes to when the configuration names no other.
pub const DEFAULT_REMOTE: &str = "origin";

/// The commits a push of the current branch would publish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unpublished {
    /// The commit at `HEAD`, resolved once: every read uses this name.
    pub head: String,
    /// The remote the push goes to: the commits are counted against what
    /// this repository knows of it.
    pub remote: String,
    /// How many remote-tracking references of that remote bound the
    /// commits. None bounds nothing: every commit reachable from `HEAD` is
    /// judged.
    pub remote_refs: usize,
    /// `HEAD` first when it is among them, then its ancestors.
    pub commits: Vec<String>,
}

/// One record of `git ls-files -s -z`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexRecord {
    pub mode: String,
    pub path: String,
}

/// One record of `git ls-tree -r -z`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRecord {
    pub mode: String,
    pub kind: String,
    pub object: String,
    pub path: String,
}

/// Splits NUL-terminated records; a last record without its NUL is a
/// truncated listing.
fn records(output: &[u8]) -> Result<Vec<&[u8]>, String> {
    if output.is_empty() {
        return Ok(Vec::new());
    }
    let Some(body) = output.strip_suffix(&[0u8]) else {
        return Err("git listing does not end with a NUL: it is truncated".to_string());
    };
    Ok(body.split(|&byte| byte == 0).collect())
}

fn utf8(bytes: &[u8], what: &str) -> Result<String, String> {
    String::from_utf8(bytes.to_vec())
        .map_err(|_| format!("{what} is not UTF-8: {}", String::from_utf8_lossy(bytes)))
}

/// Parses `git ls-files -z` and `git ls-files -o -z`: one path per record.
pub fn parse_paths(output: &[u8]) -> Result<Vec<String>, String> {
    records(output)?
        .into_iter()
        .map(|record| utf8(record, "path"))
        .collect()
}

/// Splits `<fields> TAB <path>`; the path may itself hold tabs and spaces.
fn fields_and_path<'a>(record: &'a [u8], listing: &str) -> Result<(Vec<&'a str>, String), String> {
    let malformed = || {
        format!(
            "unexpected {listing} record: {}",
            String::from_utf8_lossy(record)
        )
    };
    let tab = record
        .iter()
        .position(|&byte| byte == b'\t')
        .ok_or_else(malformed)?;
    let fields = std::str::from_utf8(&record[..tab]).map_err(|_| malformed())?;
    let path = utf8(&record[tab + 1..], "path")?;
    Ok((fields.split(' ').collect(), path))
}

/// Parses `git ls-files -s -z`: `<mode> <object> <stage> TAB <path>`.
pub fn parse_index(output: &[u8]) -> Result<Vec<IndexRecord>, String> {
    let mut out = Vec::new();
    for record in records(output)? {
        let (fields, path) = fields_and_path(record, "ls-files")?;
        let [mode, _object, _stage] = fields[..] else {
            return Err(format!("unexpected ls-files record for {path}"));
        };
        out.push(IndexRecord {
            mode: mode.to_string(),
            path,
        });
    }
    Ok(out)
}

/// Parses `git ls-tree -r -z`: `<mode> <type> <object> TAB <path>`.
pub fn parse_ls_tree(output: &[u8]) -> Result<Vec<TreeRecord>, String> {
    let mut out = Vec::new();
    for record in records(output)? {
        let (fields, path) = fields_and_path(record, "ls-tree")?;
        let [mode, kind, object] = fields[..] else {
            return Err(format!("unexpected ls-tree record for {path}"));
        };
        out.push(TreeRecord {
            mode: mode.to_string(),
            kind: kind.to_string(),
            object: object.to_string(),
            path,
        });
    }
    Ok(out)
}

/// Parses a raw commit object: header lines, a blank line, the message.
/// The identities are the `author` and `committer` headers without their
/// timestamp.
pub fn parse_commit(object: &[u8]) -> Result<Commit, String> {
    let blank = object
        .windows(2)
        .position(|pair| pair == b"\n\n")
        .ok_or("commit object without a blank line after its headers")?;
    let (headers, message) = (&object[..blank], &object[blank + 2..]);
    let identity = |key: &str| -> Result<Vec<u8>, String> {
        let prefix = format!("{key} ");
        let line = headers
            .split(|&byte| byte == b'\n')
            .find(|line| line.starts_with(prefix.as_bytes()))
            .ok_or_else(|| format!("commit object without a `{key}` header"))?;
        let end = line
            .iter()
            .rposition(|&byte| byte == b'>')
            .ok_or_else(|| format!("`{key}` header without an address"))?;
        Ok(line[prefix.len()..=end].to_vec())
    };
    Ok(Commit {
        author: identity("author")?,
        committer: identity("committer")?,
        message: message.to_vec(),
    })
}

/// A repository, known by its top-level directory.
#[derive(Debug)]
pub struct Repo {
    top: PathBuf,
}

impl Repo {
    /// Finds the repository holding the directory `from`.
    pub fn discover(from: &Path) -> Result<Self, String> {
        let output = run_git(from, &["rev-parse", "--show-toplevel"])
            .map_err(|error| format!("not inside a git working tree: {error}"))?;
        let top = utf8(&output, "top-level path")?;
        let top = top.trim_end_matches(['\n', '\r']);
        if top.is_empty() {
            return Err("git reports an empty top-level directory".to_string());
        }
        Ok(Self {
            top: PathBuf::from(top),
        })
    }

    pub fn top(&self) -> &Path {
        &self.top
    }

    /// The last component of the top-level directory: what a report calls
    /// the repository, without a path of the machine.
    pub fn name(&self) -> String {
        match self.top.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => "(root directory)".to_string(),
        }
    }

    /// The files git lists, read from the working tree: tracked files, and
    /// with `untracked` also the files that are neither tracked nor ignored.
    pub fn worktree(&self, untracked: bool) -> Result<Loaded, String> {
        let index = parse_index(&run_git(&self.top, &["ls-files", "-s", "-z"])?)?;
        let mut listed: Vec<(String, bool)> = Vec::new();
        for record in index {
            // A path with a merge conflict has one record per stage.
            if listed.last().is_some_and(|(path, _)| *path == record.path) {
                continue;
            }
            listed.push((record.path, record.mode == MODE_SYMLINK));
        }
        if untracked {
            let others = run_git(&self.top, &["ls-files", "-o", "--exclude-standard", "-z"])?;
            listed.extend(parse_paths(&others)?.into_iter().map(|path| (path, false)));
        }
        let mut entries = Vec::new();
        let mut notes = Vec::new();
        for (path, link_in_index) in listed {
            match self.read_worktree(&path, link_in_index)? {
                Ok(entry) => entries.push(entry),
                Err(reason) => notes.push(format!("{path}: skipped, {reason}")),
            }
        }
        Ok(Loaded {
            tree: Tree::new(entries)?,
            notes,
        })
    }

    /// Reads one listed path without following a link. The inner error is
    /// the reason a path holds nothing to judge.
    fn read_worktree(
        &self,
        path: &str,
        link_in_index: bool,
    ) -> Result<Result<Entry, String>, String> {
        let full = self.top.join(path);
        let metadata = match fs::symlink_metadata(&full) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Err("tracked but absent from the working tree".to_string()));
            }
            Err(error) => return Err(format!("cannot read {}: {error}", full.display())),
        };
        if metadata.is_symlink() {
            let target = fs::read_link(&full)
                .map_err(|error| format!("cannot read the link {}: {error}", full.display()))?;
            let target = target.to_string_lossy().into_owned();
            return Ok(Ok(Entry::symlink(path, target)));
        }
        if metadata.is_dir() {
            return Ok(Err(
                "a directory (a nested repository or a submodule)".to_string()
            ));
        }
        let bytes =
            fs::read(&full).map_err(|error| format!("cannot read {}: {error}", full.display()))?;
        Ok(Ok(Entry {
            path: path.to_string(),
            bytes,
            is_symlink: link_in_index,
        }))
    }

    /// The commit at `HEAD`, `None` before the first commit.
    pub fn head(&self) -> Result<Option<String>, String> {
        self.resolve("HEAD")
    }

    /// The commit `name` resolves to, `None` when it names no commit.
    fn resolve(&self, name: &str) -> Result<Option<String>, String> {
        let spec = format!("{name}^{{commit}}");
        let (code, output) = git_status(&self.top, &["rev-parse", "--verify", "--quiet", &spec])?;
        match code {
            0 => Ok(Some(utf8(&output, "commit name")?.trim().to_string())),
            1 => Ok(None),
            _ => Err(format!(
                "git rev-parse --verify {spec} failed (exit {code})"
            )),
        }
    }

    /// The remote a push of the branch `HEAD` is on goes to, as git reads
    /// it from the configuration: `branch.<name>.pushRemote`, then
    /// `remote.pushDefault`, then the remote of the upstream. A detached
    /// `HEAD` has no branch: only `remote.pushDefault` names its remote.
    /// Without any of them it is [`DEFAULT_REMOTE`].
    ///
    /// An upstream that is a local branch has the repository itself (`.`) as
    /// its remote: that names no remote, so it bounds nothing.
    fn push_remote(&self) -> Result<String, String> {
        let (code, output) = git_status(&self.top, &["symbolic-ref", "--quiet", "HEAD"])?;
        let configured = match code {
            0 => {
                let branch = utf8(&output, "branch name")?.trim().to_string();
                let listing = run_git(
                    &self.top,
                    &[
                        "for-each-ref",
                        "--format=%(refname)%00%(push:remotename)",
                        &branch,
                    ],
                )?;
                // The pattern also matches the branches under `<branch>/`.
                utf8(&listing, "remote name")?
                    .lines()
                    .filter_map(|line| line.split_once('\0'))
                    .find(|(name, _)| *name == branch)
                    .map(|(_, remote)| remote.to_string())
                    .unwrap_or_default()
            }
            1 => {
                let key = "remote.pushDefault";
                let (code, output) = git_status(&self.top, &["config", "--get", key])?;
                match code {
                    0 => utf8(&output, "remote name")?.trim().to_string(),
                    1 => String::new(),
                    _ => return Err(format!("git config --get {key} failed (exit {code})")),
                }
            }
            _ => return Err(format!("git symbolic-ref HEAD failed (exit {code})")),
        };
        Ok(match configured.as_str() {
            "" | "." => DEFAULT_REMOTE.to_string(),
            _ => configured,
        })
    }

    /// The objects the remote-tracking references of `remote` name: what
    /// this repository knows the remote to hold, as the last fetch or push
    /// left it. A reference belongs to the remote when it lies under
    /// `refs/remotes/<remote>/`, at any depth.
    fn remote_tracking(&self, remote: &str) -> Result<Vec<String>, String> {
        let listing = run_git(
            &self.top,
            &[
                "for-each-ref",
                "--format=%(objectname)%00%(refname)",
                "refs/remotes/",
            ],
        )?;
        let prefix = format!("refs/remotes/{remote}/");
        Ok(utf8(&listing, "reference listing")?
            .lines()
            .filter_map(|line| line.split_once('\0'))
            .filter(|(_, name)| name.starts_with(&prefix))
            .map(|(object, _)| object.to_string())
            .collect())
    }

    /// The commits a push would publish: those reachable from `HEAD` and
    /// from no remote-tracking reference of the remote the push goes to.
    /// The name of an upstream bounds nothing: only what the remote holds
    /// does. A remote without any reference here bounds nothing either, so
    /// a first push is judged whole. `head` is the commit at `HEAD`.
    pub fn unpublished(&self, head: &str) -> Result<Unpublished, String> {
        let remote = self.push_remote()?;
        let held = self.remote_tracking(&remote)?;
        let mut revisions = format!("{head}\n");
        for object in &held {
            revisions.push_str(&format!("^{object}\n"));
        }
        let listing = run_git_with_input(
            &self.top,
            &["rev-list", "--topo-order", "--stdin"],
            revisions.as_bytes(),
        )?;
        let commits = utf8(&listing, "commit listing")?
            .lines()
            .map(str::to_string)
            .collect();
        Ok(Unpublished {
            head: head.to_string(),
            remote,
            remote_refs: held.len(),
            commits,
        })
    }

    /// The identities and the message of a commit, read from the object
    /// itself: no configuration changes what is read.
    pub fn commit(&self, commit: &str) -> Result<Commit, String> {
        let object = run_git(&self.top, &["cat-file", "commit", commit])?;
        parse_commit(&object).map_err(|error| format!("commit {commit}: {error}"))
    }

    /// The blobs of the tree of a commit, and a note for each entry that
    /// holds no blob.
    pub fn listing(&self, commit: &str) -> Result<(Vec<TreeRecord>, Vec<String>), String> {
        let listing = run_git(&self.top, &["ls-tree", "-r", "-z", "--full-tree", commit])?;
        let mut blobs = Vec::new();
        let mut notes = Vec::new();
        for record in parse_ls_tree(&listing)? {
            if record.mode == MODE_SUBMODULE {
                notes.push(format!("{}: skipped, a submodule", record.path));
            } else if record.kind == "blob" {
                blobs.push(record);
            } else {
                return Err(format!(
                    "unexpected {} object at {}",
                    record.kind, record.path
                ));
            }
        }
        Ok((blobs, notes))
    }

    /// The tree made of `blobs`, each read from the object store: what a
    /// push publishes, whatever the working tree holds.
    pub fn tree_of(&self, blobs: Vec<TreeRecord>) -> Result<Tree, String> {
        let contents = self.read_blobs(&blobs)?;
        let entries = blobs
            .into_iter()
            .zip(contents)
            .map(|(record, bytes)| Entry {
                path: record.path,
                bytes,
                is_symlink: record.mode == MODE_SYMLINK,
            })
            .collect();
        Tree::new(entries)
    }

    /// Reads blobs through one `git cat-file --batch`, one request then one
    /// answer at a time: git flushes after each object, so neither pipe
    /// fills while the other side waits.
    fn read_blobs(&self, blobs: &[TreeRecord]) -> Result<Vec<Vec<u8>>, String> {
        let failed =
            |what: &str, error: std::io::Error| format!("git cat-file --batch: {what}: {error}");
        if blobs.is_empty() {
            return Ok(Vec::new());
        }
        let mut child = git(&self.top)
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| failed("cannot start", error))?;
        let mut stdin = child
            .stdin
            .take()
            .ok_or("git cat-file --batch: no standard input")?;
        let mut stdout = BufReader::new(
            child
                .stdout
                .take()
                .ok_or("git cat-file --batch: no standard output")?,
        );
        let mut contents = Vec::with_capacity(blobs.len());
        for blob in blobs {
            writeln!(stdin, "{}", blob.object).map_err(|error| failed("cannot ask", error))?;
            stdin.flush().map_err(|error| failed("cannot ask", error))?;
            let mut header = String::new();
            stdout
                .read_line(&mut header)
                .map_err(|error| failed("cannot read a header", error))?;
            let size = blob_size(header.trim_end(), &blob.object)
                .map_err(|error| format!("git cat-file --batch: {}: {error}", blob.path))?;
            let mut bytes = vec![0; size];
            stdout
                .read_exact(&mut bytes)
                .map_err(|error| failed("cannot read a blob", error))?;
            let mut end = [0u8; 1];
            stdout
                .read_exact(&mut end)
                .map_err(|error| failed("cannot read a blob", error))?;
            if end != *b"\n" {
                return Err(format!(
                    "git cat-file --batch: {}: blob is longer than announced",
                    blob.path
                ));
            }
            contents.push(bytes);
        }
        drop(stdin);
        let status = child.wait().map_err(|error| failed("cannot wait", error))?;
        if !status.success() {
            return Err(format!("git cat-file --batch failed: {status}"));
        }
        Ok(contents)
    }
}

/// Parses the `<object> blob <size>` header answering a request for `object`.
pub fn blob_size(header: &str, object: &str) -> Result<usize, String> {
    let fields: Vec<&str> = header.split(' ').collect();
    match fields[..] {
        [name, "blob", size] if name == object => size
            .parse()
            .map_err(|_| format!("unexpected size in `{header}`")),
        _ => Err(format!("expected `{object} blob <size>`, got `{header}`")),
    }
}

/// A git command running in `dir`, on the repository that holds `dir`.
fn git(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(dir);
    for variable in REPOSITORY_VARIABLES {
        command.env_remove(variable);
    }
    command
}

/// Runs git in `dir` and returns its exit code and its standard output.
/// Git's own messages go to the caller's standard error.
fn git_status(dir: &Path, args: &[&str]) -> Result<(i32, Vec<u8>), String> {
    let output = git(dir)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    let code = output
        .status
        .code()
        .ok_or_else(|| format!("git {} was killed: {}", args.join(" "), output.status))?;
    Ok((code, output.stdout))
}

/// Runs git in `dir` and returns its standard output; a failure carries
/// what git wrote on its standard error.
fn run_git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    run_git_with_input(dir, args, &[])
}

/// As [`run_git`], with `input` on the standard input of git. The command
/// reads its whole input before it writes: the input is written, the pipe
/// closed, then the output read.
fn run_git_with_input(dir: &Path, args: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
    let mut child = git(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run git: {error}"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| format!("git {}: no standard input", args.join(" ")))?;
    let written = stdin.write_all(input);
    drop(stdin);
    let output = child
        .wait_with_output()
        .map_err(|error| format!("cannot wait for git {}: {error}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed ({}): {}",
            args.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    // A git that ended well without reading its input was not given it.
    written.map_err(|error| format!("git {}: cannot write its input: {error}", args.join(" ")))?;
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_records_keep_paths_with_spaces_tabs_and_newlines() {
        let output = b"100644 0123456789abcdef0123456789abcdef01234567 0\tdocs/my page.md\0\
                       120000 1123456789abcdef0123456789abcdef01234567 0\ta\tb\nc.md\0";
        let parsed = parse_index(output).expect("two records");
        assert_eq!(
            parsed,
            vec![
                IndexRecord {
                    mode: "100644".to_string(),
                    path: "docs/my page.md".to_string()
                },
                IndexRecord {
                    mode: "120000".to_string(),
                    path: "a\tb\nc.md".to_string()
                },
            ]
        );
    }

    #[test]
    fn tree_records_carry_mode_type_object_and_path() {
        let output = b"100644 blob 0123456789abcdef0123456789abcdef01234567\tREADME.md\0\
                       160000 commit 1123456789abcdef0123456789abcdef01234567\tvendor/sub module\0";
        let parsed = parse_ls_tree(output).expect("two records");
        assert_eq!(parsed[0].kind, "blob");
        assert_eq!(parsed[0].path, "README.md");
        assert_eq!(parsed[1].mode, "160000");
        assert_eq!(parsed[1].object, "1123456789abcdef0123456789abcdef01234567");
        assert_eq!(parsed[1].path, "vendor/sub module");
    }

    #[test]
    fn plain_path_listings_are_split_on_nul_only() {
        assert_eq!(
            parse_paths(b"a b.md\0c\nd.md\0").expect("two paths"),
            vec!["a b.md", "c\nd.md"]
        );
        assert_eq!(
            parse_paths(b"").expect("empty listing"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_truncated_or_malformed_listing_is_an_error() {
        assert!(
            parse_paths(b"a.md\0b.md")
                .expect_err("no final NUL")
                .contains("truncated")
        );
        assert!(
            parse_index(b"100644 abc 0 no-tab\0")
                .expect_err("no tab")
                .contains("unexpected ls-files record")
        );
        assert!(
            parse_index(b"100644 abc\ta.md\0")
                .expect_err("two fields")
                .contains("unexpected ls-files record")
        );
        assert!(
            parse_ls_tree(b"100644 blob\ta.md\0")
                .expect_err("two fields")
                .contains("unexpected ls-tree record")
        );
        assert!(
            parse_paths(b"\xff.md\0")
                .expect_err("not UTF-8")
                .contains("not UTF-8")
        );
    }

    #[test]
    fn a_blob_header_must_answer_the_request() {
        assert_eq!(blob_size("abc blob 42", "abc"), Ok(42));
        assert!(blob_size("abc missing", "abc").is_err());
        assert!(blob_size("abc tree 42", "abc").is_err());
        assert!(blob_size("abd blob 42", "abc").is_err());
        assert!(blob_size("abc blob x", "abc").is_err());
    }

    #[test]
    fn a_commit_object_gives_its_identities_and_its_message() {
        let object = b"tree 0123456789abcdef0123456789abcdef01234567\n\
            parent 1123456789abcdef0123456789abcdef01234567\n\
            author A U Thor <author@example.org> 1700000000 +0100\n\
            committer C O Mitter <committer@example.org> 1700000001 +0000\n\
            gpgsig -----BEGIN-----\n line with author inside <x@example.org>\n -----END-----\n\
            \n\
            subject\n\nauthor of the body <body@example.org> stays in the message\n";
        let commit = parse_commit(object).expect("a commit object");
        assert_eq!(commit.author, b"A U Thor <author@example.org>");
        assert_eq!(commit.committer, b"C O Mitter <committer@example.org>");
        assert_eq!(
            commit.message,
            b"subject\n\nauthor of the body <body@example.org> stays in the message\n"
        );
    }

    #[test]
    fn an_identity_keeps_a_name_that_holds_an_angle_bracket() {
        let object =
            b"tree 0\nauthor a > b <a@example.org> 1 +0000\ncommitter <> 1 +0000\n\nmessage";
        let commit = parse_commit(object).expect("a commit object");
        assert_eq!(commit.author, b"a > b <a@example.org>");
        assert_eq!(commit.committer, b"<>");
        assert_eq!(commit.message, b"message");
    }

    #[test]
    fn a_malformed_commit_object_is_an_error() {
        for (object, expected) in [
            ("tree 0\nauthor a <a@example.org> 1 +0000", "blank line"),
            (
                "tree 0\ncommitter c <c@example.org> 1 +0000\n\nm",
                "`author` header",
            ),
            (
                "tree 0\nauthor a <a@example.org> 1 +0000\n\nm",
                "`committer` header",
            ),
            (
                "tree 0\nauthor a 1 +0000\ncommitter c <c@example.org> 1\n\nm",
                "without an address",
            ),
        ] {
            let error = parse_commit(object.as_bytes()).expect_err("malformed");
            assert!(error.contains(expected), "{error}");
        }
    }
}
