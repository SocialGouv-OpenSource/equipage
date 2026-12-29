//! Seeds: the hand-written generation files of a strict-file refusal
//! (decision record 0007, section 2, rule 7, and section 3, rule 2, rows
//! "Bytes" and `twin`, as the owner's answers on the plans of #142 and #60
//! amend them).
//!
//! A seed stands at a generation or orphan key of a tree. Lint rule 8 holds
//! it canonical (its bytes are the compact serialization of its value,
//! members in the template's order, `x-unknown` last), at most 4 096 bytes,
//! and every leaf from a closed source: its `bundle` a placeholder of
//! [`PLACEHOLDERS`] or a form of [`K_FORMS`], never a signed container nor
//! a part of one. Lint rule 4 recomputes an `edit` from the canonical seed,
//! and judges the dependent `bundle-withheld`: the seed is the clear view
//! of its twin's generation recipe, `bundle` and `bundle_sha384` apart,
//! changed at one place by one closed value. The whole seed, or its
//! `trust`, may be written by position, the array of its values in the
//! template's order; each value is then read by the name of its place. An
//! order vector holds a seed of two faults, one of each twin
//! ([`order_faults`]).

use std::collections::{BTreeMap, BTreeSet};

use crate::index::Digester;
use crate::lint::Outcome;
use crate::reader::{Role, parse_bytes};
use crate::recipes::{json_escaped, value_of_form};
use crate::relational::{Inputs, ReadVector, clear_change, under};
use crate::report::Violation;
use crate::trees::{GENERATION_TEMPLATE, KeyKind, content_key, trees};
use crate::value::{Json, child};

/// The dependent of a twin whose generation file is a seed.
pub const WITHHELD: &str = "bundle-withheld";

/// The bound of a seed's bytes.
pub const MAX_BYTES: usize = 4096;

/// The one name of an unknown member, at the top and in `trust`.
pub const UNKNOWN: &str = "x-unknown";

/// The placeholders of a seed's `bundle`, with the bytes each decodes to:
/// one to three zero bytes, and three `~`. None holds a `.` or decodes to
/// a JSON text.
pub const PLACEHOLDERS: [(&str, &[u8]); 4] = [
    ("AA", &[0]),
    ("AAA", &[0, 0]),
    ("AAAA", &[0, 0, 0]),
    ("fn5-", &[0x7e, 0x7e, 0x7e]),
];

/// The forms of a `bundle` that does not decode (record 0006, rule R6):
/// the form's name, the member as written and the placeholder its lenient
/// reading equals.
pub const K_FORMS: [(&str, &str, &str); 6] = [
    ("padded", "AA==", "AA"),
    ("space", "AA AA", "AAAA"),
    ("line-break", "AA\nAA", "AAAA"),
    ("outside-alphabet", "fn5+", "fn5-"),
    ("unused-bits", "AB", "AA"),
    ("unused-bits", "AAB", "AAA"),
];

/// The members of a generation file, in the template's order.
const TOP: [&str; 7] = [
    "state_format",
    "root",
    "org",
    "bundle",
    "bundle_sha384",
    "trust",
    "writer",
];

/// The members of `trust`, in the template's order.
const TRUST: [&str; 6] = [
    "delegation_version",
    "profile_version",
    "snapshot_version",
    "delegation_sha384",
    "profile_sha384",
    "snapshot_sha384",
];

/// The closed edit classes.
const CLASSES: [&str; 7] = [
    "bom",
    "invalid-utf8",
    "lone-surrogate",
    "trailing-null",
    "duplicate",
    "fraction",
    "exponent",
];

/// The closed atoms a member of a seed may hold in place of its value.
pub fn atoms() -> [Json; 8] {
    [
        Json::Null,
        Json::Bool(true),
        Json::Integer(0),
        Json::Integer(42),
        Json::String(String::new()),
        Json::String("x".to_string()),
        Json::Array(Vec::new()),
        Json::Object(Vec::new()),
    ]
}

fn is_atom(value: &Json) -> bool {
    atoms().iter().any(|atom| atom == value)
}

/// The array of the values of `object`, in the order of `names`: the one
/// form of a seed that writes a struct by position. `None` when `object`
/// does not hold exactly these members.
fn positional(names: &[&str], object: &Json) -> Option<Json> {
    if object.as_object()?.len() != names.len() {
        return None;
    }
    names
        .iter()
        .map(|name| object.get(name).cloned())
        .collect::<Option<Vec<Json>>>()
        .map(Json::Array)
}

/// The object whose [`positional`] form is `value`: `None` for anything
/// but an array of as many values as `names`.
fn named(names: &[&str], value: &Json) -> Option<Json> {
    let values = value.as_array()?;
    (values.len() == names.len()).then(|| {
        Json::Object(
            names
                .iter()
                .map(|name| name.to_string())
                .zip(values.iter().cloned())
                .collect(),
        )
    })
}

/// Whether `at` is where a seed holds `trust`: its member, or its place
/// when the whole seed is written by position.
fn is_trust(at: &str) -> bool {
    at == "/trust"
        || TOP
            .iter()
            .position(|name| *name == "trust")
            .is_some_and(|position| at == format!("/{position}"))
}

/// The digests a seed is judged with, computed once per run.
#[derive(Debug, Clone, Default)]
pub struct Digests {
    /// The SHA-384 of the bytes of each placeholder, by placeholder.
    pub placeholders: BTreeMap<&'static str, String>,
    /// The SHA-384 of each clear payload under `payloads/`, seeds apart.
    pub payloads: BTreeSet<String>,
}

/// Every seed of a vector: the place of the content, the file, and the
/// edit when there is one.
pub fn seeds(vector: &Json) -> Vec<(String, String, Option<&Json>)> {
    let mut found = Vec::new();
    for (tree_at, entries) in trees(vector) {
        for (position, entry) in entries.iter().enumerate() {
            let Some(content) = entry.get("content") else {
                continue;
            };
            let Some(file) = content.get("file").and_then(Json::as_str) else {
                continue;
            };
            let at = format!("{tree_at}/{position}/content");
            if matches!(
                content_key(vector, &at),
                Some((_, _, KeyKind::Generation { .. } | KeyKind::Orphan { .. }))
            ) {
                found.push((at, file.to_string(), content.get("edit")));
            }
        }
    }
    found
}

/// Where an order vector and one of its twins each hold a seed at one
/// entry of their starting trees, `file` being the vector's: the place of
/// the name of the file, and the seed of the twin there. The two names differ
/// with the change alone, which is judged between these two documents.
pub fn seed_pair(vector: &Json, twin: &Json, file: &str) -> Option<(String, String)> {
    let held = |vector: &Json| -> Vec<(String, String)> {
        seeds(vector)
            .into_iter()
            .filter(|(at, _, _)| at.starts_with("/tree/"))
            .map(|(at, file, _)| (at, file))
            .collect()
    };
    let theirs = held(twin);
    held(vector)
        .into_iter()
        .filter(|(_, name)| name == file)
        .find_map(|(at, _)| {
            let (_, paired) = theirs.iter().find(|(place, _)| *place == at)?;
            Some((child(&at, "file"), paired.clone()))
        })
}

/// Why the declared `change` of a seed of the starting tree tells nothing
/// apart: the entry it lies in is the temporary file of a generation, which
/// no reader opens. The seed is named by its file, or by its entry for an
/// edit.
pub fn unread_change(vector: &Json, change: &Json) -> Option<String> {
    let file = change.get("file").and_then(Json::as_str);
    let at = change.get("at").and_then(Json::as_str)?;
    let entries: Vec<String> = seeds(vector)
        .into_iter()
        .filter(|(place, name, _)| {
            place.starts_with("/tree/")
                && match file {
                    Some(file) => name == file,
                    None => under(at, place),
                }
        })
        .map(|(place, _, _)| place)
        .collect();
    let read = |place: &String| {
        matches!(
            content_key(vector, place),
            Some((_, _, KeyKind::Generation { .. }))
        )
    };
    let first = entries.first()?;
    (!entries.iter().any(read)).then(|| {
        format!(
            "/change: the seed at `{first}` is an orphan's: no reader opens it, and its change tells nothing from the twin"
        )
    })
}

/// Lint rule 4 over an order vector whose two twins, like itself, hold a
/// seed at one entry, or carry a record their schema refuses: what tells the
/// vector from one twin lies where the other twin differs from its own.
/// Everywhere else the vector is that other twin, so it holds its fault there
/// too, value included: a change that takes a fault away is no order of two
/// faults. Each twin comes with its entry of `twin`, the first one at
/// `/twin/0`.
pub fn order_faults(vector: &Json, first: (&Json, &Json), second: (&Json, &Json)) -> Vec<String> {
    let places =
        |vector: &Json| -> Vec<String> { seeds(vector).into_iter().map(|(at, _, _)| at).collect() };
    let (left, right) = (places(first.1), places(second.1));
    let seeded = places(vector)
        .iter()
        .any(|at| at.starts_with("/tree/") && left.contains(at) && right.contains(at));
    // A twin whose fault is a member of the record it carries says so by the
    // file it changes; one that hands another whole record says it by a name.
    let in_a_record = |other: &Json| {
        other
            .pointer("/twin/change/file")
            .and_then(Json::as_str)
            .is_some_and(|file| crate::relational::carries(other, file))
    };
    [(0, first.0, second.1), (1, second.0, first.1)]
        .into_iter()
        .filter(|(_, declared, other)| {
            (seeded || in_a_record(other))
                && declared.pointer("/change/at") != other.pointer("/twin/change/at")
        })
        .map(|(position, _, other)| {
            format!(
                "/twin/{position}/change/at: not the place `{}` differs from its own twin at: between two files, an order vector differs from one twin by the fault of the other",
                other.get("id").and_then(Json::as_str).unwrap_or("")
            )
        })
        .collect()
}

/// The digests of the run, when one vector at least holds a seed.
pub fn digests(
    inputs: &Inputs<'_>,
    vectors: &[ReadVector],
    digester: &mut dyn Digester,
) -> Result<Option<Digests>, String> {
    if !vectors
        .iter()
        .any(|read| read.clean && !seeds(&read.vector).is_empty())
    {
        return Ok(None);
    }
    let preimages: Vec<Vec<u8>> = PLACEHOLDERS
        .iter()
        .map(|(_, bytes)| bytes.to_vec())
        .collect();
    let held = digester.sha384_of(&preimages)?;
    let payloads: Vec<String> = inputs
        .in_roots
        .iter()
        .filter(|file| {
            file.starts_with("payloads/")
                && !file.starts_with("payloads/state/")
                && file.ends_with(".json")
        })
        .cloned()
        .collect();
    let payload_digests = digester.sha384(inputs.dir, &payloads)?;
    Ok(Some(Digests {
        placeholders: PLACEHOLDERS
            .iter()
            .map(|(name, _)| *name)
            .zip(held)
            .collect(),
        payloads: payload_digests.into_iter().collect(),
    }))
}

/// The canonical bytes of a seed's value, and the span of each member of
/// its top object and of `trust`: its pointer, the offset of its name and
/// the end of its value.
pub fn canonical(value: &Json) -> (Vec<u8>, Vec<(String, usize, usize)>) {
    let mut out = Vec::new();
    let mut spans = Vec::new();
    write(value, "", 0, &mut out, &mut spans);
    (out, spans)
}

/// The rank of a member name in its object: the template's order, then
/// any other name, `x-unknown` among them, after it.
fn rank(order: &[&str], name: &str) -> usize {
    order
        .iter()
        .position(|known| *known == name)
        .unwrap_or(order.len())
}

fn write(
    value: &Json,
    at: &str,
    depth: usize,
    out: &mut Vec<u8>,
    spans: &mut Vec<(String, usize, usize)>,
) {
    match value {
        Json::Null => out.extend_from_slice(b"null"),
        Json::Bool(held) => out.extend_from_slice(if *held { b"true" } else { b"false" }),
        Json::Integer(number) => out.extend_from_slice(number.to_string().as_bytes()),
        Json::String(text) => {
            out.push(b'"');
            out.extend_from_slice(&json_escaped(text));
            out.push(b'"');
        }
        Json::Array(items) => {
            out.push(b'[');
            for (position, item) in items.iter().enumerate() {
                if position > 0 {
                    out.push(b',');
                }
                write(item, &format!("{at}/{position}"), depth + 1, out, spans);
            }
            out.push(b']');
        }
        Json::Object(members) => {
            let order: &[&str] = match (depth, at) {
                (0, _) => &TOP,
                (1, at) if is_trust(at) => &TRUST,
                _ => &[],
            };
            let mut sorted: Vec<&(String, Json)> = members.iter().collect();
            sorted.sort_by_key(|(name, _)| rank(order, name));
            out.push(b'{');
            for (position, (name, member)) in sorted.into_iter().enumerate() {
                if position > 0 {
                    out.push(b',');
                }
                let start = out.len();
                out.push(b'"');
                out.extend_from_slice(&json_escaped(name));
                out.extend_from_slice(b"\":");
                let here = child(at, name);
                write(member, &here, depth + 1, out, spans);
                if depth <= 1 {
                    spans.push((here, start, out.len()));
                }
            }
            out.push(b'}');
        }
    }
}

/// What a digest form (record 0007, section 2, rule 6) makes of a digest.
fn forms_of(digest: &str) -> Vec<String> {
    let mut forms = vec![digest.to_ascii_uppercase()];
    let mut short = digest.to_string();
    short.pop();
    forms.push(short.clone());
    short.push('g');
    forms.push(short);
    forms
}

/// Whether `text` is `digest` or a digest form of it.
fn is_digest_or_form(text: &str, digest: &str) -> bool {
    text == digest || forms_of(digest).iter().any(|form| form == text)
}

/// Whether `token` follows the identifier grammar of record 0003, rule 15.
fn is_identifier(token: &str) -> bool {
    let bytes = token.as_bytes();
    !bytes.is_empty()
        && bytes
            .iter()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
        && bytes.first() != Some(&b'-')
        && bytes.last() != Some(&b'-')
}

/// Whether `text` is a writer of the closed sources: the plain grammar,
/// or one of the two overlong forms.
fn is_closed_writer(text: &str) -> bool {
    (text.len() <= 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b' ' | b'.' | b'-')))
        || text == "w".repeat(65)
        || text == "é".repeat(33)
}

/// The bytes a `bundle` member stands for: a placeholder's own, or the
/// placeholder a K form declares. `None` for any other value.
pub fn preimage_of(bundle: &str) -> Option<&'static str> {
    if let Some((name, _)) = PLACEHOLDERS.iter().find(|(name, _)| *name == bundle) {
        return Some(name);
    }
    K_FORMS
        .iter()
        .find(|(_, form, _)| *form == bundle)
        .map(|(_, _, preimage)| *preimage)
}

/// The places of a seed's leaves outside their closed source (lint rule
/// 8). `fingerprints` are those of build.json.
pub fn leaf_findings(
    document: &Json,
    fingerprints: &BTreeSet<String>,
    digests: &Digests,
) -> Vec<String> {
    let mut findings = Vec::new();
    let by_position = named(&TOP, document);
    let Json::Object(members) = by_position.as_ref().unwrap_or(document) else {
        if !is_atom(document) {
            findings.push(
                "the seed is no object, no array of its seven values and no closed atom: `null`, `true`, `0`, `42`, `\"\"`, `\"x\"`, `[]` or `{}`"
                    .to_string(),
            );
        }
        return findings;
    };
    let placeholder_digests: Vec<&String> = digests.placeholders.values().collect();
    for (name, value) in members {
        let at = child("", name);
        if !TOP.contains(&name.as_str()) && name != UNKNOWN {
            findings.push(outside(&at, name));
            continue;
        }
        if is_atom(value) && name != "trust" {
            continue;
        }
        let trust = named(&TRUST, value).filter(|_| name == "trust");
        let value = trust.as_ref().unwrap_or(value);
        let closed = match (name.as_str(), value) {
            ("state_format", Json::Integer(1 | 2)) => true,
            ("state_format", Json::String(text)) => text == "1",
            ("root", Json::String(text)) => fingerprints
                .iter()
                .any(|fingerprint| is_digest_or_form(text, fingerprint)),
            ("org", Json::String(text)) => {
                is_identifier(text) || is_identifier(&text.to_ascii_lowercase())
            }
            ("bundle", Json::String(text)) => preimage_of(text).is_some(),
            ("bundle_sha384", Json::String(text)) => placeholder_digests
                .iter()
                .any(|digest| is_digest_or_form(text, digest)),
            ("trust", Json::Object(inner)) => {
                for (inner_name, inner_value) in inner {
                    let inner_at = child(&at, inner_name);
                    if !TRUST.contains(&inner_name.as_str()) && inner_name != UNKNOWN {
                        findings.push(outside(&inner_at, inner_name));
                        continue;
                    }
                    if is_atom(inner_value) {
                        continue;
                    }
                    let fine = match (inner_name.as_str(), inner_value) {
                        (version, Json::Integer(number)) if version.ends_with("_version") => {
                            TRUST.contains(&version) && *number >= 0
                        }
                        (digest, Json::String(text)) if digest.ends_with("_sha384") => {
                            TRUST.contains(&digest)
                                && digests
                                    .payloads
                                    .iter()
                                    .any(|held| is_digest_or_form(text, held))
                        }
                        _ => false,
                    };
                    if !fine {
                        findings.push(outside(&inner_at, inner_name));
                    }
                }
                true
            }
            ("trust", _) => is_atom(value),
            ("writer", Json::String(text)) => is_closed_writer(text),
            _ => false,
        };
        if !closed {
            findings.push(outside(&at, name));
        }
    }
    findings
}

fn outside(at: &str, name: &str) -> String {
    if TOP.contains(&name) || TRUST.contains(&name) || name == UNKNOWN {
        format!(
            "{at}: the value is outside the closed source of the member: a seed holds a placeholder, a value its twin's recipe gives, a form of one, or a closed atom"
        )
    } else {
        format!(
            "{at}: `{name}` is no member of a generation file, and an unknown member is named `{UNKNOWN}`"
        )
    }
}

/// The edit a class makes of the canonical seed `bytes`: its offset, the
/// bytes it removes and the bytes it inserts; or why it cannot.
pub fn edit_of(
    class: &str,
    member: Option<&str>,
    document: &Json,
    bytes: &[u8],
    spans: &[(String, usize, usize)],
) -> Result<(usize, usize, Vec<u8>), String> {
    let writer_quote = || -> Result<usize, String> {
        match document.get("writer") {
            Some(Json::String(_)) => spans
                .iter()
                .find(|(at, _, _)| at == "/writer")
                .map(|(_, _, end)| end - 1)
                .ok_or_else(|| "the seed holds no `writer`".to_string()),
            _ => Err(format!(
                "`{class}` inserts before the closing quote of `writer`, and the seed's `writer` is no string"
            )),
        }
    };
    match class {
        "bom" => Ok((0, 0, vec![0xEF, 0xBB, 0xBF])),
        "invalid-utf8" => Ok((writer_quote()?, 0, vec![0xFF])),
        "lone-surrogate" => Ok((writer_quote()?, 0, b"\\ud800".to_vec())),
        "trailing-null" => Ok((bytes.len(), 0, b" null".to_vec())),
        "fraction" | "exponent" => match document.get("state_format") {
            Some(Json::Integer(_)) => spans
                .iter()
                .find(|(at, _, _)| at == "/state_format")
                .map(|(_, _, end)| {
                    let insert: &[u8] = if class == "fraction" { b".0" } else { b"e0" };
                    (*end, 0, insert.to_vec())
                })
                .ok_or_else(|| "the seed holds no `state_format`".to_string()),
            _ => Err(format!(
                "`{class}` inserts right after the digits of `state_format`, and the seed's `state_format` is no integer"
            )),
        },
        "duplicate" => {
            let member =
                member.ok_or_else(|| "`duplicate` names the member it repeats".to_string())?;
            let (_, start, end) = spans
                .iter()
                .find(|(at, _, _)| at == member)
                .ok_or_else(|| format!("`{member}` is no member of the seed"))?;
            let mut insert = vec![b','];
            insert.extend_from_slice(&bytes[*start..*end]);
            Ok((*end, 0, insert))
        }
        other => Err(format!(
            "`{other}` is no edit class: {}",
            CLASSES.join(", ")
        )),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Lint rules 8 and 4 over the seeds of one vector: the size, the
/// canonical form and the closed leaves of each, and its edit.
pub fn seed_rules(inputs: &Inputs<'_>, read: &ReadVector, digests: &Digests, out: &mut Outcome) {
    let fingerprints: BTreeSet<String> = inputs
        .builds
        .map(|builds| {
            builds
                .values()
                .map(|entry| entry.fingerprint.clone())
                .collect()
        })
        .unwrap_or_default();
    for (at, file, edit) in seeds(&read.vector) {
        let mut add = |rule: &'static str, detail: String| {
            out.violations
                .push(Violation::new(&read.path, rule, format!("{at}: {detail}")))
        };
        let Ok(bytes) = std::fs::read(inputs.dir.join(&file)) else {
            // Lint rule 3 names a file that cannot be read.
            continue;
        };
        if bytes.len() > MAX_BYTES {
            add(
                crate::relational::RULE_ASSEMBLY,
                format!(
                    "the seed `{file}` is {} bytes, over its bound of {MAX_BYTES}",
                    bytes.len()
                ),
            );
        }
        let Ok(document) = parse_bytes(&bytes, Role::Payload) else {
            // Lint rule 3 reads every clear file and names what it refuses.
            continue;
        };
        let (written, spans) = canonical(&document);
        if written != bytes {
            add(
                crate::relational::RULE_ASSEMBLY,
                format!(
                    "the seed `{file}` is not in its canonical form: compact, members in the template's order and `{UNKNOWN}` last, no byte around the value"
                ),
            );
        }
        for detail in leaf_findings(&document, &fingerprints, digests) {
            add(
                crate::relational::RULE_ASSEMBLY,
                format!("the seed `{file}` {detail}"),
            );
        }
        if let Some(Json::String(bundle)) = document.get("bundle")
            && let Some((name, form, preimage)) = K_FORMS.iter().find(|(_, form, _)| form == bundle)
        {
            let decoded = PLACEHOLDERS
                .iter()
                .find(|(held, _)| held == preimage)
                .map(|(_, bytes)| bytes.to_vec());
            if value_of_form(form.as_bytes()) != decoded {
                add(
                    crate::relational::RULE_ASSEMBLY,
                    format!(
                        "the seed `{file}` /bundle: the {name} form `{}` does not read, leniently, as its placeholder `{preimage}`",
                        form.escape_default()
                    ),
                );
            }
        }
        let Some(edit) = edit else {
            continue;
        };
        let class = edit.get("class").and_then(Json::as_str).unwrap_or("");
        let member = edit.get("member").and_then(Json::as_str);
        if member.is_some() && class != "duplicate" {
            add(
                crate::relational::RULE_TWINS,
                format!("/edit/member: `{class}` names no member: `duplicate` alone does"),
            );
        }
        match edit_of(class, member, &document, &written, &spans) {
            Err(detail) => add(crate::relational::RULE_TWINS, format!("/edit: {detail}")),
            Ok((offset, remove, insert)) => {
                // Each class inserts one byte or more at an offset within
                // the seed and removes none: the declared bytes, equal to
                // these, are never a no-op nor out of the seed.
                let declared_at = edit.get("at").and_then(Json::as_integer);
                let declared_remove = edit.get("remove").and_then(Json::as_integer);
                let declared_insert = edit.get("insert").and_then(Json::as_str).unwrap_or("");
                if declared_at != i64::try_from(offset).ok()
                    || declared_remove != i64::try_from(remove).ok()
                    || declared_insert != hex(&insert)
                {
                    add(
                        crate::relational::RULE_TWINS,
                        format!(
                            "/edit: `{class}` inserts `{}` at {offset}, removing {remove} byte(s), in the canonical seed `{file}`: the edit declares other bytes",
                            hex(&insert)
                        ),
                    );
                }
            }
        }
    }
}

/// The value of a change a seed's twin declares at `at`, against the
/// value `twin` the seed would hold there without the change: a closed
/// atom, a closed form of the member, or the values of the whole document
/// or of `trust` written by position.
fn closed_change(
    at: &str,
    value: &Json,
    twin: Option<&Json>,
    fingerprints: &BTreeSet<String>,
    digests: &Digests,
    preimage_digest: Option<&String>,
) -> bool {
    if is_atom(value) {
        return true;
    }
    let held = twin.and_then(Json::as_str).unwrap_or("");
    match (at, value) {
        ("/state_format", Json::Integer(2)) => true,
        ("/state_format", Json::String(text)) => text == "1",
        ("/root", Json::String(text)) => {
            forms_of(held).contains(text)
                || (fingerprints.contains(text) && text != held && !held.is_empty())
        }
        ("/org", Json::String(text)) => {
            (text != held && is_identifier(text)) || *text == held.to_ascii_uppercase()
        }
        ("/bundle", Json::String(text)) => K_FORMS.iter().any(|(_, form, _)| form == text),
        ("/bundle_sha384", Json::String(text)) => match preimage_digest {
            Some(truth) => {
                forms_of(truth).contains(text)
                    || (digests.placeholders.values().any(|digest| digest == text) && text != truth)
            }
            None => false,
        },
        ("/writer", Json::String(text)) => *text == "w".repeat(65) || *text == "é".repeat(33),
        ("", Json::Array(_)) => {
            twin.and_then(|twin| positional(&TOP, twin)).as_ref() == Some(value)
        }
        ("/trust", Json::Array(_)) => {
            twin.and_then(|twin| positional(&TRUST, twin)).as_ref() == Some(value)
        }
        (version, Json::Integer(0))
            if version.starts_with("/trust/") && version.ends_with("_version") =>
        {
            true
        }
        (digest, Json::String(text))
            if digest.starts_with("/trust/") && digest.ends_with("_sha384") =>
        {
            forms_of(held).contains(text)
        }
        _ => false,
    }
}

/// The dependent `bundle-withheld` of lint rule 4: the negative's seed at
/// one key of its starting tree, the twin's assembled generation at the
/// same key, every other member a runner hands the operation equal, and
/// the seed the clear view of the twin's recipe but at `bundle`,
/// `bundle_sha384` and the one declared change.
pub fn withheld_twin(
    inputs: &Inputs<'_>,
    vector: &Json,
    twin: &Json,
    change: &Json,
    follows: &[&str],
    digests: Option<&Digests>,
) -> Vec<String> {
    let mut findings = Vec::new();
    if follows != [WITHHELD] {
        findings.push(format!(
            "/follows: a seed's twin declares `{WITHHELD}` alone"
        ));
    }
    let entries = |vector: &Json| -> Vec<Json> {
        vector
            .get("tree")
            .and_then(Json::as_array)
            .map(<[Json]>::to_vec)
            .unwrap_or_default()
    };
    let (mine, theirs) = (entries(vector), entries(twin));
    let differing: Vec<usize> = (0..mine.len().max(theirs.len()))
        .filter(
            |&position| match (mine.get(position), theirs.get(position)) {
                (Some(left), Some(right)) => !left.same(right),
                _ => true,
            },
        )
        .collect();
    let [position] = differing.as_slice() else {
        findings.push(format!(
            "`{WITHHELD}` names one entry of the starting tree, a seed in the vector and the assembled generation of its twin, and {} entries differ",
            differing.len()
        ));
        return findings;
    };
    let position = *position;
    let content_at = format!("/tree/{position}/content");
    let (Some(entry), Some(twin_entry)) = (mine.get(position), theirs.get(position)) else {
        findings.push(format!(
            "`{WITHHELD}`: `/tree/{position}` is an entry of one side alone"
        ));
        return findings;
    };
    let without_content = |entry: &Json| match entry {
        Json::Object(members) => Json::Object(
            members
                .iter()
                .filter(|(name, _)| name != "content")
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    };
    if !without_content(entry).same(&without_content(twin_entry)) {
        findings.push(format!(
            "`/tree/{position}`: the entry differs from the twin's beyond its content: a seed and its twin stand at one key"
        ));
    }
    let seed = entry.get("content");
    let file = seed
        .and_then(|content| content.get("file"))
        .and_then(Json::as_str);
    let recipe = twin_entry
        .get("content")
        .and_then(|content| content.get("assemble"))
        .and_then(Json::as_str)
        .and_then(|name| inputs.library.recipes.get(name))
        .filter(|recipe| recipe.template() == GENERATION_TEMPLATE);
    let (Some(file), Some(recipe)) = (file, recipe) else {
        findings.push(format!(
            "`{WITHHELD}`: `{content_at}` is no seed in the vector, or no assembled generation in the twin: the dependent stands between a seed and its assembled generation file"
        ));
        return findings;
    };
    // Every other member a runner hands the operation is the twin's; the
    // clear files are the twin's and the seed.
    let rest = |vector: &Json| {
        let mut subject = crate::relational::subject_of(vector);
        if let Json::Object(members) = &mut subject {
            for (name, value) in members.iter_mut() {
                if name != "tree" {
                    continue;
                }
                if let Json::Array(items) = value
                    && let Some(Json::Object(entry)) = items.get_mut(position)
                {
                    entry.retain(|(key, _)| key != "content");
                }
            }
        }
        subject
    };
    if !rest(vector).same(&rest(twin)) {
        findings.push(
            "the vector differs from its twin elsewhere than the seed: a second difference"
                .to_string(),
        );
    }
    let clear = |vector: &Json, skip: Option<&str>| -> Vec<Json> {
        vector
            .get("clear")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .filter(|entry| entry.get("file").and_then(Json::as_str) != skip)
            .cloned()
            .collect()
    };
    if !Json::Array(clear(vector, Some(file))).same(&Json::Array(clear(twin, None))) {
        findings.push(format!(
            "`clear` differs from the twin's beyond the seed `{file}`: a second difference"
        ));
    }
    let Some(digests) = digests else {
        return findings;
    };
    let built = inputs.library.build(inputs.dir, &recipe.id);
    let template = inputs.library.templates.get(GENERATION_TEMPLATE);
    let view = match (template, recipe.document.get("fill")) {
        (Some(template), Some(fill)) if built.findings.is_empty() => {
            crate::recipes::clear_view(&template.members, fill, &built, "")
        }
        _ => None,
    };
    let Some(view) = view else {
        // Lint rule 8 names a recipe that does not build.
        return findings;
    };
    let Some(document) = std::fs::read(inputs.dir.join(file))
        .ok()
        .and_then(|bytes| parse_bytes(&bytes, Role::Payload).ok())
    else {
        return findings;
    };
    let op = change.get("op").and_then(Json::as_str).unwrap_or("");
    let at = change.get("at").and_then(Json::as_str).unwrap_or("");
    let edit_at = format!("{content_at}/edit");
    let is_edit = change.get("file").is_none() && at == edit_at;
    if is_edit && (op != "member-added" || seed.and_then(|seed| seed.get("edit")).is_none()) {
        findings.push(format!(
            "/change: an edit is the change `member-added` at `{edit_at}`, and the seed holds it"
        ));
    }
    if is_edit
        && let Some(declared) = change.get("value")
        && !seed
            .and_then(|seed| seed.get("edit"))
            .is_some_and(|held| held.same(declared))
    {
        findings.push(format!(
            "/change/value: the vector holds another value at `{edit_at}`"
        ));
    }
    if !is_edit {
        if change.get("file").and_then(Json::as_str) != Some(file) {
            findings.push(format!(
                "/change/file: the change of a seed's twin is at the seed `{file}`, or is its edit at `{edit_at}`"
            ));
            return findings;
        }
        if seed.and_then(|seed| seed.get("edit")).is_some() {
            findings.push(format!(
                "`{content_at}/edit`: a seed with an edit differs from its twin by the edit alone"
            ));
        }
    }
    // A seed written whole by position is read by the names of its values.
    let by_position = named(&TOP, &document);
    let read = by_position.as_ref().unwrap_or(&document);
    // The truth at `bundle_sha384`: the digest of what the seed's bundle
    // stands for.
    let bundle = read.get("bundle").and_then(Json::as_str);
    let truth = bundle
        .and_then(preimage_of)
        .and_then(|preimage| digests.placeholders.get(preimage));
    let changed = |name: &str| !is_edit && at == format!("/{name}");
    // A malformed encoding is itself the change, even if its lenient
    // reading gives the right bytes for the digest.
    if !changed("bundle")
        && let Some(value) = read.get("bundle")
        && !value
            .as_str()
            .is_some_and(|text| digests.placeholders.contains_key(text))
    {
        findings.push(format!(
            "`{file}` /bundle: only a placeholder may accompany a change elsewhere"
        ));
    }
    // The view with the seed's placeholder and its digest in place, but
    // where the change is.
    let mut expected = view.clone();
    if let Json::Object(members) = &mut expected {
        for name in ["bundle", "bundle_sha384"] {
            if changed(name) {
                continue;
            }
            let held = read.get(name).cloned();
            if let (Some(slot), Some(held)) = (
                members.iter_mut().find(|(key, _)| key == name),
                held.clone(),
            ) {
                slot.1 = held;
            }
        }
    }
    if is_edit {
        let mut found = Vec::new();
        crate::relational::differences(&document, &expected, &mut found);
        for place in found {
            findings.push(format!(
                "`{file}` {place}: the seed differs from the clear view of `{}` beyond its placeholder: an edit's seed is the view",
                recipe.id
            ));
        }
    } else {
        let result = clear_change(&document, &expected, op, at, change.get("value"));
        findings.extend(result.findings);
        if !result.real {
            findings.push(format!(
                "the declared change `{op}` at `{at}` of `{file}` is not what tells the seed from the clear view of `{}` there",
                recipe.id
            ));
        }
        for place in &result.outside {
            findings.push(format!(
                "`{file}` {place}: the seed differs from the clear view of `{}` outside the declared change, `bundle` and `bundle_sha384`: a second difference",
                recipe.id
            ));
        }
        let fingerprints: BTreeSet<String> = inputs
            .builds
            .map(|builds| {
                builds
                    .values()
                    .map(|entry| entry.fingerprint.clone())
                    .collect()
            })
            .unwrap_or_default();
        if op == "member-set"
            && let Some(value) = document.pointer(at)
            && !closed_change(
                at,
                value,
                expected.pointer(at),
                &fingerprints,
                digests,
                truth,
            )
        {
            findings.push(format!(
                "/change/value: the value at `{at}` is no closed atom and no closed form of the member its twin's recipe gives"
            ));
        }
        if op == "member-added"
            && (!matches!(at, "/x-unknown" | "/trust/x-unknown")
                || !document.pointer(at).is_some_and(is_atom))
        {
            findings.push(format!(
                "/change/at: a member added to a seed is `{UNKNOWN}`, at the top or in `trust`, and holds a closed atom"
            ));
        }
    }
    // `bundle_sha384` is the digest of what the bundle stands for, unless
    // the change is there; with no bundle to stand for, the digest of a
    // placeholder.
    if !changed("bundle_sha384")
        && let Some(value) = read.get("bundle_sha384")
    {
        let Json::String(held) = value else {
            findings.push(format!(
                "`{file}` /bundle_sha384: expected the placeholder's digest as a string"
            ));
            return findings;
        };
        let fine = match truth {
            Some(truth) => held == truth,
            None => changed("bundle") && digests.placeholders.values().any(|digest| digest == held),
        };
        if !fine {
            findings.push(format!(
                "`{file}` /bundle_sha384: `{held}` is not the digest of the placeholder its `bundle` stands for"
            ));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_inserts_within_the_seed_and_removes_nothing() {
        let bytes = br#"{"state_format":1,"org":"org-a","writer":"w"}"#;
        let document = parse_bytes(bytes, Role::Payload).expect("a seed");
        let (written, spans) = canonical(&document);
        assert_eq!(written, bytes);
        for class in CLASSES {
            let member = (class == "duplicate").then_some("/org");
            let (at, remove, insert) =
                edit_of(class, member, &document, &written, &spans).expect(class);
            assert!(!insert.is_empty(), "{class}");
            assert_eq!(remove, 0, "{class}");
            assert!(at <= written.len(), "{class}");
        }
        assert_eq!(
            edit_of("duplicate", Some("/org"), &document, &written, &spans),
            Ok((31, 0, br#","org":"org-a""#.to_vec()))
        );
        assert_eq!(
            edit_of("lone-surrogate", None, &document, &written, &spans),
            Ok((43, 0, br"\ud800".to_vec()))
        );
        for (class, insert) in [("fraction", b".0"), ("exponent", b"e0")] {
            assert_eq!(
                edit_of(class, None, &document, &written, &spans),
                Ok((17, 0, insert.to_vec()))
            );
        }
    }

    #[test]
    fn a_spelling_of_the_format_needs_digits() {
        for text in [
            r#"{"state_format":"1"}"#,
            r#"{"state_format":null}"#,
            r#"{"org":"org-a"}"#,
        ] {
            let document = parse_bytes(text.as_bytes(), Role::Payload).expect("a seed");
            let (written, spans) = canonical(&document);
            for class in ["fraction", "exponent"] {
                assert_eq!(
                    edit_of(class, None, &document, &written, &spans),
                    Err(format!(
                        "`{class}` inserts right after the digits of `state_format`, and the seed's `state_format` is no integer"
                    )),
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn each_k_form_reads_leniently_as_its_placeholder() {
        for (name, form, preimage) in K_FORMS {
            assert!(!crate::recipes::is_strict_b64u(form.as_bytes()), "{name}");
            let bytes = PLACEHOLDERS
                .iter()
                .find(|(held, _)| *held == preimage)
                .map(|(_, bytes)| bytes.to_vec());
            assert_eq!(value_of_form(form.as_bytes()), bytes, "{name}");
        }
    }
}
