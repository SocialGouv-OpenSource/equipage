//! What an answer derives from the generation it read: lint rule 8, beside
//! the derived values a vector declares (decision record 0007, section 2,
//! rule 6).
//!
//! An answer that carries `bundle_sha384` says, beside it, which generation
//! that is: the three versions and the three digests of its `position`
//! (decision record 0002, rule 5.3). The resolved view repeats two of them,
//! gives each resource its slug (0003 rule 17) and each consent its root.
//! A vector states all of them and declares none. They are computed again
//! here, from the documents of the bundle the carrier's digest is of: the
//! one an import published, else the stored one at the target of the
//! operation, as lint rule 7 finds it. A document signed again therefore
//! turns red every answer that still gives its former digest.
//!
//! A verdict and an admission answer the applied record they were handed,
//! refreshed: its position is the one the tool applied, not that of the
//! generation read, and three of its members alone may change (0002 rule
//! 5.7). The others are compared with the record of the input.
//!
//! The root of a record or of a consent entry an answer holds is the one the
//! build pins, since a record of another root is refused (0002 rule 5.7).

use std::collections::BTreeMap;

use crate::index::Digester;
use crate::lint::{self, Outcome};
use crate::reader::{self, Role};
use crate::recipes::{RULE_ASSEMBLY, SlotRole};
use crate::relational::{
    Inputs, ReadVector, Transition, carried_places, carrier_of, differences, record_bytes, under,
};
use crate::report::Violation;
use crate::value::Json;

/// The three documents of a bundle, in the order of a position.
const DOCUMENTS: [&str; 3] = ["delegation", "profile", "snapshot"];

/// Where an answer holds the fingerprint of the compiled root, per operation.
/// Lint rule 9 holds the entry of an admission to its record, whose root
/// nothing else judges when there is no verdict and no record is answered.
const ROOTS: [(&str, &str); 8] = [
    ("admit", "/applied/root"),
    ("admit", "/applied/resources/*/root"),
    ("admit", "/entry/root"),
    ("resolve", "/view/consents_required/*/root"),
    ("state/apply", "/applied/root"),
    ("state/apply", "/applied/resources/*/root"),
    ("state/verdict", "/applied/root"),
    ("state/verdict", "/applied/resources/*/root"),
];

/// The operations that answer the record they were handed, refreshed.
const REFRESHING: [&str; 2] = ["admit", "state/verdict"];

/// The members of an applied record a verdict refreshes (0002 rule 5.7).
const REFRESHED: [&str; 3] = ["binding", "bundle_sha384", "valid_until"];

/// The hexadecimal characters of a slug (0003 rule 17).
const SLUG: usize = 20;

/// A digest an answer states, waiting for the one of its preimage.
struct Stated {
    path: String,
    at: String,
    literal: String,
    preimage: usize,
    keep: usize,
    what: String,
}

/// The preimages of the run, each held once, what is compared with them, and
/// the documents of each recipe read.
#[derive(Default)]
struct Batch {
    documents: BTreeMap<String, Result<[Document; 3], String>>,
    preimages: Vec<Vec<u8>>,
    known: BTreeMap<Vec<u8>, usize>,
    stated: Vec<Stated>,
}

impl Batch {
    /// The three documents of the bundle at `source`: the bundle itself, or
    /// the one its generation nests at `/bundle`.
    fn documents(
        &mut self,
        inputs: &Inputs<'_>,
        vector: &Json,
        source: &str,
    ) -> Result<[Document; 3], String> {
        let name = vector
            .pointer(source)
            .and_then(|content| content.get("assemble"))
            .and_then(Json::as_str)
            .ok_or_else(|| format!("`{source}` assembles no generation and no bundle"))?;
        self.documents
            .entry(name.to_string())
            .or_insert_with(|| documents(inputs, name))
            .clone()
    }

    fn preimage(&mut self, bytes: Vec<u8>) -> usize {
        *self.known.entry(bytes).or_insert_with_key(|bytes| {
            self.preimages.push(bytes.clone());
            self.preimages.len() - 1
        })
    }
}

/// Compares each value the answers of `vectors` derive with the generation
/// they read. An error of `openssl` is an error: nothing judged is never a
/// pass.
pub fn check(
    inputs: &Inputs<'_>,
    vectors: &[ReadVector],
    digester: &mut dyn Digester,
    out: &mut Outcome,
) -> Result<(), String> {
    let mut batch = Batch::default();
    for read in vectors.iter().filter(|read| read.clean) {
        for (prefix, op) in lint::operations(&read.vector) {
            let operation = op.get("operation").and_then(Json::as_str).unwrap_or("");
            let expect = op.get("expect").unwrap_or(&Json::Null);
            roots(inputs, read, &prefix, operation, expect, out);
            let held = carrier_of(operation).map(|carrier| carried_places(expect, carrier));
            if held.is_none_or(|held| held.is_empty()) {
                continue;
            }
            if REFRESHING.contains(&operation) {
                refreshed(inputs, read, &prefix, op, expect, out);
                continue;
            }
            let run = Transition::new(inputs, &read.vector, prefix, op);
            positions(inputs, read, &run, op, &mut batch, out);
        }
    }
    if batch.stated.is_empty() {
        return Ok(());
    }
    let digests = digester.sha384_of(&batch.preimages)?;
    if digests.len() != batch.preimages.len() {
        return Err(format!(
            "openssl gave {} digest(s) for {} preimage(s)",
            digests.len(),
            batch.preimages.len()
        ));
    }
    for stated in batch.stated {
        let expected: String = digests[stated.preimage].chars().take(stated.keep).collect();
        out.summary.answer_values += 1;
        if stated.literal != expected {
            out.violations.push(Violation::new(
                &stated.path,
                RULE_ASSEMBLY,
                format!(
                    "{}: `{}` is not `{expected}`, {}",
                    stated.at, stated.literal, stated.what
                ),
            ));
        }
    }
    Ok(())
}

/// The fingerprints of the compiled root an answer holds.
fn roots(
    inputs: &Inputs<'_>,
    read: &ReadVector,
    prefix: &str,
    operation: &str,
    expect: &Json,
    out: &mut Outcome,
) {
    let build = read.vector.get("build").and_then(Json::as_str);
    let Some(compiled) = build.and_then(|id| inputs.builds?.get(id)) else {
        return;
    };
    for (_, at) in ROOTS.iter().filter(|(name, _)| *name == operation) {
        for (held, _) in carried_places(expect, at) {
            let literal = expect.pointer(&held).and_then(Json::as_str);
            out.summary.answer_values += 1;
            if literal != Some(compiled.fingerprint.as_str()) {
                out.violations.push(Violation::new(
                    &read.path,
                    RULE_ASSEMBLY,
                    format!(
                        "{prefix}/expect{held}: `{}` is not `{}`, the root the build pins",
                        literal.unwrap_or(""),
                        compiled.fingerprint
                    ),
                ));
            }
        }
    }
}

/// The members of the applied record an answer hands back which no verdict
/// refreshes: those of the record of the input.
fn refreshed(
    inputs: &Inputs<'_>,
    read: &ReadVector,
    prefix: &str,
    op: &Json,
    expect: &Json,
    out: &mut Outcome,
) {
    let handed = op
        .pointer("/input/applied")
        .filter(|held| !matches!(held, Json::Null))
        .ok_or_else(|| "the input hands no record".to_string())
        .and_then(|held| record_bytes(inputs, held))
        .and_then(|bytes| reader::parse_bytes(&bytes, Role::Payload));
    let handed = match handed {
        Ok(handed) => handed,
        Err(detail) => {
            out.violations.push(Violation::new(
                &read.path,
                RULE_ASSEMBLY,
                format!("{prefix}/expect/applied: a record is answered, and {detail}"),
            ));
            return;
        }
    };
    let answered = expect.get("applied").unwrap_or(&Json::Null);
    if let Json::Object(members) = answered {
        out.summary.answer_values += members
            .iter()
            .filter(|(name, _)| !REFRESHED.contains(&name.as_str()))
            .count();
    }
    let mut places = Vec::new();
    differences(answered, &handed, &mut places);
    places.retain(|place| {
        !REFRESHED
            .iter()
            .any(|name| under(place, &format!("/{name}")))
    });
    for place in places {
        out.violations.push(Violation::new(
            &read.path,
            RULE_ASSEMBLY,
            format!(
                "{prefix}/expect/applied{place}: differs from the record of the input, which a verdict refreshes at {} alone (0002#5.7)",
                REFRESHED.map(|name| format!("`{name}`")).join(", ")
            ),
        ));
    }
}

/// The position beside each carried digest of a bundle, and what the
/// resolved view repeats or derives.
fn positions(
    inputs: &Inputs<'_>,
    read: &ReadVector,
    run: &Transition<'_>,
    op: &Json,
    batch: &mut Batch,
    out: &mut Outcome,
) {
    let Some(carrier) = carrier_of(run.operation) else {
        return;
    };
    let mut findings = Vec::new();
    for (carried, item) in carried_places(run.expect, carrier) {
        let source = match run.incoming {
            Some(at) if run.published() => Ok(format!("{}{at}", run.prefix)),
            _ => run.stored(&read.vector, item),
        };
        // Lint rule 7 reports a target that cannot be told.
        let Ok(source) = source else { continue };
        let documents = match batch.documents(inputs, &read.vector, &source) {
            Ok(documents) => documents,
            Err(detail) => {
                findings.push(format!("{}/expect{carried}: {detail}", run.prefix));
                continue;
            }
        };
        let holder = carried.strip_suffix("/bundle_sha384").unwrap_or(&carried);
        let mut integer = |at: String, kind: &str, version: Option<i64>| {
            let held = run.expect.pointer(&at).and_then(Json::as_integer);
            out.summary.answer_values += 1;
            if held != version {
                findings.push(format!(
                    "{}/expect{at}: {} is not {}, the version of the {kind} `{source}` holds",
                    run.prefix,
                    held.map_or("no integer".to_string(), |held| held.to_string()),
                    version.map_or("written".to_string(), |version| version.to_string()),
                ));
            }
        };
        let mut digest = |at: String, preimage: Vec<u8>, keep: usize, what: String| {
            let literal = run.expect.pointer(&at).and_then(Json::as_str).unwrap_or("");
            let preimage = batch.preimage(preimage);
            batch.stated.push(Stated {
                path: read.path.clone(),
                at: format!("{}/expect{at}", run.prefix),
                literal: literal.to_string(),
                preimage,
                keep,
                what,
            });
        };
        let of = |kind: &str| format!("the digest of the {kind} `{source}` holds");
        for (kind, document) in DOCUMENTS.iter().zip(&documents) {
            let position = format!("{holder}/position/{kind}");
            integer(format!("{position}_version"), kind, document.version);
            digest(
                format!("{position}_sha384"),
                document.bytes.clone(),
                usize::MAX,
                of(kind),
            );
        }
        if run.operation != "resolve" {
            continue;
        }
        let [delegation, profile, _] = &documents;
        let view = "/view/profile";
        integer(
            format!("{view}/delegation_version"),
            "delegation",
            delegation.version,
        );
        integer(format!("{view}/version"), "profile", profile.version);
        digest(
            format!("{view}/sha384"),
            profile.bytes.clone(),
            usize::MAX,
            of("profile"),
        );
        let organisation = op
            .pointer("/input/organisation")
            .and_then(Json::as_str)
            .unwrap_or("");
        for (slug, resource) in carried_places(run.expect, "/view/resources/*/slug") {
            let id = resource
                .and_then(|resource| resource.get("id"))
                .and_then(Json::as_str)
                .unwrap_or("");
            digest(
                slug,
                [organisation.as_bytes(), &[0], id.as_bytes()].concat(),
                SLUG,
                format!("the slug of `{id}` in `{organisation}` (0003#17)"),
            );
        }
    }
    for detail in findings {
        out.violations
            .push(Violation::new(&read.path, RULE_ASSEMBLY, detail));
    }
}

/// One signed document of a bundle: its exact bytes and its `version`.
#[derive(Clone)]
struct Document {
    bytes: Vec<u8>,
    version: Option<i64>,
}

/// The documents of the recipe `name`, a bundle or a generation. The bytes
/// are those its build gives the payload slots.
fn documents(inputs: &Inputs<'_>, name: &str) -> Result<[Document; 3], String> {
    let built = inputs.library.build(inputs.dir, name);
    let document = |kind: &str| {
        let places = [
            format!("/bundle/{kind}/payload"),
            format!("/{kind}/payload"),
        ];
        let slot = built
            .slots
            .iter()
            .find(|slot| slot.role == SlotRole::Payload && places.contains(&slot.pointer))
            .ok_or_else(|| format!("`{name}` fills no {kind} payload"))?;
        let bytes = crate::recipes::value_of_segment(&slot.bytes)
            .ok_or_else(|| format!("`{name}` fills a {kind} payload that decodes to no bytes"))?;
        let version = reader::parse_bytes(&bytes, Role::Payload)
            .ok()
            .and_then(|document| document.get("version").and_then(Json::as_integer));
        Ok::<_, String>(Document { bytes, version })
    };
    Ok([
        document("delegation")?,
        document("profile")?,
        document("snapshot")?,
    ])
}
