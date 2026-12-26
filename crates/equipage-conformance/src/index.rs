//! `index.json` and its roots (decision record 0007, section 3, rule 1, and
//! lint rule 1 of section 6): every file of the roots with its SHA-384 and
//! its length, never itself.
//!
//! The roots are the runner's input: [`ROOT_DIRS`] and [`ROOT_FILES`]
//! under `conformance/`. Outside them sit only `index.json`, `README.md`
//! and the two trees that are no runner input, `gen/` and `records/`; any
//! other file of `conformance/` is red. A symbolic link, or a name outside
//! [`NAME`], is red: a link may point anywhere, and a name of that
//! alphabet travels unquoted through `openssl dgst -r`.
//!
//! Each SHA-384 comes from the pinned `openssl` executable, one `dgst` call
//! over many files (section 1, rule 2; section 4, rules 6 and 7): fixed
//! arguments, no shell, standard input closed, an environment that holds
//! only a scratch home, a scratch temporary directory and an empty OpenSSL
//! configuration. An `openssl` that cannot start, is not 3.5, exits
//! non-zero or prints a line it should not is an error, never a pass.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use regex::Regex;

use crate::report::{RULE_FORMAT, Violation};
use crate::value::Json;

/// The index, from `conformance/`.
pub const INDEX: &str = "index.json";
/// The directories of the index roots.
pub const ROOT_DIRS: [&str; 11] = [
    "format",
    "vectors",
    "scalars",
    "recipes",
    "segments",
    "payloads",
    "keys",
    "corpora",
    "hosts",
    "mutations",
    "wire",
];
/// The files of the index roots.
pub const ROOT_FILES: [&str; 2] = ["build.json", "reductions.json"];
/// What `conformance/` holds outside the roots: the index itself, the
/// runner contract, and the trees that are no runner input.
pub const OUTSIDE_FILES: [&str; 2] = [INDEX, "README.md"];
pub const OUTSIDE_DIRS: [&str; 2] = ["gen", "records"];
/// The alphabet of one name of a path of the roots.
pub const NAME: &str = "^[A-Za-z0-9_][A-Za-z0-9._-]*$";
/// The release of OpenSSL the digests come from.
pub const OPENSSL_RELEASE: &str = "OpenSSL 3.5.";
/// Files per `dgst` call.
const BATCH: usize = 256;

/// One file of the roots: its path from `conformance/` and its length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub path: String,
    pub len: u64,
}

/// One entry of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub sha384: String,
    pub len: u64,
}

/// Walks `conformance/`: the files of the roots, sorted by path, and the
/// findings of lint rule 1 about what lies outside them. `shown` is how a
/// finding names `conformance/`.
pub fn walk(dir: &Path, shown: &str) -> Result<(Vec<Found>, Vec<Violation>), String> {
    let name = Regex::new(NAME).map_err(|error| error.to_string())?;
    let mut found = Vec::new();
    let mut violations = Vec::new();
    for (entry_name, kind) in listed(dir)? {
        let path = format!("{shown}/{entry_name}");
        if kind == Kind::Link {
            violations.push(link(&path));
            continue;
        }
        let as_dir = kind == Kind::Dir;
        if (as_dir && OUTSIDE_DIRS.contains(&entry_name.as_str()))
            || (!as_dir && OUTSIDE_FILES.contains(&entry_name.as_str()))
        {
            continue;
        }
        let root = if as_dir {
            ROOT_DIRS.contains(&entry_name.as_str())
        } else {
            ROOT_FILES.contains(&entry_name.as_str())
        };
        if !root {
            violations.push(Violation::new(
                &path,
                RULE_FORMAT,
                "a file outside the index roots: it is no runner input and no file of the tree of record 0007, section 3",
            ));
            continue;
        }
        collect(
            dir,
            &entry_name,
            kind,
            &name,
            shown,
            &mut found,
            &mut violations,
        )?;
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    Ok((found, violations))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    File,
    Dir,
    Link,
    Other,
}

/// The entries of a directory with their kind, sorted by name. A name that
/// is not UTF-8 is an error naming the directory.
fn listed(dir: &Path) -> Result<Vec<(String, Kind)>, String> {
    let mut entries = Vec::new();
    let reading =
        fs::read_dir(dir).map_err(|error| format!("cannot list {}: {error}", dir.display()))?;
    for entry in reading {
        let entry = entry.map_err(|error| format!("cannot list {}: {error}", dir.display()))?;
        let name = entry.file_name().into_string().map_err(|name| {
            format!(
                "{}: a name that is not UTF-8: {}",
                dir.display(),
                name.to_string_lossy()
            )
        })?;
        let kind = entry.file_type().map_err(|error| {
            format!(
                "cannot read the type of {}: {error}",
                entry.path().display()
            )
        })?;
        let kind = if kind.is_symlink() {
            Kind::Link
        } else if kind.is_dir() {
            Kind::Dir
        } else if kind.is_file() {
            Kind::File
        } else {
            Kind::Other
        };
        entries.push((name, kind));
    }
    entries.sort();
    Ok(entries)
}

fn link(path: &str) -> Violation {
    Violation::new(
        path,
        RULE_FORMAT,
        "a symbolic link: the index holds bytes, and a link may point outside the roots",
    )
}

/// Collects the files at and under `relative`, a path from `dir`.
fn collect(
    dir: &Path,
    relative: &str,
    kind: Kind,
    name: &Regex,
    shown: &str,
    found: &mut Vec<Found>,
    violations: &mut Vec<Violation>,
) -> Result<(), String> {
    let path = format!("{shown}/{relative}");
    let last = relative.rsplit('/').next().unwrap_or(relative);
    if !name.is_match(last) {
        violations.push(Violation::new(
            &path,
            RULE_FORMAT,
            format!("a name outside the alphabet `{NAME}` of the index"),
        ));
        return Ok(());
    }
    match kind {
        Kind::Link => violations.push(link(&path)),
        Kind::Other => violations.push(Violation::new(
            &path,
            RULE_FORMAT,
            "neither a regular file nor a directory",
        )),
        Kind::File => {
            let full = dir.join(relative);
            let metadata = fs::metadata(&full)
                .map_err(|error| format!("cannot read {}: {error}", full.display()))?;
            found.push(Found {
                path: relative.to_string(),
                len: metadata.len(),
            });
        }
        Kind::Dir => {
            for (child, child_kind) in listed(&dir.join(relative))? {
                collect(
                    dir,
                    &format!("{relative}/{child}"),
                    child_kind,
                    name,
                    shown,
                    found,
                    violations,
                )?;
            }
        }
    }
    Ok(())
}

/// The seam to `openssl dgst`: the SHA-384 of each file, in order, and of
/// each assembled preimage, in order.
pub trait Digester {
    fn sha384(&mut self, dir: &Path, paths: &[String]) -> Result<Vec<String>, String>;
    /// The SHA-384 of each preimage of lint rule 8, in lowercase
    /// hexadecimal: the bytes a derivation assembles from its parts.
    fn sha384_of(&mut self, preimages: &[Vec<u8>]) -> Result<Vec<String>, String>;
}

/// The `openssl` the `PATH` names, run as section 4, rule 6 says.
pub struct OpenSsl {
    program: PathBuf,
    scratch: PathBuf,
    config: PathBuf,
    calls: usize,
}

/// What one run of `openssl` gave: its exit code (`None` when a signal
/// ended it), its standard output and its standard error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl OpenSsl {
    /// Finds `openssl` on the `PATH`, makes a fresh scratch directory with
    /// an empty configuration under the temporary directory, and checks
    /// that the release is 3.5.
    pub fn start() -> Result<OpenSsl, String> {
        let path = std::env::var_os("PATH").ok_or("PATH is not set: openssl cannot be found")?;
        let program = std::env::split_paths(&path)
            .map(|dir| dir.join("openssl"))
            .find(|candidate| candidate.is_file())
            .ok_or("openssl is not on the PATH: run through devbox, which pins it")?;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos();
        let scratch = std::env::temp_dir().join(format!(
            "equipage-conformance-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir(&scratch)
            .map_err(|error| format!("cannot create the scratch {}: {error}", scratch.display()))?;
        let config = scratch.join("empty.cnf");
        fs::write(&config, b"")
            .map_err(|error| format!("cannot write {}: {error}", config.display()))?;
        let mut openssl = OpenSsl {
            program,
            scratch,
            config,
            calls: 0,
        };
        let version = openssl.run(Path::new("/"), &["version".into()])?;
        let one_line = version
            .strip_suffix('\n')
            .is_some_and(|line| !line.contains('\n'));
        if !one_line || !version.starts_with(OPENSSL_RELEASE) {
            return Err(format!(
                "`openssl version` says `{}`: the digests of lot 1 come from {OPENSSL_RELEASE}x",
                version.trim()
            ));
        }
        Ok(openssl)
    }

    /// The scratch directory of this run: its home and its temporary
    /// directory. A caller that writes in it removes what it wrote.
    pub fn scratch(&self) -> &Path {
        &self.scratch
    }

    /// How many times `openssl` was started.
    pub fn calls(&self) -> usize {
        self.calls
    }

    /// Runs `openssl` with `args` in `dir`, isolated, and returns what it
    /// gave, whatever its exit code: the caller judges the outcome. An
    /// `openssl` that cannot start is an error.
    pub fn ran(&mut self, dir: &Path, args: &[OsString]) -> Result<Ran, String> {
        self.calls += 1;
        let output = Command::new(&self.program)
            .args(args)
            .current_dir(dir)
            .env_clear()
            .env("HOME", &self.scratch)
            .env("TMPDIR", &self.scratch)
            .env("OPENSSL_CONF", &self.config)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("cannot start {}: {error}", self.program.display()))?;
        Ok(Ran {
            code: output.status.code(),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }

    /// Runs `openssl` with `args` in `dir`, isolated, and returns its
    /// standard output. A non-zero exit is an error with what it said, and
    /// so is a zero exit with anything on standard error: the measured
    /// success of `version` and `dgst` writes nothing there.
    fn run(&mut self, dir: &Path, args: &[OsString]) -> Result<String, String> {
        let output = self.ran(dir, args)?;
        let shown = args
            .iter()
            .take(4)
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(" ");
        if output.code != Some(0) {
            return Err(format!(
                "`openssl {shown} …` failed ({}): {}",
                output
                    .code
                    .map_or("ended by a signal".to_string(), |code| format!(
                        "exit {code}"
                    )),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        if !output.stderr.is_empty() {
            return Err(format!(
                "`openssl {shown} …` exited 0 and wrote on its standard error, an outcome outside the measured success: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        String::from_utf8(output.stdout)
            .map_err(|_| format!("`openssl {shown} …` printed bytes that are not UTF-8"))
    }
}

impl Drop for OpenSsl {
    /// Removes the two things `start` created, by their exact paths.
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.config);
        let _ = fs::remove_dir(&self.scratch);
    }
}

impl Digester for OpenSsl {
    fn sha384(&mut self, dir: &Path, paths: &[String]) -> Result<Vec<String>, String> {
        let mut digests = Vec::with_capacity(paths.len());
        for batch in paths.chunks(BATCH) {
            let mut args: Vec<OsString> = ["dgst", "-sha384", "-r", "--"]
                .iter()
                .map(OsString::from)
                .collect();
            args.extend(batch.iter().map(OsString::from));
            let output = self.run(dir, &args)?;
            digests.extend(parse_dgst(&output, batch)?);
        }
        Ok(digests)
    }

    /// Writes each preimage to a file of its own in the scratch, since
    /// `openssl` starts with its standard input closed, hashes them with
    /// the same `dgst` call as files, and removes each by its exact path.
    fn sha384_of(&mut self, preimages: &[Vec<u8>]) -> Result<Vec<String>, String> {
        let names: Vec<String> = (0..preimages.len())
            .map(|position| format!("preimage-{position}"))
            .collect();
        let mut written = Vec::new();
        let mut result = Ok(());
        for (name, bytes) in names.iter().zip(preimages) {
            let path = self.scratch.join(name);
            match fs::write(&path, bytes) {
                Ok(()) => written.push(path),
                Err(error) => {
                    result = Err(format!("cannot write {}: {error}", path.display()));
                    break;
                }
            }
        }
        let scratch = self.scratch.clone();
        let digests = result.and_then(|()| self.sha384(&scratch, &names));
        for path in written {
            let _ = fs::remove_file(path);
        }
        digests
    }
}

/// Reads the output of `openssl dgst -sha384 -r` over `paths`: one line
/// `<96 lowercase hex> *<path>` per file, in order, nothing else.
pub fn parse_dgst(output: &str, paths: &[String]) -> Result<Vec<String>, String> {
    let lines: Vec<&str> = output.lines().collect();
    if lines.len() != paths.len() {
        return Err(format!(
            "openssl dgst printed {} line(s) for {} file(s)",
            lines.len(),
            paths.len()
        ));
    }
    let mut digests = Vec::new();
    for (line, path) in lines.iter().zip(paths) {
        let digest = line
            .strip_suffix(path.as_str())
            .and_then(|rest| rest.strip_suffix(" *"))
            .filter(|hex| {
                hex.len() == 96
                    && hex
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            })
            .ok_or_else(|| format!("openssl dgst printed `{line}` for `{path}`"))?;
        digests.push(digest.to_string());
    }
    Ok(digests)
}

/// The entries the roots give: each file of `found` with its digest.
pub fn entries(
    dir: &Path,
    found: &[Found],
    digester: &mut dyn Digester,
) -> Result<Vec<Entry>, String> {
    let paths: Vec<String> = found.iter().map(|file| file.path.clone()).collect();
    let digests = if paths.is_empty() {
        Vec::new()
    } else {
        digester.sha384(dir, &paths)?
    };
    Ok(found
        .iter()
        .zip(digests)
        .map(|(file, sha384)| Entry {
            path: file.path.clone(),
            sha384,
            len: file.len,
        })
        .collect())
}

/// The text of `index.json` for `entries`, one file per line. The paths
/// are of the alphabet [`NAME`] and need no escape.
pub fn text(entries: &[Entry]) -> String {
    let mut out = String::from("{\n  \"index_format\": 1,\n  \"files\": [");
    for (position, entry) in entries.iter().enumerate() {
        out.push_str(if position == 0 { "\n" } else { ",\n" });
        out.push_str(&format!(
            "    {{ \"path\": \"{}\", \"sha384\": \"{}\", \"len\": {} }}",
            entry.path, entry.sha384, entry.len
        ));
    }
    if !entries.is_empty() {
        out.push_str("\n  ");
    }
    out.push_str("]\n}\n");
    out
}

/// The entries `index.json` lists, as read; the shape is judged by its
/// schema, so an entry this cannot read is reported and skipped.
pub fn listed_entries(index: &Json, shown: &str) -> (Vec<Entry>, Vec<Violation>) {
    let mut entries = Vec::new();
    let mut violations = Vec::new();
    let path = format!("{shown}/{INDEX}");
    let Some(files) = index.get("files").and_then(Json::as_array) else {
        violations.push(Violation::new(
            &path,
            RULE_FORMAT,
            "the index has no array `files`",
        ));
        return (entries, violations);
    };
    for (position, file) in files.iter().enumerate() {
        let read = (
            file.get("path").and_then(Json::as_str),
            file.get("sha384").and_then(Json::as_str),
            file.get("len")
                .and_then(Json::as_integer)
                .and_then(|len| u64::try_from(len).ok()),
        );
        match read {
            (Some(file_path), Some(sha384), Some(len)) => entries.push(Entry {
                path: file_path.to_string(),
                sha384: sha384.to_string(),
                len,
            }),
            _ => violations.push(Violation::new(
                &path,
                RULE_FORMAT,
                format!("/files/{position}: an entry without a path, a digest and a length"),
            )),
        }
    }
    (entries, violations)
}

/// Lint rule 1, the index part: the index matches its roots both ways,
/// digest and length, and lists each file once, in order.
pub fn compare(listed: &[Entry], measured: &[Entry], shown: &str) -> Vec<Violation> {
    let path = format!("{shown}/{INDEX}");
    let mut violations = Vec::new();
    for pair in listed.windows(2) {
        if pair[0].path >= pair[1].path {
            violations.push(Violation::new(
                &path,
                RULE_FORMAT,
                format!(
                    "`{}` comes after `{}`: the index lists each file once, sorted by path",
                    pair[1].path, pair[0].path
                ),
            ));
        }
    }
    let by_path: BTreeMap<&str, &Entry> = listed
        .iter()
        .map(|entry| (entry.path.as_str(), entry))
        .collect();
    let on_disk: BTreeMap<&str, &Entry> = measured
        .iter()
        .map(|entry| (entry.path.as_str(), entry))
        .collect();
    for (file, measure) in &on_disk {
        match by_path.get(file) {
            None => violations.push(Violation::new(
                format!("{shown}/{file}"),
                RULE_FORMAT,
                "a file of the roots the index does not name: run `task conformance:index`",
            )),
            Some(entry) => {
                if entry.len != measure.len {
                    violations.push(Violation::new(
                        format!("{shown}/{file}"),
                        RULE_FORMAT,
                        format!(
                            "its length is {}, the index says {}",
                            measure.len, entry.len
                        ),
                    ));
                }
                if entry.sha384 != measure.sha384 {
                    violations.push(Violation::new(
                        format!("{shown}/{file}"),
                        RULE_FORMAT,
                        format!(
                            "its SHA-384 is {}, the index says {}",
                            measure.sha384, entry.sha384
                        ),
                    ));
                }
            }
        }
    }
    for file in by_path.keys() {
        if !on_disk.contains_key(file) {
            violations.push(Violation::new(
                &path,
                RULE_FORMAT,
                format!("names `{file}`, which is no file of the roots"),
            ));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str, sha: char, len: u64) -> Entry {
        Entry {
            path: path.to_string(),
            sha384: sha.to_string().repeat(96),
            len,
        }
    }

    #[test]
    fn dgst_output_is_read_line_by_line_and_nothing_else() {
        let hex = "a".repeat(96);
        let paths = vec!["format/x.json".to_string(), "build.json".to_string()];
        let output = format!("{hex} *format/x.json\n{hex} *build.json\n");
        assert_eq!(
            parse_dgst(&output, &paths),
            Ok(vec![hex.clone(), hex.clone()])
        );
        for bad in [
            format!("{hex} *format/x.json\n"),
            format!("{hex} *build.json\n{hex} *format/x.json\n"),
            format!("{hex} *format/y.json\n{hex} *build.json\n"),
            format!("{} *format/x.json\n{hex} *build.json\n", "A".repeat(96)),
            format!("{} *format/x.json\n{hex} *build.json\n", "a".repeat(95)),
            format!("{hex}  format/x.json\n{hex} *build.json\n"),
        ] {
            assert!(parse_dgst(&bad, &paths).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_index_text_is_one_file_per_line() {
        assert_eq!(text(&[]), "{\n  \"index_format\": 1,\n  \"files\": []\n}\n");
        let written = text(&[entry("a.json", 'b', 3), entry("c/d.json", 'e', 0)]);
        assert_eq!(
            written,
            format!(
                "{{\n  \"index_format\": 1,\n  \"files\": [\n    {{ \"path\": \"a.json\", \"sha384\": \"{}\", \"len\": 3 }},\n    {{ \"path\": \"c/d.json\", \"sha384\": \"{}\", \"len\": 0 }}\n  ]\n}}\n",
                "b".repeat(96),
                "e".repeat(96)
            )
        );
    }

    #[test]
    fn the_index_is_compared_both_ways_digest_and_length() {
        let measured = [entry("a.json", 'b', 3), entry("c.json", 'e', 1)];
        assert_eq!(compare(&measured, &measured, "conformance"), Vec::new());
        let rules = |listed: &[Entry]| -> Vec<String> {
            compare(listed, &measured, "conformance")
                .into_iter()
                .map(|violation| format!("{}: {}", violation.path, violation.detail))
                .collect()
        };
        assert_eq!(
            rules(&[entry("a.json", 'b', 3)]),
            [
                "conformance/c.json: a file of the roots the index does not name: run `task conformance:index`"
            ]
        );
        assert_eq!(
            rules(&[
                entry("a.json", 'b', 3),
                entry("c.json", 'e', 1),
                entry("z.json", 'e', 1)
            ]),
            ["conformance/index.json: names `z.json`, which is no file of the roots"]
        );
        assert_eq!(
            rules(&[entry("a.json", 'b', 4), entry("c.json", 'f', 1)]),
            [
                "conformance/a.json: its length is 3, the index says 4".to_string(),
                format!(
                    "conformance/c.json: its SHA-384 is {}, the index says {}",
                    "e".repeat(96),
                    "f".repeat(96)
                ),
            ]
        );
        assert_eq!(
            rules(&[entry("c.json", 'e', 1), entry("a.json", 'b', 3)]),
            [
                "conformance/index.json: `a.json` comes after `c.json`: the index lists each file once, sorted by path"
            ]
        );
    }
}
