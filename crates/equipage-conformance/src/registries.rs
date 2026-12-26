//! Lint rules 6 and 12 of decision record 0007, section 6.
//!
//! - **lint-6** Registries. The registry has one owner, `equipage-contract`,
//!   and two forms (record 0001, rule 1.2 and its Verification row "One
//!   owner per contract"): the Rust lists of the crate and the published
//!   files under `crates/equipage-contract/registry/`. Each table of each
//!   file is compared with the Rust list both ways, entry by entry and
//!   member by member: the codes and the refusals that wait for an owner's answer
//!   (`errors.json`); the constants, the vocabularies, the identifiers and
//!   the signed kinds (`constants.json`); the contracts and their rules of
//!   evolution (`contracts.json`). An entry on one side alone is red, and
//!   so is a member that differs. Every operation a contract names is one
//!   of the closed list, and every operation of that list belongs to a
//!   contract. Every `code` a vector's expectation holds is a code of the
//!   registry, its `detail` a word of the vocabulary that code names (none
//!   when it names none), and its `document` a word of the document kinds;
//!   `"unset"` stands in for any of them in a provisional vector alone.
//!   Every host table `hosts/<host>/efforts.json` validates against
//!   `efforts.schema.json` (lint rule 1), names each effort of the
//!   vocabulary exactly once and no other word, and refuses with
//!   `effort_unsupported_by_host` alone (record 0003, rule 28).
//! - **lint-12** Bounds. A vector that declares `bound` has, at the place
//!   it names, the length its constant plus its offset gives, in the
//!   constant's unit. A constant in bytes measures a `b64u` input by its
//!   decoded length, an `assemble` input by its `len`, a `repeat` input
//!   from its parts without expanding it, a string by its UTF-8 length. A constant in characters measures a string by its count
//!   of Unicode scalar values (record 0003, rule 10), neither its UTF-8
//!   bytes nor its UTF-16 units; on a byte input it is red, since bytes
//!   have no characters. The place names a whole byte input, never a
//!   member inside one: the text of a `b64u` is not its bytes. A constant
//!   that is no length, in bytes or in characters, is red.
//!
//! The threat these rules answer is an honest contributor's mistake: a
//! code added to one form and not the other, a word misspelt, a boundary
//! vector one byte off, a label sized in bytes or in UTF-16 units where its
//! bound counts characters. A deliberate bypass in a public, reviewed pull
//! request is caught by review: the lint does not claim to stop it.
//! What they do not see: a code a vector should carry and does not (that
//! is the coverage of lint rule 10), and whether a host table says what
//! the host does (each host's own witness, record 0003, rule 30).

use std::collections::BTreeSet;
use std::path::Path;

use base64::Engine as _;
use equipage_contract::Status;
use equipage_contract::code::{CodeEntry, ErrorCode, PENDING, Pending, Witness};
use equipage_contract::detail::{
    DetailShape, PUBLICATION_MEMBERS, PUBLICATION_STEPS, PublicationStep,
};
use equipage_contract::evolution::{Answer, EVOLUTION, Row};
use equipage_contract::id::{
    CONTRACTS, Contract, IDENTIFIERS, Identifier, SIGNED_KINDS, SignedKind,
};
use equipage_contract::limits::{CONSTANTS, Constant, Unit, Value};
use equipage_contract::vocab::{DocumentKind, Effort, Vocabulary, VocabularyEntry};

use crate::index::Found;
use crate::lint::{CONFORMANCE, MATRIX, Outcome};
use crate::reader::{self, Role};
use crate::report::{RULE_FORMAT, Violation};
use crate::schema::{Context, Registry, located};
use crate::value::Json;

/// Lint rule 6: the registries.
pub const RULE_REGISTRY: &str = "lint-6";
/// Lint rule 12: the bounds.
pub const RULE_BOUND: &str = "lint-12";

/// The published registry, from the repository root.
pub const REGISTRY_DIR: &str = "crates/equipage-contract/registry";
/// The schema of a host table.
pub const EFFORTS_SCHEMA: &str = "urn:equipage:conformance:efforts:1";
/// The word that stands in for a contested member of a provisional vector.
pub const UNSET: &str = "unset";

/// What lint rules 6 and 12 judged, for the last line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Judged {
    /// Entries of the Rust lists compared with the published files.
    pub entries_compared: usize,
    pub host_tables: usize,
    pub bounds_measured: usize,
}

/// One published file and the tables it holds, each compared with its
/// Rust list under the member that keys an entry.
struct Table {
    name: &'static str,
    key: &'static [&'static str],
    expected: Vec<Json>,
}

/// Runs lint rules 6 and 12 over the repository at `root`, whose files of
/// `conformance/` are `found`.
pub fn check(root: &Path, found: &[Found], schemas: &Registry, out: &mut Outcome) -> Judged {
    let mut judged = Judged::default();
    for (file, tables) in published() {
        judged.entries_compared += compare_file(root, file, &tables, out);
    }
    operations(out);
    let dir = root.join(CONFORMANCE);
    for file in found {
        let shown = format!("{CONFORMANCE}/{}", file.path);
        if file.path.starts_with("vectors/") && file.path.ends_with(".json") {
            let Ok(vector) = reader::read_file(&dir.join(&file.path), Role::Vector) else {
                continue;
            };
            vector_codes(&shown, &vector, schemas, out);
            if bound(&shown, &vector, schemas, out) {
                judged.bounds_measured += 1;
            }
        } else if file.path.starts_with("hosts/") && file.path.ends_with("/efforts.json") {
            judged.host_tables += 1;
            host_table(&dir.join(&file.path), &shown, schemas, out);
        }
    }
    judged
}

/// The three published files and their tables, rendered from the Rust
/// lists of the contract crate.
fn published() -> [(&'static str, Vec<Table>); 3] {
    [
        (
            "errors.json",
            vec![
                Table {
                    name: "codes",
                    key: &["code"],
                    expected: ErrorCode::ALL
                        .iter()
                        .map(|code| render_code(code.entry()))
                        .collect(),
                },
                Table {
                    name: "pending",
                    key: &["pending"],
                    expected: PENDING.iter().map(render_pending).collect(),
                },
            ],
        ),
        (
            "constants.json",
            vec![
                Table {
                    name: "constants",
                    key: &["name"],
                    expected: CONSTANTS.iter().map(render_constant).collect(),
                },
                Table {
                    name: "vocabularies",
                    key: &["name"],
                    expected: Vocabulary::ALL
                        .iter()
                        .map(|vocabulary| render_vocabulary(vocabulary.entry()))
                        .collect(),
                },
                Table {
                    name: "identifiers",
                    key: &["identifier"],
                    expected: IDENTIFIERS.iter().map(render_identifier).collect(),
                },
                Table {
                    name: "signed_kinds",
                    key: &["typ"],
                    expected: SIGNED_KINDS.iter().map(render_signed_kind).collect(),
                },
            ],
        ),
        (
            "contracts.json",
            vec![
                Table {
                    name: "contracts",
                    key: &["contract"],
                    expected: CONTRACTS.iter().map(render_contract).collect(),
                },
                Table {
                    name: "evolution",
                    key: &["contract", "meets"],
                    expected: EVOLUTION.iter().map(render_row).collect(),
                },
            ],
        ),
    ]
}

/// The published text of one file, as the Rust lists give it: what
/// `registry/<file>` holds when both forms agree.
pub fn published_text(file: &str) -> Option<String> {
    let (_, tables) = published().into_iter().find(|(name, _)| *name == file)?;
    let mut text = String::from("{\n  \"registry_format\": 1");
    for table in tables {
        text.push_str(&format!(",\n  \"{}\": [", table.name));
        for (position, entry) in table.expected.iter().enumerate() {
            text.push_str(if position == 0 { "\n    " } else { ",\n    " });
            text.push_str(&compact(entry));
        }
        text.push_str(if table.expected.is_empty() {
            "]"
        } else {
            "\n  ]"
        });
    }
    text.push_str("\n}\n");
    Some(text)
}

// The rendering of each Rust entry as the published registry writes it.

fn string(text: &str) -> Json {
    Json::String(text.to_string())
}

fn strings(texts: &[&str]) -> Json {
    Json::Array(texts.iter().map(|text| string(text)).collect())
}

fn integers(numbers: &[u16]) -> Json {
    Json::Array(
        numbers
            .iter()
            .map(|n| Json::Integer(i64::from(*n)))
            .collect(),
    )
}

fn object(members: Vec<(&str, Json)>) -> Json {
    Json::Object(
        members
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    )
}

fn optional(text: Option<&str>) -> Json {
    text.map(string).unwrap_or(Json::Null)
}

fn status_members(status: Status) -> [(&'static str, Json); 2] {
    [
        ("status", string(status.word())),
        ("decision", optional(status.decision())),
    ]
}

fn render_code(entry: CodeEntry) -> Json {
    let witness = match entry.witness {
        Witness::Vector(tickets) | Witness::HostData(tickets) => object(vec![
            ("kind", string(entry.witness.word())),
            ("tickets", integers(tickets)),
        ]),
        Witness::Waiver(lots) => object(vec![
            ("kind", string(entry.witness.word())),
            ("lots", integers(lots)),
        ]),
    };
    let [status, decision] = status_members(entry.status);
    object(vec![
        ("code", string(entry.code.as_str())),
        ("class", string(entry.class.word())),
        (
            "emitter",
            Json::Array(
                entry
                    .emitter
                    .iter()
                    .map(|emitter| string(emitter.word()))
                    .collect(),
            ),
        ),
        ("detail", render_detail(entry.detail)),
        ("rules", strings(entry.rules)),
        status,
        decision,
        ("witness", witness),
        ("entries", strings(entry.entries)),
    ])
}

/// A detail shape as `errors.json` writes it: the name of its vocabulary;
/// for the object of `state_io`, each member with its type: the closed
/// list of steps, and `boolean`; for the consent entry of
/// `consent_required`, the identifier of its contract.
fn render_detail(shape: Option<DetailShape>) -> Json {
    match shape {
        None => Json::Null,
        Some(DetailShape::Word(vocabulary)) => string(vocabulary.entry().name),
        Some(DetailShape::Consent) => string(DetailShape::Consent.name()),
        Some(DetailShape::Publication) => object(vec![
            (
                PUBLICATION_MEMBERS[0],
                Json::Array(
                    PUBLICATION_STEPS
                        .iter()
                        .map(|step| Json::Integer(i64::from(*step)))
                        .collect(),
                ),
            ),
            (PUBLICATION_MEMBERS[1], string("boolean")),
        ]),
    }
}

fn render_pending(pending: &Pending) -> Json {
    object(vec![
        ("pending", string(pending.name)),
        ("decision", string(pending.decision)),
        ("refusal", string(pending.refusal)),
        ("rules", strings(pending.rules)),
        ("entries", strings(pending.entries)),
    ])
}

fn render_constant(constant: &Constant) -> Json {
    let mut members = vec![("name", string(constant.name))];
    match constant.value {
        Value::Integer(value, unit) => {
            let value = i64::try_from(value).unwrap_or(i64::MAX);
            members.push(("value", Json::Integer(value)));
            members.push(("unit", string(unit.word())));
        }
        Value::Closed(words) => {
            members.push(("values", strings(words)));
            members.push(("list", string("closed")));
        }
        Value::Open(words) => {
            members.push(("values", strings(words)));
            members.push(("list", string("open")));
        }
    }
    members.push(("rules", strings(constant.rules)));
    members.extend(status_members(constant.status));
    object(members)
}

fn render_vocabulary(entry: VocabularyEntry) -> Json {
    let mut members = vec![
        ("name", string(entry.name)),
        ("words", strings(entry.words)),
        ("ordered", Json::Bool(entry.ordered)),
        ("rules", strings(entry.rules)),
    ];
    members.extend(status_members(entry.status));
    object(members)
}

fn render_identifier(identifier: &Identifier) -> Json {
    object(vec![
        ("identifier", string(identifier.identifier)),
        ("kind", string(identifier.kind.word())),
        ("rules", strings(identifier.rules)),
    ])
}

fn render_signed_kind(kind: &SignedKind) -> Json {
    object(vec![
        ("typ", string(kind.typ)),
        ("schema", string(kind.schema)),
        ("signer_table", string(kind.signer_table.word())),
        ("rules", strings(kind.rules)),
    ])
}

fn render_contract(contract: &Contract) -> Json {
    let codes: Vec<&str> = contract.codes.iter().map(|code| code.as_str()).collect();
    object(vec![
        ("contract", string(contract.contract)),
        ("record", string(contract.record)),
        ("schemas", strings(contract.schemas)),
        ("operations", strings(contract.operations)),
        ("codes", strings(&codes)),
        ("pending", strings(contract.pending)),
    ])
}

fn render_row(row: &Row) -> Json {
    let (code, pending) = match row.answer {
        Answer::None => (None, None),
        Answer::Code(code) => (Some(code.as_str()), None),
        Answer::Pending(name) => (None, Some(name)),
    };
    object(vec![
        ("contract", string(row.contract)),
        ("rule", string(row.rule)),
        ("side", string(row.side.word())),
        ("meets", string(row.meets)),
        ("does", string(row.does.word())),
        ("code", optional(code)),
        ("pending", optional(pending)),
    ])
}

/// A value on one line, members in their order, for the published files
/// and for findings.
pub fn compact(value: &Json) -> String {
    match value {
        Json::Null => "null".to_string(),
        Json::Bool(flag) => flag.to_string(),
        Json::Integer(number) => number.to_string(),
        Json::String(text) => {
            let mut out = String::from("\"");
            for c in text.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
            out
        }
        Json::Array(items) => {
            let inner: Vec<String> = items.iter().map(compact).collect();
            format!("[{}]", inner.join(", "))
        }
        Json::Object(members) => {
            let inner: Vec<String> = members
                .iter()
                .map(|(name, member)| format!("{}: {}", compact(&string(name)), compact(member)))
                .collect();
            format!("{{ {} }}", inner.join(", "))
        }
    }
}

// The comparison of the two forms.

/// Compares one published file with its tables; returns the number of
/// Rust entries it compared.
fn compare_file(root: &Path, file: &str, tables: &[Table], out: &mut Outcome) -> usize {
    let shown = format!("{REGISTRY_DIR}/{file}");
    let full = root.join(REGISTRY_DIR).join(file);
    let mut add = |detail: String| {
        out.violations
            .push(Violation::new(&shown, RULE_REGISTRY, detail))
    };
    if !full.is_file() {
        add("the published form of the registry is missing: nothing of it is compared with the crate".to_string());
        return 0;
    }
    let document = match reader::read_file(&full, Role::Registry) {
        Ok(document) => document,
        Err(error) => {
            add(error);
            return 0;
        }
    };
    let Some(members) = document.as_object() else {
        add("(root): the published registry is an object".to_string());
        return 0;
    };
    if document.get("registry_format") != Some(&Json::Integer(1)) {
        add("/registry_format: the format of the published registry is 1".to_string());
    }
    for (name, _) in members {
        if name != "registry_format" && !tables.iter().any(|table| table.name == name) {
            add(format!(
                "/{name}: no table of the crate is published under this name"
            ));
        }
    }
    let mut compared = 0;
    for table in tables {
        compared += table.expected.len();
        for detail in compare_table(table, document.get(table.name)) {
            add(detail);
        }
    }
    compared
}

/// The key of an entry: its key members, joined.
fn key_of(entry: &Json, key: &[&str]) -> Option<String> {
    let parts: Option<Vec<&str>> = key
        .iter()
        .map(|name| entry.get(name).and_then(Json::as_str))
        .collect();
    parts.map(|parts| parts.join(" "))
}

/// The findings of one table, both ways.
fn compare_table(table: &Table, found: Option<&Json>) -> Vec<String> {
    let at = format!("/{}", table.name);
    let mut findings = Vec::new();
    let Some(found) = found else {
        findings.push(format!(
            "{at}: the table is missing: none of its {} entries of the crate is published",
            table.expected.len()
        ));
        return findings;
    };
    let Some(items) = found.as_array() else {
        findings.push(format!("{at}: the table is an array of entries"));
        return findings;
    };
    let expected: Vec<(String, &Json)> = table
        .expected
        .iter()
        .map(|entry| (key_of(entry, table.key).unwrap_or_default(), entry))
        .collect();
    let mut seen = BTreeSet::new();
    for (position, item) in items.iter().enumerate() {
        let place = format!("{at}/{position}");
        let Some(key) = key_of(item, table.key) else {
            findings.push(format!(
                "{place}: an entry names itself by `{}`",
                table.key.join("` and `")
            ));
            continue;
        };
        if !seen.insert(key.clone()) {
            findings.push(format!("{place}: `{key}` is published twice"));
            continue;
        }
        match expected.iter().find(|(name, _)| *name == key) {
            None => findings.push(format!(
                "{place}: `{key}` is in the published registry and not in the crate"
            )),
            Some((_, entry)) => {
                for difference in differences(entry, item) {
                    findings.push(format!("{place}: `{key}`: {difference}"));
                }
            }
        }
    }
    for (key, _) in &expected {
        if !seen.contains(key) {
            findings.push(format!(
                "{at}: `{key}` is in the crate and not in the published registry"
            ));
        }
    }
    findings
}

/// Each member on which a published entry differs from the crate's.
fn differences(expected: &Json, found: &Json) -> Vec<String> {
    let mut out = Vec::new();
    let (Some(expected_members), Some(found_members)) = (expected.as_object(), found.as_object())
    else {
        return vec![format!(
            "the crate gives {}, the registry {}",
            compact(expected),
            compact(found)
        )];
    };
    for (name, value) in expected_members {
        match found.get(name) {
            None => out.push(format!(
                "the member `{name}` is missing; the crate gives {}",
                compact(value)
            )),
            Some(other) if !value.same(other) => out.push(format!(
                "the member `{name}` is {}; the crate gives {}",
                compact(other),
                compact(value)
            )),
            Some(_) => {}
        }
    }
    for (name, _) in found_members {
        if expected.get(name).is_none() {
            out.push(format!("the member `{name}` is not the crate's"));
        }
    }
    out
}

/// The operations of the contracts against the closed list of record
/// 0007, section 3, rule 3.
fn operations(out: &mut Outcome) {
    let shown = format!("{REGISTRY_DIR}/contracts.json");
    for detail in operation_findings(CONTRACTS) {
        out.violations
            .push(Violation::new(&shown, RULE_REGISTRY, detail));
    }
}

/// The findings of the operations of `contracts`: an operation outside the
/// closed list, and an operation of the list no contract names.
fn operation_findings(contracts: &[Contract]) -> Vec<String> {
    let known: Vec<&str> = MATRIX.iter().map(|(operation, _)| *operation).collect();
    let mut findings = Vec::new();
    for contract in contracts {
        for operation in contract.operations {
            if !known.contains(operation) {
                findings.push(format!(
                    "`{}`: the operation `{operation}` is none of the closed list of record 0007, section 3, rule 3",
                    contract.contract
                ));
            }
        }
    }
    for operation in known {
        if !contracts
            .iter()
            .any(|contract| contract.operations.contains(&operation))
        {
            findings.push(format!(
                "the operation `{operation}` belongs to no contract"
            ));
        }
    }
    findings
}

// The codes of the vectors.

/// Every `code`, `detail` and `document` of a vector's expectations.
fn vector_codes(path: &str, vector: &Json, schemas: &Registry, out: &mut Outcome) {
    let provisional = vector.get("provisional").and_then(Json::as_str).is_some();
    if let Some(expect) = vector.get("expect") {
        expect_codes(path, "/expect", expect, provisional, schemas, out);
    }
    for (position, step) in vector
        .get("steps")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        if let Some(expect) = step.get("expect") {
            expect_codes(
                path,
                &format!("/steps/{position}/expect"),
                expect,
                provisional,
                schemas,
                out,
            );
        }
    }
}

/// The schema of the consent entry, the detail of `consent_required`.
pub const CONSENT_SCHEMA: &str = "urn:equipage:contract:consent:1";

fn expect_codes(
    path: &str,
    at: &str,
    value: &Json,
    provisional: bool,
    schemas: &Registry,
    out: &mut Outcome,
) {
    let mut add = |detail: String| {
        out.violations
            .push(Violation::new(path, RULE_REGISTRY, detail))
    };
    match value {
        Json::Object(members) => {
            let unset_word = |word: &str| word == UNSET && provisional;
            let code = match value.get("code") {
                Some(Json::String(word)) if unset_word(word) => None,
                Some(Json::String(word)) => match ErrorCode::parse(word) {
                    Some(code) => Some(code),
                    None => {
                        add(format!("{at}/code: `{word}` is no code of the registry"));
                        None
                    }
                },
                _ => None,
            };
            if let Some(code) = code {
                match (code.entry().detail, value.get("detail")) {
                    (_, None) => {}
                    (_, Some(Json::String(word))) if unset_word(word) => {}
                    (None, Some(Json::Null)) => {}
                    (None, Some(other)) => add(format!(
                        "{at}/detail: the code `{}` carries no detail, and the expectation holds {}",
                        code.as_str(),
                        compact(other)
                    )),
                    (Some(DetailShape::Publication), Some(found)) => {
                        if let Some(reason) = publication_finding(found) {
                            add(format!(
                                "{at}/detail: {} is no detail of `{}`: {reason}",
                                compact(found),
                                code.as_str()
                            ));
                        }
                    }
                    (Some(DetailShape::Consent), Some(found)) => {
                        match schemas.validate(CONSENT_SCHEMA, found, Context::default()) {
                            Ok(failures) if failures.is_empty() => {}
                            Ok(failures) => add(format!(
                                "{at}/detail: {} is no consent entry, the detail of the code `{}`: {}",
                                compact(found),
                                code.as_str(),
                                failures
                                    .iter()
                                    .map(|failure| format!(
                                        "{} at `{}`",
                                        failure.keyword, failure.at
                                    ))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            )),
                            Err(error) => add(format!(
                                "{at}/detail: the detail of the code `{}` cannot be judged against `{CONSENT_SCHEMA}`: {error}",
                                code.as_str()
                            )),
                        }
                    }
                    (Some(DetailShape::Word(vocabulary)), Some(found)) => {
                        let entry = vocabulary.entry();
                        let known = found
                            .as_str()
                            .is_some_and(|word| entry.words.contains(&word));
                        if !known {
                            add(format!(
                                "{at}/detail: {} is no word of `{}`, the detail of the code `{}`{}",
                                compact(found),
                                entry.name,
                                code.as_str(),
                                waits(entry.status)
                            ));
                        }
                    }
                }
            }
            if code.is_some()
                && let Some(Json::String(word)) = value.get("document")
                && !unset_word(word)
                && DocumentKind::parse(word).is_none()
            {
                let entry = Vocabulary::DocumentKind.entry();
                add(format!(
                    "{at}/document: `{word}` is no word of `{}`{}",
                    entry.name,
                    waits(entry.status)
                ));
            }
            for (name, member) in members {
                if name != "code" && name != "detail" && name != "document" {
                    expect_codes(
                        path,
                        &crate::value::child(at, name),
                        member,
                        provisional,
                        schemas,
                        out,
                    );
                }
            }
        }
        Json::Array(items) => {
            for (position, item) in items.iter().enumerate() {
                expect_codes(
                    path,
                    &crate::value::index(at, position),
                    item,
                    provisional,
                    schemas,
                    out,
                );
            }
        }
        _ => {}
    }
}

/// Why an expected detail is not the object `{ step, uncertain }` of
/// `state_io` (record 0006, section 7), or `None` when it is.
fn publication_finding(found: &Json) -> Option<String> {
    let Json::Object(members) = found else {
        return Some("it is not the object `{ step, uncertain }`".to_string());
    };
    let names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    let mut expected = PUBLICATION_MEMBERS.to_vec();
    expected.sort_unstable();
    if sorted != expected {
        return Some(format!(
            "its members are {names:?}, and the shape holds {PUBLICATION_MEMBERS:?}"
        ));
    }
    let step = match found.get("step") {
        Some(Json::Integer(number)) => {
            match u64::try_from(*number).ok().and_then(PublicationStep::new) {
                Some(step) => step,
                None => {
                    return Some(format!(
                        "`step` is {number}, not a step of {PUBLICATION_STEPS:?}"
                    ));
                }
            }
        }
        Some(other) => {
            return Some(format!(
                "`step` is {}, not a step of {PUBLICATION_STEPS:?}",
                compact(other)
            ));
        }
        None => return Some("`step` is missing".to_string()),
    };
    match found.get("uncertain") {
        Some(Json::Bool(uncertain)) if *uncertain == step.uncertain() => None,
        Some(Json::Bool(uncertain)) => Some(format!(
            "`uncertain` is {uncertain} at step {}: a publication is uncertain at step 8 alone",
            step.number()
        )),
        Some(other) => Some(format!("`uncertain` is {}, not a boolean", compact(other))),
        None => Some("`uncertain` is missing".to_string()),
    }
}

/// What a finding adds when the vocabulary waits for a decision.
fn waits(status: Status) -> String {
    match status.decision() {
        Some(decision) => format!(
            " (its words wait for {decision}: a vector that needs one is provisional and writes `unset`)"
        ),
        None => String::new(),
    }
}

// The host tables.

fn host_table(full: &Path, path: &str, schemas: &Registry, out: &mut Outcome) {
    let table = match reader::read_file(full, Role::HostTable) {
        Ok(table) => table,
        Err(error) => {
            out.violations
                .push(Violation::new(path, RULE_FORMAT, error));
            return;
        }
    };
    match schemas.validate(EFFORTS_SCHEMA, &table, Context::default()) {
        Ok(failures) => {
            if !failures.is_empty() {
                for failure in failures {
                    out.violations.push(Violation::new(
                        path,
                        RULE_FORMAT,
                        located(
                            &failure.at,
                            &format!("`{}`: {}", failure.keyword, failure.detail),
                        ),
                    ));
                }
                return;
            }
        }
        Err(error) => {
            out.violations.push(Violation::new(
                path,
                RULE_FORMAT,
                format!("cannot be judged against `{EFFORTS_SCHEMA}`: {error}"),
            ));
            return;
        }
    }
    for detail in host_table_findings(&table) {
        out.violations
            .push(Violation::new(path, RULE_REGISTRY, detail));
    }
}

/// Lint rule 6 over a host table that validates: `absent` sends nothing,
/// each effort of the vocabulary has exactly one row and no other word
/// has one, and a refused row names `effort_unsupported_by_host`, the one
/// code record 0003, rule 28 gives it. The schema of the table names no
/// code: a format schema defines no code of a contract (record 0007,
/// section 3, rule 1), so this rule alone holds the code.
fn host_table_findings(table: &Json) -> Vec<String> {
    let mut findings = Vec::new();
    let mut add = |detail: String| findings.push(detail);
    let absent_is_unset = table
        .get("absent")
        .and_then(Json::as_object)
        .is_some_and(|members| {
            members.len() == 1 && members[0] == ("sends".to_string(), Json::Null)
        });
    if !absent_is_unset {
        add("/absent: a role without an effort leaves the host's setting as it is: `absent` is `{ \"sends\": null }` (record 0003, rules 27 and 28)".to_string());
    }
    let rows = table.get("efforts").and_then(Json::as_array).unwrap_or(&[]);
    let mut named = Vec::new();
    for (position, row) in rows.iter().enumerate() {
        let Some(word) = row.get("effort").and_then(Json::as_str) else {
            continue;
        };
        if Effort::parse(word).is_none() {
            add(format!(
                "/efforts/{position}/effort: `{word}` is no word of the effort vocabulary"
            ));
        } else if named.contains(&word) {
            add(format!(
                "/efforts/{position}/effort: `{word}` has a row already: one row per effort"
            ));
        }
        named.push(word);
    }
    for effort in Effort::ALL {
        if !named.contains(&effort.as_str()) {
            add(format!(
                "/efforts: the effort `{}` has no row: the table answers for every effort of the vocabulary",
                effort.as_str()
            ));
        }
    }
    for (position, row) in rows.iter().enumerate() {
        let Some(word) = row.get("refused").and_then(Json::as_str) else {
            continue;
        };
        let prescribed = ErrorCode::EffortUnsupportedByHost.as_str();
        if ErrorCode::parse(word).is_none() {
            add(format!(
                "/efforts/{position}/refused: `{word}` is no code of the registry"
            ));
        } else if word != prescribed {
            add(format!(
                "/efforts/{position}/refused: `{word}`, where record 0003, rule 28 has a host refuse an effort it cannot express with `{prescribed}` alone"
            ));
        }
    }
    findings
}

// The bounds.

/// The byte input among `places` that strictly contains the place `at`,
/// when one does.
fn inside_byte_input(places: &[String], at: &str) -> Option<String> {
    let mut ancestor = at;
    while let Some(cut) = ancestor.rfind('/') {
        ancestor = &ancestor[..cut];
        if places.iter().any(|place| place == ancestor) {
            return Some(ancestor.to_string());
        }
    }
    None
}

/// Lint rule 12 over one vector: whether it declares a bound that was
/// measured.
fn bound(path: &str, vector: &Json, schemas: &Registry, out: &mut Outcome) -> bool {
    let Some(declared) = vector.get("bound") else {
        return false;
    };
    let (Some(name), Some(offset), Some(at)) = (
        declared.get("constant").and_then(Json::as_str),
        declared.get("offset").and_then(Json::as_integer),
        declared.get("at").and_then(Json::as_str),
    ) else {
        return false;
    };
    let Some(place) = vector.pointer(at) else {
        // Lint rule 9 reports a place that does not exist, whatever the
        // constant: nothing is measured there.
        return false;
    };
    let mut add = |detail: String| {
        out.violations
            .push(Violation::new(path, RULE_BOUND, detail))
    };
    // The byte inputs are the places the schemas give them (lint rule 1).
    let places = crate::lint::byte_inputs(schemas, vector);
    let byte_input = places.iter().any(|place| place == at);
    if let Some(input) = inside_byte_input(&places, at) {
        add(format!(
            "/bound/at: `{at}` lies inside the byte input `{input}`: a bound names a whole input, never a place inside one"
        ));
        return false;
    }
    let Some(constant) = equipage_contract::limits::constant(name) else {
        add(format!(
            "/bound/constant: `{name}` is no constant of the registry"
        ));
        return false;
    };
    let (value, unit) = match constant.value {
        Value::Integer(value, unit @ (Unit::Bytes | Unit::Characters)) => (value, unit),
        Value::Integer(_, unit) => {
            add(format!(
                "/bound/constant: `{name}` counts {}, and a bound measures a length in bytes or in characters",
                unit.word()
            ));
            return false;
        }
        Value::Closed(_) | Value::Open(_) => {
            add(format!(
                "/bound/constant: `{name}` is a list, and a bound measures a length in bytes or in characters"
            ));
            return false;
        }
    };
    let measured = if unit == Unit::Characters {
        // A character is a Unicode scalar value (record 0003, rule 10). The
        // lint's reader holds every string as Rust text, which refuses a
        // lone surrogate, so each `char` here is one scalar value. The
        // threat is an honest mistake, a label sized in UTF-8 bytes or in
        // UTF-16 units; a deliberate bypass is caught by review.
        match place {
            Json::String(text) => text.chars().count() as i128,
            Json::Object(_) if byte_input => {
                add(format!(
                    "/bound/at: `{at}` is a byte input, and `{name}` counts characters: bytes have no characters"
                ));
                return false;
            }
            _ => {
                add(format!(
                    "/bound/at: `{at}` holds no string to measure, and `{name}` counts characters"
                ));
                return false;
            }
        }
    } else {
        let bytes = match place {
            Json::String(text) => Some(text.len() as i128),
            Json::Object(_) if byte_input => match (place.get("b64u"), place.get("len")) {
                (Some(Json::String(text)), _) => base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(text)
                    .ok()
                    .map(|bytes| bytes.len() as i128),
                (None, Some(Json::Integer(len))) if place.get("assemble").is_some() => {
                    Some(i128::from(*len))
                }
                (None, None) => place.get("repeat").and_then(crate::lint::repeat_len),
                _ => None,
            },
            _ => None,
        };
        let Some(bytes) = bytes else {
            add(format!(
                "/bound/at: `{at}` holds no bytes to measure: a string, a `b64u` input, an `assemble` input with its `len` or a `repeat` input"
            ));
            return false;
        };
        bytes
    };
    let expected = i128::from(value) + i128::from(offset);
    if measured != expected {
        let counted = if unit == Unit::Characters {
            "character(s)"
        } else {
            "byte(s)"
        };
        add(format!(
            "{at}: measures {measured} {counted}; the constant `{name}` ({value}) plus the offset {offset} gives {expected}"
        ));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(expected: Vec<Json>) -> Table {
        Table {
            name: "codes",
            key: &["code"],
            expected,
        }
    }

    fn entry(code: &str, class: &str) -> Json {
        object(vec![("code", string(code)), ("class", string(class))])
    }

    #[test]
    fn an_entry_on_one_side_alone_is_red_each_side_in_turn() {
        let both = vec![entry("a", "refusal"), entry("b", "report")];
        let published = Json::Array(both.clone());
        assert!(compare_table(&table(both.clone()), Some(&published)).is_empty());
        let crate_short = table(vec![entry("a", "refusal")]);
        assert_eq!(
            compare_table(&crate_short, Some(&published)),
            vec!["/codes/1: `b` is in the published registry and not in the crate"]
        );
        let published_short = Json::Array(vec![entry("a", "refusal")]);
        assert_eq!(
            compare_table(&table(both), Some(&published_short)),
            vec!["/codes: `b` is in the crate and not in the published registry"]
        );
    }

    #[test]
    fn a_member_that_differs_or_is_added_or_missing_is_red() {
        let crate_side = table(vec![entry("a", "refusal")]);
        let changed = Json::Array(vec![entry("a", "report")]);
        assert_eq!(
            compare_table(&crate_side, Some(&changed)),
            vec!["/codes/0: `a`: the member `class` is \"report\"; the crate gives \"refusal\""]
        );
        let added = Json::Array(vec![object(vec![
            ("code", string("a")),
            ("class", string("refusal")),
            ("note", Json::Null),
        ])]);
        assert_eq!(
            compare_table(&crate_side, Some(&added)),
            vec!["/codes/0: `a`: the member `note` is not the crate's"]
        );
        let missing = Json::Array(vec![object(vec![("code", string("a"))])]);
        assert_eq!(
            compare_table(&crate_side, Some(&missing)),
            vec!["/codes/0: `a`: the member `class` is missing; the crate gives \"refusal\""]
        );
        let twice = Json::Array(vec![entry("a", "refusal"), entry("a", "refusal")]);
        assert_eq!(
            compare_table(&crate_side, Some(&twice)),
            vec!["/codes/1: `a` is published twice"]
        );
    }

    #[test]
    fn an_operation_outside_the_list_or_in_no_contract_is_red() {
        assert!(operation_findings(CONTRACTS).is_empty());
        let mut rows: Vec<Contract> = CONTRACTS.to_vec();
        let cli_test = rows
            .iter_mut()
            .find(|row| row.operations == ["cli.surface"])
            .expect("the row of cli.surface");
        cli_test.operations = &["cli.grammar"];
        assert_eq!(
            operation_findings(&rows),
            vec![
                "`equipage.cli-test/1`: the operation `cli.grammar` is none of the closed list of record 0007, section 3, rule 3",
                "the operation `cli.surface` belongs to no contract",
            ]
        );
    }

    #[test]
    fn a_bound_at_a_place_that_holds_no_bytes_is_red() {
        let vector = object(vec![
            (
                "bound",
                object(vec![
                    ("constant", string("bundle_max_bytes")),
                    ("offset", Json::Integer(0)),
                    ("at", string("/input/count")),
                ]),
            ),
            ("input", object(vec![("count", Json::Integer(3))])),
        ]);
        let mut out = Outcome::default();
        assert!(!bound(
            "v.json",
            &vector,
            &Registry::load(Vec::new()).0,
            &mut out
        ));
        let findings: Vec<String> = out.violations.iter().map(ToString::to_string).collect();
        assert_eq!(
            findings,
            vec![
                "v.json: lint-12: /bound/at: `/input/count` holds no bytes to measure: a string, a `b64u` input, an `assemble` input with its `len` or a `repeat` input"
            ]
        );
    }

    #[test]
    fn a_bound_in_characters_at_a_place_that_holds_no_string_is_red() {
        let vector = object(vec![
            (
                "bound",
                object(vec![
                    ("constant", string("notice_text_max_characters")),
                    ("offset", Json::Integer(0)),
                    ("at", string("/input/count")),
                ]),
            ),
            ("input", object(vec![("count", Json::Integer(3))])),
        ]);
        let mut out = Outcome::default();
        assert!(!bound(
            "v.json",
            &vector,
            &Registry::load(Vec::new()).0,
            &mut out
        ));
        let findings: Vec<String> = out.violations.iter().map(ToString::to_string).collect();
        assert_eq!(
            findings,
            vec![
                "v.json: lint-12: /bound/at: `/input/count` holds no string to measure, and `notice_text_max_characters` counts characters"
            ]
        );
    }

    #[test]
    fn an_absent_effort_that_sends_or_refuses_is_red_without_the_schema() {
        let table = |absent: Json| {
            object(vec![
                ("absent", absent),
                (
                    "efforts",
                    Json::Array(
                        Effort::ALL
                            .iter()
                            .map(|effort| {
                                object(vec![
                                    ("effort", string(effort.as_str())),
                                    ("sends", string(effort.as_str())),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ])
        };
        assert!(host_table_findings(&table(object(vec![("sends", Json::Null)]))).is_empty());
        for absent in [
            object(vec![("sends", string("off"))]),
            object(vec![("refused", string("effort_unsupported_by_host"))]),
        ] {
            assert_eq!(
                host_table_findings(&table(absent)),
                vec![
                    "/absent: a role without an effort leaves the host's setting as it is: `absent` is `{ \"sends\": null }` (record 0003, rules 27 and 28)"
                ]
            );
        }
    }

    #[test]
    fn an_expected_detail_of_state_io_is_judged_member_by_member() {
        let judge = |text: &str| {
            let value = reader::parse_bytes(text.as_bytes(), Role::Registry).expect("JSON");
            publication_finding(&value)
        };
        assert_eq!(judge(r#"{ "step": 2, "uncertain": false }"#), None);
        assert_eq!(judge(r#"{ "step": 7, "uncertain": false }"#), None);
        assert_eq!(judge(r#"{ "uncertain": true, "step": 8 }"#), None);
        for (text, reason) in [
            (r#""step-6""#, "it is not the object `{ step, uncertain }`"),
            (
                r#"{ "step": 6 }"#,
                r#"its members are ["step"], and the shape holds ["step", "uncertain"]"#,
            ),
            (
                r#"{ "step": 6, "uncertain": false, "path": null }"#,
                r#"its members are ["step", "uncertain", "path"], and the shape holds ["step", "uncertain"]"#,
            ),
            (
                r#"{ "step": 5, "uncertain": false }"#,
                "`step` is 5, not a step of [2, 3, 6, 7, 8]",
            ),
            (
                r#"{ "step": "6", "uncertain": false }"#,
                "`step` is \"6\", not a step of [2, 3, 6, 7, 8]",
            ),
            (
                r#"{ "step": 8, "uncertain": false }"#,
                "`uncertain` is false at step 8: a publication is uncertain at step 8 alone",
            ),
            (
                r#"{ "step": 6, "uncertain": true }"#,
                "`uncertain` is true at step 6: a publication is uncertain at step 8 alone",
            ),
            (
                r#"{ "step": 6, "uncertain": "no" }"#,
                "`uncertain` is \"no\", not a boolean",
            ),
        ] {
            assert_eq!(judge(text).as_deref(), Some(reason), "{text}");
        }
    }

    #[test]
    fn a_finding_on_a_vocabulary_that_waits_names_the_decision_and_unset() {
        assert_eq!(
            waits(Status::Provisional("B2")),
            " (its words wait for B2: a vector that needs one is provisional and writes `unset`)"
        );
        assert_eq!(waits(Status::Confirmed), "");
    }

    #[test]
    fn the_published_text_reads_back_as_the_crate_renders_it() {
        for file in ["errors.json", "constants.json", "contracts.json"] {
            let text = published_text(file).expect("a published file");
            let document = reader::parse_bytes(text.as_bytes(), Role::Registry).expect("JSON");
            for (name, tables) in published() {
                if name == file {
                    for table in &tables {
                        assert!(compare_table(table, document.get(table.name)).is_empty());
                    }
                }
            }
        }
        assert_eq!(published_text("other.json"), None);
    }
}
