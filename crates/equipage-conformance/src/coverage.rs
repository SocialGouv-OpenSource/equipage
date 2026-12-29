//! Lint rules 10 and 11 (b) of decision record 0007, section 6.
//!
//! - **lint-10** Record lock and coverage.
//!   - *The lock.* `conformance/records/lock.json` names every decision
//!     record file under `docs/adr` (`<nnnn>-<name>.md`, the annex
//!     included) with its SHA-384 and its length, both ways: an edited
//!     record byte, a record added or removed, is red until `task
//!     conformance:lock` writes the lock again, in the change that a
//!     reviewer reads beside the coverage it may move.
//!   - *The shards.* `conformance/records/coverage/<record>/<ticket>.json`,
//!     one file per ticket that writes it, against
//!     `format/coverage.schema.json`. Every line of the traceability annex
//!     of record 0007 is in exactly one shard, in the directory of its
//!     record, with the ticket cell (and for a code entry the witness cell)
//!     the annex gives it, written alike. Every Verification row, every
//!     (code, detail) pair of `registry/errors.json` and every rule an
//!     entry of the published registry cites has exactly one disposition,
//!     in exactly one shard: vector identifiers, `guard`, `planned`,
//!     `not-data` with its reason, `host-data`, `waiver` with its reason,
//!     or `open`, which names a point record 0007 still lists under "What
//!     stays open". A row the annex gives to a later lot is `not-data` with
//!     the annex's lot; no other row is. A pair follows the witness the
//!     registry gives its code: a waived code is that waiver, a planned
//!     pair names one of its witness tickets. A `planned` entry lives in
//!     the shard of the ticket it names, so that two tickets never write
//!     one file. A vector named as coverage exists, is not blocked (a
//!     blocked vector counts as no coverage) and covers what it is named
//!     for: the row in its `coverage`, the rule in its `rules`, the pair as
//!     the `code` and `detail` of an expectation. A guard is a member of
//!     the gate or a rule of this lint ([`GUARDS`]).
//! - **lint-11b** Status. The state of each contract of
//!   `registry/contracts.json` is computed, never declared: `frozen` when
//!   every schema it names exists under the contract crate's `schemas/`,
//!   every schema those reach by `$ref` to another document,
//!   transitively, is a contract schema too, none of these carries
//!   `x-provisional` (a mark in `scalars.schema.json` keeps open each
//!   contract that reaches it), every operation it names has its input
//!   and expect schemas, every cell of those operations in
//!   `bindings.json` is `must-run` or `not-assigned`, no vector of them is
//!   blocked, every code it names is confirmed in `registry/errors.json`
//!   and no refusal it names waits; `open` otherwise, with what it waits
//!   for. The lint prints each state; refusing an `open` contract is the
//!   close of the lot (#62). Each entry of `reductions.json` names
//!   something open (an operation or a member of a contract computed
//!   `open`), only vectors that are blocked, and at least one lot 2
//!   ticket; its gate and the promise it omits are required by its
//!   schema.
//!
//! The threat these rules answer is an honest contributor's mistake: a
//! record amended under coverage written against its earlier text, a row
//! forgotten or entered twice by two tickets, a set of vectors that names
//! a vector gone or blocked, a contract called frozen while a member of
//! it waits. A deliberate bypass in a public, reviewed pull request (a
//! lock rewritten with a disposition left stale, a guard named that does
//! not judge the row) is caught by review: the lint does not claim to stop
//! it. What they do not see: whether a guard named as coverage judges
//! what its row says, and whether a reason is true. Refusing `planned`
//! and `open` is not here (L1-21).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use equipage_contract::detail::PublicationStep;

use crate::index::{Digester, Entry};
use crate::lint::{BINDINGS, CONFORMANCE, CONTRACT_SCHEMAS, Outcome, read, validate_into};
use crate::reader::{self, Role};
use crate::registries::{REGISTRY_DIR, compact};
use crate::relational::ReadVector;
use crate::report::Violation;
use crate::schema::{Context, Member, Registry, is_decision};
use crate::value::Json;

/// Lint rule 10: the record lock and the coverage.
pub const RULE_COVERAGE: &str = "lint-10";
/// Lint rule 11 (b): the state of each contract, and the reductions.
pub const RULE_STATUS: &str = "lint-11b";

/// The decision records, from the repository root.
pub const RECORDS: &str = "docs/adr";
/// The traceability annex of record 0007, under [`RECORDS`].
pub const ANNEX: &str = "0007-annex-traceability.md";
/// The record lock, from `conformance/`.
pub const LOCK: &str = "records/lock.json";
/// The coverage shards, from `conformance/`.
pub const SHARDS: &str = "records/coverage";
pub const COVERAGE_SCHEMA: &str = "urn:equipage:conformance:coverage:1";
pub const LOCK_SCHEMA: &str = "urn:equipage:conformance:lock:1";

/// What a `guard` disposition may name: a member of `task check`, or a
/// rule of this lint.
pub const GUARDS: [&str; 25] = [
    "fmt:check",
    "lint",
    "test",
    "agents:tree",
    "docs:links",
    "public:check",
    "deps:check",
    "contract:sources",
    "contract:cross",
    "conformance:check",
    "conformance:crypto",
    "conformance:corpora",
    "lint-1",
    "lint-2",
    "lint-3",
    "lint-4",
    "lint-5",
    "lint-6",
    "lint-7",
    "lint-8",
    "lint-9",
    "lint-10",
    "lint-11a",
    "lint-11b",
    "lint-12",
];

/// The prefix of the annex's disposition of a line no ticket of lot 1
/// delivers.
const NOT_LOT_1: &str = "not lot 1: ";

/// Each contract and what it waits for; frozen when nothing.
pub type States = Vec<(String, Vec<String>)>;
/// Each code: `None` when confirmed, else the decision it waits for.
pub type CodeStatus = BTreeMap<String, Option<String>>;
/// Each contract schema that exists, by its `$id`: its file name and its
/// document.
pub type SchemasById = BTreeMap<String, (String, Json)>;

/// What lint rules 10 and 11 (b) judged, for the last line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Judged {
    pub records_locked: usize,
    pub shards: usize,
    /// Lines of the annex found in exactly one shard.
    pub lines: usize,
    /// Verification rows, pairs and cited rules with one disposition.
    pub rows: usize,
    pub pairs: usize,
    pub rules: usize,
    /// Of those, the ones whose disposition is vectors.
    pub by_vectors: usize,
    /// Each contract and what it waits for; frozen when nothing.
    pub states: Vec<(String, Vec<String>)>,
    /// Why the states were not computed: a published file lint rule 6
    /// reports as unreadable.
    pub unjudged: Option<String>,
    pub reductions: usize,
}

/// What lint rules 10 and 11 (b) read besides the files they open.
pub struct Inputs<'a> {
    pub root: &'a Path,
    pub registry: &'a Registry,
    pub vectors: &'a [ReadVector],
    /// The cells of `bindings.json`, per operation.
    pub cells: &'a BTreeMap<String, Vec<(String, String)>>,
    pub reductions: Option<&'a Json>,
}

/// Runs lint rules 10 and 11 (b).
pub fn check(
    inputs: &Inputs<'_>,
    digester: &mut dyn Digester,
    out: &mut Outcome,
) -> Result<Judged, String> {
    let mut judged = Judged::default();
    let dir = inputs.root.join(CONFORMANCE);
    judged.records_locked = lock(inputs, digester, out)?;
    let vectors = vector_facts(inputs.vectors);
    coverage(
        inputs,
        &dir,
        &vectors,
        &Defined::from_crate(),
        &mut judged,
        out,
    );
    match published(inputs.root) {
        Err(error) => judged.unjudged = Some(error),
        Ok((contracts, status)) => {
            let (states, schemas, open_operations) =
                states(inputs, &dir, &vectors, &contracts, &status);
            if let Some(document) = inputs.reductions {
                let path = shown("reductions.json");
                let records = record_texts(inputs.root);
                let has_reductions = document
                    .get("reductions")
                    .and_then(Json::as_array)
                    .is_some_and(|items| !items.is_empty());
                let read = match records.get("0007") {
                    Some(text) => open_points(text),
                    None if has_reductions => {
                        Err("record 0007 is not under docs/adr: the gates are not read".to_string())
                    }
                    None => Ok(BTreeSet::new()),
                };
                let open_points = match read {
                    Ok(points) => Some(points),
                    Err(error) => {
                        out.violations.push(Violation::new(
                            RECORDS,
                            RULE_STATUS,
                            format!("{error}, so no reduction is judged"),
                        ));
                        None
                    }
                };
                let record_rules = records
                    .iter()
                    .map(|(record, text)| (record.clone(), record_rules(text)))
                    .collect();
                let findings = match &open_points {
                    None => Vec::new(),
                    Some(open_points) => reduction_findings(
                        document,
                        &Ground {
                            contracts: &contracts,
                            states: &states,
                            schemas: &schemas,
                            open_operations: &open_operations,
                            vectors: &vectors,
                            open_points,
                            record_rules: &record_rules,
                        },
                    ),
                };
                judged.reductions = document
                    .get("reductions")
                    .and_then(Json::as_array)
                    .map_or(0, <[Json]>::len);
                for finding in findings {
                    out.violations
                        .push(Violation::new(&path, RULE_STATUS, finding));
                }
            }
            judged.states = states;
        }
    }
    Ok(judged)
}

fn shown(relative: &str) -> String {
    format!("{CONFORMANCE}/{relative}")
}

// The lock.

/// The record files under `docs/adr`, sorted by name, with their length,
/// and every other `.md` file there but `README.md`: a record misnamed,
/// which the lock would otherwise never see.
type RecordFiles = (Vec<(String, u64)>, Vec<String>);

fn record_files(root: &Path) -> Result<RecordFiles, String> {
    let dir = root.join(RECORDS);
    let entries =
        std::fs::read_dir(&dir).map_err(|error| format!("cannot list {RECORDS}: {error}"))?;
    let mut found = Vec::new();
    let mut misnamed = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot list {RECORDS}: {error}"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_record_name(&name) {
            if name.ends_with(".md") && name != "README.md" {
                misnamed.push(name);
            }
            continue;
        }
        let meta = std::fs::symlink_metadata(entry.path())
            .map_err(|error| format!("cannot read {RECORDS}/{name}: {error}"))?;
        if !meta.is_file() {
            return Err(format!(
                "{RECORDS}/{name} is no regular file: a record is locked by its bytes"
            ));
        }
        found.push((name, meta.len()));
    }
    found.sort();
    misnamed.sort();
    Ok((found, misnamed))
}

/// `<four digits>-<lowercase, digits, dashes>.md`.
fn is_record_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let bytes = stem.as_bytes();
    bytes.len() > 5
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// The record files with their digests.
fn measured_records(
    root: &Path,
    digester: &mut dyn Digester,
) -> Result<(Vec<Entry>, Vec<String>), String> {
    let (files, misnamed) = record_files(root)?;
    let names: Vec<String> = files.iter().map(|(name, _)| name.clone()).collect();
    let digests = if names.is_empty() {
        Vec::new()
    } else {
        digester.sha384(&root.join(RECORDS), &names)?
    };
    let entries = files
        .into_iter()
        .zip(digests)
        .map(|((path, len), sha384)| Entry { path, sha384, len })
        .collect();
    Ok((entries, misnamed))
}

/// The text of `records/lock.json` for the records as they stand.
pub fn lock_text(root: &Path, digester: &mut dyn Digester) -> Result<String, String> {
    let (entries, misnamed) = measured_records(root, digester)?;
    if let Some(name) = misnamed.first() {
        return Err(format!(
            "{RECORDS}/{name} is no record name (`<nnnn>-<lowercase name>.md`): rename it before locking"
        ));
    }
    if entries.is_empty() {
        return Err(format!(
            "{RECORDS} holds no decision record: nothing to lock"
        ));
    }
    let mut text = String::from("{\n  \"lock_format\": 1,\n  \"records\": [");
    for (position, entry) in entries.iter().enumerate() {
        text.push_str(if position == 0 { "\n" } else { ",\n" });
        text.push_str(&format!(
            "    {{ \"path\": \"{}\", \"sha384\": \"{}\", \"len\": {} }}",
            entry.path, entry.sha384, entry.len
        ));
    }
    text.push_str("\n  ]\n}\n");
    Ok(text)
}

/// The lock against the records, both ways, digest and length. Returns
/// the number of records measured.
fn lock(
    inputs: &Inputs<'_>,
    digester: &mut dyn Digester,
    out: &mut Outcome,
) -> Result<usize, String> {
    let path = shown(LOCK);
    let (measured, misnamed) = measured_records(inputs.root, digester)?;
    for name in &misnamed {
        out.violations.push(Violation::new(
            format!("{RECORDS}/{name}"),
            RULE_COVERAGE,
            "a file of the records whose name is no record name (`<nnnn>-<lowercase name>.md`): the lock cannot hold it",
        ));
    }
    if measured.is_empty() {
        out.violations.push(Violation::new(
            RECORDS,
            RULE_COVERAGE,
            "no decision record: the lock judges nothing",
        ));
    }
    let full = inputs.root.join(CONFORMANCE).join(LOCK);
    if !full.is_file() {
        out.violations.push(Violation::new(
            &path,
            RULE_COVERAGE,
            "the record lock is missing: run `task conformance:lock`",
        ));
        return Ok(measured.len());
    }
    let Some(document) = read(&full, &path, Role::Registry, out) else {
        return Ok(measured.len());
    };
    validate_into(
        inputs.registry,
        LOCK_SCHEMA,
        &document,
        Context::default(),
        &path,
        RULE_COVERAGE,
        "",
        out,
    );
    let mut listed: BTreeMap<String, (String, i64)> = BTreeMap::new();
    let mut previous: Option<String> = None;
    for item in document
        .get("records")
        .and_then(Json::as_array)
        .unwrap_or(&[])
    {
        let (Some(name), Some(sha384), Some(len)) = (
            item.get("path").and_then(Json::as_str),
            item.get("sha384").and_then(Json::as_str),
            item.get("len").and_then(Json::as_integer),
        ) else {
            continue;
        };
        if previous.as_deref().is_some_and(|before| before >= name) {
            out.violations.push(Violation::new(
                &path,
                RULE_COVERAGE,
                format!("`{name}` is out of order or written twice: the lock lists each record once, sorted by name"),
            ));
        }
        previous = Some(name.to_string());
        listed.insert(name.to_string(), (sha384.to_string(), len));
    }
    for entry in &measured {
        let record = format!("{RECORDS}/{}", entry.path);
        match listed.remove(&entry.path) {
            None => out.violations.push(Violation::new(
                &record,
                RULE_COVERAGE,
                "a record the lock does not name: run `task conformance:lock`",
            )),
            Some((sha384, len)) => {
                if u64::try_from(len).ok() != Some(entry.len) {
                    out.violations.push(Violation::new(
                        &record,
                        RULE_COVERAGE,
                        format!("its length is {}, the lock says {len}: the record changed since its coverage was written", entry.len),
                    ));
                }
                if sha384 != entry.sha384 {
                    out.violations.push(Violation::new(
                        &record,
                        RULE_COVERAGE,
                        format!("its SHA-384 is {}, the lock says {sha384}: the record changed since its coverage was written", entry.sha384),
                    ));
                }
            }
        }
    }
    for name in listed.keys() {
        out.violations.push(Violation::new(
            &path,
            RULE_COVERAGE,
            format!("names `{name}`, which is no record under {RECORDS}"),
        ));
    }
    Ok(measured.len())
}

// The annex.

/// One line of the traceability annex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnexLine {
    pub id: String,
    /// `D`, `C` or `V`.
    pub kind: char,
    /// The disposition cell, or the registry cell of a code entry.
    pub ticket: String,
    /// The witness cell of a code entry.
    pub witness: Option<String>,
}

/// Whether `text` is `<nnnn>-<D|C|V><nn>`.
fn is_line_id(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 8
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && matches!(bytes[5], b'D' | b'C' | b'V')
        && bytes[6..].iter().all(u8::is_ascii_digit)
}

/// Whether `line` holds a line identifier as a word of its own.
fn holds_line_id(line: &str) -> bool {
    let bytes = line.as_bytes();
    (0..bytes.len().saturating_sub(7)).any(|start| {
        let before = start.checked_sub(1).map(|at| bytes[at]);
        let after = bytes.get(start + 8).copied();
        let apart = |byte: Option<u8>| byte.is_none_or(|b| !b.is_ascii_alphanumeric() && b != b'-');
        line.is_char_boundary(start)
            && line.is_char_boundary(start + 8)
            && is_line_id(&line[start..start + 8])
            && apart(before)
            && apart(after)
    })
}

/// The lines of the annex: every table row, written with or without its
/// outer pipes, that holds a line identifier. Its first cell is that
/// identifier; a code entry has six cells, a deliverable or a row five. A
/// row that holds an identifier and has another shape is an error, never
/// a skip.
pub fn annex_lines(text: &str) -> Result<Vec<AnnexLine>, String> {
    let mut lines = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if !line.contains('|') || !holds_line_id(line) {
            continue;
        }
        let trimmed = line.trim();
        let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
        let inner = inner.strip_suffix('|').unwrap_or(inner);
        let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
        let id = cells[0];
        if !is_line_id(id) {
            return Err(format!(
                "line {}: a table row holds a line identifier and its first cell `{id}` is none",
                number + 1
            ));
        }
        let kind = char::from(id.as_bytes()[5]);
        let expected = if kind == 'C' { 6 } else { 5 };
        if cells.len() != expected {
            return Err(format!(
                "line {}: `{id}` is a table row of {} cell(s), where a {} line has {expected}",
                number + 1,
                cells.len(),
                if kind == 'C' {
                    "code"
                } else {
                    "deliverable or row"
                },
            ));
        }
        lines.push(AnnexLine {
            id: id.to_string(),
            kind,
            ticket: cells[3].to_string(),
            witness: (kind == 'C').then(|| cells[4].to_string()),
        });
    }
    Ok(lines)
}

// The registry, as lint rules 10 and 11 (b) read it.

/// The witness of a code, as the registry gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Witness {
    /// `vector`, `host-data` or `waiver`.
    pub kind: &'static str,
    /// The tickets, or the lots of a waiver.
    pub numbers: Vec<u16>,
}

/// One (code, detail) pair the registry defines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    pub code: String,
    pub detail: Json,
    /// The record of the first annex entry of its code.
    pub record: String,
}

/// What the coverage is held to, from the Rust lists of the contract
/// crate, which lint rule 6 holds equal to the published files: the
/// pairs, each code's witness, and every rule an entry cites.
pub struct Defined {
    pub pairs: Vec<Pair>,
    pub witnesses: BTreeMap<String, Witness>,
    pub rules: BTreeSet<String>,
}

impl Defined {
    pub fn from_crate() -> Defined {
        Defined::with_pending(equipage_contract::code::PENDING)
    }

    /// The lists of the crate, with `pending` for the refusals that wait
    /// for a name: each cites rules, which need a disposition as any other
    /// rule a registry entry cites.
    pub fn with_pending(pending: &[equipage_contract::code::Pending]) -> Defined {
        use equipage_contract::code::{ErrorCode, Witness as Of};
        use equipage_contract::detail::{DetailShape, PUBLICATION_STEPS};
        let mut defined = Defined {
            pairs: Vec::new(),
            witnesses: BTreeMap::new(),
            rules: BTreeSet::new(),
        };
        for code in ErrorCode::ALL {
            let entry = code.entry();
            let name = code.as_str().to_string();
            let record = entry
                .entries
                .first()
                .and_then(|id| id.get(..4))
                .unwrap_or("")
                .to_string();
            let details: Vec<Json> = match entry.detail {
                None => vec![Json::Null],
                Some(DetailShape::Word(vocabulary)) => vocabulary
                    .entry()
                    .words
                    .iter()
                    .map(|word| Json::String((*word).to_string()))
                    .collect(),
                // The consent entry is no list of values: its one pair
                // names the shape by the identifier of its contract.
                Some(DetailShape::Consent) => {
                    vec![Json::String(DetailShape::Consent.name().to_string())]
                }
                Some(DetailShape::Publication) => PUBLICATION_STEPS
                    .iter()
                    .filter_map(|step| PublicationStep::new(u64::from(*step)))
                    .map(|step| {
                        Json::Object(vec![
                            ("step".to_string(), Json::Integer(i64::from(step.number()))),
                            ("uncertain".to_string(), Json::Bool(step.uncertain())),
                        ])
                    })
                    .collect(),
            };
            for detail in details {
                defined.pairs.push(Pair {
                    code: name.clone(),
                    detail,
                    record: record.clone(),
                });
            }
            let (kind, numbers) = match entry.witness {
                Of::Vector(numbers) => ("vector", numbers),
                Of::HostData(numbers) => ("host-data", numbers),
                Of::Waiver(numbers) => ("waiver", numbers),
            };
            defined.witnesses.insert(
                name,
                Witness {
                    kind,
                    numbers: numbers.to_vec(),
                },
            );
            defined
                .rules
                .extend(entry.rules.iter().map(|rule| (*rule).to_string()));
        }
        let cited = equipage_contract::limits::CONSTANTS
            .iter()
            .flat_map(|constant| constant.rules)
            .chain(
                equipage_contract::vocab::Vocabulary::ALL
                    .iter()
                    .flat_map(|vocabulary| vocabulary.entry().rules),
            )
            .chain(
                equipage_contract::id::IDENTIFIERS
                    .iter()
                    .flat_map(|identifier| identifier.rules),
            )
            .chain(
                equipage_contract::id::SIGNED_KINDS
                    .iter()
                    .flat_map(|kind| kind.rules),
            )
            .chain(
                equipage_contract::evolution::EVOLUTION
                    .iter()
                    .map(|row| &row.rule),
            );
        defined.rules.extend(cited.map(|rule| (*rule).to_string()));
        defined.rules.extend(
            pending
                .iter()
                .flat_map(|entry| entry.rules)
                .map(|rule| (*rule).to_string()),
        );
        defined
    }
}

/// The rows of `registry/contracts.json` and the status of each code of
/// `registry/errors.json`, which the states are computed from; `None`,
/// and the reason, when a file cannot be read, which lint rule 6 reports.
fn published(root: &Path) -> Result<(Vec<Json>, CodeStatus), String> {
    let read = |name: &str| -> Result<Json, String> {
        let relative = format!("{REGISTRY_DIR}/{name}");
        reader::read_file(&root.join(&relative), Role::Registry)
            .map_err(|error| format!("{relative}: {error}"))
    };
    let contracts = read("contracts.json")?
        .get("contracts")
        .and_then(Json::as_array)
        .map(<[Json]>::to_vec)
        .ok_or("contracts.json has no array `contracts`")?;
    let mut status = BTreeMap::new();
    for code in read("errors.json")?
        .get("codes")
        .and_then(Json::as_array)
        .ok_or("errors.json has no array `codes`")?
    {
        let Some(name) = code.get("code").and_then(Json::as_str) else {
            continue;
        };
        let confirmed = code.get("status").and_then(Json::as_str) == Some("confirmed");
        let decision = code
            .get("decision")
            .and_then(Json::as_str)
            .unwrap_or("an owner's answer")
            .to_string();
        status.insert(name.to_string(), (!confirmed).then_some(decision));
    }
    Ok((contracts, status))
}

// The vectors, as coverage.

/// What one vector covers, and whether it is blocked.
#[derive(Debug, Clone, Default)]
pub struct VectorFacts {
    pub path: String,
    /// The decision a provisional vector waits for.
    pub blocked: Option<String>,
    pub coverage: BTreeSet<String>,
    pub rules: BTreeSet<String>,
    /// The compact (code, detail) of each expectation that holds a code.
    pub pairs: BTreeSet<(String, String)>,
    pub operations: BTreeSet<String>,
}

fn vector_facts(vectors: &[ReadVector]) -> BTreeMap<String, VectorFacts> {
    let mut facts = BTreeMap::new();
    for read in vectors {
        let vector = &read.vector;
        let Some(id) = vector.get("id").and_then(Json::as_str) else {
            continue;
        };
        let strings = |name: &str| -> BTreeSet<String> {
            vector
                .get(name)
                .and_then(Json::as_array)
                .unwrap_or(&[])
                .iter()
                .filter_map(Json::as_str)
                .map(str::to_string)
                .collect()
        };
        let mut fact = VectorFacts {
            path: read.path.clone(),
            blocked: vector
                .get("provisional")
                .and_then(Json::as_str)
                .map(str::to_string),
            coverage: strings("coverage"),
            rules: strings("rules"),
            ..VectorFacts::default()
        };
        let mut expects = vec![vector];
        expects.extend(
            vector
                .get("steps")
                .and_then(Json::as_array)
                .unwrap_or(&[])
                .iter(),
        );
        for holder in expects {
            if let Some(operation) = holder.get("operation").and_then(Json::as_str) {
                fact.operations.insert(operation.to_string());
            }
            if let Some(expect) = holder.get("expect")
                && let Some(code) = expect.get("code").and_then(Json::as_str)
            {
                let detail = expect.get("detail").cloned().unwrap_or(Json::Null);
                fact.pairs
                    .insert((code.to_string(), compact(&pair_detail(code, detail))));
            }
        }
        facts.insert(id.to_string(), fact);
    }
    facts
}

/// The detail of the pair an expectation covers: its detail, or, for a
/// code whose detail is a consent entry, the one detail of its pair, the
/// identifier of that contract, whatever entry the expectation holds.
fn pair_detail(code: &str, detail: Json) -> Json {
    use equipage_contract::code::ErrorCode;
    use equipage_contract::detail::DetailShape;
    let consent = ErrorCode::parse(code)
        .is_some_and(|code| code.entry().detail == Some(DetailShape::Consent));
    match detail {
        Json::Object(_) if consent => Json::String(DetailShape::Consent.name().to_string()),
        other => other,
    }
}

// The coverage.

/// What a disposition covers.
enum Subject<'a> {
    Line(&'a str),
    Pair(&'a str, &'a Json),
    Rule(&'a str),
}

impl Subject<'_> {
    fn covered_by(&self, facts: &VectorFacts) -> bool {
        match self {
            Subject::Line(id) => facts.coverage.contains(*id),
            Subject::Pair(code, detail) => facts
                .pairs
                .contains(&((*code).to_string(), compact(detail))),
            Subject::Rule(rule) => facts.rules.contains(*rule),
        }
    }

    fn what(&self) -> &'static str {
        match self {
            Subject::Line(_) => "in its `coverage`",
            Subject::Pair(..) => "as the code and detail of an expectation",
            Subject::Rule(_) => "in its `rules`",
        }
    }
}

/// One shard as read: its shown path, its record and its ticket number.
struct Shard {
    path: String,
    record: String,
    ticket: String,
    document: Json,
}

/// The entries of a directory, sorted by name, each with the metadata of
/// the entry itself (a link is not followed); none when it does not exist.
/// A directory that cannot be listed is a finding at `shown`.
fn list(path: &Path, shown: &str, out: &mut Outcome) -> Vec<(String, std::fs::Metadata)> {
    if !path.exists() {
        return Vec::new();
    }
    let entries = std::fs::read_dir(path).and_then(|entries| {
        entries
            .map(|entry| {
                let entry = entry?;
                let meta = std::fs::symlink_metadata(entry.path())?;
                Ok((entry.file_name().to_string_lossy().into_owned(), meta))
            })
            .collect::<std::io::Result<Vec<_>>>()
    });
    match entries {
        Ok(mut found) => {
            found.sort_by(|a, b| a.0.cmp(&b.0));
            found
        }
        Err(error) => {
            out.violations.push(Violation::new(
                shown,
                RULE_COVERAGE,
                format!("cannot be listed, so nothing in it is judged: {error}"),
            ));
            Vec::new()
        }
    }
}

/// Lists the shards; anything else under `records/` is red.
fn shards(dir: &Path, out: &mut Outcome) -> Option<Vec<Shard>> {
    let records = dir.join("records");
    let listed = list(&records, &shown("records"), out);
    for (name, meta) in listed {
        let fits = (name == "lock.json" && meta.is_file()) || (name == "coverage" && meta.is_dir());
        if !fits {
            out.violations.push(Violation::new(
                shown(&format!("records/{name}")),
                RULE_COVERAGE,
                "records/ holds lock.json and the directory coverage/ alone",
            ));
        }
    }
    let base = dir.join(SHARDS);
    if !base.is_dir() {
        out.violations.push(Violation::new(
            shown(SHARDS),
            RULE_COVERAGE,
            "the coverage shards are missing: nothing of the annex is covered",
        ));
        return None;
    }
    let mut found = Vec::new();
    for (record, meta) in list(&base, &shown(SHARDS), out) {
        let record_path = shown(&format!("{SHARDS}/{record}"));
        if !meta.is_dir() || record.len() != 4 || !record.bytes().all(|b| b.is_ascii_digit()) {
            out.violations.push(Violation::new(
                &record_path,
                RULE_COVERAGE,
                "coverage/ holds one directory per record, named by its four digits",
            ));
            continue;
        }
        for (name, meta) in list(&base.join(&record), &record_path, out) {
            let path = format!("{record_path}/{name}");
            let ticket = name.strip_suffix(".json").filter(|stem| {
                !stem.is_empty()
                    && !stem.starts_with('0')
                    && stem.bytes().all(|b| b.is_ascii_digit())
            });
            let Some(ticket) = ticket.filter(|_| meta.is_file()) else {
                out.violations.push(Violation::new(
                    &path,
                    RULE_COVERAGE,
                    "a shard is a file `<ticket number>.json`",
                ));
                continue;
            };
            let Some(document) = read(&base.join(&record).join(&name), &path, Role::Registry, out)
            else {
                continue;
            };
            found.push(Shard {
                path,
                record: record.clone(),
                ticket: format!("#{ticket}"),
                document,
            });
        }
    }
    Some(found)
}

/// One entry of a shard, keyed for the rule "exactly once".
struct Found<'a> {
    shard: &'a Shard,
    entry: &'a Json,
}

fn coverage(
    inputs: &Inputs<'_>,
    dir: &Path,
    vectors: &BTreeMap<String, VectorFacts>,
    published: &Defined,
    judged: &mut Judged,
    out: &mut Outcome,
) {
    let annex_path = format!("{RECORDS}/{ANNEX}");
    let annex = match std::fs::read_to_string(inputs.root.join(&annex_path)) {
        Ok(text) => match annex_lines(&text) {
            Ok(lines) if lines.is_empty() => {
                out.violations.push(Violation::new(
                    &annex_path,
                    RULE_COVERAGE,
                    "the annex holds no line: the coverage judges nothing",
                ));
                Vec::new()
            }
            Ok(lines) => lines,
            Err(error) => {
                out.violations
                    .push(Violation::new(&annex_path, RULE_COVERAGE, error));
                Vec::new()
            }
        },
        Err(error) => {
            out.violations.push(Violation::new(
                &annex_path,
                RULE_COVERAGE,
                format!("cannot read the traceability annex: {error}"),
            ));
            Vec::new()
        }
    };
    let mut by_id: BTreeMap<&str, &AnnexLine> = BTreeMap::new();
    for line in &annex {
        if by_id.insert(line.id.as_str(), line).is_some() {
            out.violations.push(Violation::new(
                &annex_path,
                RULE_COVERAGE,
                format!("`{}` is written twice in the annex", line.id),
            ));
        }
    }
    // Record 0007 is read whatever the shards hold, and before they are
    // read: without its gates, an `open` entry added later would pass
    // unjudged, so a record 0007 that is missing or unreadable is red on
    // its own, once, even when the shards cannot be read.
    let open_points = match record_texts(inputs.root).get("0007") {
        Some(text) => open_points(text),
        None => Err("record 0007 is not under docs/adr, or cannot be read as text".to_string()),
    };
    if let Err(error) = &open_points {
        out.violations.push(Violation::new(
            RECORDS,
            RULE_COVERAGE,
            format!("{error}: no `open` entry of the shards is judged"),
        ));
    }
    let Some(shards) = shards(dir, out) else {
        return;
    };
    judged.shards = shards.len();
    let mut lines: BTreeMap<String, Vec<Found<'_>>> = BTreeMap::new();
    let mut pairs: BTreeMap<(String, String), Vec<Found<'_>>> = BTreeMap::new();
    let mut rules: BTreeMap<String, Vec<Found<'_>>> = BTreeMap::new();
    for shard in &shards {
        validate_into(
            inputs.registry,
            COVERAGE_SCHEMA,
            &shard.document,
            Context::default(),
            &shard.path,
            RULE_COVERAGE,
            "",
            out,
        );
        let member = |name: &str| shard.document.get(name).and_then(Json::as_str);
        if member("record") != Some(shard.record.as_str()) {
            out.violations.push(Violation::new(
                &shard.path,
                RULE_COVERAGE,
                format!(
                    "its `record` is not `{}`, the name of its directory",
                    shard.record
                ),
            ));
        }
        if member("ticket") != Some(shard.ticket.as_str()) {
            out.violations.push(Violation::new(
                &shard.path,
                RULE_COVERAGE,
                format!(
                    "its `ticket` is not `{}`, the name of its file",
                    shard.ticket
                ),
            ));
        }
        let entries = |name: &str| {
            shard
                .document
                .get(name)
                .and_then(Json::as_array)
                .unwrap_or(&[])
        };
        for entry in entries("lines") {
            if let Some(id) = entry.get("line").and_then(Json::as_str) {
                lines
                    .entry(id.to_string())
                    .or_default()
                    .push(Found { shard, entry });
            }
        }
        for entry in entries("pairs") {
            if let Some(code) = entry.get("code").and_then(Json::as_str) {
                let detail = entry.get("detail").cloned().unwrap_or(Json::Null);
                pairs
                    .entry((code.to_string(), compact(&detail)))
                    .or_default()
                    .push(Found { shard, entry });
            }
        }
        for entry in entries("rules") {
            if let Some(rule) = entry.get("rule").and_then(Json::as_str) {
                rules
                    .entry(rule.to_string())
                    .or_default()
                    .push(Found { shard, entry });
            }
        }
    }
    let shards_path = shown(SHARDS);
    let judge = Judge {
        vectors,
        root: dir,
        open_points: open_points.as_ref().ok(),
    };

    // The lines of the annex.
    for line in &annex {
        if !lines.contains_key(&line.id) {
            out.violations.push(Violation::new(
                &shards_path,
                RULE_COVERAGE,
                format!("`{}` of the annex is in no shard", line.id),
            ));
        }
    }
    for (id, found) in &lines {
        let Some(first) = once(id, found, out) else {
            continue;
        };
        let Some(line) = by_id.get(id.as_str()) else {
            out.violations.push(Violation::new(
                &first.shard.path,
                RULE_COVERAGE,
                format!("`{id}` is no line of the annex"),
            ));
            continue;
        };
        judged.lines += 1;
        in_record(first, &id[..4], id, out);
        let cell = |name: &str| first.entry.get(name).and_then(Json::as_str);
        if cell("ticket") != Some(line.ticket.as_str()) {
            out.violations.push(Violation::new(
                &first.shard.path,
                RULE_COVERAGE,
                format!(
                    "`{id}`: its ticket is `{}`, where the annex writes `{}`",
                    cell("ticket").unwrap_or("nothing"),
                    line.ticket
                ),
            ));
        }
        if cell("witness") != line.witness.as_deref() {
            out.violations.push(Violation::new(
                &first.shard.path,
                RULE_COVERAGE,
                match &line.witness {
                    Some(witness) => format!(
                        "`{id}`: its witness is `{}`, where the annex writes `{witness}`",
                        cell("witness").unwrap_or("nothing")
                    ),
                    None => format!("`{id}` is no code entry: it has no witness"),
                },
            ));
        }
        let disposition = first.entry.get("disposition");
        match (line.kind, disposition) {
            ('V', None) => out.violations.push(Violation::new(
                &first.shard.path,
                RULE_COVERAGE,
                format!("`{id}` is a Verification row without a disposition"),
            )),
            ('V', Some(disposition)) => {
                judged.rows += 1;
                let not_data = disposition.get("not-data").and_then(Json::as_str);
                match (line.ticket.strip_prefix(NOT_LOT_1), not_data) {
                    (Some(lot), Some(written)) if lot == written && first.entry.get("share").is_some() => out.violations.push(Violation::new(
                        &first.shard.path,
                        RULE_COVERAGE,
                        format!("`{id}`: the annex gives it to {lot}, with no share in lot 1: it carries no `share`"),
                    )),
                    (Some(lot), Some(written)) if lot == written => {}
                    (Some(lot), _) => out.violations.push(Violation::new(
                        &first.shard.path,
                        RULE_COVERAGE,
                        format!("`{id}`: the annex gives it to {lot}: its disposition is `not-data` `{lot}`, with its reason"),
                    )),
                    (None, Some(_)) if first.entry.get("share").is_none() => out.violations.push(Violation::new(
                        &first.shard.path,
                        RULE_COVERAGE,
                        format!("`{id}`: the annex gives it to a ticket of lot 1: it is no `not-data`, unless the share of lot 1 has landed and its `share` says so"),
                    )),
                    (None, Some(_)) => {}
                    (None, None) => {}
                }
                judge.disposition(first, &Subject::Line(id), disposition, judged, out);
            }
            (_, Some(_)) => out.violations.push(Violation::new(
                &first.shard.path,
                RULE_COVERAGE,
                format!("`{id}` is no Verification row: it has no disposition (a code's pairs have theirs)"),
            )),
            // A share is the landed part of a disposition still owed: a line
            // with no disposition has none to share.
            (_, None) if first.entry.get("share").is_some() => out.violations.push(Violation::new(
                &first.shard.path,
                RULE_COVERAGE,
                format!("`{id}` is no Verification row: it has no share, which is part of a disposition"),
            )),
            (_, None) => {}
        }
    }

    // The (code, detail) pairs.
    let mut expected: BTreeMap<(String, String), &Pair> = BTreeMap::new();
    for pair in &published.pairs {
        expected.insert((pair.code.clone(), compact(&pair.detail)), pair);
    }
    for (key, pair) in &expected {
        if !pairs.contains_key(key) {
            out.violations.push(Violation::new(
                &shards_path,
                RULE_COVERAGE,
                format!("the pair (`{}`, {}) is in no shard", pair.code, key.1),
            ));
        }
    }
    for (key, found) in &pairs {
        let label = format!("(`{}`, {})", key.0, key.1);
        let Some(first) = once(&label, found, out) else {
            continue;
        };
        let Some(pair) = expected.get(key) else {
            out.violations.push(Violation::new(
                &first.shard.path,
                RULE_COVERAGE,
                format!("{label} is no pair of the registry"),
            ));
            continue;
        };
        judged.pairs += 1;
        in_record(first, &pair.record, &label, out);
        let Some(disposition) = first.entry.get("disposition") else {
            continue;
        };
        if let Some(witness) = published.witnesses.get(&pair.code) {
            witness_rule(first, &label, witness, disposition, out);
        }
        judge.disposition(
            first,
            &Subject::Pair(&pair.code, &pair.detail),
            disposition,
            judged,
            out,
        );
    }

    // The rules the registry cites.
    for rule in &published.rules {
        if !rules.contains_key(rule) {
            out.violations.push(Violation::new(
                &shards_path,
                RULE_COVERAGE,
                format!("the rule `{rule}`, which the registry cites, is in no shard"),
            ));
        }
    }
    for (rule, found) in &rules {
        let label = format!("`{rule}`");
        let Some(first) = once(&label, found, out) else {
            continue;
        };
        if !published.rules.contains(rule) {
            out.violations.push(Violation::new(
                &first.shard.path,
                RULE_COVERAGE,
                format!("{label} is cited by no entry of the registry"),
            ));
            continue;
        }
        judged.rules += 1;
        in_record(first, rule.get(..4).unwrap_or(""), &label, out);
        if let Some(disposition) = first.entry.get("disposition") {
            judge.disposition(first, &Subject::Rule(rule), disposition, judged, out);
        }
    }
}

/// The first place of an entry, when it is in exactly one shard; a
/// finding at each further place otherwise.
fn once<'a, 'b>(label: &str, found: &'b [Found<'a>], out: &mut Outcome) -> Option<&'b Found<'a>> {
    if found.len() > 1 {
        let places: Vec<&str> = found.iter().map(|f| f.shard.path.as_str()).collect();
        for further in &found[1..] {
            out.violations.push(Violation::new(
                &further.shard.path,
                RULE_COVERAGE,
                format!(
                    "{} is written {} times across the shards ({}): exactly once",
                    if label.starts_with(['`', '(']) {
                        label.to_string()
                    } else {
                        format!("`{label}`")
                    },
                    found.len(),
                    places.join(", ")
                ),
            ));
        }
        return None;
    }
    found.first()
}

/// An entry lies in the directory of its record.
fn in_record(found: &Found<'_>, record: &str, label: &str, out: &mut Outcome) {
    if found.shard.record != record {
        let label = if label.starts_with(['`', '(']) {
            label.to_string()
        } else {
            format!("`{label}`")
        };
        out.violations.push(Violation::new(
            &found.shard.path,
            RULE_COVERAGE,
            format!("{label} belongs to record {record}: its shard is under {SHARDS}/{record}/"),
        ));
    }
}

/// `lot 2`, `lots 4 and 5`.
fn lots(numbers: &[u16]) -> String {
    match numbers {
        [one] => format!("lot {one}"),
        [first, second] => format!("lots {first} and {second}"),
        _ => format!(
            "lots {}",
            numbers
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// A pair's disposition follows the witness of its code.
fn witness_rule(
    found: &Found<'_>,
    label: &str,
    witness: &Witness,
    disposition: &Json,
    out: &mut Outcome,
) {
    let waiver = disposition.get("waiver").and_then(Json::as_str);
    let planned = disposition.get("planned").and_then(Json::as_str);
    let host_data = disposition.get("host-data").is_some();
    let finding = match witness.kind {
        "waiver" => {
            let expected = lots(&witness.numbers);
            (waiver != Some(expected.as_str())).then(|| {
                format!("{label}: the registry waives its code to {expected}: its disposition is `waiver` `{expected}`, with its reason")
            })
        }
        kind => {
            let tickets: Vec<String> = witness.numbers.iter().map(|n| format!("#{n}")).collect();
            if waiver.is_some() {
                Some(format!(
                    "{label}: the registry gives its code a {kind} witness, no waiver"
                ))
            } else if host_data && kind != "host-data" {
                Some(format!(
                    "{label}: the registry gives its code a {kind} witness, no host data"
                ))
            } else {
                planned
                    .filter(|planned| !tickets.iter().any(|ticket| ticket == planned))
                    .map(|planned| {
                        format!(
                            "{label}: planned for {planned}, which is no witness ticket of its code ({})",
                            tickets.join(", ")
                        )
                    })
            }
        }
    };
    if let Some(finding) = finding {
        out.violations
            .push(Violation::new(&found.shard.path, RULE_COVERAGE, finding));
    }
}

struct Judge<'a> {
    vectors: &'a BTreeMap<String, VectorFacts>,
    root: &'a Path,
    /// The points record 0007 still lists under "What stays open"; none
    /// when they were not read, which is reported once for the record.
    open_points: Option<&'a BTreeSet<String>>,
}

impl Judge<'_> {
    /// The vectors a disposition or a share names hold their subject: each
    /// exists, none is blocked, and each names the subject as a vector
    /// disposition must. `whose` prefixes the vector in a finding, so that
    /// a share's vector reads apart from the disposition's.
    fn vectors_hold(
        &self,
        label: &str,
        whose: &str,
        subject: &Subject<'_>,
        ids: &[Json],
        push: &mut impl FnMut(String),
    ) {
        for id in ids.iter().filter_map(Json::as_str) {
            match self.vectors.get(id) {
                None => push(format!("{label}: {whose}`{id}` is no vector")),
                Some(facts) => {
                    if let Some(decision) = &facts.blocked {
                        push(format!(
                            "{label}: {whose}`{id}` is blocked, it waits for {decision}: a blocked vector counts as no coverage"
                        ));
                    }
                    if !subject.covered_by(facts) {
                        push(format!(
                            "{label}: {whose}`{id}` does not name it {}",
                            subject.what()
                        ));
                    }
                }
            }
        }
    }

    /// The rules every disposition keeps, whatever it covers.
    fn disposition(
        &self,
        found: &Found<'_>,
        subject: &Subject<'_>,
        disposition: &Json,
        judged: &mut Judged,
        out: &mut Outcome,
    ) {
        let label = match subject {
            Subject::Line(id) => format!("`{id}`"),
            Subject::Pair(code, detail) => format!("(`{code}`, {})", compact(detail)),
            Subject::Rule(rule) => format!("`{rule}`"),
        };
        let path = &found.shard.path;
        let mut push = |detail: String| {
            out.violations
                .push(Violation::new(path, RULE_COVERAGE, detail));
        };
        if let Some(share) = found.entry.get("share") {
            if disposition.get("guard").is_some() || disposition.get("vectors").is_some() {
                push(format!(
                    "{label}: a `share` names what has landed of an entry still owed: its disposition names what owes the rest, never a guard or vectors, which claim the whole"
                ));
            }
            for item in share.as_array().unwrap_or(&[]) {
                for guard in item
                    .get("guard")
                    .and_then(Json::as_array)
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(Json::as_str)
                {
                    if !GUARDS.contains(&guard) {
                        push(format!(
                            "{label}: the share's `{guard}` is no member of the gate and no rule of the lint"
                        ));
                    }
                }
                if let Some(ids) = item.get("vectors").and_then(Json::as_array) {
                    self.vectors_hold(&label, "the share's ", subject, ids, &mut push);
                }
            }
        }
        if let Some(ids) = disposition.get("vectors").and_then(Json::as_array) {
            judged.by_vectors += 1;
            self.vectors_hold(&label, "", subject, ids, &mut push);
        }
        for guard in disposition
            .get("guard")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(Json::as_str)
        {
            if !GUARDS.contains(&guard) {
                push(format!(
                    "{label}: `{guard}` is no member of the gate and no rule of the lint"
                ));
            }
        }
        if let Some(ticket) = disposition.get("planned").and_then(Json::as_str)
            && ticket != found.shard.ticket
        {
            push(format!(
                "{label}: planned for {ticket}, in the shard of {}: a planned entry lives in the shard of the ticket that fills it",
                found.shard.ticket
            ));
        }
        // An `open` entry names a point record 0007 still lists: once the
        // owner answers, the entry is owed its disposition. The threat is
        // an honest contributor's mistake, a row left open after its answer
        // landed; a point added back to the record to keep a row open is
        // caught by review. The lint holds that the point is still open;
        // whether the point concerns the row is the reviewer's to judge.
        if let Some(point) = disposition.get("open").and_then(Json::as_str)
            && let Some(points) = self.open_points
            && !points.contains(point)
        {
            push(format!(
                "{label}: open on `{point}`, which record 0007 no longer lists under \"What stays open\": the entry is owed its disposition"
            ));
        }
        if let Some(file) = disposition.get("host-data").and_then(Json::as_str) {
            let is_table = file.starts_with("hosts/") && file.ends_with("/efforts.json");
            if !is_table || !self.root.join(file).is_file() {
                push(format!(
                    "{label}: `{file}` is no host table of {CONFORMANCE}/hosts/"
                ));
            }
        }
    }
}

// The state of each contract.

/// What the state of a contract is computed from, besides its row.
pub struct Facts<'a> {
    /// Each contract schema that exists, by file name: those the rows
    /// name and those they reach by `$ref`.
    pub schemas: &'a BTreeMap<String, Json>,
    /// The operations whose input and expect schemas exist.
    pub operations: &'a BTreeSet<String>,
    /// Each operation's blocked vectors: identifier and decision.
    pub blocked: &'a BTreeMap<String, Vec<(String, String)>>,
    /// Each code: `None` when confirmed, else its decision.
    pub status: &'a BTreeMap<String, Option<String>>,
    pub cells: &'a BTreeMap<String, Vec<(String, String)>>,
}

/// What a contract waits for, in words; frozen when empty.
pub fn contract_reasons(row: &Json, facts: &Facts<'_>) -> Vec<String> {
    let strings = |name: &str| -> Vec<&str> {
        row.get(name)
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(Json::as_str)
            .collect()
    };
    let mut reasons = Vec::new();
    let named = strings("schemas");
    for schema in &named {
        match facts.schemas.get(*schema) {
            None => reasons.push(format!("the schema `{schema}` does not exist")),
            Some(document) => {
                let mut marks = Vec::new();
                provisional_marks(document, "", &mut marks);
                for (at, decision) in marks {
                    reasons.push(format!(
                        "`{schema}` {at} carries `x-provisional` {decision}"
                    ));
                }
            }
        }
    }
    // A contract depends on every schema its schemas reach by `$ref`, so a
    // mark in a shared definition keeps open each contract that reaches
    // it. The threat is an honest contributor's mistake: a mark placed in
    // a schema no row names, such as `scalars.schema.json`. A deliberate
    // bypass (a reference rewritten to dodge the walk) is caught by
    // review. The row's schemas are walked as one closure, so each
    // reached schema and each dangling reference is reported once.
    let Reach { reached, dangling } = reached_schemas(&named, facts.schemas);
    for (holder, at, reference) in dangling {
        let via = reached
            .get(holder)
            .map(|source| format!(", reached from `{source}`"))
            .unwrap_or_default();
        reasons.push(format!(
            "`{holder}` {at} refers to `{reference}`, which names no contract schema{via}"
        ));
    }
    for (name, source) in &reached {
        let mut marks = Vec::new();
        provisional_marks(&facts.schemas[*name], "", &mut marks);
        for (at, decision) in marks {
            reasons.push(format!(
                "`{name}` {at} carries `x-provisional` {decision}, reached from `{source}`"
            ));
        }
    }
    for operation in strings("operations") {
        if !facts.operations.contains(operation) {
            reasons.push(format!(
                "the operation `{operation}` has no input and expect schemas"
            ));
        }
        let row = facts.cells.get(operation);
        for binding in BINDINGS {
            let cell = row
                .and_then(|row| row.iter().find(|(name, _)| name == binding))
                .map(|(_, cell)| cell.as_str());
            match cell {
                Some("must-run" | "not-assigned") => {}
                Some(other) => {
                    reasons.push(format!("the cell `{operation}` / `{binding}` is `{other}`"))
                }
                None => reasons.push(format!("the cell `{operation}` / `{binding}` is missing")),
            }
        }
        for (id, decision) in facts.blocked.get(operation).into_iter().flatten() {
            reasons.push(format!(
                "the vector `{id}` of `{operation}` is blocked: it waits for {decision}"
            ));
        }
    }
    for code in strings("codes") {
        match facts.status.get(code) {
            None => reasons.push(format!("the code `{code}` is not in the registry")),
            Some(Some(decision)) => reasons.push(format!(
                "the code `{code}` is not confirmed: it waits for {decision}"
            )),
            Some(None) => {}
        }
    }
    for pending in strings("pending") {
        reasons.push(format!("the refusal `{pending}` waits for a name"));
    }
    if row.get("pending").and_then(Json::as_array).is_none() {
        reasons.push("its row has no array `pending`".to_string());
    }
    reasons
}

/// The document a `$ref` names, as `Registry::resolve` reads it: the part
/// before `#`, empty for the document that holds the reference.
fn referenced_id(reference: &str) -> &str {
    reference.split_once('#').map_or(reference, |(id, _)| id)
}

/// What the schemas of a row reach by `$ref`.
struct Reach<'a> {
    /// Each reached schema, the sources apart, with the source it is
    /// reported through.
    reached: BTreeMap<&'a str, &'a str>,
    /// Each reference that names no contract schema: the schema that
    /// holds it, where, and the reference.
    dangling: Vec<(&'a str, String, String)>,
}

/// Every contract schema that `sources` reach by `$ref`, transitively,
/// the sources apart, each with the source it is reported through; and
/// each reference on the way that names no contract schema: the schema
/// that holds it, where, and the reference, sorted. The sources are
/// walked in sorted order as one closure: a schema is followed once, so a
/// cycle ends and a reference is recorded once, and a schema reached
/// from several sources is reported through the first of them, in sorted
/// order, that reaches it. Lint rule 2 refuses a reference that names no
/// schema loaded; this walk only refuses to call frozen what it could not
/// read.
fn reached_schemas<'a>(sources: &[&'a str], schemas: &'a BTreeMap<String, Json>) -> Reach<'a> {
    let by_id: BTreeMap<&str, &str> = schemas
        .iter()
        .filter_map(|(name, document)| Some((document.get("$id")?.as_str()?, name.as_str())))
        .collect();
    let sorted: BTreeSet<&'a str> = sources.iter().copied().collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut reached = BTreeMap::new();
    let mut dangling = Vec::new();
    for &source in &sorted {
        if !seen.insert(source) {
            continue;
        }
        let mut pending = vec![source];
        while let Some(name) = pending.pop() {
            let Some(document) = schemas.get(name) else {
                continue;
            };
            let mut references = Vec::new();
            crate::schema::collect_references(document, "", &mut references);
            for (at, reference) in references {
                let id = referenced_id(&reference);
                if id.is_empty() {
                    continue;
                }
                match by_id.get(id) {
                    None => {
                        let at = if at.is_empty() { "/".to_string() } else { at };
                        dangling.push((name, at, reference));
                    }
                    Some(target) => {
                        if seen.insert(target) {
                            reached.insert(*target, source);
                            pending.push(target);
                        }
                    }
                }
            }
        }
    }
    for source in &sorted {
        reached.remove(source);
    }
    dangling.sort();
    Reach { reached, dangling }
}

/// Every `x-provisional` of a schema document: where, and its decision.
/// Each member is read as `schema::member` reads it, as the references
/// are: the values of `const` and `enum` are data, so a member named
/// `x-provisional` there is no mark; the keys of `properties` and `$defs`
/// are names, so a property named `const` is a schema. `default` and
/// `examples`, also data, are refused by lint rule 2.
fn provisional_marks(value: &Json, at: &str, marks: &mut Vec<(String, String)>) {
    match value {
        Json::Object(members) => {
            for (key, value) in members {
                let here = crate::value::child(at, key);
                match crate::schema::member(key, value) {
                    Member::Data => {}
                    Member::Named(named) => {
                        for (name, schema) in named {
                            provisional_marks(schema, &crate::value::child(&here, name), marks);
                        }
                    }
                    Member::Walked if key == crate::schema::ANNOTATION => {
                        let decision = value.as_str().unwrap_or("an unnamed decision");
                        marks.push((
                            if at.is_empty() {
                                "/".to_string()
                            } else {
                                at.to_string()
                            },
                            decision.to_string(),
                        ));
                    }
                    Member::Walked => provisional_marks(value, &here, marks),
                }
            }
        }
        Json::Array(items) => {
            for (position, item) in items.iter().enumerate() {
                provisional_marks(item, &crate::value::index(at, position), marks);
            }
        }
        _ => {}
    }
}

/// The state of each contract, and the `$id` of each contract schema that
/// exists, named or reached, with its file name.
fn states(
    inputs: &Inputs<'_>,
    dir: &Path,
    vectors: &BTreeMap<String, VectorFacts>,
    contracts: &[Json],
    status: &BTreeMap<String, Option<String>>,
) -> (States, SchemasById, BTreeSet<String>) {
    let mut schemas = BTreeMap::new();
    let mut ids = BTreeMap::new();
    let mut operations = BTreeSet::new();
    for row in contracts {
        for name in row
            .get("schemas")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(Json::as_str)
        {
            let full = inputs.root.join(CONTRACT_SCHEMAS).join(name);
            if let Ok(document) = reader::read_file(&full, Role::Schema) {
                schemas.insert(name.to_string(), document);
            }
        }
        for operation in row
            .get("operations")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(Json::as_str)
        {
            let base = dir.join("format/operations").join(operation);
            if base.join("input.schema.json").is_file() && base.join("expect.schema.json").is_file()
            {
                operations.insert(operation.to_string());
            }
        }
    }
    // The contract schemas the named ones reach by `$ref`, from the
    // registry lint rule 2 loaded: `contract_reasons` reads their marks.
    let prefix = format!("{CONTRACT_SCHEMAS}/");
    let mut pending: Vec<String> = schemas.keys().cloned().collect();
    while let Some(name) = pending.pop() {
        let mut references = Vec::new();
        crate::schema::collect_references(&schemas[&name], "", &mut references);
        for (_, reference) in references {
            let id = referenced_id(&reference);
            let (Some(path), Some(document)) =
                (inputs.registry.path_of(id), inputs.registry.document(id))
            else {
                continue;
            };
            if let Some(file) = path.strip_prefix(&prefix)
                && !schemas.contains_key(file)
            {
                schemas.insert(file.to_string(), document.clone());
                pending.push(file.to_string());
            }
        }
    }
    // A reduction may name a member of any of these, named or reached.
    for (name, document) in &schemas {
        if let Some(id) = document.get("$id").and_then(Json::as_str) {
            ids.insert(id.to_string(), (name.clone(), document.clone()));
        }
    }
    let mut blocked: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (id, facts) in vectors {
        if let Some(decision) = &facts.blocked {
            for operation in &facts.operations {
                blocked
                    .entry(operation.clone())
                    .or_default()
                    .push((id.clone(), decision.clone()));
            }
        }
    }
    let facts = Facts {
        schemas: &schemas,
        operations: &operations,
        blocked: &blocked,
        status,
        cells: inputs.cells,
    };
    let states = contracts
        .iter()
        .map(|row| {
            let name = row
                .get("contract")
                .and_then(Json::as_str)
                .unwrap_or("a row without a name")
                .to_string();
            (name, contract_reasons(row, &facts))
        })
        .collect();
    let open_operations = contracts
        .iter()
        .flat_map(|row| {
            row.get("operations")
                .and_then(Json::as_array)
                .unwrap_or(&[])
                .iter()
                .filter_map(Json::as_str)
        })
        .filter(|operation| operation_open(operation, &facts))
        .map(str::to_string)
        .collect();
    (states, ids, open_operations)
}

/// Whether an operation keeps its contracts open on its own: it has no
/// input and expect schemas, a cell of it is not filled, or a vector of it
/// is blocked.
fn operation_open(operation: &str, facts: &Facts<'_>) -> bool {
    let row = facts.cells.get(operation);
    let unfilled = BINDINGS.iter().any(|binding| {
        !matches!(
            row.and_then(|row| row.iter().find(|(name, _)| name == binding))
                .map(|(_, cell)| cell.as_str()),
            Some("must-run" | "not-assigned")
        )
    });
    !facts.operations.contains(operation)
        || unfilled
        || facts
            .blocked
            .get(operation)
            .is_some_and(|ids| !ids.is_empty())
}

/// The text of each decision record under `docs/adr`, its annex apart,
/// by its four digits; a record that cannot be read is absent, and the
/// lock reports it.
fn record_texts(root: &Path) -> BTreeMap<String, String> {
    let mut texts = BTreeMap::new();
    if let Ok((files, _)) = record_files(root) {
        for (name, _) in files {
            if name == ANNEX {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(root.join(RECORDS).join(&name)) {
                texts.insert(name[..4].to_string(), text);
            }
        }
    }
    texts
}

/// The subsections of "What stays open" whose points a reduction may
/// answer: those that block a freeze or the close of the lot. The points
/// that block nothing are never a gate.
pub const GATE_SUBSECTIONS: [&str; 2] = [
    "*These block a freeze or the close of the lot.*",
    "*These amend a record.*",
];

/// What the line of a heading of [`GATE_SUBSECTIONS`] says, right after the
/// heading, when its last point is answered.
const NO_POINT: &str = " No point is open.";

/// The gates a record still lists under "What stays open": the first
/// cell of each table row that is a decision identifier
/// ([`crate::schema::DECISION`]), in a subsection
/// of [`GATE_SUBSECTIONS`]; a row before any subsection, or under another
/// one, is no gate. Each heading of [`GATE_SUBSECTIONS`] is found exactly
/// once there and holds one point at least, or says that no point is open,
/// never both; or the gates are not read: a heading reworded or a table
/// that is lost would otherwise drop its points without a word.
pub fn open_points(text: &str) -> Result<BTreeSet<String>, String> {
    let mut points = BTreeSet::new();
    let mut found = [0usize; GATE_SUBSECTIONS.len()];
    let mut held = [0usize; GATE_SUBSECTIONS.len()];
    let mut answered = [false; GATE_SUBSECTIONS.len()];
    let mut inside = false;
    let mut gate: Option<usize> = None;
    for line in text.lines() {
        if line.starts_with("**What stays open") {
            inside = true;
            continue;
        }
        if line.starts_with("## ") {
            inside = false;
        }
        if !inside {
            continue;
        }
        if line.starts_with("*These ") {
            gate = GATE_SUBSECTIONS
                .iter()
                .position(|heading| line.starts_with(heading));
            if let Some(index) = gate {
                found[index] += 1;
                answered[index] = line[GATE_SUBSECTIONS[index].len()..].starts_with(NO_POINT);
            }
            continue;
        }
        let Some(index) = gate else {
            continue;
        };
        // A row is any line that opens with a pipe, its first cell trimmed:
        // `|R4|` and `| R4 |` are the same row in Markdown. The cell is a
        // point when it is a decision identifier, in the one grammar of
        // `schema::DECISION`, which an `x-provisional` mark uses too.
        let Some(rest) = line.trim_start().strip_prefix('|') else {
            continue;
        };
        let cell = rest.split('|').next().unwrap_or_default().trim();
        if is_decision(cell) {
            held[index] += 1;
            points.insert(cell.to_string());
        }
    }
    for (index, heading) in GATE_SUBSECTIONS.iter().enumerate() {
        if found[index] != 1 {
            return Err(format!(
                "the heading {heading} is found {} time(s) under \"What stays open\", where it is found once: the gates are not read",
                found[index]
            ));
        }
        if held[index] == 0 && !answered[index] {
            return Err(format!(
                "the subsection {heading} of \"What stays open\" holds no point and does not say so: the gates are not read"
            ));
        }
        if held[index] > 0 && answered[index] {
            return Err(format!(
                "the subsection {heading} of \"What stays open\" holds {} point(s) and says that none is open: the gates are not read",
                held[index]
            ));
        }
    }
    Ok(points)
}

/// The rules of a record, as `<record>#<rule>` cites them: in its section
/// "Decision", each numbered section (`### 3. …` gives `3`), each
/// numbered rule at the start of a line, under its section (`3.2`) or
/// alone when the record numbers no section (`40`), and each lettered
/// step the rule writes in its text, as the first cell of a table row
/// (`| f |` gives `2.4.f`) or an indented item (`   f. `).
pub fn record_rules(text: &str) -> BTreeSet<String> {
    let mut rules = BTreeSet::new();
    let mut inside = false;
    let mut section: Option<String> = None;
    let mut rule_of_steps: Option<String> = None;
    let step = |line: &str| -> Option<char> {
        let body = line.trim_start();
        if body.len() == line.len() {
            return None;
        }
        let mut chars = body.chars();
        let letter = chars.next().filter(char::is_ascii_lowercase)?;
        let rest = chars.as_str();
        (rest.starts_with(". ") || rest.starts_with(") ")).then_some(letter)
    };
    let table_step = |line: &str| -> Option<char> {
        let cell = line
            .trim_start()
            .strip_prefix('|')?
            .split('|')
            .next()?
            .trim();
        let mut chars = cell.chars();
        let letter = chars.next().filter(char::is_ascii_lowercase)?;
        chars.next().is_none().then_some(letter)
    };
    let number = |line: &str| -> Option<String> {
        let digits: String = line.chars().take_while(char::is_ascii_digit).collect();
        (!digits.is_empty() && line[digits.len()..].starts_with(". ")).then_some(digits)
    };
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.trim() == "Decision";
            section = None;
            rule_of_steps = None;
            continue;
        }
        if !inside {
            continue;
        }
        if let Some(title) = line.strip_prefix("### ") {
            rule_of_steps = None;
            section = number(title);
            if let Some(section) = &section {
                rules.insert(section.clone());
            }
            continue;
        }
        if let Some(rule) = number(line) {
            let rule = match &section {
                Some(section) => format!("{section}.{rule}"),
                None => rule,
            };
            rules.insert(rule.clone());
            rule_of_steps = Some(rule);
            continue;
        }
        if let Some(rule) = &rule_of_steps
            && let Some(letter) = step(line).or_else(|| table_step(line))
        {
            rules.insert(format!("{rule}.{letter}"));
        }
    }
    rules
}

/// Whether `<record>#<rule>` names a rule, or a lettered step of a rule,
/// that its record writes.
fn rule_exists(cited: &str, records: &BTreeMap<String, BTreeSet<String>>) -> bool {
    cited
        .split_once('#')
        .and_then(|(record, rule)| records.get(record).map(|rules| rules.contains(rule)))
        .unwrap_or(false)
}

/// What a reduction is judged against.
pub struct Ground<'a> {
    pub contracts: &'a [Json],
    pub states: &'a [(String, Vec<String>)],
    pub schemas: &'a SchemasById,
    /// The operations that keep a contract open on their own.
    pub open_operations: &'a BTreeSet<String>,
    pub vectors: &'a BTreeMap<String, VectorFacts>,
    /// The points record 0007 still lists under "What stays open".
    pub open_points: &'a BTreeSet<String>,
    /// The rules of each record, by its four digits.
    pub record_rules: &'a BTreeMap<String, BTreeSet<String>>,
}

/// Lint rule 11 (b) over `reductions.json`: each entry answers a gate
/// that record 0007 still lists as open, omits rules that exist, leaves
/// out an operation or a member that keeps an open contract open, names
/// only blocked vectors, and names the lot 2 tickets it blocks.
pub fn reduction_findings(document: &Json, ground: &Ground<'_>) -> Vec<String> {
    let open: BTreeSet<&str> = ground
        .states
        .iter()
        .filter(|(_, reasons)| !reasons.is_empty())
        .map(|(name, _)| name.as_str())
        .collect();
    let listing = |member: &str, value: &str| -> Vec<&str> {
        ground
            .contracts
            .iter()
            .filter(|row| {
                row.get(member)
                    .and_then(Json::as_array)
                    .is_some_and(|items| items.iter().any(|item| item.as_str() == Some(value)))
            })
            .filter_map(|row| row.get("contract").and_then(Json::as_str))
            .collect()
    };
    // A contract owns the schemas it names and those they reach by `$ref`:
    // a reduction may leave out a member of a shared definition.
    let by_name: BTreeMap<String, Json> = ground
        .schemas
        .values()
        .map(|(name, document)| (name.clone(), document.clone()))
        .collect();
    let owners_of = |schema: &str| -> Vec<&str> {
        ground
            .contracts
            .iter()
            .filter(|row| {
                row.get("schemas")
                    .and_then(Json::as_array)
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(Json::as_str)
                    .any(|named| {
                        named == schema
                            || reached_schemas(&[named], &by_name)
                                .reached
                                .contains_key(schema)
                    })
            })
            .filter_map(|row| row.get("contract").and_then(Json::as_str))
            .collect()
    };
    let mut findings = Vec::new();
    for (position, reduction) in document
        .get("reductions")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let at = format!("/reductions/{position}");
        match reduction.get("answer").and_then(Json::as_str) {
            Some(answer) if ground.open_points.contains(answer) => {}
            Some(answer) => findings.push(format!(
                "{at}/answer: `{answer}` is no point that record 0007 still lists under \"What stays open\""
            )),
            None => findings.push(format!("{at}/answer: it names no gate")),
        }
        for (index, rule) in reduction
            .get("omits")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .enumerate()
        {
            let Some(rule) = rule.as_str() else { continue };
            if !rule_exists(rule, ground.record_rules) {
                findings.push(format!(
                    "{at}/omits/{index}: `{rule}` is no rule of its record"
                ));
            }
        }
        let left_out = reduction.get("left_out");
        if let Some(operation) = left_out
            .and_then(|l| l.get("operation"))
            .and_then(Json::as_str)
        {
            let owners = listing("operations", operation);
            if owners.is_empty() {
                findings.push(format!(
                    "{at}/left_out: the operation `{operation}` belongs to no contract"
                ));
            } else if !owners.iter().any(|owner| open.contains(owner)) {
                findings.push(format!(
                    "{at}/left_out: the operation `{operation}` belongs to frozen contracts only ({}): the reduction names nothing open",
                    owners.join(", ")
                ));
            } else if !ground.open_operations.contains(operation) {
                findings.push(format!(
                    "{at}/left_out: the operation `{operation}` has its schemas, its cells filled and no blocked vector: it keeps nothing open"
                ));
            }
        } else if let Some(member) = left_out
            .and_then(|l| l.get("member"))
            .and_then(Json::as_str)
        {
            let Some(((name, schema), pointer)) = member
                .split_once('#')
                .and_then(|(id, pointer)| ground.schemas.get(id).map(|found| (found, pointer)))
            else {
                findings.push(format!(
                    "{at}/left_out: `{member}` names no schema of a contract that exists"
                ));
                continue;
            };
            let owners = owners_of(name);
            let selected = schema.pointer(pointer);
            if selected.is_none() {
                findings.push(format!(
                    "{at}/left_out: `{member}` names no member of `{name}`"
                ));
            }
            let mark = selected
                .and_then(|value| value.get(crate::schema::ANNOTATION))
                .and_then(Json::as_str);
            let answer = reduction.get("answer").and_then(Json::as_str);
            if !owners.iter().any(|owner| open.contains(owner)) {
                findings.push(format!(
                    "{at}/left_out: the member `{member}` belongs to frozen contracts only ({}): the reduction names nothing open",
                    owners.join(", ")
                ));
            } else if selected.is_some() && mark.is_none() {
                findings.push(format!(
                    "{at}/left_out: the member `{member}` carries no `x-provisional` of its own: it keeps nothing open"
                ));
            } else if let Some(mark) = mark
                && Some(mark) != answer
            {
                findings.push(format!(
                    "{at}/left_out: the member `{member}` waits for {mark}, not for the gate the reduction answers"
                ));
            }
        } else {
            findings.push(format!(
                "{at}/left_out: it names no operation and no member"
            ));
            continue;
        }
        for (index, id) in reduction
            .get("blocked_vectors")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .enumerate()
        {
            let Some(id) = id.as_str() else { continue };
            match ground.vectors.get(id) {
                None => findings.push(format!("{at}/blocked_vectors/{index}: `{id}` is no vector")),
                Some(facts) if facts.blocked.is_none() => findings.push(format!(
                    "{at}/blocked_vectors/{index}: `{id}` is not blocked"
                )),
                Some(_) => {}
            }
        }
        if reduction
            .get("blocked_tickets")
            .and_then(Json::as_array)
            .is_none_or(<[Json]>::is_empty)
        {
            findings.push(format!(
                "{at}/blocked_tickets: it names no lot 2 ticket that the gate blocks"
            ));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one pair of `consent_required` is covered by an expectation
    /// whatever entry its detail holds; no other code's detail is renamed.
    #[test]
    fn an_entry_of_consent_required_covers_its_one_pair() {
        let entry = json(vec![("resource", Json::String("llm-main".to_string()))]);
        assert_eq!(
            pair_detail("consent_required", entry.clone()),
            Json::String("equipage.consent/1".to_string())
        );
        let defined = Defined::from_crate();
        let pairs: Vec<&Json> = defined
            .pairs
            .iter()
            .filter(|pair| pair.code == "consent_required")
            .map(|pair| &pair.detail)
            .collect();
        assert_eq!(pairs, [&Json::String("equipage.consent/1".to_string())]);
        assert_eq!(pair_detail("state_conflict", entry.clone()), entry);
        assert_eq!(pair_detail("consent_required", Json::Null), Json::Null);
        let step = json(vec![("step", Json::Integer(6))]);
        assert_eq!(pair_detail("state_io", step.clone()), step);
    }

    fn json(members: Vec<(&str, Json)>) -> Json {
        Json::Object(
            members
                .into_iter()
                .map(|(name, value)| (name.to_string(), value))
                .collect(),
        )
    }

    fn strings(items: &[&str]) -> Json {
        Json::Array(
            items
                .iter()
                .map(|item| Json::String(item.to_string()))
                .collect(),
        )
    }

    /// One contract row: one schema, one operation, one code.
    fn row() -> Json {
        json(vec![
            ("contract", Json::String("equipage.mini/1".to_string())),
            ("schemas", strings(&["mini.schema.json"])),
            ("operations", strings(&["resolve"])),
            ("codes", strings(&["profile_invalid"])),
            ("pending", strings(&[])),
        ])
    }

    struct World {
        schemas: BTreeMap<String, Json>,
        operations: BTreeSet<String>,
        blocked: BTreeMap<String, Vec<(String, String)>>,
        status: BTreeMap<String, Option<String>>,
        cells: BTreeMap<String, Vec<(String, String)>>,
    }

    /// Everything the row names exists and nothing of it waits.
    fn world() -> World {
        let schema = json(vec![(
            "properties",
            json(vec![(
                "name",
                json(vec![(
                    "$comment",
                    Json::String("0003#1 A name.".to_string()),
                )]),
            )]),
        )]);
        World {
            schemas: [("mini.schema.json".to_string(), schema)].into(),
            operations: ["resolve".to_string()].into(),
            blocked: BTreeMap::new(),
            status: [("profile_invalid".to_string(), None)].into(),
            cells: [(
                "resolve".to_string(),
                BINDINGS
                    .iter()
                    .map(|binding| (binding.to_string(), "must-run".to_string()))
                    .collect(),
            )]
            .into(),
        }
    }

    fn reasons(world: &World) -> Vec<String> {
        contract_reasons(
            &row(),
            &Facts {
                schemas: &world.schemas,
                operations: &world.operations,
                blocked: &world.blocked,
                status: &world.status,
                cells: &world.cells,
            },
        )
    }

    #[test]
    fn a_contract_whose_parts_all_exist_and_wait_for_nothing_is_frozen() {
        assert_eq!(reasons(&world()), Vec::<String>::new());
    }

    #[test]
    fn a_property_that_carries_x_provisional_leaves_the_contract_open() {
        let mut world = world();
        world.schemas.insert(
            "mini.schema.json".to_string(),
            json(vec![(
                "properties",
                json(vec![(
                    "name",
                    json(vec![("x-provisional", Json::String("R3".to_string()))]),
                )]),
            )]),
        );
        assert_eq!(
            reasons(&world),
            ["`mini.schema.json` /properties/name carries `x-provisional` R3"]
        );
    }

    /// A schema document `$id` `urn:<name>` whose property `p` refers to
    /// `reference`, or carries `x-provisional` R3 when `reference` is `None`.
    fn linked(name: &str, reference: Option<&str>) -> Json {
        let property = match reference {
            Some(reference) => json(vec![("$ref", Json::String(reference.to_string()))]),
            None => json(vec![("x-provisional", Json::String("R3".to_string()))]),
        };
        json(vec![
            ("$id", Json::String(format!("urn:{name}"))),
            ("properties", json(vec![("p", property)])),
        ])
    }

    /// The reasons of `world` computed on another thread, which must end
    /// within ten seconds: a walk that does not end fails, never hangs.
    fn bounded_reasons(world: World) -> Vec<String> {
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = send.send(reasons(&world));
        });
        let reasons = receive.recv_timeout(std::time::Duration::from_secs(10));
        assert!(reasons.is_ok(), "the walk of the references does not end");
        reasons.unwrap_or_default()
    }

    #[test]
    fn a_mark_in_a_schema_reached_by_ref_leaves_the_contract_open() {
        let mut world = world();
        world.schemas.insert(
            "mini.schema.json".to_string(),
            linked("a", Some("urn:b#/$defs/d")),
        );
        world
            .schemas
            .insert("b.schema.json".to_string(), linked("b", None));
        assert_eq!(
            bounded_reasons(world),
            [
                "`b.schema.json` /properties/p carries `x-provisional` R3, reached from `mini.schema.json`"
            ]
        );
    }

    #[test]
    fn a_mark_two_references_away_leaves_the_contract_open() {
        let mut world = world();
        world
            .schemas
            .insert("mini.schema.json".to_string(), linked("a", Some("urn:b")));
        world
            .schemas
            .insert("b.schema.json".to_string(), linked("b", Some("urn:c")));
        world
            .schemas
            .insert("c.schema.json".to_string(), linked("c", None));
        assert_eq!(
            bounded_reasons(world),
            [
                "`c.schema.json` /properties/p carries `x-provisional` R3, reached from `mini.schema.json`"
            ]
        );
    }

    #[test]
    fn a_reference_beneath_a_property_named_enum_reaches_its_mark() {
        let mut world = world();
        world.schemas.insert(
            "mini.schema.json".to_string(),
            json(vec![
                ("$id", Json::String("urn:a".to_string())),
                (
                    "properties",
                    json(vec![(
                        "enum",
                        json(vec![("$ref", Json::String("urn:b".to_string()))]),
                    )]),
                ),
            ]),
        );
        world
            .schemas
            .insert("b.schema.json".to_string(), linked("b", None));
        assert_eq!(
            bounded_reasons(world),
            [
                "`b.schema.json` /properties/p carries `x-provisional` R3, reached from `mini.schema.json`"
            ]
        );
    }

    #[test]
    fn a_reference_two_named_schemas_reach_gives_one_reason() {
        let mut world = world();
        world.schemas.remove("mini.schema.json");
        world
            .schemas
            .insert("a.schema.json".to_string(), linked("a", Some("urn:b")));
        world
            .schemas
            .insert("b.schema.json".to_string(), linked("b", Some("urn:format")));
        let mut row = row();
        if let Json::Object(members) = &mut row {
            for (key, value) in members.iter_mut() {
                if key == "schemas" {
                    *value = strings(&["b.schema.json", "a.schema.json"]);
                }
            }
        }
        let reasons = contract_reasons(
            &row,
            &Facts {
                schemas: &world.schemas,
                operations: &world.operations,
                blocked: &world.blocked,
                status: &world.status,
                cells: &world.cells,
            },
        );
        assert_eq!(
            reasons,
            [
                "`b.schema.json` /properties/p refers to `urn:format`, which names no contract schema"
            ]
        );
    }

    #[test]
    fn a_cycle_of_references_ends_and_keeps_nothing_open() {
        let mut world = world();
        world
            .schemas
            .insert("mini.schema.json".to_string(), linked("a", Some("urn:b")));
        world.schemas.insert(
            "b.schema.json".to_string(),
            linked("b", Some("urn:a#/$defs/d")),
        );
        assert_eq!(bounded_reasons(world), Vec::<String>::new());
    }

    #[test]
    fn a_reference_to_no_contract_schema_leaves_the_contract_open() {
        let mut world = world();
        world
            .schemas
            .insert("mini.schema.json".to_string(), linked("a", Some("urn:b")));
        world
            .schemas
            .insert("b.schema.json".to_string(), linked("b", Some("urn:none")));
        assert_eq!(
            bounded_reasons(world),
            [
                "`b.schema.json` /properties/p refers to `urn:none`, which names no contract schema, reached from `mini.schema.json`"
            ]
        );
    }

    #[test]
    fn a_mark_in_a_const_or_an_enum_value_is_data_and_keeps_nothing_open() {
        let mut world = world();
        let data = || json(vec![("x-provisional", Json::String("R3".to_string()))]);
        world.schemas.insert(
            "mini.schema.json".to_string(),
            json(vec![(
                "properties",
                json(vec![
                    ("fixed", json(vec![("const", data())])),
                    ("listed", json(vec![("enum", Json::Array(vec![data()]))])),
                ]),
            )]),
        );
        assert_eq!(reasons(&world), Vec::<String>::new());
    }

    #[test]
    fn a_property_named_const_or_enum_is_a_schema_whose_mark_is_seen() {
        let mut world = world();
        let marked = || json(vec![("x-provisional", Json::String("R3".to_string()))]);
        world.schemas.insert(
            "mini.schema.json".to_string(),
            json(vec![
                ("properties", json(vec![("const", marked())])),
                ("$defs", json(vec![("enum", marked())])),
            ]),
        );
        assert_eq!(
            reasons(&world),
            [
                "`mini.schema.json` /properties/const carries `x-provisional` R3",
                "`mini.schema.json` /$defs/enum carries `x-provisional` R3"
            ]
        );
    }

    #[test]
    fn a_blocked_vector_of_its_operation_leaves_the_contract_open() {
        let mut world = world();
        world.blocked.insert(
            "resolve".to_string(),
            vec![("resolve/view/one".to_string(), "R4".to_string())],
        );
        assert_eq!(
            reasons(&world),
            ["the vector `resolve/view/one` of `resolve` is blocked: it waits for R4"]
        );
    }

    #[test]
    fn an_unconfirmed_code_leaves_the_contract_open() {
        let mut world = world();
        world
            .status
            .insert("profile_invalid".to_string(), Some("B2".to_string()));
        assert_eq!(
            reasons(&world),
            ["the code `profile_invalid` is not confirmed: it waits for B2"]
        );
    }

    #[test]
    fn an_open_cell_of_its_operation_leaves_the_contract_open() {
        let mut world = world();
        world.cells.insert(
            "resolve".to_string(),
            vec![
                ("in-process".to_string(), "must-run".to_string()),
                ("binary".to_string(), "open".to_string()),
                ("core-test".to_string(), "not-assigned".to_string()),
            ],
        );
        assert_eq!(reasons(&world), ["the cell `resolve` / `binary` is `open`"]);
    }

    #[test]
    fn a_schema_it_names_that_does_not_exist_leaves_the_contract_open() {
        let mut world = world();
        world.schemas.clear();
        assert_eq!(
            reasons(&world),
            ["the schema `mini.schema.json` does not exist"]
        );
    }

    #[test]
    fn an_operation_without_its_schemas_or_a_missing_cell_leaves_the_contract_open() {
        let mut world = world();
        world.operations.clear();
        world.cells.clear();
        assert_eq!(
            reasons(&world),
            [
                "the operation `resolve` has no input and expect schemas",
                "the cell `resolve` / `in-process` is missing",
                "the cell `resolve` / `binary` is missing",
                "the cell `resolve` / `core-test` is missing",
            ]
        );
    }

    #[test]
    fn a_code_outside_the_registry_or_a_pending_refusal_leaves_the_contract_open() {
        let mut world = world();
        world.status.clear();
        let mut row = row();
        if let Json::Object(members) = &mut row {
            members.retain(|(name, _)| name != "pending");
            members.push(("pending".to_string(), strings(&["usage"])));
        }
        let found = contract_reasons(
            &row,
            &Facts {
                schemas: &world.schemas,
                operations: &world.operations,
                blocked: &world.blocked,
                status: &world.status,
                cells: &world.cells,
            },
        );
        assert_eq!(
            found,
            [
                "the code `profile_invalid` is not in the registry",
                "the refusal `usage` waits for a name",
            ]
        );
    }

    fn reduction_of(
        answer: &str,
        omits: &[&str],
        left_out: Json,
        vectors: &[&str],
        tickets: &[&str],
    ) -> Json {
        json(vec![(
            "reductions",
            Json::Array(vec![json(vec![
                ("answer", Json::String(answer.to_string())),
                ("omits", strings(omits)),
                ("left_out", left_out),
                ("blocked_vectors", strings(vectors)),
                ("blocked_tickets", strings(tickets)),
            ])]),
        )])
    }

    fn reduction(left_out: Json, vectors: &[&str], tickets: &[&str]) -> Json {
        reduction_of("R3", &["0003#34"], left_out, vectors, tickets)
    }

    fn operation(name: &str) -> Json {
        json(vec![("operation", Json::String(name.to_string()))])
    }

    fn member(pointer: &str) -> Json {
        json(vec![("member", Json::String(pointer.to_string()))])
    }

    fn schema(properties: Vec<(&str, Json)>) -> Json {
        json(vec![("properties", json(properties))])
    }

    /// Three contracts: `equipage.mini/1`, open by its operation
    /// `resolve` and its member `name`; `equipage.more/1`, open, whose
    /// operation `state/read` keeps nothing open; `equipage.done/1`,
    /// frozen. Record 0007 lists R3 as open; record 0003 has rule 34.
    fn judged(document: &Json) -> Vec<String> {
        let contracts = vec![
            row(),
            json(vec![
                ("contract", Json::String("equipage.more/1".to_string())),
                ("schemas", strings(&[])),
                ("operations", strings(&["state/read"])),
            ]),
            json(vec![
                ("contract", Json::String("equipage.done/1".to_string())),
                ("schemas", strings(&["done.schema.json"])),
                ("operations", strings(&["bind"])),
            ]),
        ];
        let states = vec![
            ("equipage.mini/1".to_string(), vec!["a reason".to_string()]),
            ("equipage.more/1".to_string(), vec!["a reason".to_string()]),
            ("equipage.done/1".to_string(), Vec::new()),
        ];
        let plain = || {
            json(vec![(
                "$comment",
                Json::String("0003#1 A text.".to_string()),
            )])
        };
        let provisional = json(vec![("x-provisional", Json::String("R3".to_string()))]);
        let schemas: SchemasById = [
            (
                "urn:mini:mini".to_string(),
                (
                    "mini.schema.json".to_string(),
                    schema(vec![("name", provisional), ("plain", plain())]),
                ),
            ),
            (
                "urn:mini:done".to_string(),
                (
                    "done.schema.json".to_string(),
                    schema(vec![("name", plain())]),
                ),
            ),
        ]
        .into();
        let vectors = [
            (
                "resolve/view/blocked".to_string(),
                VectorFacts {
                    blocked: Some("R4".to_string()),
                    ..VectorFacts::default()
                },
            ),
            ("resolve/view/plain".to_string(), VectorFacts::default()),
        ]
        .into();
        let open_operations = ["resolve".to_string()].into();
        let open_points = ["R3".to_string(), "A5".to_string()].into();
        let record_rules = [(
            "0003".to_string(),
            ["34".to_string(), "2".to_string()].into(),
        )]
        .into();
        reduction_findings(
            document,
            &Ground {
                contracts: &contracts,
                states: &states,
                schemas: &schemas,
                open_operations: &open_operations,
                vectors: &vectors,
                open_points: &open_points,
                record_rules: &record_rules,
            },
        )
    }

    #[test]
    fn a_reduction_of_an_open_operation_with_blocked_vectors_and_tickets_passes() {
        let document = reduction(operation("resolve"), &["resolve/view/blocked"], &["#90"]);
        assert_eq!(judged(&document), Vec::<String>::new());
        assert_eq!(
            judged(&reduction(
                member("urn:mini:mini#/properties/name"),
                &[],
                &["#90"]
            )),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_reduction_that_names_nothing_open_is_red() {
        assert_eq!(
            judged(&reduction(operation("bind"), &[], &["#90"])),
            [
                "/reductions/0/left_out: the operation `bind` belongs to frozen contracts only (equipage.done/1): the reduction names nothing open"
            ]
        );
        assert_eq!(
            judged(&reduction(
                member("urn:mini:done#/properties/name"),
                &[],
                &["#90"]
            )),
            [
                "/reductions/0/left_out: the member `urn:mini:done#/properties/name` belongs to frozen contracts only (equipage.done/1): the reduction names nothing open"
            ]
        );
    }

    #[test]
    fn a_reduction_of_what_keeps_nothing_open_in_an_open_contract_is_red() {
        assert_eq!(
            judged(&reduction(operation("state/read"), &[], &["#90"])),
            [
                "/reductions/0/left_out: the operation `state/read` has its schemas, its cells filled and no blocked vector: it keeps nothing open"
            ]
        );
        assert_eq!(
            judged(&reduction(
                member("urn:mini:mini#/properties/plain"),
                &[],
                &["#90"]
            )),
            [
                "/reductions/0/left_out: the member `urn:mini:mini#/properties/plain` carries no `x-provisional` of its own: it keeps nothing open"
            ]
        );
    }

    #[test]
    fn a_reduction_of_a_member_is_judged_by_its_own_mark_and_the_gate_it_answers() {
        assert_eq!(
            judged(&reduction(
                member("urn:mini:mini#/properties"),
                &[],
                &["#90"]
            )),
            [
                "/reductions/0/left_out: the member `urn:mini:mini#/properties` carries no `x-provisional` of its own: it keeps nothing open"
            ]
        );
        assert_eq!(
            judged(&reduction_of(
                "A5",
                &["0003#34"],
                member("urn:mini:mini#/properties/name"),
                &[],
                &["#90"]
            )),
            [
                "/reductions/0/left_out: the member `urn:mini:mini#/properties/name` waits for R3, not for the gate the reduction answers"
            ]
        );
    }

    #[test]
    fn a_reduction_of_a_member_that_does_not_exist_is_red() {
        assert_eq!(
            judged(&reduction(
                member("urn:mini:mini#/properties/gone"),
                &[],
                &["#90"]
            )),
            [
                "/reductions/0/left_out: `urn:mini:mini#/properties/gone` names no member of `mini.schema.json`"
            ]
        );
    }

    #[test]
    fn a_reduction_of_no_contract_or_of_a_schema_that_does_not_exist_is_red() {
        assert_eq!(
            judged(&reduction(operation("admit"), &[], &["#90"])),
            ["/reductions/0/left_out: the operation `admit` belongs to no contract"]
        );
        assert_eq!(
            judged(&reduction(
                member("urn:mini:gone#/properties/name"),
                &[],
                &["#90"]
            )),
            [
                "/reductions/0/left_out: `urn:mini:gone#/properties/name` names no schema of a contract that exists"
            ]
        );
    }

    #[test]
    fn a_reduction_of_a_gate_record_0007_does_not_list_is_red() {
        assert_eq!(
            judged(&reduction_of(
                "R9",
                &["0003#34"],
                operation("resolve"),
                &[],
                &["#90"]
            )),
            [
                "/reductions/0/answer: `R9` is no point that record 0007 still lists under \"What stays open\""
            ]
        );
    }

    #[test]
    fn a_reduction_that_omits_a_rule_that_does_not_exist_is_red() {
        assert_eq!(
            judged(&reduction_of(
                "R3",
                &["0003#9999", "0009#1", "0003#2"],
                operation("resolve"),
                &[],
                &["#90"]
            )),
            [
                "/reductions/0/omits/0: `0003#9999` is no rule of its record",
                "/reductions/0/omits/1: `0009#1` is no rule of its record",
            ]
        );
    }

    #[test]
    fn a_reduction_that_names_a_vector_not_blocked_or_no_ticket_is_red() {
        assert_eq!(
            judged(&reduction(
                operation("resolve"),
                &["resolve/view/plain", "resolve/view/gone"],
                &[]
            )),
            [
                "/reductions/0/blocked_vectors/0: `resolve/view/plain` is not blocked",
                "/reductions/0/blocked_vectors/1: `resolve/view/gone` is no vector",
                "/reductions/0/blocked_tickets: it names no lot 2 ticket that the gate blocks",
            ]
        );
    }

    #[test]
    fn a_point_is_the_trimmed_first_cell_of_a_row_in_the_identifier_grammar() {
        let text = "**What stays open.**\n\n*These block a freeze or the close of the lot.*\n\n| Point | Question |\n| --- | --- |\n|A5| Where? |\n  |  E3  | When? |\n| R4a | A suffixed point |\n| r4 | small |\n| R | no digit |\n| RR4 | two letters |\n| R4ab | two suffixes |\n| A5 B1 | two points |\n\n*These amend a record.*\n\n|R4|Absent?|\n";
        assert_eq!(
            open_points(text),
            Ok(["A5", "E3", "R4", "R4a"].map(str::to_string).into())
        );
    }

    #[test]
    fn a_subsection_whose_points_are_answered_says_so() {
        let text = "**What stays open.**\n\n*These block a freeze or the close of the lot.*\n\n| E3 | When? |\n\n*These amend a record.* No point is open.\n\n*These block nothing.*\n\n| W2 | Which area? |\n";
        assert_eq!(open_points(text), Ok(["E3".to_string()].into()));
        let both = text.replace("No point is open.", "No point is open.\n\n| R4 | Absent? |");
        assert_eq!(
            open_points(&both),
            Err("the subsection *These amend a record.* of \"What stays open\" holds 1 point(s) and says that none is open: the gates are not read".to_string())
        );
        let elsewhere = text.replace(" No point is open.", " A text. No point is open.");
        assert_eq!(
            open_points(&elsewhere),
            Err("the subsection *These amend a record.* of \"What stays open\" holds no point and does not say so: the gates are not read".to_string())
        );
    }

    #[test]
    fn the_open_points_and_the_rules_are_read_from_the_record_text() {
        let text = "## Decision\n\n### 2. Signers\n\n1. A signer.\n   a. Its first half.\n   counts once.\n4. Counting.\n\n   | Step | Rule |\n   | --- | --- |\n   | a | A kid |\n   | f | The threshold |\n\n## Consequences\n\n3. Outside the decision.\n\n**What stays open, and who answers.** Text.\n\n| E9 | before any subsection |\n\n*These block a freeze or the close of the lot.*\n\n| Point | Question |\n| --- | --- |\n| A5 | Where? |\n\n*These block nothing.* Text.\n\n| W2 | Which area? |\n\n*These amend a record.* Text.\n\n| R3 | Which unit? |\n\n## Verification\n\n| R9 | not a point here |\n";
        assert_eq!(
            open_points(text),
            Ok(["A5".to_string(), "R3".to_string()].into())
        );
        let reworded = text.replace("*These amend a record.*", "*These change a record.*");
        assert_eq!(
            open_points(&reworded),
            Err("the heading *These amend a record.* is found 0 time(s) under \"What stays open\", where it is found once: the gates are not read".to_string())
        );
        let doubled = text.replace(
            "*These block nothing.*",
            "*These amend a record.*\n\n| R4 | Absent? |\n\n*These block nothing.*",
        );
        assert_eq!(
            open_points(&doubled),
            Err("the heading *These amend a record.* is found 2 time(s) under \"What stays open\", where it is found once: the gates are not read".to_string())
        );
        let empty = text.replace("| A5 | Where? |", "");
        assert_eq!(
            open_points(&empty),
            Err("the subsection *These block a freeze or the close of the lot.* of \"What stays open\" holds no point and does not say so: the gates are not read".to_string())
        );
        let rules = record_rules(text);
        assert_eq!(
            rules,
            ["2", "2.1", "2.1.a", "2.4", "2.4.a", "2.4.f"]
                .map(str::to_string)
                .into()
        );
        let records = [("0002".to_string(), rules)].into();
        assert!(rule_exists("0002#2.4", &records));
        assert!(rule_exists("0002#2.4.f", &records));
        assert!(!rule_exists("0002#2.4.b", &records));
        assert!(!rule_exists("0002#2.4.zzz", &records));
        assert!(!rule_exists("0002#2.5", &records));
        assert!(!rule_exists("0002#2.4.7", &records));
        let flat = record_rules("## Decision\n\n### The payload\n\n40. Codes.\n");
        assert_eq!(flat, ["40".to_string()].into());
    }

    #[test]
    fn annex_lines_are_read_by_their_cells_and_a_row_of_another_shape_is_an_error() {
        let text = "| ID | Rule | Item | Disposition | Note |\n|---|---|---|---|---|\n| 0001-D01 | rule 1 | A thing | #47 | A note |\n| 0001-C01 | rule 2 | `usage_invalid` | #47 | #52 |  |\n| 0001-V01 | row 2 | A row | not lot 1: lot 2 | |\n";
        assert_eq!(
            annex_lines(text).expect("three lines"),
            [
                AnnexLine {
                    id: "0001-D01".into(),
                    kind: 'D',
                    ticket: "#47".into(),
                    witness: None
                },
                AnnexLine {
                    id: "0001-C01".into(),
                    kind: 'C',
                    ticket: "#47".into(),
                    witness: Some("#52".into())
                },
                AnnexLine {
                    id: "0001-V01".into(),
                    kind: 'V',
                    ticket: "not lot 1: lot 2".into(),
                    witness: None
                },
            ]
        );
        let bare = "0003-V99 | rule 40 | New verification | #58 | witness\n";
        assert_eq!(
            annex_lines(bare).expect("a row without its outer pipes"),
            [AnnexLine {
                id: "0003-V99".into(),
                kind: 'V',
                ticket: "#58".into(),
                witness: None
            }]
        );
        let shifted = "| row | 0003-V99 | rule 40 | #58 | witness |\n";
        assert_eq!(
            annex_lines(shifted),
            Err(
                "line 1: a table row holds a line identifier and its first cell `row` is none"
                    .to_string()
            )
        );
        assert_eq!(
            annex_lines("Entry 0002-C30 groups five strings.\n"),
            Ok(Vec::new())
        );
        assert_eq!(
            annex_lines("| a | 10001-D012 | x0001-D01 |\n"),
            Ok(Vec::new())
        );
        let broken = "| 0001-C01 | rule 2 | `usage_invalid` | #47 | #52 |\n";
        assert_eq!(
            annex_lines(broken),
            Err(
                "line 1: `0001-C01` is a table row of 5 cell(s), where a code line has 6"
                    .to_string()
            )
        );
    }

    #[test]
    fn the_facts_of_a_vector_read_the_expectation_of_each_step() {
        let step = |operation: &str, code: &str| {
            json(vec![
                ("operation", Json::String(operation.to_string())),
                (
                    "expect",
                    json(vec![("code", Json::String(code.to_string()))]),
                ),
            ])
        };
        let vector = json(vec![
            ("id", Json::String("state/tree/two".to_string())),
            ("operation", Json::String("state/tree".to_string())),
            ("provisional", Json::String("R8".to_string())),
            ("coverage", strings(&["0006-V22"])),
            ("rules", strings(&["0006#2"])),
            (
                "steps",
                Json::Array(vec![
                    step("state/import", "state_dir_unavailable"),
                    step("state/read", "state_corrupt"),
                ]),
            ),
        ]);
        let facts = vector_facts(&[ReadVector {
            path: "conformance/vectors/state/tree/two.json".to_string(),
            vector,
            format_clean: true,
            clean: true,
        }]);
        let facts = &facts["state/tree/two"];
        assert_eq!(facts.blocked.as_deref(), Some("R8"));
        assert_eq!(
            facts.pairs,
            [
                ("state_corrupt".to_string(), "null".to_string()),
                ("state_dir_unavailable".to_string(), "null".to_string()),
            ]
            .into()
        );
        assert_eq!(
            facts.operations,
            ["state/import", "state/read", "state/tree"]
                .map(str::to_string)
                .into()
        );
    }

    #[test]
    fn a_rule_a_pending_refusal_cites_needs_a_disposition() {
        use equipage_contract::code::Pending;
        let waiting = Pending {
            name: "usage",
            decision: "B9",
            refusal: "the usage refusal",
            rules: &["0001#9.9"],
            entries: &[],
        };
        let defined = Defined::with_pending(&[waiting]);
        assert!(defined.rules.contains("0001#9.9"));
        assert!(!Defined::from_crate().rules.contains("0001#9.9"));
        // Judged against the shards of the repository, where no entry
        // gives it a disposition: red.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut out = Outcome::default();
        let (registry, _) = Registry::load(
            ["coverage.schema.json", "vector.schema.json"]
                .iter()
                .map(|name| {
                    let path = root.join("conformance/format").join(name);
                    let document = reader::read_file(&path, Role::Schema).expect("a format schema");
                    (format!("conformance/format/{name}"), document)
                })
                .collect(),
        );
        let cells = BTreeMap::new();
        let inputs = Inputs {
            root: &root,
            registry: &registry,
            vectors: &[],
            cells: &cells,
            reductions: None,
        };
        let mut judged = Judged::default();
        coverage(
            &inputs,
            &root.join(CONFORMANCE),
            &BTreeMap::new(),
            &defined,
            &mut judged,
            &mut out,
        );
        // The vectors are not read here: what the shards claim of them is
        // judged by the lint over the tree, not by this test.
        let findings: Vec<String> = out
            .violations
            .iter()
            .map(ToString::to_string)
            .filter(|finding| !finding.ends_with("` is no vector"))
            .collect();
        assert_eq!(
            findings,
            [
                "conformance/records/coverage: lint-10: the rule `0001#9.9`, which the registry cites, is in no shard"
            ]
        );
    }

    #[test]
    fn a_record_name_is_four_digits_a_dash_and_a_lowercase_name() {
        for name in ["0001-shape-and-scope.md", "0007-annex-traceability.md"] {
            assert!(is_record_name(name), "{name}");
        }
        for name in [
            "README.md",
            "0001.md",
            "001-a.md",
            "0001-Shape.md",
            "0001-a.txt",
            "0001-a b.md",
        ] {
            assert!(!is_record_name(name), "{name}");
        }
    }
}
