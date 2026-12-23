//! The `deps` guard: the dependency set of each crate of lot 1,
//! `equipage-contract` and `equipage-conformance`, is the one its own
//! `deps.allow` records, measured by `cargo` at every run (decision record
//! 0007, section 1, rules 3 to 8). Every rule below holds for both crates
//! unless it names one.
//!
//! - **D1** a package the listings measure in a context, and for a target,
//!   that `deps.allow` does not list.
//! - **D2** a line of `deps.allow` the listings do not measure.
//! - **D3** a licence that differs from the one listed.
//! - **D4** features that differ from the ones listed.
//! - **D5** a licence outside the closed list `MIT`, `Apache-2.0`,
//!   `Unicode-3.0`, `Unlicense`, as `AND`, `OR` and parentheses combine them.
//! - **D6** a line that still holds a path after normalisation, or a source
//!   other than crates.io.
//! - **D7** in the contract crate, a feature or a `[features]` table (read
//!   from the manifest text too, since `cargo metadata` shows no empty
//!   table), a build script, a development dependency, or a direct
//!   dependency other than `serde` declared as record 0007 says: no default
//!   features, exactly `derive` and `alloc`, on every target.
//! - **D8** `equipage-conformance` in the contract crate's graph.
//! - **D9** one name measured twice in one context, under two versions,
//!   sources, licences or feature sets: `deps.allow` keys a line by name.
//! - **D10** in the conformance crate, a direct dependency, of any kind,
//!   outside the five of record 0007, section 1 (`equipage-contract`,
//!   `serde`, `serde_json`, `base64`, `regex`), one of them missing or
//!   declared twice. A direct dependency on a package the graph already
//!   holds changes no line of the listings: only the manifest shows it. The
//!   features of these five are measured by D4, not fixed here: the record
//!   fixes the exact declaration of the contract crate's one dependency
//!   alone (D7).
//!
//! The threat it answers is an honest contributor's mistake. A deliberate
//! bypass in a public, reviewed pull request is caught by review: the guard
//! does not claim to stop it.
//!
//! The listings are those of rule 3: per target `A(T)`, then `A(all)` and
//! `B` over every platform. `linked` for `T` is every line of `A(T)` neither
//! marked `(proc-macro)` nor under such a line, read from the depth column;
//! `build` is every line of `A(all)` at or under a procedural macro, plus
//! every package of `B` that `A(all)` does not hold. The crate itself, the
//! line at depth 0, is no dependency: only its licence is judged. In the
//! listings of the conformance crate, `equipage-contract` is a dependency
//! as any other, a package of the workspace its `deps.allow` names.
//!
//! Normalisation (rule 6) replaces the parenthesised path of a package that
//! lies inside the workspace by `(workspace)`. A package of the workspace
//! therefore passes as any other once `deps.allow` names it: the file has no
//! column for a source, and a path package inside the workspace is what the
//! miniatures of the tests are made of.
//!
//! `cargo` that cannot start, exits non-zero, or prints an empty or
//! unreadable listing is an error (exit 2), never a pass. Only [`Cargo`]
//! starts `cargo`; every rule is a pure function over what it printed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::json;
use crate::tree::{Violation, one_line};

/// The crate whose set is a contract of record 0001, section 6.
pub const CRATE: &str = "equipage-contract";
/// Its manifest, from the workspace root.
pub const MANIFEST: &str = "crates/equipage-contract/Cargo.toml";
/// Its allowed set, from the workspace root.
pub const ALLOW_PATH: &str = "crates/equipage-contract/deps.allow";
/// Where `--write-listings` writes the normalised listings.
pub const LISTINGS_DIR: &str = "crates/equipage-contract/listings";
/// The targets of rule 3: the CI runner, then the two phone targets.
pub const TARGETS: [&str; 3] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-linux-android",
    "aarch64-apple-ios",
];
/// The closed list of licences of rule 8.
pub const LICENCES: [&str; 4] = ["MIT", "Apache-2.0", "Unicode-3.0", "Unlicense"];
/// The crate that never enters an application's graph.
pub const CONFORMANCE: &str = "equipage-conformance";
/// The direct dependencies of the conformance crate, record 0007, section
/// 1, the table: exactly these, each once.
pub const CONFORMANCE_DIRECT: [&str; 5] = [
    "equipage-contract",
    "serde",
    "serde_json",
    "base64",
    "regex",
];

/// Which rules of its own a crate answers besides those every crate
/// answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// D7 and D8.
    Contract,
    /// D10.
    Conformance,
}

/// One crate the guard measures, its files named from the workspace root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subject {
    pub name: &'static str,
    pub manifest: &'static str,
    pub allow: &'static str,
    pub listings_dir: &'static str,
    pub role: Role,
}

/// The contract crate.
pub const CONTRACT_SUBJECT: Subject = Subject {
    name: CRATE,
    manifest: MANIFEST,
    allow: ALLOW_PATH,
    listings_dir: LISTINGS_DIR,
    role: Role::Contract,
};

/// The conformance crate.
pub const CONFORMANCE_SUBJECT: Subject = Subject {
    name: CONFORMANCE,
    manifest: "crates/equipage-conformance/Cargo.toml",
    allow: "crates/equipage-conformance/deps.allow",
    listings_dir: "crates/equipage-conformance/listings",
    role: Role::Conformance,
};

/// Every crate the gate measures, in the order they are judged. A crate of
/// this list that the workspace does not hold is an error, never a pass.
pub const SUBJECTS: [Subject; 2] = [CONTRACT_SUBJECT, CONFORMANCE_SUBJECT];
/// The format string of rule 3.
pub const FORMAT: &str = "|{p}|{l}|{f}";

pub const RULE_UNLISTED: &str = "D1";
pub const RULE_UNMEASURED: &str = "D2";
pub const RULE_LICENCE: &str = "D3";
pub const RULE_FEATURES: &str = "D4";
pub const RULE_CLOSED_LICENCE: &str = "D5";
pub const RULE_SOURCE: &str = "D6";
pub const RULE_CRATE_MANIFEST: &str = "D7";
pub const RULE_CONFORMANCE: &str = "D8";
pub const RULE_AMBIGUOUS: &str = "D9";
pub const RULE_CONFORMANCE_DIRECT: &str = "D10";

const MACRO_MARK: &str = " (proc-macro)";
const WORKSPACE_MARK: &str = "(workspace)";

/// The context of a package: linked into a target, or compiled on the build
/// machine only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Context {
    Linked,
    Build,
}

impl Context {
    fn word(self) -> &'static str {
        match self {
            Context::Linked => "linked",
            Context::Build => "build",
        }
    }
}

/// One listing of rule 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listing {
    /// The file name it is written under, without extension: `A-<target>`,
    /// `A-all` or `B`.
    pub name: &'static str,
    pub target: &'static str,
    pub edges: &'static str,
}

/// The five listings, in the order they run.
pub const LISTINGS: [Listing; 5] = [
    Listing {
        name: "A-x86_64-unknown-linux-gnu",
        target: TARGETS[0],
        edges: "normal",
    },
    Listing {
        name: "A-aarch64-linux-android",
        target: TARGETS[1],
        edges: "normal",
    },
    Listing {
        name: "A-aarch64-apple-ios",
        target: TARGETS[2],
        edges: "normal",
    },
    Listing {
        name: "A-all",
        target: "all",
        edges: "normal",
    },
    Listing {
        name: "B",
        target: "all",
        edges: "no-dev",
    },
];

impl Listing {
    /// The arguments of `cargo` for this listing of `krate`, exactly those
    /// of rule 3.
    pub fn args(&self, krate: &str) -> Vec<String> {
        [
            "tree",
            "--locked",
            "-p",
            krate,
            "--target",
            self.target,
            "-e",
            self.edges,
            "--no-dedupe",
            "--prefix",
            "depth",
            "-f",
            FORMAT,
        ]
        .map(str::to_string)
        .to_vec()
    }
}

/// The arguments of the one `cargo metadata` the guard runs: the workspace
/// root and the manifest facts of each crate it measures.
pub fn metadata_args() -> Vec<String> {
    ["metadata", "--format-version", "1", "--locked", "--no-deps"]
        .map(str::to_string)
        .to_vec()
}

/// What one run of `cargo` gave back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// The seam to `cargo`: one run for one list of arguments.
pub trait Cargo {
    /// An error is a `cargo` that could not start; one that ran and failed
    /// is an [`Output`] with its code.
    fn run(&mut self, args: &[String]) -> Result<Output, String>;
}

/// The `cargo` found on the `PATH`, run in `dir` with the caller's
/// environment.
pub struct RealCargo {
    pub dir: PathBuf,
}

impl Cargo for RealCargo {
    fn run(&mut self, args: &[String]) -> Result<Output, String> {
        let output = Command::new("cargo")
            .args(args)
            .current_dir(&self.dir)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("cannot start cargo: {error}"))?;
        Ok(Output {
            code: output.status.code(),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }
}

/// Runs `cargo` and returns its standard output, or an error that says what
/// was asked and what `cargo` said.
fn call(cargo: &mut dyn Cargo, args: &[String]) -> Result<String, String> {
    let output = cargo.run(args)?;
    let asked = format!("cargo {}", args.join(" "));
    if output.code != Some(0) {
        let code = output
            .code
            .map_or_else(|| "ended by a signal".to_string(), |c| format!("exit {c}"));
        let said = String::from_utf8_lossy(&output.stderr);
        let said = match said.trim() {
            "" => "nothing on standard error".to_string(),
            text => text.to_string(),
        };
        return Err(format!("`{asked}` failed ({code}): {said}"));
    }
    String::from_utf8(output.stdout)
        .map_err(|_| format!("`{asked}` printed bytes that are not UTF-8"))
}

/// Where a package comes from, as `{p}` prints it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// No parentheses: crates.io.
    Registry,
    /// A path inside the workspace, normalised to `(workspace)`.
    Workspace,
    /// Anything else, as printed: a path outside the workspace, a git
    /// repository, another registry.
    Other(String),
}

/// One line of a listing, read and normalised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub depth: usize,
    pub name: String,
    pub version: String,
    pub proc_macro: bool,
    pub source: Source,
    pub licence: String,
    pub features: BTreeSet<String>,
    /// The line as it is compared and committed.
    pub normalised: String,
}

/// Reads one line `<depth>|{p}|{l}|{f}`. The package text sits between the
/// first bar and the two last ones, so a path that holds a bar is read
/// whole. `root` is the workspace root, as `cargo metadata` names it.
pub fn parse_line(raw: &str, root: &str) -> Result<Line, String> {
    let (depth_text, rest) = raw
        .split_once('|')
        .ok_or_else(|| format!("no `|` after the depth: `{}`", one_line(raw)))?;
    if depth_text.is_empty() || !depth_text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("the depth is not a number: `{}`", one_line(raw)));
    }
    let depth: usize = depth_text
        .parse()
        .map_err(|_| format!("the depth is out of range: `{}`", one_line(raw)))?;
    let mut tail = rest.rsplitn(3, '|');
    let (Some(features_text), Some(licence), Some(package)) =
        (tail.next(), tail.next(), tail.next())
    else {
        return Err(format!("fewer than four fields: `{}`", one_line(raw)));
    };
    let (name, after_name) = package
        .split_once(" v")
        .ok_or_else(|| format!("no version in `{}`", one_line(package)))?;
    if name.is_empty() || name.contains(' ') {
        return Err(format!("no package name in `{}`", one_line(package)));
    }
    let (version, mut marks) = match after_name.find(' ') {
        Some(space) => after_name.split_at(space),
        None => (after_name, ""),
    };
    if version.is_empty() {
        return Err(format!("an empty version in `{}`", one_line(package)));
    }
    let proc_macro = match marks.strip_prefix(MACRO_MARK) {
        Some(after) => {
            marks = after;
            true
        }
        None => false,
    };
    let source = if marks.is_empty() {
        Source::Registry
    } else {
        let inner = marks
            .strip_prefix(" (")
            .and_then(|text| text.strip_suffix(')'))
            .ok_or_else(|| format!("an unreadable source in `{}`", one_line(package)))?;
        let inside = inner == root
            || inner
                .strip_prefix(root)
                .is_some_and(|below| below.starts_with('/'));
        if inside {
            Source::Workspace
        } else {
            Source::Other(inner.to_string())
        }
    };
    let mut features = BTreeSet::new();
    if !features_text.is_empty() {
        for feature in features_text.split(',') {
            if feature.is_empty() || !features.insert(feature.to_string()) {
                return Err(format!(
                    "an empty or repeated feature in `{}`",
                    one_line(raw)
                ));
            }
        }
    }
    let mark = if proc_macro { MACRO_MARK } else { "" };
    let shown = match &source {
        Source::Registry => String::new(),
        Source::Workspace => format!(" {WORKSPACE_MARK}"),
        Source::Other(text) => format!(" ({text})"),
    };
    let normalised = format!("{depth}|{name} v{version}{mark}{shown}|{licence}|{features_text}");
    Ok(Line {
        depth,
        name: name.to_string(),
        version: version.to_string(),
        proc_macro,
        source,
        licence: licence.to_string(),
        features,
        normalised,
    })
}

/// Reads a whole listing of `krate`. It must start with that crate at depth
/// 0, a path of the workspace, hold it once, and never jump more than one
/// level down. An empty listing is an error: it would judge nothing.
pub fn parse_listing(text: &str, root: &str, krate: &str) -> Result<Vec<Line>, String> {
    let lines: Vec<Line> = text
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| parse_line(line, root))
        .collect::<Result<_, _>>()?;
    let Some(first) = lines.first() else {
        return Err("the listing is empty: nothing would be judged".to_string());
    };
    if first.depth != 0 || first.name != krate || first.source != Source::Workspace {
        return Err(format!(
            "the listing does not start with {krate} of the workspace at depth 0: `{}`",
            first.normalised
        ));
    }
    for pair in lines.windows(2) {
        let (before, line) = (&pair[0], &pair[1]);
        if line.depth == 0 || line.depth > before.depth + 1 {
            return Err(format!(
                "a depth that does not follow the line before: `{}` after `{}`",
                line.normalised, before.normalised
            ));
        }
    }
    Ok(lines)
}

/// The text of a normalised listing, as committed.
pub fn normalised_text(lines: &[Line]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(&line.normalised);
        text.push('\n');
    }
    text
}

/// Splits the dependency lines of a listing (depth 0 apart) into those
/// outside every procedural macro and those at or under one.
pub fn split_by_macro(lines: &[Line]) -> (Vec<&Line>, Vec<&Line>) {
    let (mut outside, mut under) = (Vec::new(), Vec::new());
    let mut macro_at: Option<usize> = None;
    for line in lines.iter().filter(|line| line.depth > 0) {
        if macro_at.is_some_and(|depth| line.depth <= depth) {
            macro_at = None;
        }
        if macro_at.is_none() && line.proc_macro {
            macro_at = Some(line.depth);
        }
        if macro_at.is_some() {
            under.push(line);
        } else {
            outside.push(line);
        }
    }
    (outside, under)
}

/// A package as a violation names it: name, version, and its source when
/// it is not crates.io.
fn shown(line: &Line) -> String {
    match &line.source {
        Source::Registry => format!("{} v{}", line.name, line.version),
        Source::Workspace => format!("{} v{} {WORKSPACE_MARK}", line.name, line.version),
        Source::Other(source) => format!("{} v{} ({})", line.name, line.version, one_line(source)),
    }
}

/// The identity of a package across listings.
fn identity(line: &Line) -> (&str, &str, &Source) {
    (&line.name, &line.version, &line.source)
}

/// A measured package in one context, for one target (`None` for `build`,
/// which is taken over every platform).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub name: String,
    pub context: Context,
    pub target: Option<&'static str>,
}

impl Key {
    fn describe(&self) -> String {
        match self.target {
            Some(target) => format!("`{}` {} on {target}", self.name, self.context.word()),
            None => format!("`{}` {} on all platforms", self.name, self.context.word()),
        }
    }
}

/// What the listings say of one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measured {
    pub licence: String,
    pub features: BTreeSet<String>,
}

/// The partition of rule 3, from the five parsed listings in the order of
/// [`LISTINGS`]. A name met twice in one context with two different lines
/// is a D9 violation of the file `allow` and keeps its first measure.
pub fn partition(
    listings: &[Vec<Line>; 5],
    allow: &'static str,
    violations: &mut Vec<Violation>,
) -> BTreeMap<Key, Measured> {
    let mut measured: BTreeMap<Key, (Measured, String)> = BTreeMap::new();
    // The first package met under each name and context, and the target it
    // was met for: one line of `deps.allow` names one package on every
    // target it lists.
    let mut identities: BTreeMap<(String, Context), (String, Option<&'static str>)> =
        BTreeMap::new();
    let mut reported: BTreeSet<String> = BTreeSet::new();
    let mut add = |key: Key, line: &Line, violations: &mut Vec<Violation>| {
        let this = Measured {
            licence: line.licence.clone(),
            features: line.features.clone(),
        };
        let shown = shown(line);
        let named = (key.name.clone(), key.context);
        match identities.get(&named) {
            None => {
                identities.insert(named, (shown.clone(), key.target));
            }
            Some((first_shown, first_target)) => {
                if *first_shown != shown && *first_target != key.target {
                    let detail = format!(
                        "`{}` {} is measured as `{}` on {} and as `{}` on {}: one line names one package",
                        key.name,
                        key.context.word(),
                        first_shown,
                        first_target.unwrap_or("all platforms"),
                        shown,
                        key.target.unwrap_or("all platforms"),
                    );
                    if reported.insert(detail.clone()) {
                        violations.push(Violation::new(allow, None, RULE_AMBIGUOUS, detail));
                    }
                }
            }
        }
        match measured.get(&key) {
            None => {
                measured.insert(key, (this, shown));
            }
            Some((first, first_shown)) => {
                if *first != this || *first_shown != shown {
                    violations.push(Violation::new(
                        allow,
                        None,
                        RULE_AMBIGUOUS,
                        format!(
                            "{} is measured twice, as `{}` and as `{}`",
                            key.describe(),
                            first_shown,
                            shown
                        ),
                    ));
                }
            }
        }
    };
    for (index, target) in TARGETS.iter().enumerate() {
        let (outside, _) = split_by_macro(&listings[index]);
        for line in outside {
            let key = Key {
                name: line.name.clone(),
                context: Context::Linked,
                target: Some(target),
            };
            add(key, line, violations);
        }
    }
    let (_, under) = split_by_macro(&listings[3]);
    let in_all: BTreeSet<_> = listings[3].iter().map(identity).collect();
    let through_build = listings[4]
        .iter()
        .filter(|line| line.depth > 0 && !in_all.contains(&identity(line)));
    for line in under.into_iter().chain(through_build) {
        let key = Key {
            name: line.name.clone(),
            context: Context::Build,
            target: None,
        };
        add(key, line, violations);
    }
    measured
        .into_iter()
        .map(|(key, (measure, _))| (key, measure))
        .collect()
}

/// One line of `deps.allow`, expanded to one entry per target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allowed {
    pub line: usize,
    pub licence: String,
    pub features: BTreeSet<String>,
}

/// Reads `deps.allow`: one line per package and context,
/// `name|licence|context|targets|features`; `targets` is a comma-separated
/// list of the targets of rule 3 for `linked`, and `all` for `build`;
/// `features` is a comma-separated list, empty for none. A blank line or a
/// line starting with `#` is no entry. A line that does not read is an
/// error naming its number: the guard does not guess what it meant. `path`
/// is the file's name from the workspace root, as errors name it.
pub fn parse_allow(text: &str, path: &str) -> Result<BTreeMap<Key, Allowed>, String> {
    let mut allowed = BTreeMap::new();
    let mut lines_of: BTreeMap<(String, Context), usize> = BTreeMap::new();
    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        if raw.trim().is_empty() || raw.starts_with('#') {
            continue;
        }
        let fail = |what: &str| format!("{path}:{number}: {what}: `{}`", one_line(raw));
        let fields: Vec<&str> = raw.split('|').collect();
        let [name, licence, context, targets, features] = fields[..] else {
            return Err(fail("five fields separated by `|` expected"));
        };
        let plain = |text: &str| {
            !text.is_empty()
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        };
        if !plain(name) {
            return Err(fail(
                "a package name of letters, digits, `-` and `_` expected",
            ));
        }
        if licence.trim().is_empty() || licence.trim() != licence {
            return Err(fail("a licence without surrounding blanks expected"));
        }
        let context = match context {
            "linked" => Context::Linked,
            "build" => Context::Build,
            _ => return Err(fail("the context is `linked` or `build`")),
        };
        let targets: Vec<Option<&'static str>> = match context {
            Context::Build if targets == "all" => vec![None],
            Context::Build => return Err(fail("a `build` line names the targets `all`")),
            Context::Linked => {
                let mut seen = Vec::new();
                for target in targets.split(',') {
                    let known = TARGETS
                        .iter()
                        .find(|known| **known == target)
                        .ok_or_else(|| fail("a `linked` line names targets of rule 3 only"))?;
                    if seen.contains(&Some(*known)) {
                        return Err(fail("a target named twice"));
                    }
                    seen.push(Some(*known));
                }
                seen
            }
        };
        let mut feature_set = BTreeSet::new();
        if !features.is_empty() {
            for feature in features.split(',') {
                if !plain(feature) || !feature_set.insert(feature.to_string()) {
                    return Err(fail("an empty, malformed or repeated feature"));
                }
            }
        }
        // One line per package and context (record 0007, section 1): a
        // second line would let one package carry other features on some
        // targets. The file is then malformed, not judged: it says nothing
        // the measure can be compared with.
        if let Some(before) = lines_of.insert((name.to_string(), context), number) {
            return Err(fail(&format!(
                "`{name}` {} is already listed on line {before}: one line per package and context",
                context.word()
            )));
        }
        for target in targets {
            let key = Key {
                name: name.to_string(),
                context,
                target,
            };
            let entry = Allowed {
                line: number,
                licence: licence.to_string(),
                features: feature_set.clone(),
            };
            if let Some(before) = allowed.insert(key.clone(), entry) {
                return Err(fail(&format!(
                    "{} is already listed on line {}",
                    key.describe(),
                    before.line
                )));
            }
        }
    }
    Ok(allowed)
}

/// True when a licence expression uses only the closed list, joined by
/// `AND` and `OR`, grouped by balanced parentheses.
pub fn licence_is_allowed(expression: &str) -> bool {
    let spaced = expression.replace('(', " ( ").replace(')', " ) ");
    let tokens: Vec<&str> = spaced.split_whitespace().collect();
    let mut at = 0;
    expression_reads(&tokens, &mut at, 0) && at == tokens.len()
}

/// `operand (("AND" | "OR") operand)*`, an operand being a licence of the
/// closed list or a parenthesised expression.
fn expression_reads(tokens: &[&str], at: &mut usize, depth: usize) -> bool {
    if depth > 16 {
        return false;
    }
    loop {
        match tokens.get(*at) {
            Some(&"(") => {
                *at += 1;
                if !expression_reads(tokens, at, depth + 1) || tokens.get(*at) != Some(&")") {
                    return false;
                }
                *at += 1;
            }
            Some(licence) if LICENCES.contains(licence) => *at += 1,
            _ => return false,
        }
        match tokens.get(*at) {
            Some(&"AND" | &"OR") => *at += 1,
            _ => return true,
        }
    }
}

/// Compares the measure with `deps.allow`, the file `allow`, in both
/// directions, licence and features included.
pub fn compare(
    measured: &BTreeMap<Key, Measured>,
    allowed: &BTreeMap<Key, Allowed>,
    allow: &'static str,
) -> Vec<Violation> {
    let mut violations = Vec::new();
    for (key, measure) in measured {
        let Some(entry) = allowed.get(key) else {
            violations.push(Violation::new(
                allow,
                None,
                RULE_UNLISTED,
                format!(
                    "{} is measured and not listed (licence `{}`, features `{}`)",
                    key.describe(),
                    measure.licence,
                    join(&measure.features)
                ),
            ));
            continue;
        };
        if entry.licence != measure.licence {
            violations.push(Violation::new(
                allow,
                Some(entry.line),
                RULE_LICENCE,
                format!(
                    "{}: the licence measured is `{}`, the line lists `{}`",
                    key.describe(),
                    measure.licence,
                    entry.licence
                ),
            ));
        }
        if entry.features != measure.features {
            violations.push(Violation::new(
                allow,
                Some(entry.line),
                RULE_FEATURES,
                format!(
                    "{}: the features measured are `{}`, the line lists `{}`",
                    key.describe(),
                    join(&measure.features),
                    join(&entry.features)
                ),
            ));
        }
    }
    for (key, entry) in allowed {
        if !measured.contains_key(key) {
            violations.push(Violation::new(
                allow,
                Some(entry.line),
                RULE_UNMEASURED,
                format!("{} is listed and not measured", key.describe()),
            ));
        }
    }
    violations
}

fn join(features: &BTreeSet<String>) -> String {
    features.iter().cloned().collect::<Vec<_>>().join(",")
}

/// The rules every line of every listing of `subject` answers alone: D5,
/// D6, and D8 for the contract crate. One violation per listing and
/// finding, the listing named.
pub fn line_rules(subject: &Subject, listing: &Listing, lines: &[Line]) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut seen = BTreeSet::new();
    for line in lines {
        let mut found = Vec::new();
        if !licence_is_allowed(&line.licence) {
            found.push((
                RULE_CLOSED_LICENCE,
                format!(
                    "`{} v{}` has the licence `{}`, outside the closed list {}",
                    line.name,
                    line.version,
                    line.licence,
                    LICENCES.join(", ")
                ),
            ));
        }
        if let Source::Other(source) = &line.source {
            found.push((
                RULE_SOURCE,
                format!(
                    "`{} v{}` comes from `{}`: a path outside the workspace or a source other than crates.io",
                    line.name,
                    line.version,
                    one_line(source)
                ),
            ));
        }
        if subject.role == Role::Contract && line.name == CONFORMANCE {
            found.push((
                RULE_CONFORMANCE,
                format!("`{CONFORMANCE}` is in the graph of {CRATE}"),
            ));
        }
        for (rule, detail) in found {
            if seen.insert((rule, detail.clone())) {
                violations.push(Violation::new(
                    subject.allow,
                    None,
                    rule,
                    format!("listing {}: {detail}", listing.name),
                ));
            }
        }
    }
    violations
}

/// The facts of one crate's manifest, as `cargo metadata` reads them, and
/// the workspace root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub workspace_root: String,
    pub features: Vec<String>,
    pub build_script: bool,
    pub dev_dependencies: Vec<String>,
    /// The normal and build dependencies the manifest declares, as
    /// `cargo metadata` reads them.
    pub direct: Vec<Direct>,
}

/// One direct dependency of a crate, normal or build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Direct {
    pub name: String,
    /// `None` for a normal dependency, `Some("build")` for a build one.
    pub kind: Option<String>,
    pub default_features: bool,
    pub features: BTreeSet<String>,
    pub target: Option<String>,
    pub optional: bool,
    pub rename: Option<String>,
}

/// The one direct dependency of the contract crate (record 0007, section 1,
/// the table and rule 1): `serde`, no default features, `derive` and
/// `alloc`.
pub const DIRECT_NAME: &str = "serde";
pub const DIRECT_FEATURES: [&str; 2] = ["alloc", "derive"];

/// A member of a dependency that is a string or `null`.
fn optional_string(value: &json::Value) -> Result<Option<String>, String> {
    match value {
        json::Value::Null => Ok(None),
        other => Ok(Some(other.as_str()?.to_string())),
    }
}

fn boolean(value: &json::Value) -> Result<bool, String> {
    match value {
        json::Value::Bool(flag) => Ok(*flag),
        _ => Err("a boolean is expected".to_string()),
    }
}

/// Reads the output of [`metadata_args`] for `subject`, which must be a
/// member, exactly once, at its manifest.
pub fn parse_metadata(text: &str, subject: &Subject) -> Result<Manifest, String> {
    let document = json::parse(text).map_err(|error| format!("cargo metadata: {error}"))?;
    let workspace_root = document.get("workspace_root")?.as_str()?.to_string();
    let (krate, manifest) = (subject.name, subject.manifest);
    let expected = format!("{workspace_root}/{manifest}");
    let mut found = Vec::new();
    for package in document.get("packages")?.as_array()? {
        if package.get("name")?.as_str()? == krate {
            found.push(package);
        }
    }
    let [package] = found[..] else {
        return Err(format!(
            "cargo metadata lists {} package(s) named {krate}, expected 1",
            found.len()
        ));
    };
    let manifest_path = package.get("manifest_path")?.as_str()?;
    if manifest_path != expected {
        return Err(format!(
            "{krate} is not at {manifest} of the workspace: `{}`",
            one_line(manifest_path)
        ));
    }
    let features = package
        .get("features")?
        .as_object()?
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    let mut build_script = false;
    for target in package.get("targets")?.as_array()? {
        for kind in target.get("kind")?.as_array()? {
            if kind.as_str()? == "custom-build" {
                build_script = true;
            }
        }
    }
    let mut dev_dependencies = Vec::new();
    let mut direct = Vec::new();
    for dependency in package.get("dependencies")?.as_array()? {
        let name = dependency.get("name")?.as_str()?.to_string();
        let kind = optional_string(dependency.get("kind")?)?;
        if kind.as_deref() == Some("dev") {
            dev_dependencies.push(name);
            continue;
        }
        let mut features = BTreeSet::new();
        for feature in dependency.get("features")?.as_array()? {
            features.insert(feature.as_str()?.to_string());
        }
        direct.push(Direct {
            name,
            kind,
            default_features: boolean(dependency.get("uses_default_features")?)?,
            features,
            target: optional_string(dependency.get("target")?)?,
            optional: boolean(dependency.get("optional")?)?,
            rename: optional_string(dependency.get("rename")?)?,
        });
    }
    Ok(Manifest {
        workspace_root,
        features,
        build_script,
        dev_dependencies,
        direct,
    })
}

/// D7: the contract crate has no feature, no build script, no development
/// dependency, and one direct dependency: `serde`, no default features,
/// exactly `derive` and `alloc`, on every target, neither optional nor
/// renamed. A second direct dependency on a package the graph already holds
/// would change no line of the listings: only the manifest shows it.
pub fn manifest_rules(manifest: &Manifest) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut add = |detail: String| {
        violations.push(Violation::new(MANIFEST, None, RULE_CRATE_MANIFEST, detail));
    };
    if !manifest.features.is_empty() {
        add(format!(
            "{CRATE} has features ({}): it has no `[features]` table",
            manifest.features.join(", ")
        ));
    }
    if manifest.build_script {
        add(format!("{CRATE} has a build script: it has none"));
    }
    for name in &manifest.dev_dependencies {
        add(format!(
            "{CRATE} has the development dependency `{name}`: it has none"
        ));
    }
    let wanted: BTreeSet<String> = DIRECT_FEATURES.iter().map(|f| f.to_string()).collect();
    let mut serde_seen = 0;
    for direct in &manifest.direct {
        let name = &direct.name;
        if direct.kind.is_some() || name != DIRECT_NAME {
            let kind = direct.kind.as_deref().unwrap_or("normal");
            add(format!(
                "{CRATE} has the {kind} dependency `{name}`: its one direct dependency is `{DIRECT_NAME}`"
            ));
            continue;
        }
        serde_seen += 1;
        if direct.default_features {
            add(format!(
                "`{DIRECT_NAME}` keeps its default features: they are off"
            ));
        }
        if direct.features != wanted {
            add(format!(
                "`{DIRECT_NAME}` is asked for the features `{}`: exactly `{}`",
                join(&direct.features),
                DIRECT_FEATURES.join(",")
            ));
        }
        if let Some(target) = &direct.target {
            add(format!(
                "`{DIRECT_NAME}` is declared for `{}` only: it is declared for every target",
                one_line(target)
            ));
        }
        if direct.optional {
            add(format!("`{DIRECT_NAME}` is optional: it is not"));
        }
        if let Some(rename) = &direct.rename {
            add(format!(
                "`{DIRECT_NAME}` is renamed `{}`: it is not",
                one_line(rename)
            ));
        }
    }
    if serde_seen != 1 {
        add(format!(
            "{CRATE} declares `{DIRECT_NAME}` {serde_seen} time(s): exactly once"
        ));
    }
    violations
}

/// D10: the direct dependencies of the conformance crate, of any kind, are
/// the five of [`CONFORMANCE_DIRECT`], each declared once.
pub fn conformance_direct_rules(manifest: &Manifest) -> Vec<Violation> {
    let mut violations = Vec::new();
    let path = CONFORMANCE_SUBJECT.manifest;
    let mut add = |detail: String| {
        violations.push(Violation::new(path, None, RULE_CONFORMANCE_DIRECT, detail));
    };
    let wanted = CONFORMANCE_DIRECT.join(", ");
    for name in &manifest.dev_dependencies {
        add(format!(
            "{CONFORMANCE} has the development dependency `{name}`: its direct dependencies are {wanted}"
        ));
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for direct in &manifest.direct {
        let name = direct.name.as_str();
        match (&direct.kind, CONFORMANCE_DIRECT.contains(&name)) {
            (None, true) => *counts.entry(name).or_default() += 1,
            (kind, _) => {
                let kind = kind.as_deref().unwrap_or("normal");
                add(format!(
                    "{CONFORMANCE} has the {kind} dependency `{name}`: its direct dependencies are {wanted}, normal ones"
                ));
            }
        }
    }
    for name in CONFORMANCE_DIRECT {
        let count = counts.get(name).copied().unwrap_or(0);
        if count != 1 {
            add(format!(
                "{CONFORMANCE} declares `{name}` {count} time(s): exactly once"
            ));
        }
    }
    violations
}

/// D7 on the text of the contract crate's manifest: a `[features]` table,
/// even empty, which `cargo metadata` does not show, or a top-level
/// `features` key written dotted or inline. Only table headers and
/// top-level keys are read; a line inside a multi-line string is read as
/// any other, which can only refuse more.
pub fn manifest_text_rules(text: &str) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut top_level = true;
    for (line, number) in text.lines().zip(1..) {
        let body = line.trim();
        if let Some(header) = body.strip_prefix('[') {
            let name = header
                .trim_start_matches('[')
                .split(']')
                .next()
                .unwrap_or("");
            top_level = false;
            if first_key(name) == "features" {
                violations.push(Violation::new(
                    MANIFEST,
                    Some(number),
                    RULE_CRATE_MANIFEST,
                    format!("{CRATE} has a `[features]` table: it has none"),
                ));
            }
            continue;
        }
        if top_level {
            let key = body.split('=').next().unwrap_or("");
            if body.contains('=') && first_key(key) == "features" {
                violations.push(Violation::new(
                    MANIFEST,
                    Some(number),
                    RULE_CRATE_MANIFEST,
                    format!("{CRATE} has a top-level `features` key: it has no features"),
                ));
            }
        }
    }
    violations
}

/// The first segment of a dotted TOML key, its blanks and either kind of
/// quotation marks removed: `features`, `"features"`, `'features'`,
/// ` features . x ` all give `features`.
fn first_key(key: &str) -> &str {
    key.split('.')
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .trim()
}

/// What a run of the guard measured.
#[derive(Debug)]
pub struct Measure {
    pub workspace_root: PathBuf,
    pub violations: Vec<Violation>,
    /// Each listing's path from the workspace root and normalised text,
    /// crate by crate in the order of the subjects, listing by listing in
    /// the order of [`LISTINGS`].
    pub listings: Vec<(String, String)>,
    /// How many packages, contexts and targets were judged, per crate.
    pub judged: Vec<(&'static str, usize)>,
}

/// Runs `cargo metadata` once, then for each of `subjects` the five
/// listings; reads each crate's manifest and `deps.allow` through `read`
/// from the workspace root `cargo` names, and judges.
pub fn measure(
    cargo: &mut dyn Cargo,
    read: &mut dyn FnMut(&Path) -> Result<String, String>,
    subjects: &[Subject],
) -> Result<Measure, String> {
    if subjects.is_empty() {
        return Err("no crate to measure: nothing would be judged".to_string());
    }
    let metadata = call(cargo, &metadata_args())?;
    let mut violations = Vec::new();
    let mut texts = Vec::new();
    let mut judged = Vec::new();
    let mut root_path = PathBuf::new();
    for subject in subjects {
        let manifest = parse_metadata(&metadata, subject)?;
        let root = manifest.workspace_root.clone();
        root_path = PathBuf::from(&root);
        match subject.role {
            Role::Contract => {
                violations.extend(manifest_rules(&manifest));
                violations.extend(manifest_text_rules(&read(
                    &root_path.join(subject.manifest),
                )?));
            }
            Role::Conformance => violations.extend(conformance_direct_rules(&manifest)),
        }
        let mut parsed: Vec<Vec<Line>> = Vec::new();
        for listing in &LISTINGS {
            let text = call(cargo, &listing.args(subject.name))?;
            let lines = parse_listing(&text, &root, subject.name)
                .map_err(|error| format!("{}: listing {}: {error}", subject.name, listing.name))?;
            violations.extend(line_rules(subject, listing, &lines));
            texts.push((
                format!("{}/{}.txt", subject.listings_dir, listing.name),
                normalised_text(&lines),
            ));
            parsed.push(lines);
        }
        let listings: [Vec<Line>; 5] = parsed
            .try_into()
            .map_err(|_| "the five listings were not all read".to_string())?;
        let measured = partition(&listings, subject.allow, &mut violations);
        let allow_text = read(&root_path.join(subject.allow))?;
        let allowed = parse_allow(&allow_text, subject.allow)?;
        if allowed.is_empty() {
            return Err(format!(
                "{} lists no package: nothing would be compared",
                subject.allow
            ));
        }
        violations.extend(compare(&measured, &allowed, subject.allow));
        judged.push((subject.name, measured.len()));
    }
    violations.sort();
    Ok(Measure {
        workspace_root: root_path,
        violations,
        listings: texts,
        judged,
    })
}

/// The listings as they are written: refused while one still holds a path
/// (D6), so that no machine path is ever written.
pub fn listings_to_write(measure: &Measure) -> Result<Vec<(String, String)>, String> {
    if measure
        .violations
        .iter()
        .any(|violation| violation.rule == RULE_SOURCE)
    {
        return Err(
            "a listing still holds a path or a source other than crates.io (D6): nothing is written"
                .to_string(),
        );
    }
    Ok(measure.listings.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "/w/ws";

    fn lines(text: &str) -> Vec<Line> {
        parse_listing(text, ROOT, CRATE).expect("a listing")
    }

    #[test]
    fn a_line_is_read_and_normalised() {
        let line = parse_line(
            "2|pm v0.1.0 (proc-macro) (/w/ws/crates/pm)|MIT OR Apache-2.0|a,b",
            ROOT,
        )
        .expect("a line");
        assert_eq!(line.depth, 2);
        assert_eq!(line.name, "pm");
        assert_eq!(line.version, "0.1.0");
        assert!(line.proc_macro);
        assert_eq!(line.source, Source::Workspace);
        assert_eq!(line.licence, "MIT OR Apache-2.0");
        assert_eq!(
            line.normalised,
            "2|pm v0.1.0 (proc-macro) (workspace)|MIT OR Apache-2.0|a,b"
        );
        let registry = parse_line(
            "1|unicode-ident v1.0.27|(MIT OR Apache-2.0) AND Unicode-3.0|",
            ROOT,
        )
        .expect("a line");
        assert_eq!(registry.source, Source::Registry);
        assert_eq!(registry.licence, "(MIT OR Apache-2.0) AND Unicode-3.0");
        assert!(registry.features.is_empty());
        let barred = parse_line("0|c v0.0.0 (/w/ws/a|b)|MIT|", ROOT).expect("a line");
        assert_eq!(barred.source, Source::Workspace);
    }

    #[test]
    fn a_path_outside_the_workspace_or_another_source_is_kept_as_printed() {
        for (raw, source) in [
            ("1|o v0.2.0 (/w/outside)|MIT|", "/w/outside"),
            ("1|o v0.2.0 (/w/ws-sibling/o)|MIT|", "/w/ws-sibling/o"),
            (
                "1|g v1.0.0 (https://git.example/g#0123abcd)|MIT|",
                "https://git.example/g#0123abcd",
            ),
            ("1|r v1.0.0 (registry `other`)|MIT|", "registry `other`"),
        ] {
            let line = parse_line(raw, ROOT).expect("a line");
            assert_eq!(line.source, Source::Other(source.to_string()), "{raw}");
            assert!(line.normalised.contains(source), "{raw}");
        }
    }

    #[test]
    fn a_malformed_line_or_listing_is_an_error() {
        for raw in [
            "x|a v1|MIT|",
            "|a v1|MIT|",
            "1 a v1|MIT|",
            "1|a v1|MIT",
            "1|a|MIT|",
            "1| v1|MIT|",
            "1|a v1 (x|MIT|",
            "1|a v1 junk|MIT|",
            "1|a v1|MIT|f,,g",
            "1|a v1|MIT|f,f",
        ] {
            assert!(parse_line(raw, ROOT).is_err(), "{raw}");
        }
        assert!(parse_listing("", ROOT, CRATE).is_err_and(|error| error.contains("empty")));
        assert!(parse_listing("\n\n", ROOT, CRATE).is_err());
        for listing in [
            "1|serde v1|MIT|\n",
            "0|other v0.0.0 (/w/ws/x)|MIT|\n",
            "0|equipage-contract v0.0.0|MIT|\n",
            "0|equipage-contract v0.0.0 (/w/ws/c)|MIT|\n2|a v1|MIT|\n",
            "0|equipage-contract v0.0.0 (/w/ws/c)|MIT|\n0|equipage-contract v0.0.0 (/w/ws/c)|MIT|\n",
        ] {
            assert!(parse_listing(listing, ROOT, CRATE).is_err(), "{listing}");
        }
    }

    #[test]
    fn the_depth_column_says_what_is_under_a_macro() {
        let listing = lines(
            "0|equipage-contract v0.0.0 (/w/ws/c)|MIT|\n\
             1|a v1|MIT|\n\
             2|pm v1 (proc-macro)|MIT|\n\
             3|pd v1|MIT|\n\
             4|pdd v1|MIT|\n\
             2|b v1|MIT|\n\
             1|pm2 v1 (proc-macro)|MIT|\n\
             1|c v1|MIT|\n",
        );
        let (outside, under) = split_by_macro(&listing);
        let names = |found: Vec<&Line>| found.iter().map(|l| l.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(outside), ["a", "b", "c"]);
        assert_eq!(names(under), ["pm", "pd", "pdd", "pm2"]);
    }

    #[test]
    fn the_licence_list_is_closed_and_read_as_an_expression() {
        for good in [
            "MIT",
            "MIT OR Apache-2.0",
            "(MIT OR Apache-2.0) AND Unicode-3.0",
            "Unlicense OR MIT",
            "((MIT))",
        ] {
            assert!(licence_is_allowed(good), "{good}");
        }
        for bad in [
            "",
            "GPL-3.0-only",
            "MIT OR GPL-3.0-only",
            "MIT/Apache-2.0",
            "mit",
            "MIT AND",
            "MIT OR OR Apache-2.0",
            "(MIT",
            "MIT)",
            "MIT WITH LLVM-exception",
            "Apache-2.0 WITH LLVM-exception",
            "MIT Apache-2.0",
        ] {
            assert!(!licence_is_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn a_malformed_allow_file_is_an_error_naming_its_line() {
        for (text, line) in [
            ("a|MIT|linked|all|\n", 1),
            (
                "a|MIT|linked|aarch64-apple-ios|x\na|MIT|linked|aarch64-linux-android|x,y\n",
                2,
            ),
            ("a|MIT|build|all|\na|MIT|build|all|x\n", 2),
            ("# c\na|MIT|build|x86_64-unknown-linux-gnu|\n", 2),
            (
                "a|MIT|linked|aarch64-linux-android,aarch64-linux-android|\n",
                1,
            ),
            ("a|MIT|linked||\n", 1),
            ("a|MIT|both|all|\n", 1),
            ("a|MIT|build|all\n", 1),
            ("a|MIT|build|all||\n", 1),
            ("a b|MIT|build|all|\n", 1),
            ("a||build|all|\n", 1),
            ("a| MIT|build|all|\n", 1),
            ("a|MIT|build|all|x,,y\n", 1),
            ("a|MIT|build|all|x,x\n", 1),
            ("a|MIT|build|all|\na|MIT|build|all|\n", 2),
            (
                "a|MIT|linked|aarch64-apple-ios|\na|MIT|linked|aarch64-apple-ios,aarch64-linux-android|\n",
                2,
            ),
        ] {
            let error = parse_allow(text, ALLOW_PATH).expect_err(text);
            assert!(
                error.starts_with(&format!("{ALLOW_PATH}:{line}: ")),
                "{text}: {error}"
            );
        }
        let allowed = parse_allow(
            "# comment\n\na|MIT|linked|aarch64-apple-ios,aarch64-linux-android|x\nb|MIT|build|all|\n",
            ALLOW_PATH,
        )
        .expect("valid");
        assert_eq!(allowed.len(), 3);
    }

    #[test]
    fn metadata_gives_the_root_and_the_manifest_facts() {
        let text = r#"{"workspace_root": "/w/ws", "packages": [
            {"name": "other", "manifest_path": "/w/ws/o/Cargo.toml", "features": {}, "targets": [], "dependencies": []},
            {"name": "equipage-contract", "manifest_path": "/w/ws/crates/equipage-contract/Cargo.toml",
             "features": {"f": [], "g": ["f"]},
             "targets": [{"kind": ["lib"]}, {"kind": ["custom-build"]}],
             "dependencies": [
               {"name": "serde", "kind": null, "uses_default_features": false, "features": ["derive", "alloc"], "target": null, "optional": false, "rename": null},
               {"name": "d", "kind": "dev"},
               {"name": "b", "kind": "build", "uses_default_features": true, "features": [], "target": null, "optional": false, "rename": null}]}
        ]}"#;
        let manifest = parse_metadata(text, &CONTRACT_SUBJECT).expect("valid");
        assert_eq!(manifest.workspace_root, "/w/ws");
        assert_eq!(manifest.features, ["f", "g"]);
        assert!(manifest.build_script);
        assert_eq!(manifest.dev_dependencies, ["d"]);
        assert_eq!(manifest.direct.len(), 2);
        let details: Vec<String> = manifest_rules(&manifest)
            .iter()
            .map(|violation| format!("{}: {}", violation.rule, violation.detail))
            .collect();
        assert_eq!(
            details,
            [
                "D7: equipage-contract has features (f, g): it has no `[features]` table",
                "D7: equipage-contract has a build script: it has none",
                "D7: equipage-contract has the development dependency `d`: it has none",
                "D7: equipage-contract has the build dependency `b`: its one direct dependency is `serde`",
            ]
        );
        for bad in [
            r#"{"workspace_root": "/w/ws", "packages": []}"#,
            r#"{"workspace_root": "/w/ws", "packages": [{"name": "equipage-contract", "manifest_path": "/w/other/Cargo.toml", "features": {}, "targets": [], "dependencies": []}]}"#,
            r#"{"packages": []}"#,
            "not json",
        ] {
            assert!(parse_metadata(bad, &CONTRACT_SUBJECT).is_err(), "{bad}");
        }
    }

    /// The manifest facts of a contract crate whose one direct dependency is
    /// `serde` as it is declared, changed by `change`.
    fn direct_violations(change: impl FnOnce(&mut Direct)) -> Vec<String> {
        let mut direct = Direct {
            name: "serde".to_string(),
            kind: None,
            default_features: false,
            features: ["alloc", "derive"].map(str::to_string).into(),
            target: None,
            optional: false,
            rename: None,
        };
        change(&mut direct);
        let manifest = Manifest {
            workspace_root: ROOT.to_string(),
            features: Vec::new(),
            build_script: false,
            dev_dependencies: Vec::new(),
            direct: vec![direct],
        };
        manifest_rules(&manifest)
            .into_iter()
            .map(|violation| violation.detail)
            .collect()
    }

    #[test]
    fn the_one_direct_dependency_is_serde_as_record_0007_declares_it() {
        assert_eq!(direct_violations(|_| {}), Vec::<String>::new());
        assert_eq!(
            direct_violations(|d| d.default_features = true),
            ["`serde` keeps its default features: they are off"]
        );
        assert_eq!(
            direct_violations(|d| {
                d.features.insert("std".to_string());
            }),
            ["`serde` is asked for the features `alloc,derive,std`: exactly `alloc,derive`"]
        );
        assert_eq!(
            direct_violations(|d| {
                d.features.remove("alloc");
            }),
            ["`serde` is asked for the features `derive`: exactly `alloc,derive`"]
        );
        assert_eq!(
            direct_violations(|d| d.target = Some("cfg(unix)".to_string())),
            ["`serde` is declared for `cfg(unix)` only: it is declared for every target"]
        );
        assert_eq!(
            direct_violations(|d| d.optional = true),
            ["`serde` is optional: it is not"]
        );
        assert_eq!(
            direct_violations(|d| d.rename = Some("s".to_string())),
            ["`serde` is renamed `s`: it is not"]
        );
        assert_eq!(
            direct_violations(|d| d.name = "serde_core".to_string()),
            [
                "equipage-contract has the normal dependency `serde_core`: its one direct dependency is `serde`",
                "equipage-contract declares `serde` 0 time(s): exactly once",
            ]
        );
    }

    #[test]
    fn a_features_table_is_read_from_the_manifest_text_even_empty() {
        let rules = |text: &str| -> Vec<Option<usize>> {
            manifest_text_rules(text)
                .into_iter()
                .map(|violation| violation.line)
                .collect()
        };
        assert_eq!(rules("[package]\nname = \"c\"\n\n[features]\n"), [Some(4)]);
        assert_eq!(rules("[ features ]\nx = []\n"), [Some(1)]);
        assert_eq!(rules("features.x = []\n[package]\n"), [Some(1)]);
        assert_eq!(rules("features = { x = [] }\n"), [Some(1)]);
        assert_eq!(rules("['features']\n"), [Some(1)]);
        assert_eq!(rules("[ \"features\" ]\n"), [Some(1)]);
        assert_eq!(rules("[ 'features' . x ]\n"), [Some(1)]);
        assert_eq!(rules("'features'.x = []\n"), [Some(1)]);
        assert_eq!(rules("\"features\" = {}\n"), [Some(1)]);
        assert_eq!(
            rules(
                "[package]\nname = \"c\"\nfeatures = 1\n[dependencies]\nserde = { features = [\"derive\"] }\n"
            ),
            Vec::<Option<usize>>::new()
        );
    }

    /// A `cargo` that answers from a table, keyed by the first words.
    struct Table(Vec<(String, Output)>);

    impl Cargo for Table {
        fn run(&mut self, args: &[String]) -> Result<Output, String> {
            let asked = args.join(" ");
            self.0
                .iter()
                .find(|(key, _)| asked.starts_with(key.as_str()))
                .map(|(_, output)| output.clone())
                .ok_or_else(|| format!("no answer for {asked}"))
        }
    }

    fn ok(text: &str) -> Output {
        Output {
            code: Some(0),
            stdout: text.as_bytes().to_vec(),
            stderr: Vec::new(),
        }
    }

    const METADATA: &str = r#"{"workspace_root": "/w/ws", "packages": [{"name": "equipage-contract", "manifest_path": "/w/ws/crates/equipage-contract/Cargo.toml", "features": {}, "targets": [{"kind": ["lib"]}], "dependencies": [{"name": "serde", "kind": null, "uses_default_features": false, "features": ["derive", "alloc"], "target": null, "optional": false, "rename": null}]}]}"#;
    const LISTING: &str =
        "0|equipage-contract v0.0.0 (/w/ws/crates/equipage-contract)|MIT|\n1|a v1|MIT|x\n";

    fn table(listing: Output) -> Table {
        Table(vec![
            ("metadata".to_string(), ok(METADATA)),
            ("tree".to_string(), listing),
        ])
    }

    fn measure_contract(
        cargo: &mut dyn Cargo,
        read: &mut dyn FnMut(&Path) -> Result<String, String>,
    ) -> Result<Measure, String> {
        measure(cargo, read, &[CONTRACT_SUBJECT])
    }

    fn allow(text: &'static str) -> impl FnMut(&Path) -> Result<String, String> {
        move |_| Ok(text.to_string())
    }

    const ALLOW: &str =
        "a|MIT|linked|x86_64-unknown-linux-gnu,aarch64-linux-android,aarch64-apple-ios|x\n";

    #[test]
    fn a_clean_measure_has_no_violation_and_names_what_it_judged() {
        let measure = measure_contract(&mut table(ok(LISTING)), &mut allow(ALLOW)).expect("judged");
        assert_eq!(measure.violations, Vec::new());
        assert_eq!(measure.judged, [(CRATE, 3)]);
        assert_eq!(
            measure.listings[0].1,
            "0|equipage-contract v0.0.0 (workspace)|MIT|\n1|a v1|MIT|x\n"
        );
        let files = listings_to_write(&measure).expect("writable");
        assert_eq!(files.len(), 5);
        assert_eq!(
            files[4].0,
            "crates/equipage-contract/listings/B.txt".to_string()
        );
    }

    #[test]
    fn a_failing_or_silent_cargo_is_an_error_never_a_pass() {
        let failed = Output {
            code: Some(101),
            stdout: LISTING.as_bytes().to_vec(),
            stderr: b"error: the lock file needs to be updated".to_vec(),
        };
        let error =
            measure_contract(&mut table(failed), &mut allow(ALLOW)).expect_err("cargo failed");
        assert!(error.contains("exit 101"), "{error}");
        assert!(error.contains("lock file"), "{error}");
        let killed = Output {
            code: None,
            stdout: LISTING.as_bytes().to_vec(),
            stderr: Vec::new(),
        };
        let error = measure_contract(&mut table(killed), &mut allow(ALLOW)).expect_err("killed");
        assert!(error.contains("signal"), "{error}");
        let error = measure_contract(&mut table(ok("")), &mut allow(ALLOW)).expect_err("empty");
        assert!(error.contains("empty"), "{error}");
        let error = measure_contract(&mut table(ok(LISTING)), &mut allow("# nothing\n"))
            .expect_err("no line");
        assert!(error.contains("lists no package"), "{error}");
        let mut unreadable = |_: &Path| Err("cannot read".to_string());
        assert!(measure_contract(&mut table(ok(LISTING)), &mut unreadable).is_err());
    }

    #[test]
    fn a_leftover_path_is_red_and_never_written() {
        let listing = "0|equipage-contract v0.0.0 (/w/ws/crates/equipage-contract)|MIT|\n1|a v1 (/w/outside/a)|MIT|x\n";
        let measure = measure_contract(&mut table(ok(listing)), &mut allow(ALLOW)).expect("judged");
        assert!(
            measure
                .violations
                .iter()
                .any(|violation| violation.rule == RULE_SOURCE),
            "{:?}",
            measure.violations
        );
        assert!(listings_to_write(&measure).is_err());
    }
}
