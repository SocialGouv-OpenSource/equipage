//! The relational rules of the lint: what one vector says about another
//! vector, a mutation entry or a derived value. Decision record 0007,
//! section 6, rules 4, 5, 7 and 8, in the share of #46:
//!
//! - **lint-4** Twins, clear-file share. A negative names one valid twin
//!   (a positive or a limit); an order vector names two, each a negative of
//!   one of its faults, at two different places, whose own twin is valid;
//!   no other vector names a twin, and none lists a refused organisation
//!   (`state/list`). The change is one operation at one place
//!   of the vector or of one clear file it names; every other difference is
//!   a dependent that `follows` declares and the lint recomputes (a derived
//!   value of rule 8); anything else is a second difference. A change or a
//!   dependent of the recipe share (a segment, a signer, a recipe, an
//!   assembled digest or length, a payload re-encoded, a signature made
//!   again) is red until the recipe schema and the oracle exist (#54).
//! - **lint-5** Mutations, both directions, any kind: every entry a vector
//!   cites exists in a shard `mutations/<operation>/<group>.json` and names
//!   the vector in `reddens`; every vector an entry reddens exists and
//!   cites it; a negative or order vector cites one entry or more; an entry
//!   identifier is unique across the shards.
//! - **lint-7** Order, vector share: `permutation_of` names another vector,
//!   which names this one back, and both hold the same `expect`, but at a
//!   bundle digest carrier and a paired generation, either preserved or
//!   published. Entries match by key and metadata. One input at least is
//!   in the other order. Each carrier names its incoming bundle or the
//!   exact generation in the tree before the operation.
//! - **lint-8** Derivations: `format/derivations.json` holds the five shapes
//!   of section 2, rule 6, member by member as [`SHAPES`] fixes them: the
//!   rule each cites, its parts and separators in order, its encoding, the
//!   characters it keeps and the operations that carry it. Each derived value a
//!   vector declares is assembled from its referenced parts in the shape's
//!   order with the shape's separators, hashed by the pinned `openssl`,
//!   encoded, sliced and compared with its literal; a part that is not the
//!   reference the shape fixes (another file, another place) is red; two
//!   different part lists that give the same preimage are red, since the
//!   shape then does not separate its parts; every vector of an operation a
//!   shape names in `carried_by` declares it.
//!
//! Rules 4 and 8 judge only vectors that the other rules left without a
//! finding, and rules 5 and 7 only vectors that validate against the
//! vector format: a vector already red would add noise, never a pass. When
//! a file under `vectors/` cannot be read, an identifier that names no
//! vector is not reported: the run is red by rule 1 already.
//!
//! The threat these rules answer is an honest contributor's mistake: a
//! twin that differs twice, a mutation list out of step with its vectors, a
//! slug typed by hand. A deliberate bypass in a public, reviewed pull
//! request (a shape edited together with every literal it gives) is caught
//! by review; the pair (`ab`, `c`) and (`a`, `bc`) keeps the separator of
//! the slug visible to the lint even then.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use base64::Engine as _;

use crate::index::Digester;
use crate::lint::{self, MATRIX, Outcome};
use crate::reader::Role;
use crate::report::Violation;
use crate::schema::Registry;
use crate::value::{Json, child, index, items_differ_by_one};

pub const RULE_TWINS: &str = "lint-4";
pub const RULE_MUTATIONS: &str = "lint-5";
pub const RULE_ORDER: &str = "lint-7";
pub const RULE_ASSEMBLY: &str = "lint-8";

pub const DERIVATIONS_FILE: &str = "format/derivations.json";
pub const DERIVATIONS_SCHEMA: &str = "urn:equipage:conformance:derivations:1";
pub const MUTATIONS_SCHEMA: &str = "urn:equipage:conformance:mutations:1";

/// One part of a fixed shape: separator bytes in lowercase hexadecimal,
/// a place of the vector's own input, or a reference to bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedPart {
    Separator(&'static str),
    Input(&'static str),
    Reference(&'static str),
}

/// One shape of `derivations.json` as the record fixes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedShape {
    pub name: &'static str,
    /// The rule of a record whose formula the shape writes.
    pub rule: &'static str,
    pub parts: &'static [FixedPart],
    /// The hash of the preimage; the lint computes SHA-384 alone.
    pub hash: &'static str,
    pub encoding: &'static str,
    pub keep: usize,
    /// Each operation whose every vector declares the shape, with the
    /// place of its literal.
    pub carried_by: &'static [(&'static str, &'static str)],
}

/// The five shapes record 0007, section 2, rule 6 asks
/// `derivations.json` to fix, each as the rule it cites writes it:
/// `kid = BASE64URL(SHA-384(ASCII(alg) ‖ 0x00 ‖ key bytes))` (0002 rule
/// 2.3); the root fingerprint, the digest of the root's payload (0002
/// rule 3.1); a payload digest (0002 rule 1.12); `bundle_sha384` (0006
/// section 3); the slug, the first 20 hexadecimal characters of SHA-384
/// over the organisation identifier, one zero byte and the resource
/// identifier (0003 rule 17). It changes only with an owner's amendment
/// of the rule a shape cites, in the same change as `derivations.json`,
/// which the lint compares with it member by member.
pub const SHAPES: [FixedShape; 5] = [
    FixedShape {
        name: "kid",
        rule: "0002#2.3",
        parts: &[
            FixedPart::Reference("key-alg"),
            FixedPart::Separator("00"),
            FixedPart::Reference("key"),
        ],
        hash: "sha384",
        encoding: "base64url",
        keep: 64,
        carried_by: &[],
    },
    FixedShape {
        name: "root-fingerprint",
        rule: "0002#3.1",
        parts: &[FixedPart::Reference("payload")],
        hash: "sha384",
        encoding: "hex",
        keep: 96,
        carried_by: &[],
    },
    FixedShape {
        name: "payload-sha384",
        rule: "0002#1.12",
        parts: &[FixedPart::Reference("payload")],
        hash: "sha384",
        encoding: "hex",
        keep: 96,
        carried_by: &[],
    },
    FixedShape {
        name: "bundle-sha384",
        rule: "0006#3",
        parts: &[FixedPart::Reference("assembled")],
        hash: "sha384",
        encoding: "hex",
        keep: 96,
        // The members that carry the stored bundle's digest (record 0007,
        // section 2, rule 6, as the owner's answer on the plan of #142
        // amends it): the generation an answer reads, the hint of an
        // applied record.
        carried_by: &[
            ("state/import", "/expect/generation/bundle_sha384"),
            ("state/read", "/expect/generation/bundle_sha384"),
            (
                "state/list",
                "/expect/organisations/*/generation/bundle_sha384",
            ),
            ("state/tree", "/expect/generation/bundle_sha384"),
            ("state/apply", "/expect/applied/bundle_sha384"),
            ("state/verdict", "/expect/applied/bundle_sha384"),
            ("admit", "/expect/applied/bundle_sha384"),
            ("resolve", "/expect/view/generation/bundle_sha384"),
            ("bind", "/expect/publication/generation/bundle_sha384"),
            (
                "cli.surface",
                "/expect/publication/generation/bundle_sha384",
            ),
            (
                "verify/bundle",
                "/expect/publication/generation/bundle_sha384",
            ),
        ],
    },
    FixedShape {
        name: "slug",
        rule: "0003#17",
        parts: &[
            FixedPart::Input("/organisation"),
            FixedPart::Separator("00"),
            FixedPart::Input("/resource"),
        ],
        hash: "sha384",
        encoding: "hex",
        keep: 20,
        carried_by: &[("id.slug", "/expect/slug")],
    },
];

/// A list of parts in words, for a finding.
fn parts_text(parts: &[(&str, String)]) -> String {
    let words: Vec<String> = parts
        .iter()
        .map(|(kind, value)| format!("{kind} {value}"))
        .collect();
    format!("[{}]", words.join(", "))
}

fn fixed_parts(parts: &[FixedPart]) -> Vec<(&'static str, String)> {
    parts
        .iter()
        .map(|part| match part {
            FixedPart::Separator(hex) => ("separator", hex.to_string()),
            FixedPart::Input(pointer) => ("input", pointer.to_string()),
            FixedPart::Reference(name) => ("reference", name.to_string()),
        })
        .collect()
}

fn shape_parts(parts: &[ShapePart]) -> Vec<(&'static str, String)> {
    parts
        .iter()
        .map(|part| match part {
            ShapePart::Separator(bytes) => (
                "separator",
                bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
            ),
            ShapePart::Input(pointer) => ("input", pointer.clone()),
            ShapePart::Reference(name) => ("reference", name.clone()),
        })
        .collect()
}

fn carriers_text(carriers: &[(String, String)]) -> String {
    let words: Vec<String> = carriers
        .iter()
        .map(|(operation, at)| format!("{operation} {at}"))
        .collect();
    format!("[{}]", words.join(", "))
}

/// Compares the shapes of the file with [`SHAPES`]: one finding per member
/// that differs, per shape missing and per shape the record asks for not.
fn fixed_shape_rules(path: &str, shapes: &BTreeMap<String, Shape>, out: &mut Outcome) {
    let mut add = |at: String, detail: String| {
        out.violations.push(Violation::new(
            path,
            RULE_ASSEMBLY,
            format!("{at}: {detail}"),
        ))
    };
    for fixed in &SHAPES {
        let name = fixed.name;
        let Some(shape) = shapes.get(name) else {
            add(
                "/derivations".to_string(),
                format!("the shape `{name}` ({}) is missing", fixed.rule),
            );
            continue;
        };
        let fixes = format!(
            "where record 0007, section 2, rule 6 and {} fix",
            fixed.rule
        );
        if shape.rule != fixed.rule {
            add(
                format!("/derivations/{name}/rule"),
                format!("`{}`, {fixes} `{}`", shape.rule, fixed.rule),
            );
        }
        let (found, wanted) = (shape_parts(&shape.parts), fixed_parts(fixed.parts));
        if found != wanted {
            add(
                format!("/derivations/{name}/parts"),
                format!("{}, {fixes} {}", parts_text(&found), parts_text(&wanted)),
            );
        }
        if shape.hash != fixed.hash {
            add(
                format!("/derivations/{name}/hash"),
                format!("`{}`, {fixes} `{}`", shape.hash, fixed.hash),
            );
        }
        if shape.encoding != fixed.encoding {
            add(
                format!("/derivations/{name}/encoding"),
                format!("`{}`, {fixes} `{}`", shape.encoding, fixed.encoding),
            );
        }
        if shape.keep != fixed.keep {
            add(
                format!("/derivations/{name}/keep"),
                format!("{}, {fixes} {}", shape.keep, fixed.keep),
            );
        }
        let wanted_carriers: Vec<(String, String)> = fixed
            .carried_by
            .iter()
            .map(|(operation, at)| (operation.to_string(), at.to_string()))
            .collect();
        if shape.carried_by != wanted_carriers {
            add(
                format!("/derivations/{name}/carried_by"),
                format!(
                    "{}, {fixes} {}",
                    carriers_text(&shape.carried_by),
                    carriers_text(&wanted_carriers)
                ),
            );
        }
    }
    for name in shapes.keys() {
        if !SHAPES.iter().any(|fixed| fixed.name == name) {
            add(
                format!("/derivations/{name}"),
                "no rule of record 0007, section 2, rule 6 asks for this shape".to_string(),
            );
        }
    }
}

/// The dependents of the recipe share, which #54 recomputes.
const RECIPE_FOLLOWS: [&str; 2] = ["payload-reencoded", "signatures-remade"];

/// One vector as the lint read it.
pub struct ReadVector {
    pub path: String,
    pub vector: Json,
    /// It validates against the vector format.
    pub format_clean: bool,
    /// No other rule found anything in it.
    pub clean: bool,
}

/// What the relational rules read besides the vectors.
pub struct Inputs<'a> {
    pub dir: &'a Path,
    pub in_roots: &'a BTreeSet<String>,
    pub registry: &'a Registry,
    /// Every file under `vectors/` was read.
    pub complete: bool,
    /// The templates and recipes, for the recipe share of rule 4.
    pub library: &'a crate::recipes::Library,
    /// The entries of `build.json`, for a twin under another build.
    pub builds: Option<&'a BTreeMap<String, lint::BuildEntry>>,
}

/// Runs lint rules 4, 5, 7 and 8 (their share of #46). An error of
/// `openssl` is an error: nothing judged is never a pass.
pub fn check(
    inputs: &Inputs<'_>,
    vectors: &[ReadVector],
    digester: &mut dyn Digester,
    out: &mut Outcome,
) -> Result<(), String> {
    let mut by_id: BTreeMap<&str, &ReadVector> = BTreeMap::new();
    for read in vectors {
        if let Some(id) = read.vector.get("id").and_then(Json::as_str) {
            by_id.entry(id).or_insert(read);
        }
    }
    let known = Known {
        by_id: &by_id,
        complete: inputs.complete,
    };
    mutation_rules(inputs, vectors, &known, out);
    for read in vectors.iter().filter(|read| read.format_clean) {
        permutation_rule(inputs, read, &known, out);
        transition_rules(inputs, read, out);
    }
    let shapes = derivation_shapes(inputs, out);
    let signers = crate::recipes::signers(inputs.dir);
    let seeds = crate::seeds::digests(inputs, vectors, digester)?;
    let mut batch = Batch::default();
    for read in vectors.iter().filter(|read| read.clean) {
        if let Some(shapes) = &shapes {
            derived_values(inputs, read, shapes, &mut batch, out);
        }
        if let Some(seeds) = &seeds {
            crate::seeds::seed_rules(inputs, read, seeds, out);
        }
        twin_rule(inputs, read, &known, shapes.as_ref(), seeds.as_ref(), out);
        table_keys(inputs, read, &known, signers.as_ref(), out);
    }
    batch.judge(digester, out)
}

/// The vectors by identifier, and whether every vector file was read.
struct Known<'a> {
    by_id: &'a BTreeMap<&'a str, &'a ReadVector>,
    complete: bool,
}

impl Known<'_> {
    /// The vector of `id`; `Err(true)` when none exists and that can be
    /// said, `Err(false)` when a vector file could not be read.
    fn find(&self, id: &str) -> Result<&ReadVector, bool> {
        self.by_id.get(id).copied().ok_or(self.complete)
    }
}

fn kind(vector: &Json) -> &str {
    vector.get("kind").and_then(Json::as_str).unwrap_or("")
}

fn id(vector: &Json) -> &str {
    vector.get("id").and_then(Json::as_str).unwrap_or("")
}

/// The strings of an array member, those that are strings.
fn strings<'a>(vector: &'a Json, name: &str) -> Vec<&'a str> {
    vector
        .get(name)
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .filter_map(Json::as_str)
        .collect()
}

// Lint rule 5.

/// One entry of a mutation shard.
struct Entry {
    shard: String,
    /// The operation of the shard's path, `mutations/<operation>/`.
    operation: String,
    at: String,
    reddens: Vec<String>,
}

fn mutation_rules(
    inputs: &Inputs<'_>,
    vectors: &[ReadVector],
    known: &Known<'_>,
    out: &mut Outcome,
) {
    let operations: BTreeSet<&str> = MATRIX.iter().map(|(operation, _)| *operation).collect();
    let mut entries: BTreeMap<String, Entry> = BTreeMap::new();
    for file in inputs
        .in_roots
        .iter()
        .filter(|file| file.starts_with("mutations/"))
    {
        let path = format!("{}/{file}", lint::CONFORMANCE);
        let shape = file
            .strip_prefix("mutations/")
            .and_then(|rest| rest.strip_suffix(".json"))
            .and_then(|rest| rest.rsplit_once('/'))
            .filter(|(operation, group)| operations.contains(operation) && is_name(group));
        let Some((operation, _)) = shape else {
            out.violations.push(Violation::new(
                &path,
                RULE_MUTATIONS,
                "a file under mutations/ that is not mutations/<operation>/<group>.json, <operation> one of the closed list",
            ));
            continue;
        };
        let Some(document) = lint::read(&inputs.dir.join(file), &path, Role::Registry, out) else {
            continue;
        };
        if !lint::validate_into(
            inputs.registry,
            MUTATIONS_SCHEMA,
            &document,
            Default::default(),
            &path,
            RULE_MUTATIONS,
            "",
            out,
        ) {
            continue;
        }
        out.summary.mutation_entries += document
            .get("entries")
            .and_then(Json::as_array)
            .map_or(0, <[Json]>::len);
        for (position, entry) in document
            .get("entries")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .enumerate()
        {
            let Some(entry_id) = entry.get("id").and_then(Json::as_str) else {
                continue;
            };
            let at = index("/entries", position);
            if let Some(first) = entries.get(entry_id) {
                out.violations.push(Violation::new(
                    &path,
                    RULE_MUTATIONS,
                    format!(
                        "{at}/id: the entry `{entry_id}` is also an entry of {}: an identifier is unique across the shards",
                        first.shard
                    ),
                ));
                continue;
            }
            entries.insert(
                entry_id.to_string(),
                Entry {
                    shard: path.clone(),
                    operation: operation.to_string(),
                    at,
                    reddens: strings(entry, "reddens")
                        .into_iter()
                        .map(str::to_string)
                        .collect(),
                },
            );
        }
    }
    for (entry_id, entry) in &entries {
        for (position, reddened) in entry.reddens.iter().enumerate() {
            match known.find(reddened) {
                Ok(read) => {
                    let operation = read.vector.get("operation").and_then(Json::as_str);
                    if operation != Some(entry.operation.as_str()) {
                        out.violations.push(Violation::new(
                            &entry.shard,
                            RULE_MUTATIONS,
                            format!(
                                "{}/reddens/{position}: `{reddened}` is a vector of `{}`, and the shard holds the entries of `{}`: an entry lies in the shard of the operation of the vectors it reddens",
                                entry.at,
                                operation.unwrap_or("no operation"),
                                entry.operation
                            ),
                        ));
                    }
                    if !strings(&read.vector, "mutations").contains(&entry_id.as_str()) {
                        out.violations.push(Violation::new(
                            &entry.shard,
                            RULE_MUTATIONS,
                            format!(
                                "{}/reddens/{position}: the entry `{entry_id}` reddens `{reddened}`, which does not cite it in its mutations",
                                entry.at
                            ),
                        ));
                    }
                }
                Err(true) => out.violations.push(Violation::new(
                    &entry.shard,
                    RULE_MUTATIONS,
                    format!("{}/reddens/{position}: `{reddened}` is no vector", entry.at),
                )),
                Err(false) => {}
            }
        }
    }
    for read in vectors {
        let vector = &read.vector;
        let cited = strings(vector, "mutations");
        if matches!(kind(vector), "negative" | "order") && cited.is_empty() {
            out.violations.push(Violation::new(
                &read.path,
                RULE_MUTATIONS,
                format!(
                    "a {} vector cites one entry of a mutation list or more",
                    kind(vector)
                ),
            ));
        }
        for (position, entry_id) in cited.iter().enumerate() {
            match entries.get(*entry_id) {
                None => out.violations.push(Violation::new(
                    &read.path,
                    RULE_MUTATIONS,
                    format!("/mutations/{position}: `{entry_id}` is no entry of a shard under mutations/"),
                )),
                Some(entry) if !entry.reddens.iter().any(|name| name == id(vector)) => {
                    out.violations.push(Violation::new(
                        &read.path,
                        RULE_MUTATIONS,
                        format!(
                            "/mutations/{position}: the vector cites `{entry_id}`, whose entry in {} does not name it in `reddens`",
                            entry.shard
                        ),
                    ))
                }
                Some(_) => {}
            }
        }
    }
}

fn is_name(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

// Lint rule 7.

fn permutation_rule(inputs: &Inputs<'_>, read: &ReadVector, known: &Known<'_>, out: &mut Outcome) {
    let mut add = |detail: String| {
        out.violations
            .push(Violation::new(&read.path, RULE_ORDER, detail))
    };
    // Recipe share: a vector that assembles two signature entries or more
    // has its sibling in the other order (record 0007, section 3, rule 2).
    let assembled = crate::recipes::assembled_inputs(inputs.registry, &read.vector);
    let held = |name: &String| {
        crate::recipes::entry_count(inputs.library, inputs.dir, std::slice::from_ref(name))
    };
    let most = assembled
        .iter()
        .map(|(_, name)| held(name))
        .max()
        .unwrap_or(0);
    let Some(sibling_id) = read.vector.get("permutation_of").and_then(Json::as_str) else {
        if most >= 2 {
            add(format!(
                "an assembled input holds {most} signature entries and it names no `permutation_of`: every fixture of two entries or more has its sibling in the other order"
            ));
        }
        return;
    };
    if sibling_id == id(&read.vector) {
        add("/permutation_of: a vector is not its own sibling".to_string());
        return;
    }
    let sibling = match known.find(sibling_id) {
        Ok(sibling) => sibling,
        Err(true) => {
            add(format!("/permutation_of: `{sibling_id}` is no vector"));
            return;
        }
        Err(false) => return,
    };
    let back = sibling.vector.get("permutation_of").and_then(Json::as_str);
    if back != Some(id(&read.vector)) {
        add(format!(
            "/permutation_of: `{sibling_id}` does not name this vector back: `permutation_of` is reciprocal"
        ));
    }
    for detail in expectation_differences(inputs, &read.vector, &sibling.vector) {
        add(format!("/permutation_of: `{sibling_id}` {detail}"));
    }
    // Recipe share: at each place, the sibling assembles the same recipe or
    // its sibling, and one place at least holds the other order. The places
    // of an expected tree count: the core stores a bundle in its input's
    // order, so the sibling vector holds there its sibling recipe when it
    // has two entries or more, the same recipe otherwise (record 0007,
    // section 3, rule 2, row `permutation_of`). Their `expect` then differ
    // there by that stored bundle and its digest, which the comparison
    // above sets apart ([`expectation_differences`]).
    // A tree's list order is immaterial. Keep the actual pointer for
    // diagnostics and the input/expectation distinction.
    let indexed = |vector: &Json| {
        crate::recipes::assemblies(inputs.registry, vector)
            .into_iter()
            .map(|(place, name)| {
                let key = crate::trees::content_key(vector, &place)
                    .and_then(|(root, path, _)| {
                        let (tree, _) = place.strip_suffix("/content")?.rsplit_once('/')?;
                        Some((tree.to_string(), Some((root, path))))
                    })
                    .unwrap_or_else(|| (place.clone(), None));
                (key, (place, name))
            })
            .collect::<BTreeMap<_, _>>()
    };
    let theirs = indexed(&sibling.vector);
    let mine = indexed(&read.vector);
    if mine.keys().ne(theirs.keys()) {
        add(format!(
            "/permutation_of: `{sibling_id}` assembles its recipes at other places: a sibling assembles at the same places"
        ));
        return;
    }
    // Each input of two entries or more is in the other order, every other
    // input the same; one input at least is in the other order.
    let mut reversed = 0;
    let padding = |vector: &Json, place: &str| {
        vector
            .pointer(place)
            .and_then(|content| content.get("padding"))
            .and_then(Json::as_integer)
    };
    for (key, (place, name)) in &mine {
        let Some((other_place, other)) = theirs.get(key) else {
            add(format!(
                "/permutation_of: at `{place}`, `{sibling_id}` assembles no recipe: a sibling assembles at the same places"
            ));
            continue;
        };
        if padding(&read.vector, place) != padding(&sibling.vector, other_place) {
            add(format!(
                "/permutation_of: at `{place}`, `{sibling_id}` pads its generation by another count: the two orders of one file have one size"
            ));
        }
        let entries = held(name);
        if entries >= 2 {
            let paired = inputs
                .library
                .recipes
                .get(name)
                .and_then(|recipe| recipe.permutation_of())
                == Some(other.as_str());
            if !paired {
                add(format!(
                    "/permutation_of: at `{place}`, `{name}` holds {entries} signature entries, and the sibling's `{other}` is not its sibling in the other order"
                ));
            } else if !crate::lint::in_expectation(place) {
                reversed += 1;
            }
        } else if other != name {
            add(format!(
                "/permutation_of: at `{place}`, `{name}` holds fewer than two signature entries, and the sibling's `{other}` is another recipe: the sibling holds it the same"
            ));
        }
    }
    if reversed == 0 {
        add(format!(
            "/permutation_of: no input of `{sibling_id}` holds the sibling in the other order of a recipe of two signature entries or more: two siblings differ by the order of one input at least"
        ));
    }
}

pub(crate) fn carrier_of(operation: &str) -> Option<&'static str> {
    SHAPES
        .iter()
        .find(|shape| shape.name == "bundle-sha384")?
        .carried_by
        .iter()
        .find(|(name, _)| *name == operation)?
        .1
        .strip_prefix("/expect")
}

/// The places of `expect` where the carrier `at` holds a string, each with
/// the item of the array it stands in. The one `*` of a carrier stands for
/// every item of an array (`state/list`): each item is a place of its own,
/// so none is judged for another. A carrier without `*` is one place, of
/// no item.
pub(crate) fn carried_places<'a>(expect: &'a Json, at: &str) -> Vec<(String, Option<&'a Json>)> {
    let places: Vec<(String, Option<&Json>)> = match at.split_once("/*/") {
        None => vec![(at.to_string(), None)],
        Some((array, member)) => expect
            .pointer(array)
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .enumerate()
            .map(|(position, item)| (format!("{}/{member}", index(array, position)), Some(item)))
            .collect(),
    };
    places
        .into_iter()
        .filter(|(place, _)| expect.pointer(place).and_then(Json::as_str).is_some())
        .collect()
}

/// Resolve the root independently: directories and the lock precede any
/// organisation-specific write. A missing organisation grants no such write.
struct Target {
    root: &'static str,
    directory: String,
    org: Result<String, String>,
}

impl Target {
    fn key(&self) -> (&str, String) {
        let path = match &self.org {
            Ok(org) => format!("{}/orgs/{org}/generation.json", self.directory),
            Err(_) => self.directory.clone(),
        };
        (self.root, path)
    }
}

pub(crate) struct Transition<'a> {
    pub(crate) prefix: String,
    pub(crate) operation: &'a str,
    pub(crate) expect: &'a Json,
    effect: &'a Json,
    pub(crate) incoming: Option<&'static str>,
    target: Result<Target, String>,
    before: Result<Option<String>, String>,
}

impl<'a> Transition<'a> {
    pub(crate) fn new(inputs: &Inputs<'_>, vector: &Json, prefix: String, op: &'a Json) -> Self {
        let operation = op.get("operation").and_then(Json::as_str).unwrap_or("");
        let expect = op.get("expect").unwrap_or(&Json::Null);
        let incoming = crate::projection::incoming(op, vector.get("environment"));
        let effect = match incoming {
            None => &Json::Null,
            Some(_) if matches!(operation, "state/import" | "state/tree") => expect,
            Some(_) => expect.get("publication").unwrap_or(&Json::Null),
        };
        let target = (|| {
            let (root, base) =
                crate::trees::base(vector.get("environment")).ok_or("no state base")?;
            let build = vector
                .get("build")
                .and_then(Json::as_str)
                .and_then(|id| inputs.builds?.get(id))
                .ok_or("no root of the build")?;
            Ok(Target {
                root,
                directory: format!("{base}equipage/roots/{}", build.fingerprint),
                org: organisation_of(inputs, op.get("input"), incoming),
            })
        })();
        let before = crate::trees::tree_before(vector, &prefix);
        Self {
            prefix,
            operation,
            expect,
            effect,
            incoming,
            target,
            before,
        }
    }

    pub(crate) fn published(&self) -> bool {
        self.effect.get("outcome").and_then(Json::as_str) == Some("published")
    }

    fn visible_at(&self, key: &(String, String)) -> bool {
        (self.published()
            || (self.effect.get("code").and_then(Json::as_str) == Some("state_io")
                && self
                    .effect
                    .pointer("/detail/step")
                    .and_then(Json::as_integer)
                    == Some(8)))
            && self.target.as_ref().is_ok_and(|target| {
                target.org.is_ok() && target.root == key.0 && target.key().1 == key.1
            })
    }

    /// The input the generation this operation reads comes from: the bundle
    /// of the last earlier step that published it, else its entry in the
    /// starting tree.
    fn comes_from(&self, inputs: &Inputs<'_>, vector: &Json) -> Option<String> {
        let (root, path) = self.target.as_ref().ok()?.key();
        let key = (root.to_string(), path);
        let steps = lint::operations(vector);
        let earlier = steps
            .iter()
            .take_while(|(prefix, _)| *prefix != self.prefix);
        let published = earlier
            .map(|(prefix, op)| Transition::new(inputs, vector, prefix.clone(), op))
            .filter(|run| run.visible_at(&key))
            .last();
        if let Some(run) = published {
            return Some(format!("{}{}", run.prefix, run.incoming?));
        }
        let place = vector
            .get("tree")
            .and_then(Json::as_array)?
            .iter()
            .position(|entry| {
                entry.get("root").and_then(Json::as_str) == Some(key.0.as_str())
                    && entry.get("path").and_then(Json::as_str) == Some(key.1.as_str())
            })?;
        Some(format!("/tree/{place}/content"))
    }

    /// The stored generation this operation reads: the one of its target,
    /// or, for an item of a list, the one of the organisation the item
    /// names at `org`.
    pub(crate) fn stored(&self, vector: &Json, item: Option<&Json>) -> Result<String, String> {
        let before = self
            .before
            .as_ref()
            .map_err(Clone::clone)?
            .as_deref()
            .ok_or("the tree before the operation holds no generation")?;
        let target = self.target.as_ref().map_err(Clone::clone)?;
        let named;
        let target = match item {
            None => target,
            Some(item) => {
                named = Target {
                    root: target.root,
                    directory: target.directory.clone(),
                    org: match item.get("org").and_then(Json::as_str) {
                        Some(org) if org.len() <= 63 && crate::trees::is_identifier(org) => {
                            Ok(org.to_string())
                        }
                        _ => Err("the entry names no organisation at `org`".to_string()),
                    },
                };
                &named
            }
        };
        let org = target.org.as_ref().map_err(Clone::clone)?;
        let (root, path) = target.key();
        let found: Vec<_> = vector
            .pointer(before)
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.get("root").and_then(Json::as_str) == Some(root)
                    && entry.get("path").and_then(Json::as_str) == Some(path.as_str())
            })
            .map(|(position, _)| position)
            .collect();
        match found.as_slice() {
            [position] => Ok(format!("{before}/{position}/content")),
            _ => Err(format!(
                "`{before}` holds {} generation(s) of the root of the build for `{org}`: the target of the carrier is one",
                found.len()
            )),
        }
    }
}

/// The organisation whose generation the carrier of a part answers for:
/// the one its input names; for an import, the one its incoming bundle
/// delegates; for an admit, the `org` of the applied record its input
/// carries (the plan of #142, as the owner accepted it). A member that
/// names it and cannot be read is an error: the target is never guessed.
fn organisation_of(
    inputs: &Inputs<'_>,
    input: Option<&Json>,
    incoming: Option<&str>,
) -> Result<String, String> {
    let input = input.ok_or_else(|| {
        "/input: the operation has no input, and its carrier names no organisation".to_string()
    })?;
    if incoming.is_none()
        && let Some(named) = input.get("organisation")
    {
        return match named.as_str() {
            Some(org) if org.len() <= 63 && crate::trees::is_identifier(org) => Ok(org.to_string()),
            Some(org) => Err(format!(
                "/input/organisation: `{org}` is no organisation identifier"
            )),
            None => Err("/input/organisation: the member is no string".to_string()),
        };
    }
    if let Some(at) = incoming {
        let name = input
            .pointer(at.strip_prefix("/input").unwrap_or(at))
            .and_then(|bundle| bundle.get("assemble"))
            .and_then(Json::as_str)
            .unwrap_or("");
        let built = inputs.library.build(inputs.dir, name);
        let payload = built
            .slots
            .iter()
            .find(|slot| {
                slot.pointer == "/delegation/payload"
                    && slot.role == crate::recipes::SlotRole::Payload
            })
            .ok_or_else(|| {
                format!(
                    "{at}: `{name}` fills no delegation payload: the organisation of the bundle cannot be read"
                )
            })?;
        // The bytes of a payload slot are those of its segment, a base64url
        // form: the document is what it decodes to.
        let decoded = crate::recipes::value_of_segment(&payload.bytes).ok_or_else(|| {
            format!(
                "{at}: `{name}` fills a delegation payload that decodes to no bytes: the organisation of the bundle cannot be read"
            )
        })?;
        return organisation_in(at, &decoded);
    }
    let held = input
        .get("applied")
        .filter(|applied| !matches!(applied, Json::Null))
        .ok_or_else(|| {
            "/input/applied: the input carries no applied record, and its carrier names no organisation"
                .to_string()
        })?;
    organisation_in("/input/applied", &record_bytes(inputs, held)?)
}

/// The bytes of the applied record an input carries at `/input/applied`: a
/// payload file, or the bytes the vector holds.
pub(crate) fn record_bytes(inputs: &Inputs<'_>, held: &Json) -> Result<Vec<u8>, String> {
    if let Some(file) = held.get("file").and_then(Json::as_str) {
        let full = payload_file(inputs, file).ok_or_else(|| {
            format!("/input/applied/file: `{file}` is no file under payloads/ the index holds")
        })?;
        return std::fs::read(&full)
            .map_err(|error| format!("/input/applied/file: cannot read `{file}`: {error}"));
    }
    match lint::carried_bytes(Some(held)) {
        Some((_, bytes)) => Ok(bytes),
        None => Err("/input/applied: the record is carried in no form the lint reads".to_string()),
    }
}

/// The `org` of the document `bytes` hold, at `at`.
fn organisation_in(at: &str, bytes: &[u8]) -> Result<String, String> {
    let document = crate::reader::parse_bytes(bytes, Role::Payload)
        .map_err(|detail| format!("{at}: the document cannot be read: {detail}"))?;
    match document.get("org").and_then(Json::as_str) {
        Some(org) if org.len() <= 63 && crate::trees::is_identifier(org) => Ok(org.to_string()),
        _ => Err(format!(
            "{at}: `org` of the document is no organisation identifier"
        )),
    }
}
/// Rules 9 and 7 judge the same operation, before tree and target.
fn transition_rules(inputs: &Inputs<'_>, read: &ReadVector, out: &mut Outcome) {
    let vector = &read.vector;
    let state = crate::trees::in_state(vector);
    for (prefix, op) in lint::operations(vector) {
        let run = Transition::new(inputs, vector, prefix, op);
        let prefix = &run.prefix;
        crate::projection::check(op, run.incoming.is_some(), state, prefix, &read.path, out);
        for (place, org, before) in misplaced_entries(run.expect) {
            out.violations.push(Violation::new(
                &read.path,
                crate::trees::RULE_CONSISTENCY,
                format!(
                    "{prefix}/expect{place}: `{org}` stands after `{before}`: a list gives each organisation once, in the byte order of the identifiers"
                ),
            ));
        }
        if run.operation == "verify/bundle"
            && run.expect.get("publication").is_some()
            && let Some(org) = run.expect.get("org").and_then(Json::as_str)
            && let Ok(target) = &run.target
            && let Ok(delegated) = &target.org
            && delegated != org
        {
            out.violations.push(Violation::new(
                &read.path,
                crate::trees::RULE_CONSISTENCY,
                format!(
                    "{prefix}/expect/org: differs from the delegated organisation `{delegated}`"
                ),
            ));
        }
        if let Some(after) = run
            .expect
            .pointer("/publication/tree")
            .or_else(|| run.expect.get("tree"))
            .and_then(Json::as_array)
            && let Ok(before_at) = &run.before
        {
            let before = before_at
                .as_deref()
                .and_then(|at| vector.pointer(at))
                .and_then(Json::as_array)
                .unwrap_or(&[]);
            let target = run.target.as_ref().ok().map(Target::key);
            let at = if run.expect.get("publication").is_some() {
                format!("{prefix}/expect/publication")
            } else {
                format!("{prefix}/expect")
            };
            crate::trees::effect_rules(
                inputs.library,
                inputs.dir,
                before_at.as_deref(),
                before,
                after,
                run.effect,
                run.expect,
                run.incoming.and_then(|at| op.pointer(at)),
                target.as_ref().map(|(root, path)| (*root, path.as_str())),
                &at,
                &read.path,
                out,
            );
        }
        let Some(carrier) = carrier_of(run.operation) else {
            continue;
        };
        for (carried, item) in carried_places(run.expect, carrier) {
            let place = format!("{prefix}/expect{carried}");
            let source = match run.incoming {
                Some(at) if run.published() => Ok(format!("{prefix}{at}")),
                _ => run.stored(vector, item),
            };
            let detail = match source {
                Err(detail) => format!(
                    "{place}: the target of the stored bundle's digest cannot be told: {detail}"
                ),
                Ok(target) => {
                    let declared = vector
                        .get("derived")
                        .and_then(Json::as_array)
                        .unwrap_or(&[])
                        .iter()
                        .filter(|derived| {
                            derived.get("at").and_then(Json::as_str) == Some(place.as_str())
                                && derived.get("file").is_none()
                        });
                    let mut count = 0;
                    let mut correct = true;
                    for derived in declared {
                        count += 1;
                        correct &= matches!(derived.get("parts").and_then(Json::as_array), Some([part])
                        if part.get("assembled").and_then(Json::as_str)==Some(target.as_str())
                        && if run.published() {part.get("nested").is_none()} else {part.get("nested").and_then(Json::as_str)==Some("/bundle")});
                    }
                    // Rule 8 alone reports a missing declaration.
                    if correct && count <= 1 {
                        continue;
                    }
                    if run.published() {
                        format!(
                            "{place}: the published bundle's digest is derived directly from `{target}`"
                        )
                    } else {
                        format!(
                            "{place}: the stored bundle's digest is derived from `{target}`, the generation of the tree before the operation at its target, nested at `/bundle`"
                        )
                    }
                }
            };
            out.violations
                .push(Violation::new(&read.path, RULE_ORDER, detail));
        }
    }
}

/// The differences of the expectations of two siblings in the other
/// order outside what the order of their inputs may change: a carrier of
/// the stored bundle's digest, and the content of an entry that is, in
/// both, an assembled generation preserved or published at the target.
/// Entries are matched by key, their type, mode and link target first.
fn expectation_differences(inputs: &Inputs<'_>, mine: &Json, theirs: &Json) -> Vec<String> {
    let mut findings = Vec::new();
    let (left, right) = (lint::operations(mine), lint::operations(theirs));
    if left.len() != right.len() {
        return vec![
            "holds another `expect`: two siblings in the other order hold the same".to_string(),
        ];
    }
    fn without_tree(expect: &Json) -> Json {
        match expect {
            Json::Object(members) => Json::Object(
                members
                    .iter()
                    .filter(|(name, _)| name != "tree")
                    .map(|(name, value)| {
                        (
                            name.clone(),
                            if name == "publication" {
                                without_tree(value)
                            } else {
                                value.clone()
                            },
                        )
                    })
                    .collect(),
            ),
            other => other.clone(),
        }
    }
    let assembled = crate::recipes::assembled_inputs(inputs.registry, mine);
    for ((prefix, op), (other_prefix, twin)) in left.into_iter().zip(right) {
        let a = Transition::new(inputs, mine, prefix, op);
        let b = Transition::new(inputs, theirs, other_prefix, twin);
        let prefix = &a.prefix;
        if a.prefix != b.prefix || a.operation != b.operation || a.incoming != b.incoming {
            findings.push(format!("runs another operation at `{prefix}`"));
            continue;
        }
        let mut found = Vec::new();
        if let (Some(input), Some(other)) = (op.get("input"), twin.get("input")) {
            differences(input, other, &mut found);
            for diff in found.drain(..) {
                let at = format!("{prefix}/input{diff}");
                if !assembled.iter().any(|(place, _)| under(&at, place)) {
                    findings.push(format!("holds another input at `{at}`: sibling inputs differ only by assembly order"));
                }
            }
        }
        differences(&without_tree(a.expect), &without_tree(b.expect), &mut found);
        for place in found {
            let carries = |expect: &Json| {
                carrier_of(a.operation).is_some_and(|carrier| {
                    carried_places(expect, carrier)
                        .iter()
                        .any(|(carried, _)| *carried == place)
                })
            };
            if carries(a.expect) && carries(b.expect) {
                continue;
            }
            findings.push(format!("holds another `expect` at `{prefix}/expect{place}`: two siblings in the other order hold the same, but at the stored bundle's digest and at a generation each leaves in place"));
        }
        let tree_path = if a.expect.get("publication").is_some() {
            "/publication/tree"
        } else {
            "/tree"
        };
        let tree_at = format!("{prefix}/expect{tree_path}");
        let trees = (
            a.expect.pointer(tree_path).and_then(Json::as_array),
            b.expect.pointer(tree_path).and_then(Json::as_array),
        );
        let (Some(mine_tree), Some(their_tree)) = trees else {
            if trees.0.is_some() != trees.1.is_some() {
                findings.push(format!("holds another `expect` at `{tree_at}`: one sibling expects a tree, the other none"));
            }
            continue;
        };
        let key = |entry: &Json| {
            (
                entry
                    .get("root")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
                entry
                    .get("path")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
            )
        };
        let metadata = |entry: &Json| match entry {
            Json::Object(members) => Json::Object(
                members
                    .iter()
                    .filter(|(name, _)| name != "content")
                    .cloned()
                    .collect(),
            ),
            other => other.clone(),
        };
        // The content of the entry of the same key in a vector's own tree
        // before the operation.
        let before_content =
            |vector: &Json, run: &Transition<'_>, wanted: &(String, String)| -> Option<Json> {
                vector
                    .pointer(run.before.as_ref().ok()?.as_deref()?)?
                    .as_array()?
                    .iter()
                    .find(|entry| key(entry) == *wanted)?
                    .get("content")
                    .cloned()
            };
        let generation = |content: Option<&Json>| {
            content
                .and_then(|content| content.get("assemble"))
                .and_then(Json::as_str)
                .and_then(|name| inputs.library.recipes.get(name))
                .is_some_and(|recipe| recipe.template() == crate::trees::GENERATION_TEMPLATE)
        };
        for entry in mine_tree {
            let wanted = key(entry);
            let Some(other) = their_tree.iter().find(|held| key(held) == wanted) else {
                findings.push(format!(
                    "holds another `expect` at `{tree_at}`: the entry `{}` `{}` is in one sibling's tree alone",
                    wanted.0, wanted.1
                ));
                continue;
            };
            if !metadata(entry).same(&metadata(other)) {
                findings.push(format!(
                    "holds another `expect` at `{tree_at}`: the entry `{}` `{}` differs in its type, mode or link target",
                    wanted.0, wanted.1
                ));
                continue;
            }
            let (content, other_content) = (entry.get("content"), other.get("content"));
            let same = |left: Option<&Json>, right: Option<&Json>| match (left, right) {
                (Some(x), Some(y)) => x.same(y),
                (None, None) => true,
                _ => false,
            };
            if same(content, other_content) {
                continue;
            }
            let preserved = generation(content)
                && generation(other_content)
                && same(before_content(mine, &a, &wanted).as_ref(), content)
                && same(before_content(theirs, &b, &wanted).as_ref(), other_content);
            let published = generation(content)
                && generation(other_content)
                && a.visible_at(&wanted)
                && b.visible_at(&wanted);
            if !preserved && !published {
                findings.push(format!(
                    "holds another `expect` at `{tree_at}`: the content of `{}` `{}` differs, and it is not, in both, an assembled generation left in place from its own tree",
                    wanted.0, wanted.1
                ));
            }
        }
        for entry in their_tree {
            let wanted = key(entry);
            if !mine_tree.iter().any(|held| key(held) == wanted) {
                findings.push(format!(
                    "holds another `expect` at `{tree_at}`: the entry `{}` `{}` is in one sibling's tree alone",
                    wanted.0, wanted.1
                ));
            }
        }
    }
    findings
}

// Lint rule 8.

/// One part of a shape.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ShapePart {
    Separator(Vec<u8>),
    Input(String),
    /// `payload`, `key`, `key-alg` or `assembled`.
    Reference(String),
}

#[derive(Debug, Clone)]
struct Shape {
    rule: String,
    parts: Vec<ShapePart>,
    hash: String,
    encoding: String,
    base64url: bool,
    keep: usize,
    carried_by: Vec<(String, String)>,
}

/// The shapes of `derivations.json`, once it is read and judged; `None`
/// when it cannot be used, which is a finding already.
fn derivation_shapes(inputs: &Inputs<'_>, out: &mut Outcome) -> Option<BTreeMap<String, Shape>> {
    let path = format!("{}/{DERIVATIONS_FILE}", lint::CONFORMANCE);
    let before = out.violations.len();
    let document = lint::format_file(
        inputs.dir,
        DERIVATIONS_FILE,
        DERIVATIONS_SCHEMA,
        inputs.registry,
        out,
        true,
    )?;
    if out.violations.len() != before {
        return None;
    }
    let mut shapes = BTreeMap::new();
    for (name, shape) in document
        .get("derivations")
        .and_then(Json::as_object)
        .unwrap_or(&[])
    {
        let mut parts = Vec::new();
        for part in shape.get("parts").and_then(Json::as_array).unwrap_or(&[]) {
            if let Some(hex) = part.get("separator").and_then(Json::as_str) {
                parts.push(ShapePart::Separator(hex_bytes(hex)));
            } else if let Some(pointer) = part.get("pointer").and_then(Json::as_str) {
                parts.push(ShapePart::Input(pointer.to_string()));
            } else if let Some(reference) = part.get("reference").and_then(Json::as_str) {
                parts.push(ShapePart::Reference(reference.to_string()));
            }
        }
        let hash = shape
            .get("hash")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        let encoding = shape
            .get("encoding")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        let base64url = encoding == "base64url";
        let keep = shape.get("keep").and_then(Json::as_integer).unwrap_or(0) as usize;
        let at = format!("/derivations/{name}");
        let mut add = |detail: String| {
            out.violations.push(Violation::new(
                &path,
                RULE_ASSEMBLY,
                format!("{at}: {detail}"),
            ))
        };
        if parts
            .iter()
            .all(|part| matches!(part, ShapePart::Separator(_)))
        {
            add("a shape holds one reference or more: separators alone name nothing".to_string());
        }
        let full = if base64url { 64 } else { 96 };
        if keep > full {
            add(format!("keeps {keep} characters of a digest of {full}"));
        }
        let carried_by = shape
            .get("carried_by")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(|carrier| {
                Some((
                    carrier.get("operation")?.as_str()?.to_string(),
                    carrier.get("at")?.as_str()?.to_string(),
                ))
            })
            .collect();
        shapes.insert(
            name.clone(),
            Shape {
                rule: shape
                    .get("rule")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
                parts,
                hash,
                encoding,
                base64url,
                keep,
                carried_by,
            },
        );
    }
    // The shapes stay usable whatever the comparison finds: a vector is
    // judged by the shape the file holds, and a shape off the record is
    // red by itself.
    fixed_shape_rules(&path, &shapes, out);
    Some(shapes)
}

/// Lowercase hexadecimal to bytes; the schema holds the alphabet and the
/// even length.
fn hex_bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks(2)
        .filter_map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect()
}

/// A derived value waiting for its digest.
struct Pending {
    path: String,
    at: String,
    derivation: String,
    rule: String,
    literal: String,
    preimage: Vec<u8>,
    parts: Vec<Vec<u8>>,
    base64url: bool,
    keep: usize,
}

/// Every derived value of the run, hashed by one `dgst` call.
#[derive(Default)]
struct Batch {
    pending: Vec<Pending>,
}

impl Batch {
    fn judge(self, digester: &mut dyn Digester, out: &mut Outcome) -> Result<(), String> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let preimages: Vec<Vec<u8>> = self
            .pending
            .iter()
            .map(|pending| pending.preimage.clone())
            .collect();
        let digests = digester.sha384_of(&preimages)?;
        if digests.len() != self.pending.len() {
            return Err(format!(
                "openssl gave {} digest(s) for {} preimage(s)",
                digests.len(),
                self.pending.len()
            ));
        }
        // Keyed by derivation and preimage: a value of another shape over
        // the same bytes never stands in for the first of a shape.
        let mut seen: BTreeMap<(&str, &[u8]), &Pending> = BTreeMap::new();
        for (pending, digest) in self.pending.iter().zip(&digests) {
            out.summary.derived_recomputed += 1;
            let encoded = if pending.base64url {
                base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hex_bytes(digest))
            } else {
                digest.clone()
            };
            let expected: String = encoded.chars().take(pending.keep).collect();
            if pending.literal != expected {
                out.violations.push(Violation::new(
                    &pending.path,
                    RULE_ASSEMBLY,
                    format!(
                        "{}: the literal `{}` is not `{expected}`, the `{}` of its parts ({})",
                        pending.at, pending.literal, pending.derivation, pending.rule
                    ),
                ));
            }
            let key = (pending.derivation.as_str(), pending.preimage.as_slice());
            match seen.get(&key) {
                Some(first) if first.parts != pending.parts => {
                    out.violations.push(Violation::new(
                        &pending.path,
                        RULE_ASSEMBLY,
                        format!(
                            "{}: its parts give the preimage the other parts of {} {} give: the shape of `{}` does not separate its parts",
                            pending.at, first.path, first.at, pending.derivation
                        ),
                    ));
                }
                Some(_) => {}
                None => {
                    seen.insert(key, pending);
                }
            }
        }
        Ok(())
    }
}

/// Lint rule 8 over the derived values of one vector.
fn derived_values(
    inputs: &Inputs<'_>,
    read: &ReadVector,
    shapes: &BTreeMap<String, Shape>,
    batch: &mut Batch,
    out: &mut Outcome,
) {
    let vector = &read.vector;
    let declared = vector
        .get("derived")
        .and_then(Json::as_array)
        .unwrap_or(&[]);
    // Each part of the vector that runs an operation, the vector's own and
    // each step's: a carrier is declared where it holds a string, at the
    // place of that part's expectation (record 0007, section 3, rule 2,
    // row `steps`). A refusal holds none, and has nothing to derive.
    for (prefix, op) in lint::operations(vector) {
        let operation = op.get("operation").and_then(Json::as_str).unwrap_or("");
        let expect = op.get("expect");
        for (name, shape) in shapes {
            for (carrier, at) in &shape.carried_by {
                let Some(member) = at.strip_prefix("/expect") else {
                    continue;
                };
                let Some(expect) = expect.filter(|_| carrier == operation) else {
                    continue;
                };
                for (held, _) in carried_places(expect, member) {
                    let place = format!("{prefix}/expect{held}");
                    let carried = declared.iter().any(|value| {
                        value.get("derivation").and_then(Json::as_str) == Some(name)
                            && value.get("file").is_none()
                            && value.get("at").and_then(Json::as_str) == Some(place.as_str())
                    });
                    if !carried {
                        out.violations.push(Violation::new(
                            &read.path,
                            RULE_ASSEMBLY,
                            format!("a vector of `{operation}` declares the derivation `{name}` of its literal at `{place}`"),
                        ));
                    }
                }
            }
        }
    }
    let mut findings: Vec<String> = Vec::new();
    for (position, value) in declared.iter().enumerate() {
        let place = index("/derived", position);
        let mut add = |detail: String| findings.push(format!("{place}: {detail}"));
        let derivation = value.get("derivation").and_then(Json::as_str).unwrap_or("");
        let Some(shape) = shapes.get(derivation) else {
            add(format!("`{derivation}` is no shape of {DERIVATIONS_FILE}"));
            continue;
        };
        let at = value.get("at").and_then(Json::as_str).unwrap_or("");
        let literal = match value.get("file").and_then(Json::as_str) {
            None => vector.pointer(at).cloned(),
            Some(file) => match payload_file(inputs, file) {
                Some(full) => lint::read(&full, &lint::shown(file), Role::Payload, out)
                    .and_then(|document| document.pointer(at).cloned()),
                None => {
                    add(format!(
                        "/file: `{file}` is no file under payloads/ the index holds"
                    ));
                    continue;
                }
            },
        };
        let Some(literal) = literal.as_ref().and_then(Json::as_str).map(str::to_string) else {
            add(format!("/at: `{at}` holds no string"));
            continue;
        };
        let references: Vec<&ShapePart> = shape
            .parts
            .iter()
            .filter(|part| !matches!(part, ShapePart::Separator(_)))
            .collect();
        let given = value.get("parts").and_then(Json::as_array).unwrap_or(&[]);
        if given.len() != references.len() {
            add(format!(
                "/parts: {} part(s), where the shape of `{derivation}` takes {}",
                given.len(),
                references.len()
            ));
            continue;
        }
        let mut bytes_of = Vec::new();
        let mut complete = true;
        for (number, (reference, part)) in references.iter().zip(given).enumerate() {
            let part_at = format!("/parts/{number}");
            let resolved = match reference {
                ShapePart::Input(pointer) => {
                    match (part.get("input").and_then(Json::as_str), part.get("file")) {
                        (_, Some(_)) => Err(format!(
                            "{part_at}: the part points at another file: the shape of `{derivation}` takes `{pointer}` of the vector's own input"
                        )),
                        (Some(given), None) if given != pointer => Err(format!(
                            "{part_at}: `{given}` of the input, where the shape of `{derivation}` takes `{pointer}`: a swapped or wrong part"
                        )),
                        (Some(_), None) => vector
                            .get("input")
                            .and_then(|input| input.pointer(pointer))
                            .and_then(Json::as_str)
                            .map(|text| text.as_bytes().to_vec())
                            .ok_or_else(|| {
                                format!("{part_at}: the input holds no string at `{pointer}`")
                            }),
                        (None, None) => Err(format!("{part_at}: the part names no place")),
                    }
                }
                ShapePart::Reference(kind) if kind == "payload" => {
                    match part.get("file").and_then(Json::as_str) {
                        Some(file) => match payload_file(inputs, file) {
                            Some(_) if !judged_clear(vector, file) => Err(format!(
                                "{part_at}: the payload `{file}` is no clear file the vector names in `clear` without `fails_at`: a part is hashed once the reader and its schema have judged it"
                            )),
                            Some(full) => std::fs::read(&full).map_err(|error| {
                                format!("{part_at}: cannot read `{file}`: {error}")
                            }),
                            None => Err(format!(
                                "{part_at}: the part points at another file, `{file}`: the shape of `{derivation}` takes a file under payloads/ the index holds"
                            )),
                        },
                        None => Err(format!(
                            "{part_at}: the part points at the vector's input, where the shape of `{derivation}` takes a file under payloads/"
                        )),
                    }
                }
                ShapePart::Reference(kind) if kind == "assembled" => {
                    assembled_part(inputs, vector, part, &part_at)
                }
                ShapePart::Reference(kind) => Err(format!(
                    "{part_at}: the reference `{kind}` of `{derivation}` is of a manifest entry (#53), which no tree holds yet: no vector carries this derivation before it"
                )),
                ShapePart::Separator(_) => unreachable!("separators are filtered out"),
            };
            match resolved {
                Ok(bytes) => bytes_of.push(bytes),
                Err(detail) => {
                    complete = false;
                    add(detail);
                }
            }
        }
        if !complete {
            continue;
        }
        let mut preimage = Vec::new();
        let mut parts = bytes_of.iter();
        for part in &shape.parts {
            match part {
                ShapePart::Separator(bytes) => preimage.extend_from_slice(bytes),
                _ => preimage.extend_from_slice(parts.next().expect("one part per reference")),
            }
        }
        batch.pending.push(Pending {
            path: read.path.clone(),
            at: match value.get("file").and_then(Json::as_str) {
                Some(file) => format!("{place} ({file} {at})"),
                None => at.to_string(),
            },
            derivation: derivation.to_string(),
            rule: shape.rule.clone(),
            literal,
            preimage,
            parts: bytes_of,
            base64url: shape.base64url,
            keep: shape.keep,
        });
    }
    for detail in findings {
        out.violations
            .push(Violation::new(&read.path, RULE_ASSEMBLY, detail));
    }
}

/// The bytes of a bundle an `assembled` part names: the place of the
/// vector that holds `assemble`, and with `nested: "/bundle"` the bundle a
/// generation file nests. The bytes are those the build of the recipe
/// gives, never its text, and a build with findings resolves nothing
/// (record 0007, section 2, rule 6, as the owner's answer on the plan of
/// #142 amends it).
fn assembled_part(
    inputs: &Inputs<'_>,
    vector: &Json,
    part: &Json,
    part_at: &str,
) -> Result<Vec<u8>, String> {
    let Some(place) = part.get("assembled").and_then(Json::as_str) else {
        return Err(format!(
            "{part_at}: the part names no place that assembles a recipe (`assembled`)"
        ));
    };
    let Some(name) = vector
        .pointer(place)
        .and_then(|held| held.get("assemble"))
        .and_then(Json::as_str)
    else {
        return Err(format!("{part_at}: `{place}` holds no `assemble`"));
    };
    let built = inputs.library.build(inputs.dir, name);
    if !built.findings.is_empty() {
        return Err(format!(
            "{part_at}: `{name}` does not build: no digest is taken over it"
        ));
    }
    let (recipe, bytes) = match part.get("nested").and_then(Json::as_str) {
        Some(nested) => {
            let Some(encoded) = built.encoded.iter().find(|held| held.pointer == nested) else {
                return Err(format!(
                    "{part_at}: `{name}` nests no container at `{nested}`"
                ));
            };
            (encoded.nested.clone(), encoded.bytes.clone())
        }
        None => (
            name.to_string(),
            built
                .assembled()
                .map(|bytes| bytes.as_bytes().to_vec())
                .unwrap_or_default(),
        ),
    };
    let template = inputs
        .library
        .recipes
        .get(&recipe)
        .map(crate::recipes::Recipe::template)
        .unwrap_or("");
    if template != "bundle/1" {
        return Err(format!(
            "{part_at}: `{recipe}` fills `{template}`: the digest of a bundle is taken over a `bundle/1`"
        ));
    }
    Ok(bytes)
}

/// Whether `file` is a clear file lint rule 3 judged valid for `vector`:
/// named in `clear` without `fails_at`, by a vector off the `bytes` layer,
/// which rule 3 exempts. Rule 8 runs on vectors no other rule found
/// anything in, so the reader read it and its schema accepted it.
fn judged_clear(vector: &Json, file: &str) -> bool {
    vector.get("layer").and_then(Json::as_str) != Some("bytes")
        && vector
            .get("clear")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .any(|entry| {
                entry.get("file").and_then(Json::as_str) == Some(file)
                    && entry.get("fails_at").is_none()
            })
}

/// The full path of a file under `payloads/` the index holds.
fn payload_file(inputs: &Inputs<'_>, file: &str) -> Option<std::path::PathBuf> {
    (file.starts_with("payloads/") && inputs.in_roots.contains(file)).then(|| inputs.dir.join(file))
}

// Lint rule 4.

/// Where two values differ: present in both, in the vector alone, in its
/// twin alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Both,
    Vector,
    Twin,
}

/// The places where `vector` and `twin` differ, members and items followed
/// down; arrays of two lengths differ as a whole.
fn diff(vector: Option<&Json>, twin: Option<&Json>, at: &str, out: &mut Vec<(String, Side)>) {
    match (vector, twin) {
        (None, None) => {}
        (Some(_), None) => out.push((at.to_string(), Side::Vector)),
        (None, Some(_)) => out.push((at.to_string(), Side::Twin)),
        (Some(Json::Object(left)), Some(Json::Object(right))) => {
            let mut names: Vec<&str> = left.iter().map(|(key, _)| key.as_str()).collect();
            names.extend(
                right
                    .iter()
                    .map(|(key, _)| key.as_str())
                    .filter(|key| !left.iter().any(|(name, _)| name == key)),
            );
            for name in names {
                diff(
                    member(left, name),
                    member(right, name),
                    &child(at, name),
                    out,
                );
            }
        }
        (Some(Json::Array(left)), Some(Json::Array(right))) if left.len() == right.len() => {
            for (position, (l, r)) in left.iter().zip(right).enumerate() {
                diff(Some(l), Some(r), &index(at, position), out);
            }
        }
        (Some(left), Some(right)) => {
            if !left.same(right) {
                out.push((at.to_string(), Side::Both));
            }
        }
    }
}

/// A twin under another entry of `build.json` (record 0007, section 3,
/// rule 2, row `twin`, as the owner's answer on the plan review of #59
/// amends it): one `member-set` of `/build`, to an entry of another root
/// and the same floor, every other member a runner hands the operation
/// equal. Its outcome is collected across the runs of each entry
/// (clause 7 of rule 8).
fn build_twin(
    inputs: &Inputs<'_>,
    vector: &Json,
    twin: &Json,
    op: &str,
    change: &Json,
    follows: &[&str],
) -> Vec<String> {
    let mut findings = Vec::new();
    if op != "member-set" {
        findings.push(format!(
            "/change/op: `{op}` at `/build`: a twin under another build changes `/build` by a `member-set` alone"
        ));
        return findings;
    }
    if !follows.is_empty() {
        findings.push("/follows: a change of `/build` has no dependent".to_string());
    }
    let name = |vector: &Json| {
        vector
            .get("build")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string()
    };
    let (mine, theirs) = (name(vector), name(twin));
    if change
        .get("value")
        .is_some_and(|value| value.as_str() != Some(mine.as_str()))
    {
        findings.push(format!("/change/value: the vector's `build` is `{mine}`"));
    }
    let Some(builds) = inputs.builds else {
        findings.push(
            "a change of `/build` is judged against build.json, which does not exist".to_string(),
        );
        return findings;
    };
    match (builds.get(&mine), builds.get(&theirs)) {
        (Some(left), Some(right)) => {
            if left.fingerprint == right.fingerprint {
                findings.push(format!(
                    "/change/at: `{mine}` and `{theirs}` pin one root: a twin under another build is under another root"
                ));
            }
            if left.snapshot_not_before != right.snapshot_not_before {
                findings.push(format!(
                    "/change/at: `{mine}` pins the floor `{}` and `{theirs}` the floor `{}`: a twin under another build keeps the floor",
                    left.snapshot_not_before, right.snapshot_not_before
                ));
            }
        }
        _ => findings.push(format!(
            "/change/at: `{mine}` or `{theirs}` is no entry of build.json"
        )),
    }
    let rest = |vector: &Json| match subject(vector) {
        Json::Object(members) => Json::Object(
            members
                .into_iter()
                .filter(|(name, _)| name != "build")
                .collect(),
        ),
        other => other,
    };
    if !rest(vector).same(&rest(twin))
        || !Json::Array(clear_entries_json(vector)).same(&Json::Array(clear_entries_json(twin)))
    {
        findings.push(
            "the vector differs from its twin elsewhere than `/build`: a second difference"
                .to_string(),
        );
    }
    findings
}

/// The entries of `clear`, as written.
fn clear_entries_json(vector: &Json) -> Vec<Json> {
    vector
        .get("clear")
        .and_then(Json::as_array)
        .map(<[Json]>::to_vec)
        .unwrap_or_default()
}

/// The member `name` of an object's members.
fn member<'a>(members: &'a [(String, Json)], name: &str) -> Option<&'a Json> {
    members
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

/// What a twin is compared on: the members of a vector that a runner
/// hands the operation, the expectations apart.
fn subject(vector: &Json) -> Json {
    let mut members = Vec::new();
    for name in [
        "operation",
        "build",
        "requires",
        "tree",
        "environment",
        "input",
    ] {
        if let Some(value) = vector.get(name) {
            members.push((name.to_string(), value.clone()));
        }
    }
    if let Some(steps) = vector.get("steps").and_then(Json::as_array) {
        let steps = steps
            .iter()
            .map(|step| {
                Json::Object(
                    ["operation", "input"]
                        .iter()
                        .filter_map(|name| Some((name.to_string(), step.get(name)?.clone())))
                        .collect(),
                )
            })
            .collect();
        members.push(("steps".to_string(), Json::Array(steps)));
    }
    Json::Object(members)
}

/// What a twin is compared on, for the seed share of lint rule 4.
pub(crate) fn subject_of(vector: &Json) -> Json {
    subject(vector)
}

/// Every place where two documents differ.
pub(crate) fn differences(mine: &Json, theirs: &Json, out: &mut Vec<String>) {
    let mut found = Vec::new();
    diff(Some(mine), Some(theirs), "", &mut found);
    out.extend(found.into_iter().map(|(place, _)| place));
}

/// Whether `place` is `at` or under it.
pub(crate) fn under(place: &str, at: &str) -> bool {
    place == at
        || place
            .strip_prefix(at)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The entries of a list out of the byte order of their identifiers, or
/// there twice (record 0006, section 6, point 7), each by its place with
/// the identifier before it. No schema states the order, and two entries of
/// one organisation would both derive from its one generation.
fn misplaced_entries(expect: &Json) -> Vec<(String, String, String)> {
    let orgs: Vec<&str> = expect
        .get("organisations")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .map(|entry| entry.get("org").and_then(Json::as_str).unwrap_or(""))
        .collect();
    orgs.windows(2)
        .enumerate()
        .filter(|(_, pair)| pair[0].as_bytes() >= pair[1].as_bytes())
        .map(|(position, pair)| {
            (
                format!("{}/org", index("/organisations", position + 1)),
                pair[1].to_string(),
                pair[0].to_string(),
            )
        })
        .collect()
}

/// The place of the first refused entry of a list a vector expects
/// (`state/list`, record 0006, section 6, point 7): the operation answers,
/// and the entry is a refusal all the same.
fn refused_entry(vector: &Json) -> Option<String> {
    lint::operations(vector)
        .into_iter()
        .find_map(|(prefix, op)| {
            let at = format!("{prefix}/expect/organisations");
            let position = op
                .pointer("/expect/organisations")?
                .as_array()?
                .iter()
                .position(|entry| matches!(entry.get("refusal"), Some(Json::Object(_))))?;
            Some(format!("{}/refusal", index(&at, position)))
        })
}

fn twin_rule(
    inputs: &Inputs<'_>,
    read: &ReadVector,
    known: &Known<'_>,
    shapes: Option<&BTreeMap<String, Shape>>,
    seeds: Option<&crate::seeds::Digests>,
    out: &mut Outcome,
) {
    let vector = &read.vector;
    let kind = kind(vector);
    let twins: Vec<&Json> = match vector.get("twin") {
        None => Vec::new(),
        Some(Json::Array(items)) => items.iter().collect(),
        Some(single) => vec![single],
    };
    let array = matches!(vector.get("twin"), Some(Json::Array(_)));
    let shape_finding = match (kind, vector.get("twin").is_some(), array) {
        ("negative", false, _) => Some("a negative names one valid twin (`twin`)".to_string()),
        ("negative", true, true) => Some(
            "a negative names one valid twin, not two: two twins are an order vector's".to_string(),
        ),
        ("order", false, _) | ("order", true, false) => Some(
            "an order vector names two twins, each a negative of one of its two faults".to_string(),
        ),
        ("positive" | "limit", true, _) => Some(format!(
            "a {kind} vector names no twin: only a negative or an order vector has one"
        )),
        ("positive" | "limit", false, _) => refused_entry(vector).map(|at| {
            format!(
                "{at}: a {kind} vector lists no refused organisation: a negative proves the refusal by its twin, the list where that entry is sound"
            )
        }),
        _ => None,
    };
    if let Some(detail) = shape_finding {
        out.violations
            .push(Violation::new(&read.path, RULE_TWINS, detail));
        return;
    }
    let mut places = Vec::new();
    let mut compared: Vec<(&Json, &Json)> = Vec::new();
    for (position, twin) in twins.iter().enumerate() {
        let mut findings = Vec::new();
        let at = if array {
            format!("/twin/{position}")
        } else {
            "/twin".to_string()
        };
        let of = twin.get("of").and_then(Json::as_str).unwrap_or("");
        let change = twin.get("change");
        let place = (
            change
                .and_then(|change| change.get("file"))
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_string(),
            change
                .and_then(|change| change.get("at"))
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_string(),
        );
        if places.contains(&place) {
            findings.push(format!(
                "{at}/change: the place of the other twin's change: the two twins of an order vector each take away another fault"
            ));
        }
        places.push(place);
        let other = if of == id(vector) {
            findings.push(format!("{at}/of: a vector is not its own twin"));
            None
        } else {
            match known.find(of) {
                Ok(other) => Some(other),
                Err(true) => {
                    findings.push(format!("{at}/of: `{of}` is no vector"));
                    None
                }
                Err(false) => None,
            }
        };
        if let Some(other) = other {
            let other_kind = self::kind(&other.vector);
            let mut fit = true;
            if kind == "negative" && !matches!(other_kind, "positive" | "limit") {
                findings.push(format!(
                    "{at}/of: `{of}` is a {other_kind} vector: the twin of a negative is valid, a positive or a limit"
                ));
                fit = false;
            }
            if kind == "order" {
                if other_kind != "negative" {
                    findings.push(format!(
                        "{at}/of: `{of}` is a {other_kind} vector: each twin of an order vector is a negative of one of its faults, never valid and never holding both"
                    ));
                    fit = false;
                } else {
                    let valid = other
                        .vector
                        .get("twin")
                        .filter(|twin| !matches!(twin, Json::Array(_)))
                        .and_then(|twin| twin.get("of"))
                        .and_then(Json::as_str)
                        .and_then(|name| known.by_id.get(name))
                        .is_some_and(|own| matches!(self::kind(&own.vector), "positive" | "limit"));
                    if !valid {
                        findings.push(format!(
                            "{at}/of: `{of}` names no valid twin of its own: each twin of an order vector has one"
                        ));
                    }
                }
            }
            // A twin red by another rule is judged once it is not.
            if fit && other.clean {
                for detail in compare_twin(inputs, read, other, twin, shapes, seeds, out) {
                    findings.push(format!("{at}: {detail}"));
                }
                out.summary.twins_compared += 1;
                compared.push((*twin, &other.vector));
            }
        }
        for detail in findings {
            out.violations
                .push(Violation::new(&read.path, RULE_TWINS, detail));
        }
    }
    if let ("order", [first, second]) = (kind, compared.as_slice()) {
        for detail in crate::seeds::order_faults(vector, *first, *second) {
            out.violations
                .push(Violation::new(&read.path, RULE_TWINS, detail));
        }
    }
}

/// The twins a vector names, one or two.
fn twins_of(vector: &Json) -> Vec<&Json> {
    match vector.get("twin") {
        None => Vec::new(),
        Some(Json::Array(items)) => items.iter().collect(),
        Some(single) => vec![single],
    }
}

/// Lint rule 4, record 0007 section 4 rule 9 (b): each key string of a
/// signer table, in the input of a vector or in a clear root or delegation
/// payload it names, is the raw key of the manifest of the table's own
/// signer: the identifier, the algorithm and the role (or the organisation)
/// are the manifest entry's. The one place a twin's change puts a string
/// (a member set or added, an item added) may hold another. Where the change
/// is the role the table is checked for, its signers are those of the twin's
/// role: the table is the twin's, member for member.
fn table_keys(
    inputs: &Inputs<'_>,
    read: &ReadVector,
    known: &Known<'_>,
    signers: Option<&BTreeMap<String, crate::recipes::Signer>>,
    out: &mut Outcome,
) {
    let vector = &read.vector;
    // (file, pointer): the places the twins' changes put a value at.
    let exempt: Vec<(String, String)> = twins_of(vector)
        .iter()
        .filter_map(|twin| {
            let change = twin.get("change")?;
            matches!(
                change.get("op").and_then(Json::as_str)?,
                "member-set" | "member-added" | "item-added"
            )
            .then(|| {
                (
                    change
                        .get("file")
                        .and_then(Json::as_str)
                        .unwrap_or("")
                        .to_string(),
                    change
                        .get("at")
                        .and_then(Json::as_str)
                        .unwrap_or("")
                        .to_string(),
                )
            })
        })
        .collect();
    // (file, base pointer, the signers array, what the signer must be).
    let mut tables: Vec<(String, String, &Json, Holder)> = Vec::new();
    for (prefix, operation, input, _) in lint::parts(vector) {
        if operation != "verify/table" {
            continue;
        }
        let holder = match (
            input.get("document").and_then(Json::as_str),
            input.get("role").and_then(Json::as_str),
        ) {
            (Some("root"), Some(role)) => Holder::Role(
                twin_role(vector, &format!("{prefix}/input/role"), known)
                    .unwrap_or_else(|| role.to_string()),
            ),
            (Some("delegation"), _) => Holder::AnyOrg,
            _ => continue,
        };
        if let Some(list) = input.get("table").and_then(|table| table.get("signers")) {
            tables.push((
                String::new(),
                format!("{prefix}/input/table/signers"),
                list,
                holder,
            ));
        }
    }
    let documents: Vec<(String, Json)> = vector
        .get("clear")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .filter_map(|entry| entry.get("file").and_then(Json::as_str))
        .filter(|file| file.starts_with("payloads/"))
        .filter_map(|file| {
            let document = crate::reader::read_file(&inputs.dir.join(file), Role::Payload).ok()?;
            Some((file.to_string(), document))
        })
        .collect();
    for (file, document) in &documents {
        match document.get("schema").and_then(Json::as_str) {
            Some("equipage.root/1") => {
                for (role, entry) in document
                    .get("roles")
                    .and_then(Json::as_object)
                    .unwrap_or(&[])
                {
                    if let Some(list) = entry.get("signers") {
                        tables.push((
                            file.clone(),
                            format!("/roles/{role}/signers"),
                            list,
                            Holder::Role(role.clone()),
                        ));
                    }
                }
            }
            Some("equipage.delegation/1") => {
                if let (Some(list), Some(org)) = (
                    document.get("signers"),
                    document.get("org").and_then(Json::as_str),
                ) {
                    tables.push((
                        file.clone(),
                        "/signers".to_string(),
                        list,
                        Holder::Org(org.to_string()),
                    ));
                }
            }
            _ => {}
        }
    }
    if tables.is_empty() {
        return;
    }
    let Some(signers) = signers else {
        out.violations.push(Violation::new(
            &read.path,
            RULE_TWINS,
            format!(
                "the table keys are not judged: the manifest `{}` cannot be read, and a key of a table is the raw key of its own signer (record 0007, section 4, rule 9 (b))",
                crate::crypto::MANIFEST
            ),
        ));
        return;
    };
    for (file, base, list, holder) in tables {
        // The organisation of the first signer of a delegation table that
        // names none: every signer of that table belongs to it.
        let mut organisation: Option<String> = None;
        let shown_file = if file.is_empty() {
            String::new()
        } else {
            format!("`{file}` ")
        };
        let mut finding = |place: &str, detail: String| {
            if exempt
                .iter()
                .any(|(changed, at)| *changed == file && under(place, at))
            {
                return;
            }
            out.violations.push(Violation::new(
                &read.path,
                RULE_TWINS,
                format!("{shown_file}{place}: {detail}"),
            ));
        };
        for (position, signer) in list.as_array().unwrap_or(&[]).iter().enumerate() {
            let here = index(&base, position);
            let (Some(id), Some(keys)) = (
                signer.get("id").and_then(Json::as_str),
                signer.get("keys").and_then(Json::as_object),
            ) else {
                continue;
            };
            let Some(known) = signers.get(id) else {
                finding(
                    &here,
                    format!(
                        "`{id}` is no signer of the manifest: a key of a table is the raw key of its own signer (record 0007, section 4, rule 9 (b))"
                    ),
                );
                continue;
            };
            // A signer at the place the twin changes never establishes the
            // organisation of the table, nor is judged by it.
            let changed_here = exempt
                .iter()
                .any(|(changed, at)| *changed == file && under(&here, at));
            let fits = match &holder {
                Holder::Role(role) => known.role.as_deref() == Some(role.as_str()),
                Holder::AnyOrg => match (&known.org, &organisation) {
                    (Some(_), _) if changed_here => true,
                    (Some(org), None) => {
                        organisation = Some(org.clone());
                        true
                    }
                    (Some(org), Some(first)) if org == first => true,
                    (Some(org), Some(first)) => {
                        finding(
                            &here,
                            format!(
                                "`{id}` belongs to the organisation `{org}` and another signer of the table to `{first}`: the signers of one delegation table belong to one organisation (record 0007, section 4, rule 9 (b))"
                            ),
                        );
                        true
                    }
                    (None, _) => false,
                },
                Holder::Org(org) => known.org.as_deref() == Some(org.as_str()),
            };
            if !fits {
                finding(
                    &here,
                    format!(
                        "`{id}` is no signer of the manifest of the table's role or organisation: a key of a table is the raw key of its own signer (record 0007, section 4, rule 9 (b))"
                    ),
                );
            }
            for (alg, key) in keys {
                let Some(text) = key.as_str() else {
                    continue;
                };
                if known.raw.get(alg).map(String::as_str) != Some(text) {
                    finding(
                        &child(&child(&here, "keys"), alg),
                        format!(
                            "the `{alg}` key string is not the raw key of the manifest of `{id}`, the table's own signer (record 0007, section 4, rule 9 (b))"
                        ),
                    );
                }
            }
        }
    }
}

/// The role the twin of `vector` holds at `at`, when the declared change of
/// `vector` sets it there.
fn twin_role(vector: &Json, at: &str, known: &Known<'_>) -> Option<String> {
    let twin = twins_of(vector)
        .into_iter()
        .find(|twin| twin.pointer("/change/at").and_then(Json::as_str) == Some(at))?;
    let other = known.by_id.get(twin.get("of")?.as_str()?)?;
    other.vector.pointer(at)?.as_str().map(str::to_string)
}

/// What the signers of a table must be in the manifest.
enum Holder {
    /// A signer of the root's role.
    Role(String),
    /// A signer of one organisation, the same for every signer of the table
    /// (a delegation's table, no organisation named in the input).
    AnyOrg,
    /// A signer of that organisation.
    Org(String),
}

/// The places where a derived value of `vector` sits, each with the file
/// that holds it (`""` for the vector itself) and its derivation.
fn derived_places(vector: &Json) -> Vec<(String, String, String)> {
    vector
        .get("derived")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .filter_map(|value| {
            Some((
                value
                    .get("file")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
                value.get("at")?.as_str()?.to_string(),
                value.get("derivation")?.as_str()?.to_string(),
            ))
        })
        .collect()
}

/// Reads a clear file the lint judges a twin on.
fn clear_document(inputs: &Inputs<'_>, file: &str, out: &mut Outcome) -> Option<Json> {
    lint::read(
        &inputs.dir.join(file),
        &lint::shown(file),
        lint::clear_role(file).unwrap_or(Role::Payload),
        out,
    )
}

/// Where a vector and its twin each carry a file at one input, at a role a
/// contract schema is pinned to, `file` being the vector's and refused by that
/// schema: the place of the name of the file, and the file of the twin there.
/// Each side names its own in `clear`, since a vector whose record is read
/// names no file its schema refuses. A change between two files that validate
/// is the name of the file, a `member-set` at that place.
fn carried_pair(vector: &Json, twin: &Json, file: &str) -> Option<(String, String)> {
    clear_entries_json(vector)
        .into_iter()
        .find(|entry| entry.get("file").and_then(Json::as_str) == Some(file))?
        .get("fails_at")?;
    let mut places = Vec::new();
    carried_files(&subject(vector), "", &mut places);
    let (place, _) = places.into_iter().find(|(_, name)| name == file)?;
    let paired = subject(twin).pointer(&place)?.as_str()?.to_string();
    Some((place, paired))
}

/// Whether `vector` carries `file` at such a role.
pub(crate) fn carries(vector: &Json, file: &str) -> bool {
    let mut places = Vec::new();
    carried_files(&subject(vector), "", &mut places);
    places.iter().any(|(_, name)| name == file)
}

/// The files `value` carries at a role a contract schema is pinned to, each
/// with the place of its name.
fn carried_files(value: &Json, at: &str, out: &mut Vec<(String, String)>) {
    match value {
        Json::Object(members) => {
            for (name, held) in members {
                let place = child(at, name);
                if lint::CARRIER_SCHEMAS.iter().any(|(role, _)| role == name)
                    && let Some(file) = held.get("file").and_then(Json::as_str)
                {
                    out.push((child(&place, "file"), file.to_string()));
                }
                carried_files(held, &place, out);
            }
        }
        Json::Array(items) => {
            for (position, held) in items.iter().enumerate() {
                carried_files(held, &index(at, position), out);
            }
        }
        _ => {}
    }
}

/// Whether `value` names a file a runner reads or fills: a recipe or the
/// exact bytes of an output of the core.
fn names_a_file(value: &Json) -> bool {
    match value {
        Json::Object(members) => members.iter().any(|(name, held)| {
            (matches!(name.as_str(), "assemble" | "file") && held.as_str().is_some())
                || names_a_file(held)
        }),
        Json::Array(items) => items.iter().any(names_a_file),
        _ => false,
    }
}

/// Compares a vector with one twin: the declared change, its dependents,
/// every other place equal. Returns the findings.
fn compare_twin(
    inputs: &Inputs<'_>,
    read: &ReadVector,
    other: &ReadVector,
    twin: &Json,
    shapes: Option<&BTreeMap<String, Shape>>,
    seeds: Option<&crate::seeds::Digests>,
    out: &mut Outcome,
) -> Vec<String> {
    let mut findings = Vec::new();
    let vector = &read.vector;
    let of = id(&other.vector);
    let change = twin.get("change").cloned().unwrap_or(Json::Null);
    let op = change.get("op").and_then(Json::as_str).unwrap_or("");
    let change_at = change.get("at").and_then(Json::as_str).unwrap_or("");
    let change_file = change.get("file").and_then(Json::as_str);
    let follows = strings(twin, "follows");
    if let Some(finding) = crate::seeds::unread_change(vector, &change) {
        return vec![finding];
    }
    // A seed and its assembled generation file (the dependent
    // `bundle-withheld`): judged by the seed share alone.
    if follows.contains(&crate::seeds::WITHHELD) {
        return crate::seeds::withheld_twin(
            inputs,
            vector,
            &other.vector,
            &change,
            &follows,
            seeds,
        );
    }
    let option = OPTION_OPS.contains(&op);
    // The vector format gives an operation of a command line no `file`.
    if option && option_list(change_at).is_none() {
        findings.push(format!(
            "/change/at: `{change_at}`: `{op}` changes the argument list of `cli.surface` alone, at `/input/arguments/<index>` of a vector or of a step of `cli.surface`"
        ));
        return findings;
    }
    // `recipe_twin` compares the inputs alone: an expected tree routes no twin.
    let assembled: Vec<String> = crate::recipes::assembled_inputs(inputs.registry, vector)
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    let recipe_twins = crate::recipes::clear_twins(inputs.library, inputs.dir, &assembled);
    if matches!(
        op,
        "segment-replaced" | "signer-removed" | "entry-removed" | "entry-repeated" | "entry-added"
    ) || change_file
        .is_some_and(|file| file.starts_with("recipes/") || recipe_twins.contains(file))
        || follows.iter().any(|follow| RECIPE_FOLLOWS.contains(follow))
    {
        let mut kept = Vec::new();
        let found = recipe_twin(inputs, read, other, &change, &follows, &mut kept);
        // Only a twin pair that is clean declares a kept signature.
        if found.is_empty() {
            out.summary
                .kept
                .extend(kept.into_iter().map(|kept| crate::recipes::KeptSignature {
                    vector: id(vector).to_string(),
                    ..kept
                }));
        }
        return found;
    }
    if !change_at.starts_with('/') {
        findings.push(format!(
            "/change/at: `{change_at}` names no member and no item: only the seed of a negative changes whole"
        ));
        return findings;
    }
    if change_at == "/build" && change_file.is_none() {
        return build_twin(inputs, vector, &other.vector, op, &change, &follows);
    }
    if change_file.is_none()
        && !["/input", "/tree", "/environment"]
            .iter()
            .any(|root| under(change_at, root))
        && !is_step_input(change_at)
    {
        findings.push(format!(
            "/change/at: `{change_at}` is no place of the input, the steps' input, the tree or the environment: a change of the vector is one of what a runner hands the operation"
        ));
        return findings;
    }
    let mine = clear_entries(vector);
    let theirs = clear_entries(&other.vector);
    if mine.len() != theirs.len() {
        findings.push(format!(
            "`clear` names {} file(s), and `clear` of `{of}` {}: a second difference",
            mine.len(),
            theirs.len()
        ));
        return findings;
    }
    if let Some(file) = change_file
        && !mine.iter().any(|(name, _)| name == file)
    {
        findings.push(format!(
            "/change/file: `{file}` is no clear file the vector names in `clear`"
        ));
        return findings;
    }
    // One clear file is named once on each side: two entries of one file would
    // hide the second pair behind the first.
    for (side, entries) in [("vector", &mine), (of, &theirs)] {
        for (position, (file, _)) in entries.iter().enumerate() {
            if entries[..position].iter().any(|(held, _)| held == file) {
                findings.push(format!(
                    "`clear` of `{side}` names `{file}` twice: a clear file is named once"
                ));
                return findings;
            }
        }
    }
    // The differences, each with the file it lies in ("" for the vector); those
    // of the document the change is at are the change's, judged by the one
    // comparison of two clear documents.
    let (subject_mine, subject_theirs) = (subject(vector), subject(&other.vector));
    let declared = change.get("value");
    let mut differences: Vec<(String, String)> = Vec::new();
    let mut judged: Option<ClearChange> = None;
    // The pairs of files whose bytes differ, judged on them once every
    // difference of their members is the change's or a dependent's.
    let mut in_other_bytes = Vec::new();
    // An order vector and a twin may each hold a seed at one entry, and two
    // twins may each carry a record at one input: the two names differ there
    // with the change of the file.
    let renamed = change_file.and_then(|file| {
        let seeds = if kind(vector) == "order" {
            crate::seeds::seed_pair(vector, &other.vector, file)
        } else {
            None
        };
        seeds.or_else(|| carried_pair(vector, &other.vector, file))
    });
    // An input that names its files tells which of them a runner reads; one
    // of literals alone names none, and its clear files are not compared with
    // it.
    if let Some(file) = change_file
        && subject_mine.same(&subject_theirs)
        && names_a_file(&subject_mine)
    {
        findings.push(format!(
            "/change/file: a runner hands the operation what `{of}` hands it: the change of `{file}` reaches no input"
        ));
        return findings;
    }
    if change_file.is_none() {
        let mut result = if option {
            option_change(&subject_mine, &subject_theirs, &change)
        } else {
            clear_change(&subject_mine, &subject_theirs, op, change_at, declared)
        };
        if let Some(error) = item_unit_error(&subject_mine, &subject_theirs, op, change_at) {
            result.findings.push(format!("/change: {error}"));
        }
        differences.extend(
            result
                .outside
                .iter()
                .map(|place| (String::new(), place.clone())),
        );
        judged = Some(result);
    } else {
        let mut found = Vec::new();
        diff(Some(&subject_mine), Some(&subject_theirs), "", &mut found);
        differences.extend(
            found
                .into_iter()
                .filter(|(place, _)| renamed.as_ref().is_none_or(|(named, _)| named != place))
                .map(|(place, _)| (String::new(), place)),
        );
    }
    for (position, ((file, schema), (twin_file, twin_schema))) in
        mine.iter().zip(&theirs).enumerate()
    {
        if schema != twin_schema {
            findings.push(format!(
                "/clear/{position}: judged by `{schema}`, and by `{twin_schema}` in `{of}`: a second difference"
            ));
        }
        let is_changed = Some(file.as_str()) == change_file;
        if file == twin_file && !is_changed {
            continue;
        }
        if is_changed
            && let Some((place, paired)) = &renamed
            && paired != twin_file
        {
            findings.push(format!(
                "/clear/{position}: `{file}` faces `{twin_file}` in `clear` of `{of}`, which holds `{paired}` at {place}: the change is judged between the two seeds a runner writes there"
            ));
            return findings;
        }
        let bytes = std::fs::read(inputs.dir.join(file));
        let twin_bytes = std::fs::read(inputs.dir.join(twin_file));
        let same_bytes = match (&bytes, &twin_bytes) {
            (Ok(bytes), Ok(twin_bytes)) => bytes == twin_bytes,
            _ => {
                findings.push(format!(
                    "/clear/{position}: `{file}` or `{twin_file}` cannot be read"
                ));
                continue;
            }
        };
        if same_bytes && !is_changed {
            continue;
        }
        let (Some(document), Some(twin_document)) = (
            clear_document(inputs, file, out),
            clear_document(inputs, twin_file, out),
        ) else {
            continue;
        };
        if let (false, Ok(bytes), Ok(twin_bytes)) = (same_bytes, bytes, twin_bytes) {
            in_other_bytes.push((position, file, twin_file, bytes, twin_bytes));
        }
        if is_changed {
            let result = clear_change(&document, &twin_document, op, change_at, declared);
            differences.extend(
                result
                    .outside
                    .iter()
                    .map(|place| (file.clone(), place.clone())),
            );
            judged = Some(result);
        } else {
            let mut found = Vec::new();
            diff(Some(&document), Some(&twin_document), "", &mut found);
            differences.extend(found.into_iter().map(|(place, _)| (file.clone(), place)));
        }
    }
    let Some(judged) = judged else {
        return findings;
    };
    findings.extend(judged.findings);
    if !judged.real {
        findings.push(format!(
            "the declared change `{op}` at `{change_at}`{} is not what tells the vector from `{of}` there",
            change_file.map(|file| format!(" of `{file}`")).unwrap_or_default()
        ));
    }
    // Every other difference is a dependent, declared and recomputed.
    let derived_mine = derived_places(vector);
    let derived_theirs = derived_places(&other.vector);
    let mut kinds_seen = BTreeSet::new();
    for (file, place) in &differences {
        let shown_place = if file.is_empty() {
            place.clone()
        } else {
            format!("`{file}` {place}")
        };
        let twin_file = twin_file_of(&mine, &theirs, file);
        let recomputed = derived_mine
            .iter()
            .find(|(f, a, _)| f == file && a == place)
            .is_some_and(|(_, _, derivation)| {
                shapes.is_some_and(|shapes| shapes.contains_key(derivation))
                    && derived_theirs
                        .iter()
                        .any(|(f, a, d)| *f == twin_file && a == place && d == derivation)
            });
        if recomputed {
            kinds_seen.insert("digest-recomputed");
            if !follows.contains(&"digest-recomputed") {
                findings.push(format!(
                    "{shown_place}: a derived value the change recomputes, and `follows` does not declare `digest-recomputed`"
                ));
            }
        } else if let Some(kind) = assembled_dependent(vector, file, place) {
            kinds_seen.insert(kind);
            // The digest and the length of a padded generation file follow
            // its count, and lint rule 8 recomputes both on each side.
            let padded = change_file.is_none()
                && op == "member-set"
                && change_at.strip_suffix("/padding")
                    == place.rsplit_once('/').map(|(holder, _)| holder);
            if padded && follows.contains(&kind) {
                continue;
            }
            if follows.contains(&kind) {
                findings.push(format!(
                    "{shown_place}: `{kind}` is declared, and an assembled input changes only with a change of the recipe share, which this change is not: a second difference"
                ));
            } else {
                findings.push(format!(
                    "{shown_place}: a dependent neither recomputable nor declared in `follows`"
                ));
            }
        } else {
            findings.push(format!(
                "{shown_place}: a second difference from `{of}`, outside the declared change and its dependents"
            ));
        }
    }
    for follow in follows {
        if RECIPE_FOLLOWS.contains(&follow) || kinds_seen.contains(follow) {
            continue;
        }
        findings.push(format!(
            "/follows: `{follow}` is declared, and no dependent of that kind differs"
        ));
    }
    // Each member that differs is accounted for: what is left is the bytes.
    if findings.is_empty() {
        for (position, file, twin_file, bytes, twin_bytes) in in_other_bytes {
            let change = (Some(file.as_str()) == change_file).then_some((op, change_at));
            let dependents: Vec<&str> = differences
                .iter()
                .filter(|(held, _)| held == file)
                .map(|(_, place)| place.as_str())
                .collect();
            findings.extend(
                other_bytes(&bytes, &twin_bytes, change, &dependents).map(|detail| {
                    format!("/clear/{position}: `{file}` and `{twin_file}` of `{of}` {detail}")
                }),
            );
        }
    }
    findings
}

/// What two clear files hold in other bytes than the change and its
/// dependents: a clear file is signed, hashed and measured as it is written.
pub(crate) fn other_bytes(
    mine: &[u8],
    theirs: &[u8],
    change: Option<(&str, &str)>,
    dependents: &[&str],
) -> Option<String> {
    match crate::spans::same_outside(mine, theirs, change, dependents) {
        Ok(true) => None,
        Ok(false) => Some(
            "hold the same members in other bytes outside the declared change and its dependents: a second difference"
                .to_string(),
        ),
        Err(error) => Some(format!("cannot be compared by their bytes: {error}")),
    }
}

/// What the one comparison of two clear documents finds of a declared change.
pub(crate) struct ClearChange {
    /// The change is what its word says tells the two documents apart there.
    pub real: bool,
    /// Findings of the rules of the change: an array set whole, a member set
    /// above several places, the value declared.
    pub findings: Vec<String>,
    /// The places where the two documents differ outside the scope of the
    /// change (for an item word, the array; for the others, the member): each
    /// caller decides what such a place may be.
    pub outside: Vec<String>,
}

/// The one comparison of the documents `mine` (the negative's) and `theirs`
/// (its twin's) for the declared change `op` at `at`, with its `declared`
/// value when it has one.
pub(crate) fn clear_change(
    mine: &Json,
    theirs: &Json,
    op: &str,
    at: &str,
    declared: Option<&Json>,
) -> ClearChange {
    let mut findings = Vec::new();
    let (value, twin_value) = (mine.pointer(at), theirs.pointer(at));
    let parent_is_object = |document: &Json| {
        at.rsplit_once('/')
            .and_then(|(parent, _)| document.pointer(parent))
            .is_some_and(|parent| matches!(parent, Json::Object(_)))
    };
    let real = match op {
        "member-set" => matches!((value, twin_value), (Some(a), Some(b)) if !a.same(b)),
        "member-added" => value.is_some() && twin_value.is_none() && parent_is_object(theirs),
        "member-removed" => value.is_none() && twin_value.is_some() && parent_is_object(mine),
        "item-added" => items_differ_by_one(mine, theirs, at),
        "item-removed" => items_differ_by_one(theirs, mine, at),
        _ => false,
    };
    // The change of an item is at the item; the arrays that hold it differ as
    // a whole, and that difference is the change's.
    let scope = if matches!(op, "item-added" | "item-removed") {
        at.rsplit_once('/').map(|(parent, _)| parent).unwrap_or("")
    } else {
        at
    };
    // An array changes by its items, never by a member set of the whole array
    // (record 0007, section 3, rule 2, row `twin`).
    if op == "member-set"
        && matches!(
            (value, twin_value),
            (Some(Json::Array(_)), Some(Json::Array(_)))
        )
    {
        findings.push(format!(
            "/change/at: `{at}` is an array on both sides: an array changes by its items, `item-added`, `item-removed`, or a `member-set` of one item"
        ));
    }
    let mut found = Vec::new();
    diff(Some(mine), Some(theirs), "", &mut found);
    let places: Vec<String> = found.into_iter().map(|(place, _)| place).collect();
    let (inside, outside): (Vec<String>, Vec<String>) = places
        .iter()
        .cloned()
        .partition(|place| under(place, scope));
    // A member set names the one place that differs: a pointer above two
    // differing places would let a twin differ twice under one change.
    if real && op == "member-set" && inside != [at] {
        findings.push(format!(
            "/change/at: `{at}` covers {} differing places ({}): a twin differs by one field, and the change names that one member",
            inside.len(),
            inside.join(", ")
        ));
    }
    if let Some(declared) = declared {
        if op == "member-removed" {
            findings.push("/change/value: a member removed has no value".to_string());
        } else if op == "item-removed" {
            findings.push("/change/value: an item removed has no value".to_string());
        } else if !value.is_some_and(|held| held.same(declared)) {
            findings.push(format!(
                "/change/value: the vector holds another value at `{at}`"
            ));
        }
    }
    ClearChange {
        real,
        findings,
        outside,
    }
}

/// The four operations of a command line (record 0007, section 3, rule 2,
/// row `twin`): an option and its value are one field of a twin.
const OPTION_OPS: [&str; 4] = [
    "option-added",
    "option-removed",
    "option-set",
    "option-moved",
];

/// The argument list an operation of a command line changes and the index
/// it names, when `at` is `/input/arguments/<index>` of a vector or
/// `/steps/<n>/input/arguments/<index>` of a step; none anywhere else.
/// Lint rule 9 holds that only `cli.surface` holds an argument list, and
/// rule 4 judges a vector that rule 9 passed: the place is enough.
fn option_list(at: &str) -> Option<(String, usize)> {
    let (list, last) = at.rsplit_once('/')?;
    let index = last
        .parse::<usize>()
        .ok()
        .filter(|index| index.to_string() == last)?;
    let in_step = list
        .strip_prefix("/steps/")
        .and_then(|rest| rest.strip_suffix("/input/arguments"))
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()));
    (list == "/input/arguments" || in_step).then(|| (list.to_string(), index))
}

/// Whether the token at `at` of an argument list is a value: present and
/// not beginning with `--`.
fn is_value(list: &[Json], at: usize) -> bool {
    list.get(at)
        .and_then(Json::as_str)
        .is_some_and(|token| !token.starts_with("--"))
}

/// Whether the token at `at` of an argument list is an option: it begins
/// with `--` and is not `--` itself, which ends the options.
fn is_option(list: &[Json], at: usize) -> bool {
    list.get(at)
        .and_then(Json::as_str)
        .is_some_and(|token| token.starts_with("--") && token != "--")
}

/// Whether the unit of `len` tokens at `start` of `list` is whole there: a
/// unit of one token is never followed by a value, which would be its own.
fn is_whole(list: &[Json], start: usize, len: usize) -> bool {
    len != 1 || !is_value(list, start + 1)
}

/// Whether the place before the token at `at` of `list` lies between an
/// option and its value, where no unit is taken from or put.
fn splits(list: &[Json], at: usize) -> bool {
    at > 0 && is_option(list, at - 1) && is_value(list, at)
}

/// The finding of an operation on an item at an argument list (record
/// 0007, section 3, rule 2, row `twin`): the item it takes from the twin
/// or puts in the negative is never an option whose value follows, which
/// changes with its value by an operation of a command line.
fn item_unit_error(mine: &Json, theirs: &Json, op: &str, at: &str) -> Option<String> {
    let sides: &[(&str, &Json)] = match op {
        "item-added" => &[("the vector", mine)],
        "item-removed" => &[("the twin", theirs)],
        "member-set" => &[("the twin", theirs), ("the vector", mine)],
        _ => return None,
    };
    let (list, index) = option_list(at)?;
    sides.iter().find_map(|(side, subject)| {
        let tokens = subject.pointer(&list).and_then(Json::as_array)?;
        (is_option(tokens, index) && is_value(tokens, index + 1)).then(|| {
            format!(
                "`{op}` at `{at}`: {side} holds there the option `{}`, whose value follows: an option with its value changes by an operation of a command line",
                tokens[index].as_str().unwrap_or_default()
            )
        })
    })
}

/// Whether the unit `unit` of the operation `op` is whole where it stands
/// (record 0007, section 3, rule 2, row `twin`): a unit of one token is not
/// followed by a value, in the twin where it is taken and in the negative
/// where it is put, and no unit is taken from or put between an option and
/// its value. `theirs` and `mine` are the two lists the operation already
/// tells apart.
fn whole_unit_error(
    theirs: &[Json],
    mine: &[Json],
    op: &str,
    index: usize,
    unit: &[Json],
    from: Option<usize>,
) -> Option<String> {
    let len = unit.len();
    let not_whole = |side: &str, start: usize| {
        format!(
            "the unit of one token at {start} of {side} is followed by a value: one field is a whole unit, an option with its value"
        )
    };
    let split = |verb: &str, at: usize| {
        format!(
            "the unit is {verb} at {at}, between an option and its value: one field is a whole unit"
        )
    };
    match op {
        "option-added" => {
            if !is_whole(mine, index, len) {
                return Some(not_whole("the vector", index));
            }
            splits(theirs, index).then(|| split("put", index))
        }
        "option-removed" => {
            if !is_whole(theirs, index, len) {
                return Some(not_whole("the twin", index));
            }
            splits(mine, index).then(|| split("taken", index))
        }
        "option-set" => {
            let old = (theirs.len() + len).checked_sub(mine.len())?;
            if !is_whole(theirs, index, old) {
                return Some(not_whole("the twin", index));
            }
            (!is_whole(mine, index, len)).then(|| not_whole("the vector", index))
        }
        "option-moved" => {
            let from = from?;
            if !is_whole(theirs, from, len) {
                return Some(not_whole("the twin", from));
            }
            if !is_whole(mine, index, len) {
                return Some(not_whole("the vector", index));
            }
            let mut taken = theirs.to_vec();
            taken.drain(from..from + len);
            if splits(&taken, from) {
                return Some(split("taken", from));
            }
            splits(&taken, index).then(|| split("put", index))
        }
        _ => None,
    }
}

/// Whether `tokens` is a unit of a command line: an option and its value,
/// one or two strings, the first beginning with `--` and not `--` alone,
/// the second not beginning with `--`.
fn unit_error(tokens: &[Json]) -> Option<String> {
    if tokens.is_empty() || tokens.len() > 2 {
        return Some(format!(
            "a unit of {} token(s): an option and its value are one or two",
            tokens.len()
        ));
    }
    // The vector format makes every token a string.
    let texts: Vec<&str> = tokens
        .iter()
        .map(|token| token.as_str().unwrap_or_default())
        .collect();
    if texts[0] == "--" {
        return Some(
            "the first token is `--`, which ends the options: `--` alone is no option and begins no unit"
                .to_string(),
        );
    }
    if !texts[0].starts_with("--") {
        return Some(format!(
            "the first token `{}` does not begin with `--`: a unit is an option and its value",
            texts[0]
        ));
    }
    if texts.len() == 2 && texts[1].starts_with("--") {
        return Some(format!(
            "the second token `{}` begins with `--`: two options are two fields",
            texts[1]
        ));
    }
    None
}

/// The twin's argument list `theirs` with the unit `unit` of the operation
/// `op` applied at `index` (and taken from `from` for `option-moved`), for
/// a negative's list of `mine_len` tokens; none when the twin does not hold
/// what the operation names.
fn apply_option(
    theirs: &[Json],
    op: &str,
    index: usize,
    unit: &[Json],
    from: Option<usize>,
    mine_len: usize,
) -> Option<Vec<Json>> {
    let held_at = |start: usize| {
        theirs
            .get(start..start + unit.len())
            .is_some_and(|held| held.iter().zip(unit).all(|(a, b)| a.same(b)))
    };
    let splice = |list: &[Json], at: usize, cut: usize, put: &[Json]| -> Option<Vec<Json>> {
        let tail = list.get(at + cut..)?;
        let mut out = list.get(..at)?.to_vec();
        out.extend_from_slice(put);
        out.extend_from_slice(tail);
        Some(out)
    };
    match op {
        "option-added" => splice(theirs, index, 0, unit),
        "option-removed" => held_at(index).then(|| splice(theirs, index, unit.len(), &[]))?,
        "option-set" => {
            // The old unit's length follows from the two lists.
            let old = (theirs.len() + unit.len()).checked_sub(mine_len)?;
            let replaced = theirs.get(index..index + old)?;
            if unit_error(replaced).is_some() {
                return None;
            }
            splice(theirs, index, old, unit)
        }
        "option-moved" => {
            let from = from?;
            if !held_at(from) {
                return None;
            }
            let taken = splice(theirs, from, unit.len(), &[])?;
            splice(&taken, index, 0, unit)
        }
        _ => None,
    }
}

/// The comparison of the subjects `mine` (the negative's) and `theirs` (its
/// twin's) for a declared operation of a command line: the negative's
/// argument list is the twin's with the operation applied, and nothing else
/// of the list differs. Its scope is the argument list: every other
/// differing place is outside.
fn option_change(mine: &Json, theirs: &Json, change: &Json) -> ClearChange {
    let mut findings = Vec::new();
    let op = change.get("op").and_then(Json::as_str).unwrap_or("");
    let at = change.get("at").and_then(Json::as_str).unwrap_or("");
    let mut found = Vec::new();
    diff(Some(mine), Some(theirs), "", &mut found);
    let places: Vec<String> = found.into_iter().map(|(place, _)| place).collect();
    let Some((list, index)) = option_list(at) else {
        return ClearChange {
            real: false,
            findings,
            outside: places,
        };
    };
    let outside = places
        .iter()
        .filter(|place| !under(place, &list))
        .cloned()
        .collect();
    let unit = change
        .get("value")
        .and_then(Json::as_array)
        .map(<[Json]>::to_vec)
        .unwrap_or_default();
    let real = if let Some(error) = unit_error(&unit) {
        findings.push(format!("/change/value: {error}"));
        false
    } else {
        let from = change
            .get("from")
            .and_then(Json::as_integer)
            .and_then(|from| usize::try_from(from).ok());
        match (
            mine.pointer(&list).and_then(Json::as_array),
            theirs.pointer(&list).and_then(Json::as_array),
        ) {
            (Some(mine_list), Some(their_list)) => {
                let told = apply_option(their_list, op, index, &unit, from, mine_list.len())
                    .is_some_and(|expected| {
                        expected.len() == mine_list.len()
                            && expected.iter().zip(mine_list).all(|(a, b)| a.same(b))
                            && places.iter().any(|place| under(place, &list))
                    });
                // Only an operation that tells the two lists apart is judged
                // whole: its places are known to lie within both.
                let whole = told
                    .then(|| whole_unit_error(their_list, mine_list, op, index, &unit, from))
                    .flatten();
                if let Some(error) = &whole {
                    findings.push(format!("/change/value: {error}"));
                }
                told && whole.is_none()
            }
            _ => false,
        }
    };
    ClearChange {
        real,
        findings,
        outside,
    }
}

/// The recipe share of lint rule 4, on the vector's side: the two vectors
/// differ only at one assembled byte input, by the recipe it names and the
/// digest and length `follows` declares; the two recipes are compared by
/// [`crate::recipes::compare_twin`].
fn recipe_twin(
    inputs: &Inputs<'_>,
    read: &ReadVector,
    other: &ReadVector,
    change: &Json,
    follows: &[&str],
    kept: &mut Vec<crate::recipes::KeptSignature>,
) -> Vec<String> {
    let mut findings = Vec::new();
    let vector = &read.vector;
    let of = id(&other.vector);
    if clear_entries(vector) != clear_entries(&other.vector) {
        findings.push(format!(
            "`clear` differs from that of `{of}`: a change of the recipe share leaves the clear files of the vector as they are"
        ));
    }
    let mut found = Vec::new();
    diff(
        Some(&subject(vector)),
        Some(&subject(&other.vector)),
        "",
        &mut found,
    );
    let mut holders = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    let mut positions = Vec::new();
    for (place, _) in found {
        let (parent, last) = place.rsplit_once('/').unwrap_or(("", place.as_str()));
        if last.ends_with("_sha384")
            && let Some(at) = parent.strip_suffix("/input/position")
            && [vector, &other.vector].iter().all(|vector| {
                vector
                    .pointer(&format!("{at}/operation"))
                    .and_then(Json::as_str)
                    == Some("state/apply")
            })
        {
            positions.push(place);
            continue;
        }
        let assembled = |vector: &Json| {
            vector
                .pointer(parent)
                .and_then(|holder| holder.get("assemble"))
                .is_some()
        };
        match last {
            "assemble" if assembled(vector) && assembled(&other.vector) => {
                holders.insert(parent.to_string());
            }
            "sha384" if assembled(vector) && assembled(&other.vector) => {
                kinds.insert("digest-recomputed");
            }
            "len" if assembled(vector) && assembled(&other.vector) => {
                kinds.insert("length-updated");
            }
            _ => findings.push(format!(
                "{place}: a second difference from `{of}`: a change of the recipe share differs at one assembled input alone"
            )),
        }
    }
    for kind in &kinds {
        if !follows.contains(kind) {
            findings.push(format!(
                "the assembled input's {} differs from `{of}`, and `follows` does not declare `{kind}`",
                if *kind == "digest-recomputed" { "digest" } else { "length" }
            ));
        }
    }
    for kind in ["digest-recomputed", "length-updated"] {
        if follows.contains(&kind) && !kinds.contains(kind) {
            findings.push(format!(
                "/follows: `{kind}` is declared, and no dependent of that kind differs"
            ));
        }
    }
    let Some(holder) = holders.iter().next().filter(|_| holders.len() == 1) else {
        findings.push(format!(
            "{} assembled input(s) name another recipe than in `{of}`: a change of the recipe share changes one",
            holders.len()
        ));
        return findings;
    };
    let name = |vector: &Json| {
        vector
            .pointer(holder)
            .and_then(|holder| holder.get("assemble"))
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string()
    };
    let (mine, theirs) = (name(vector), name(&other.vector));
    // The position an apply previewed follows the declared change alone: on
    // each side, the generation that apply reads comes from the very input
    // the change is at, and the position is its trust digest of the document.
    for place in &positions {
        let (at, member) = place
            .split_once("/input/position/")
            .unwrap_or((place.as_str(), ""));
        for vector in [vector, &other.vector] {
            let digest = vector.pointer(at).and_then(|op| {
                let read = Transition::new(inputs, vector, at.to_string(), op);
                if read.comes_from(inputs, vector).as_ref() != Some(holder) {
                    return None;
                }
                let content = vector.pointer(&read.stored(vector, None).ok()?)?;
                let recipe = content.get("assemble").and_then(Json::as_str)?;
                let built = inputs.library.build(inputs.dir, recipe);
                let trust = format!("/trust/{member}");
                let slot = built.slots.into_iter().find(|slot| slot.pointer == trust)?;
                (slot.fill.get("source").and_then(Json::as_str) == Some("own"))
                    .then_some(slot.bytes)
            });
            let previewed = vector.pointer(place).and_then(Json::as_str);
            if digest.is_none() || digest.as_deref() != previewed.map(str::as_bytes) {
                findings.push(format!(
                    "{place}: a second difference from `{of}`: it is not the digest of the changed document in the generation the apply reads"
                ));
            }
        }
    }
    let valid_twin = matches!(kind(&other.vector), "positive" | "limit");
    let (details, found) = crate::recipes::compare_twin(
        inputs.library,
        inputs.dir,
        &mine,
        &theirs,
        change,
        follows,
        valid_twin,
    );
    findings.extend(details);
    kept.extend(found);
    findings
}

/// Whether `at` is the `input` of a step, `/steps/<n>/input`, or lies under it.
pub(crate) fn is_step_input(at: &str) -> bool {
    let Some(rest) = at.strip_prefix("/steps/") else {
        return false;
    };
    let Some((number, tail)) = rest.split_once('/') else {
        return false;
    };
    !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && under(&format!("/{tail}"), "/input")
}

/// The (file, schema) of each entry of `clear`.
fn clear_entries(vector: &Json) -> Vec<(String, String)> {
    vector
        .get("clear")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .map(|entry| {
            let text = |name: &str| {
                entry
                    .get(name)
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string()
            };
            (text("file"), text("schema"))
        })
        .collect()
}

/// The file of the twin at the position of `file` in the vector's
/// `clear`; `""`, the vector itself, for `""`.
fn twin_file_of(mine: &[(String, String)], theirs: &[(String, String)], file: &str) -> String {
    if file.is_empty() {
        return String::new();
    }
    mine.iter()
        .position(|(name, _)| name == file)
        .and_then(|position| theirs.get(position))
        .map(|(name, _)| name.clone())
        .unwrap_or_default()
}

/// The kind of dependent a difference of the vector at `place` is when it
/// is the digest or the length of an assembled byte input.
fn assembled_dependent(vector: &Json, file: &str, place: &str) -> Option<&'static str> {
    if !file.is_empty() {
        return None;
    }
    let (parent, last) = place.rsplit_once('/')?;
    let holder = vector.pointer(parent)?;
    holder.get("assemble")?;
    match last {
        "sha384" => Some("digest-recomputed"),
        "len" => Some("length-updated"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_carried_at_its_role_wherever_the_input_holds_it() {
        let text = r#"{"input":{"descriptors":[{"fd":3,"applied":{"file":"payloads/a.json"}}],"other":{"file":"payloads/b.json"}}}"#;
        let value = crate::reader::parse_bytes(text.as_bytes(), Role::Payload).expect("JSON");
        let mut places = Vec::new();
        carried_files(&value, "", &mut places);
        assert_eq!(
            places,
            [(
                "/input/descriptors/0/applied/file".to_string(),
                "payloads/a.json".to_string()
            )]
        );
    }

    #[test]
    fn an_input_names_a_recipe_or_the_file_of_an_output() {
        let names = |text: &str| {
            let value = crate::reader::parse_bytes(text.as_bytes(), Role::Payload).expect("JSON");
            names_a_file(&value)
        };
        for named in [
            r#"{"bundle":{"assemble":"org-a/bundle","len":1}}"#,
            r#"{"tree":[{"content":{"file":"payloads/state/a.json"}}]}"#,
        ] {
            assert!(names(named), "{named}");
        }
        for literal in [
            r#"{"endpoint":"https://a.example/v1","steps":[]}"#,
            r#"{"file":null,"assemble":{"len":1}}"#,
        ] {
            assert!(!names(literal), "{literal}");
        }
    }
}
