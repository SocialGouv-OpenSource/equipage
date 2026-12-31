//! The lint of the vector format: rules 1, 2, 3, 9 and 11 (a) of decision
//! record 0007, section 6, here; rules 6 and 12 in [`crate::registries`]
//! and rules 10 and 11 (b) in [`crate::coverage`], which [`check`] runs
//! last; and the share of rules 4, 5, 7 and 8 that
//! [`crate::relational`] holds. Every other rule of that table belongs to
//! a later ticket and is not judged here.
//!
//! - **lint-1** Format: `index.json` matches its roots both ways, digest
//!   and length ([`crate::index`]); every clear file the lint reads is read
//!   by [`crate::reader`], which refuses duplicate names; every vector
//!   validates against `vector.schema.json` and its operation's input and
//!   expect schemas, and, where an operation pairs them, its
//!   `pair.schema.json` over `{ input, expect }`; it holds each byte input
//!   as exactly one of `b64u`, canonical base64url, `assemble`, `file` or
//!   `repeat`, a `repeat` only at the place a `bound` measures,
//!   a byte input being a place the schemas give the definition of one
//!   ([`byte_inputs`]), never an object that merely holds those names;
//!   vector identifiers are unique;
//!   every scalar table validates against `scalar-table.schema.json` and
//!   is named after its grammar; `bindings.json`, `reductions.json` and
//!   `index.json` validate against their schemas.
//! - **lint-2** Schema profile ([`crate::schema`]).
//! - **lint-3** Schema as oracle, on clear files only: a positive's clear
//!   files validate; a `schema` negative's declared file fails, at its
//!   declared place alone; a `semantic`, `crypto` or `state` negative's
//!   clear files still validate; the seed of an order vector fails at the
//!   places its two twins declare; a `container` vector names a fixture
//!   that exists under `format/fixtures/`, and that the fixture is of the
//!   vector's class is not checked before the recipe schema (#54): the
//!   summary counts those fixtures apart; `bytes` is exempt; a row of a
//!   scalar table of kind `pattern` or `value` gets the verdict it states
//!   from the definition its table names, for the reason its kind says,
//!   and is red when the definition holds no rule of that kind; a value
//!   written twice in one table is red (lint rule 1).
//! - **lint-9** Consistency: a vector holds `input` and `expect`, or
//!   `steps`; a time in an input forces `requires: ["time"]` and the
//!   reverse; `build` names an entry of `build.json`; `bound` names a place
//!   under the vector's input or a step's input, or a padded generation file
//!   of the starting tree, never an expectation nor another member of a
//!   step; a byte input `file` names a file under
//!   `payloads/` the index holds, in a role pinned in [`CARRIER_SCHEMAS`]
//!   (today `applied`), which `clear` names with that role's schema
//!   (`urn:equipage:contract:applied-record:1`), itself judging an object
//!   at its root;
//!   lint rule 3 then judges that file whatever the layer, `bytes`
//!   included: a positive's validates, a negative's fails at its
//!   `fails_at`; a `b64u` or a `repeat` at such a role whose bytes are
//!   one JSON object is a record, and its bytes are those of a file
//!   `clear` names with the role's schema, the JSON whitespace around
//!   each set aside (0002 rule 5.7), so that the schema judges it;
//!   on each operation a vector runs, its own and each step's
//!   ([`parts`]): an `input` holds `arguments` in `cli.surface` alone, a
//!   descriptor number of a `cli.surface` input is written once, and the
//!   version document a `cli.surface` expectation holds is the root
//!   fingerprint and the floor of the entry of `build.json` the vector
//!   names;
//!   every operation it runs has at least
//!   one `must-run` cell in `bindings.json`. The matrix is judged whatever
//!   the vectors: every cell holds the cell, the `by` and the `source` that
//!   [`MATRIX`], the matrix answers C1 and A6 fix, gives it.
//! - **lint-4, lint-5, lint-7, lint-8** The relational rules, in their
//!   share of #46: twins, mutation lists, permutation siblings and
//!   derivations ([`crate::relational`]).
//! - **lint-10, lint-11b** The record lock, the coverage shards, the
//!   state of each contract and the reductions ([`crate::coverage`]),
//!   run last.
//! - **lint-11a** A `provisional` vector has its contested member, each
//!   property of its operation's expect schema whose `x-provisional` names
//!   the vector's decision, present and `unset`; such a vector is blocked,
//!   which the summary says.
//!
//! The threat this lint answers is an honest contributor's mistake. A
//! deliberate bypass in a public, reviewed pull request is caught by
//! review: the lint does not claim to stop it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use base64::Engine as _;

use crate::index::{self, Digester, Entry};
use crate::reader::{self, Role};
use crate::recipes::RULE_ASSEMBLY;
use crate::relational;
use crate::report::{RULE_CONSISTENCY, RULE_FORMAT, RULE_ORACLE, RULE_PROVISIONAL, Violation};
use crate::schema::{Context, Failure, Registry, located};
use crate::value::Json;

/// The data of the vectors, from the repository root.
pub const CONFORMANCE: &str = "conformance";
/// The contract schemas, from the repository root.
pub const CONTRACT_SCHEMAS: &str = "crates/equipage-contract/schemas";

pub const VECTOR_SCHEMA: &str = "urn:equipage:conformance:vector:1";
pub const SCALAR_SCHEMA: &str = "urn:equipage:conformance:scalar-table:1";
pub const BINDINGS_SCHEMA: &str = "urn:equipage:conformance:bindings:1";
pub const REDUCTIONS_SCHEMA: &str = "urn:equipage:conformance:reductions:1";
pub const BUILD_SCHEMA: &str = "urn:equipage:conformance:build:1";
pub const BUILD_FILE: &str = "build.json";
pub const INDEX_SCHEMA: &str = "urn:equipage:conformance:index:1";

/// The one operation whose input holds an argument list, and the member
/// that holds it (lint rule 9).
pub const CLI_SURFACE: &str = "cli.surface";
pub const ARGUMENTS: &str = "arguments";

/// The three bindings of section 3, rule 5.
pub const BINDINGS: [&str; 3] = ["in-process", "binary", "core-test"];

/// The keywords that judge a row of kind `value`: its range, its length or
/// its enumeration.
pub const VALUE_KEYWORDS: [&str; 6] = [
    "minimum",
    "maximum",
    "minLength",
    "maxLength",
    "enum",
    "const",
];

/// What the lint judged, for its last line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    pub indexed: usize,
    pub schemas: usize,
    pub vectors: usize,
    /// Each blocked vector: its path, its identifier and the decision it
    /// waits for.
    pub blocked: Vec<(String, String, String)>,
    pub scalar_tables: usize,
    pub rows_judged: usize,
    pub rows_without_oracle: usize,
    /// Container vectors whose fixture is of their class: the reject
    /// fixture of the free-shape recipe they assemble, or the accept
    /// fixture of the template of their standard recipe.
    pub fixtures_classed: usize,
    /// What lint rule 8 and the recipe share of rule 7 judged.
    pub recipes: crate::recipes::Judged,
    /// Byte inputs of the vectors assembled and compared, digest and length.
    pub assemblies: usize,
    /// What lint rules 6 and 12 judged.
    pub registries: crate::registries::Judged,
    /// Twin pairs compared by lint rule 4.
    pub twins_compared: usize,
    /// The signatures kept over a changed input that clean twin pairs
    /// declare, which lint rule 8 reads for the key duty of section 4,
    /// rule 9 (a).
    pub kept: Vec<crate::recipes::KeptSignature>,
    /// Entries of the mutation shards read by lint rule 5.
    pub mutation_entries: usize,
    /// Derived values assembled, hashed and compared by lint rule 8.
    pub derived_recomputed: usize,
    /// Values an answer derives compared with the generation it read, and
    /// the roots it holds with the one of its build (lint rule 8).
    pub answer_values: usize,
    /// What lint rules 10 and 11 (b) judged.
    pub coverage: crate::coverage::Judged,
}

/// The findings and the summary of one run.
#[derive(Debug, Clone, Default)]
pub struct Outcome {
    pub violations: Vec<Violation>,
    pub summary: Summary,
}

/// Where the lint reads: the repository root.
pub struct Repo {
    pub root: PathBuf,
}

impl Repo {
    fn conformance(&self) -> PathBuf {
        self.root.join(CONFORMANCE)
    }
}

/// Shown path of a file of `conformance/`.
pub(crate) fn shown(relative: &str) -> String {
    format!("{CONFORMANCE}/{relative}")
}

/// Computes the index the roots give: its text and the findings about the
/// files outside the roots, which it does not hold.
pub fn index_text(
    repo: &Repo,
    digester: &mut dyn Digester,
) -> Result<(String, Vec<Violation>), String> {
    let dir = repo.conformance();
    if !dir.is_dir() {
        return Err(format!(
            "{CONFORMANCE}/ is not a directory of {}",
            repo.root.display()
        ));
    }
    let (found, violations) = index::walk(&dir, CONFORMANCE)?;
    let entries = index::entries(&dir, &found, digester)?;
    Ok((index::text(&entries), violations))
}

/// Runs lint rules 1, 2, 3, 6, 9, 10, 11 and 12, and the relational
/// rules, over the repository.
pub fn check(repo: &Repo, digester: &mut dyn Digester) -> Result<Outcome, String> {
    let dir = repo.conformance();
    if !dir.is_dir() {
        return Err(format!(
            "{CONFORMANCE}/ is not a directory of {}",
            repo.root.display()
        ));
    }
    let mut out = Outcome::default();
    let (found, walk_violations) = index::walk(&dir, CONFORMANCE)?;
    out.violations.extend(walk_violations);
    let measured = index::entries(&dir, &found, digester)?;
    out.summary.indexed = measured.len();
    let in_roots: BTreeSet<String> = found.iter().map(|file| file.path.clone()).collect();

    // The schemas: those of the format, then those of the contracts.
    let mut documents = Vec::new();
    for file in &found {
        if file.path.starts_with("format/")
            && file.path.ends_with(".schema.json")
            && let Some(document) = read(
                &dir.join(&file.path),
                &shown(&file.path),
                Role::Schema,
                &mut out,
            )
        {
            documents.push((shown(&file.path), document));
        }
    }
    for path in contract_schemas(&repo.root.join(CONTRACT_SCHEMAS))? {
        let relative = path
            .strip_prefix(&repo.root)
            .map_err(|_| format!("{} lies outside the repository", path.display()))?
            .to_string_lossy()
            .into_owned();
        if let Some(document) = read(&path, &relative, Role::Schema, &mut out) {
            documents.push((relative, document));
        }
    }
    let (registry, profile) = Registry::load(documents);
    out.violations.extend(profile);
    out.summary.schemas = registry.len();

    // The files of the format.
    let index_document = format_file(&dir, INDEX_FILE, INDEX_SCHEMA, &registry, &mut out, true);
    if let Some(document) = &index_document {
        let (listed, unreadable) = index::listed_entries(document, CONFORMANCE);
        out.violations.extend(unreadable);
        out.violations
            .extend(index::compare(&listed, &measured, CONFORMANCE));
    }
    let bindings_document = format_file(
        &dir,
        "format/bindings.json",
        BINDINGS_SCHEMA,
        &registry,
        &mut out,
        true,
    );
    let bindings = bindings_document.as_ref().map(cells).unwrap_or_default();
    if let Some(document) = &bindings_document {
        matrix_rules(document, &mut out);
    }
    let reductions = format_file(
        &dir,
        "reductions.json",
        REDUCTIONS_SCHEMA,
        &registry,
        &mut out,
        true,
    );
    let builds = build_entries(&dir, &registry, digester, &mut out)?;
    let library = crate::recipes::load(&dir, &in_roots, &registry, &mut out.violations);

    // The vectors.
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    let mut read_vectors = Vec::new();
    let mut complete = true;
    let judged = Judged {
        registry: &registry,
        dir: &dir,
        in_roots: &in_roots,
        bindings: &bindings,
        builds: builds.as_ref(),
        library: &library,
    };
    for file in &found {
        if !file.path.starts_with("vectors/") {
            continue;
        }
        let path = shown(&file.path);
        if !file.path.ends_with(".json") {
            out.violations.push(Violation::new(
                &path,
                RULE_FORMAT,
                "a file under vectors/ that is not a vector: a vector is a .json file",
            ));
            continue;
        }
        let Some(vector) = read(&dir.join(&file.path), &path, Role::Vector, &mut out) else {
            complete = false;
            continue;
        };
        out.summary.vectors += 1;
        let before = out.violations.len();
        if let Some(id) = vector.get("id").and_then(Json::as_str)
            && let Some(other) = ids.insert(id.to_string(), path.clone())
        {
            out.violations.push(Violation::new(
                &path,
                RULE_FORMAT,
                format!("the identifier `{id}` is also the identifier of {other}"),
            ));
        }
        let format_clean = judged.vector(&path, &vector, &mut out);
        let clean = out.violations.len() == before;
        read_vectors.push(relational::ReadVector {
            path,
            vector,
            format_clean,
            clean,
        });
    }
    judged.order_seeds(&mut read_vectors, &mut out);
    let inputs = relational::Inputs {
        dir: &dir,
        in_roots: &in_roots,
        registry: &registry,
        complete,
        library: &library,
        builds: builds.as_ref(),
    };
    relational::check(&inputs, &read_vectors, digester, &mut out)?;
    crate::answers::check(&inputs, &read_vectors, digester, &mut out)?;
    let mut by_id = BTreeMap::new();
    let mut assembling = Vec::new();
    for read in &read_vectors {
        let id = read.vector.get("id").and_then(Json::as_str).unwrap_or("");
        let names = |places: Vec<(String, String)>| {
            places.into_iter().map(|(_, name)| name).collect::<Vec<_>>()
        };
        let field = |name: &str| {
            read.vector
                .get(name)
                .and_then(Json::as_str)
                .map(str::to_string)
        };
        by_id.insert(
            id.to_string(),
            crate::recipes::VectorRecipes {
                kind: field("kind").unwrap_or_default(),
                assembled: names(crate::recipes::assemblies(&registry, &read.vector)),
                inputs: names(crate::recipes::assembled_inputs(&registry, &read.vector)),
                sibling: field("permutation_of"),
            },
        );
        if read.format_clean {
            assembling.push((read.path.clone(), read.vector.clone()));
        }
    }
    let signers = crate::recipes::signers(&dir);
    out.summary.recipes = crate::recipes::check(
        &library,
        &crate::recipes::Inputs {
            dir: &dir,
            registry: &registry,
            signers: signers.as_ref(),
            vectors: &by_id,
        },
        digester,
        &mut out,
    )?;
    out.summary.assemblies = crate::recipes::vector_assemblies(
        &library,
        &registry,
        &dir,
        &assembling,
        digester,
        &mut out,
    )?;

    // The scalar tables.
    for file in &found {
        if !file.path.starts_with("scalars/") {
            continue;
        }
        let path = shown(&file.path);
        let Some(grammar) = file
            .path
            .strip_prefix("scalars/")
            .and_then(|name| name.strip_suffix(".json"))
            .filter(|name| !name.contains('/'))
        else {
            out.violations.push(Violation::new(
                &path,
                RULE_FORMAT,
                "a file under scalars/ that is not scalars/<grammar>.json",
            ));
            continue;
        };
        let Some(table) = read(&dir.join(&file.path), &path, Role::Vector, &mut out) else {
            continue;
        };
        out.summary.scalar_tables += 1;
        scalar_table(&registry, &path, grammar, &table, &mut out);
    }

    out.summary.registries = crate::registries::check(&repo.root, &found, &registry, &mut out);
    let coverage = crate::coverage::Inputs {
        root: &repo.root,
        registry: &registry,
        vectors: &read_vectors,
        cells: &bindings,
        reductions: reductions.as_ref(),
    };
    out.summary.coverage = crate::coverage::check(&coverage, digester, &mut out)?;

    out.violations.sort();
    out.violations.dedup();
    Ok(out)
}

const INDEX_FILE: &str = index::INDEX;

/// Reads a clear file; a refusal is a finding of lint rule 1.
pub(crate) fn read(full: &Path, shown: &str, role: Role, out: &mut Outcome) -> Option<Json> {
    match reader::read_file(full, role) {
        Ok(value) => Some(value),
        Err(error) => {
            out.violations
                .push(Violation::new(shown, RULE_FORMAT, error));
            None
        }
    }
}

/// The schema files under the contract crate's `schemas/`, sorted; none
/// when the directory does not exist yet.
pub(crate) fn contract_schemas(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    if !dir.exists() {
        return Ok(found);
    }
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        let entries = std::fs::read_dir(&current)
            .map_err(|error| format!("cannot list {}: {error}", current.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("cannot list {}: {error}", current.display()))?;
            let kind = entry.file_type().map_err(|error| error.to_string())?;
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if path.to_string_lossy().ends_with(".schema.json") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Reads a file of the format and validates it against its schema; a file
/// that is missing is a finding when `required`.
pub(crate) fn format_file(
    dir: &Path,
    relative: &str,
    schema: &str,
    registry: &Registry,
    out: &mut Outcome,
    required: bool,
) -> Option<Json> {
    let path = shown(relative);
    let full = dir.join(relative);
    if !full.is_file() {
        if required {
            out.violations
                .push(Violation::new(&path, RULE_FORMAT, "the file is missing"));
        }
        return None;
    }
    let document = read(&full, &path, Role::Registry, out)?;
    validate_into(
        registry,
        schema,
        &document,
        Context::default(),
        &path,
        RULE_FORMAT,
        "",
        out,
    );
    Some(document)
}

/// Validates and reports each failure under `rule`, located under
/// `prefix`. A schema that cannot be used is a finding too: nothing it
/// should judge passes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn validate_into(
    registry: &Registry,
    schema: &str,
    instance: &Json,
    context: Context<'_>,
    path: &str,
    rule: &'static str,
    prefix: &str,
    out: &mut Outcome,
) -> bool {
    match registry.validate(schema, instance, context) {
        Ok(failures) => {
            let clean = failures.is_empty();
            for failure in failures {
                out.violations
                    .push(Violation::new(path, rule, failure_text(prefix, &failure)));
            }
            clean
        }
        Err(error) => {
            out.violations.push(Violation::new(
                path,
                rule,
                format!("cannot be judged against `{schema}`: {error}"),
            ));
            false
        }
    }
}

fn failure_text(prefix: &str, failure: &Failure) -> String {
    located(
        &format!("{prefix}{}", failure.at),
        &format!("`{}`: {}", failure.keyword, failure.detail),
    )
}

/// The cells of `bindings.json`: per operation, each binding with its cell.
fn cells(document: &Json) -> BTreeMap<String, Vec<(String, String)>> {
    let mut found = BTreeMap::new();
    for (operation, row) in document
        .get("cells")
        .and_then(Json::as_object)
        .unwrap_or(&[])
    {
        let row: Vec<(String, String)> = row
            .as_object()
            .unwrap_or(&[])
            .iter()
            .filter_map(|(binding, cell)| {
                cell.get("cell")
                    .and_then(Json::as_str)
                    .map(|state| (binding.clone(), state.to_string()))
            })
            .collect();
        found.insert(operation.clone(), row);
    }
    found
}

/// The entry names of `build.json`, or `None` when it does not exist. Its
/// entries' members are fixed by the ticket that commits the first root;
/// the lint reads their names alone: an object `entries` of objects, under
/// `build_format: 1`.
/// `build.json`, when it exists: against its schema; each root is a
/// payload of kind `test` whose SHA-384 is the declared fingerprint.
fn build_entries(
    dir: &Path,
    registry: &Registry,
    digester: &mut dyn Digester,
    out: &mut Outcome,
) -> Result<Option<BTreeMap<String, BuildEntry>>, String> {
    let Some(document) = format_file(dir, BUILD_FILE, BUILD_SCHEMA, registry, out, false) else {
        return Ok(None);
    };
    let path = shown(BUILD_FILE);
    let mut names = BTreeMap::new();
    let mut roots = Vec::new();
    for (name, entry) in document
        .get("entries")
        .and_then(Json::as_object)
        .unwrap_or_default()
    {
        let text = |member: &str| {
            entry
                .get(member)
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_string()
        };
        names.insert(
            name.clone(),
            BuildEntry {
                fingerprint: text("fingerprint"),
                snapshot_not_before: text("snapshot_not_before"),
            },
        );
        let root = entry.get("root").and_then(Json::as_str).unwrap_or("");
        let full = dir.join(root);
        if !root.starts_with("payloads/") || !full.is_file() {
            out.violations.push(Violation::new(
                &path,
                RULE_ASSEMBLY,
                format!("/entries/{name}/root: `{root}` is no root payload under payloads/"),
            ));
            continue;
        }
        let Some(payload) = read(&full, &shown(root), Role::Payload, out) else {
            continue;
        };
        for failure in crate::recipes::root_failures(registry, &payload) {
            out.violations.push(Violation::new(
                &path,
                RULE_ASSEMBLY,
                format!(
                    "/entries/{name}/root: `{root}` is no root document of its schema: {failure}"
                ),
            ));
        }
        if payload.get("kind").and_then(Json::as_str) != Some("test") {
            out.violations.push(Violation::new(
                &path,
                RULE_ASSEMBLY,
                format!("/entries/{name}/root: `{root}` does not say `kind: test`: every root a run pins is a test root (record 0002, rule 9.3)"),
            ));
        }
        let declared = entry
            .get("fingerprint")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        roots.push((name.clone(), root.to_string(), declared));
    }
    let paths: Vec<String> = roots.iter().map(|(_, root, _)| root.clone()).collect();
    let digests = if paths.is_empty() {
        Vec::new()
    } else {
        digester.sha384(dir, &paths)?
    };
    for ((name, root, declared), digest) in roots.iter().zip(digests) {
        if &digest != declared {
            out.violations.push(Violation::new(
                &path,
                RULE_ASSEMBLY,
                format!("/entries/{name}/fingerprint: `{declared}` is not the SHA-384 `{digest}` of `{root}` (record 0002, rule 3.1)"),
            ));
        }
    }
    Ok(Some(names))
}

/// What an entry of `build.json` pins, as a run's test binary announces
/// it in its version document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildEntry {
    pub fingerprint: String,
    pub snapshot_not_before: String,
}

/// The role a clear file is read in, from where it lies; `None` for a
/// tree that holds no clear file (`segments/`, `corpora/`) or a file that
/// is no JSON.
pub fn clear_role(relative: &str) -> Option<Role> {
    if !relative.ends_with(".json") {
        return None;
    }
    let role = match relative.split('/').next()? {
        "payloads" => Role::Payload,
        "recipes" => Role::Recipe,
        "hosts" => Role::HostTable,
        "keys" if relative == crate::crypto::MANIFEST => Role::Registry,
        "keys" => Role::Triple,
        "vectors" | "scalars" => Role::Vector,
        "format" if relative.starts_with("format/fixtures/") => Role::FormatFixture,
        "format" if relative.ends_with(".schema.json") => Role::Schema,
        "format" | "mutations" | "build.json" | "reductions.json" => Role::Registry,
        _ => return None,
    };
    Some(role)
}

/// What every vector is judged with.
struct Judged<'a> {
    registry: &'a Registry,
    dir: &'a Path,
    in_roots: &'a BTreeSet<String>,
    bindings: &'a BTreeMap<String, Vec<(String, String)>>,
    builds: Option<&'a BTreeMap<String, BuildEntry>>,
    library: &'a crate::recipes::Library,
}

/// The input and expect schemas of an operation, by path.
fn operation_schema(operation: &str, part: &str) -> String {
    shown(&format!("format/operations/{operation}/{part}.schema.json"))
}

impl Judged<'_> {
    /// Judges one vector; whether it validates against the vector format.
    fn vector(&self, path: &str, vector: &Json, out: &mut Outcome) -> bool {
        // Lint rule 1: the vector format.
        let format_clean = validate_into(
            self.registry,
            VECTOR_SCHEMA,
            vector,
            Context::default(),
            path,
            RULE_FORMAT,
            "",
            out,
        );
        if !format_clean {
            return false;
        }
        let places = byte_inputs(self.registry, vector);
        byte_forms(vector, &places, path, out);
        crate::trees::tree_rules(self.library, self.dir, vector, path, out);
        crate::trees::carry_rules(vector, path, out);
        let provisional = vector.get("provisional").and_then(Json::as_str);
        let contested = RefCell::new(Vec::new());
        let context = Context {
            provisional,
            contested: Some(&contested),
            unset_skips: None,
            marks: None,
        };
        let parts = parts(vector);
        let mut schemas_found = true;
        for (prefix, operation, input, expect) in &parts {
            for (part, value, part_context) in [
                ("input", *input, Context::default()),
                ("expect", *expect, context),
            ] {
                let schema_path = operation_schema(operation, part);
                match self.registry.id_at(&schema_path) {
                    Some(id) => {
                        validate_into(
                            self.registry,
                            id,
                            value,
                            part_context,
                            path,
                            RULE_FORMAT,
                            &format!("{prefix}/{part}"),
                            out,
                        );
                    }
                    None => {
                        schemas_found = false;
                        out.violations.push(Violation::new(
                            path,
                            RULE_FORMAT,
                            format!("{prefix}/{part}: the operation `{operation}` has no {part} schema `{schema_path}`: no vector of it is judged before the ticket that writes its schema lands"),
                        ));
                    }
                }
            }
        }
        // An operation whose answer depends on the form of its input pairs
        // them in `pair.schema.json`, judged over `{ input, expect }`.
        for (prefix, operation, input, expect) in &parts {
            if let Some(id) = self.registry.id_at(&operation_schema(operation, "pair")) {
                let pair = Json::Object(vec![
                    ("input".to_string(), (*input).clone()),
                    ("expect".to_string(), (*expect).clone()),
                ]);
                validate_into(
                    self.registry,
                    id,
                    &pair,
                    Context {
                        provisional,
                        ..Context::default()
                    },
                    path,
                    RULE_FORMAT,
                    prefix,
                    out,
                );
            }
        }
        self.oracle(path, vector, &places, out);
        self.consistency(path, vector, &places, out);
        if schemas_found {
            provisional_rule(path, vector, &contested.into_inner(), out);
        }
        true
    }

    /// Lint rule 3 over one vector.
    fn oracle(&self, path: &str, vector: &Json, places: &[String], out: &mut Outcome) {
        let layer = vector.get("layer").and_then(Json::as_str).unwrap_or("");
        let kind = vector.get("kind").and_then(Json::as_str).unwrap_or("");
        let fixture = vector.get("fixture").and_then(Json::as_str);
        match (layer, fixture) {
            ("container", Some(fixture)) => {
                if !fixture.starts_with("format/fixtures/") || !self.in_roots.contains(fixture) {
                    out.violations.push(Violation::new(path, RULE_ORACLE, format!("/fixture: `{fixture}` is no file under format/fixtures/ the index holds")));
                } else {
                    // Its class: the fixture of the recipe it assembles.
                    // An expected tree is an output: the inputs alone class it.
                    let classes: Vec<String> =
                        crate::recipes::assembled_inputs(self.registry, vector)
                            .into_iter()
                            .filter_map(|(_, name)| self.library.recipes.get(&name))
                            .filter_map(|recipe| match recipe.fixture() {
                                Some(reject) => Some(reject.to_string()),
                                None => self
                                    .library
                                    .templates
                                    .get(recipe.template())
                                    .map(|template| template.fixture.clone()),
                            })
                            .collect();
                    if classes.iter().any(|class| class == fixture) {
                        out.summary.fixtures_classed += 1;
                    } else {
                        out.violations.push(Violation::new(
                            path,
                            RULE_ORACLE,
                            format!("/fixture: `{fixture}` is not of the vector's class: the reject fixture of the free-shape recipe it assembles, or the accept fixture of its standard recipe's template ({})", if classes.is_empty() { "it assembles no recipe as an input".to_string() } else { classes.join(", ") }),
                        ));
                    }
                }
            }
            ("container", None) => out.violations.push(Violation::new(
                path,
                RULE_ORACLE,
                "a container vector names the fixture of its class under format/fixtures/",
            )),
            (_, Some(_)) => out.violations.push(Violation::new(
                path,
                RULE_ORACLE,
                "/fixture: only a container vector names a fixture",
            )),
            (_, None) => {}
        }
        // A clear file a byte input `file` carries, or that a record
        // carried as `b64u` or `repeat` names, is judged whatever the
        // layer, the `bytes` layer included: a positive's validates, a
        // negative's fails at its declared place alone.
        let carried: BTreeSet<String> = file_inputs(vector, places)
            .into_iter()
            .map(|(_, file)| file)
            .chain(
                self.carried_records(vector, places)
                    .into_iter()
                    .flat_map(|record| record.named),
            )
            .collect();
        if layer == "bytes" && carried.is_empty() {
            return;
        }
        let negative = matches!(kind, "negative" | "order");
        let clear = vector.get("clear").and_then(Json::as_array).unwrap_or(&[]);
        let schema_negative = layer == "schema" && matches!(kind, "negative" | "order");
        if layer == "schema" && matches!(kind, "positive" | "limit") && clear.is_empty() {
            out.violations.push(Violation::new(
                path,
                RULE_ORACLE,
                format!("a schema {kind} names the clear file that validates (`clear`): nothing would be judged"),
            ));
        }
        if schema_negative && !clear.iter().any(|entry| entry.get("fails_at").is_some()) {
            out.violations.push(Violation::new(path, RULE_ORACLE, "a schema negative declares the clear file it fails and the place it fails at (`clear`, `fails_at`)"));
        }
        let declared = clear
            .iter()
            .filter(|entry| entry.get("fails_at").is_some())
            .count();
        if schema_negative && declared > 1 {
            out.violations.push(Violation::new(
                path,
                RULE_ORACLE,
                format!("a schema negative declares one failing file, not {declared}"),
            ));
        }
        let of_two_faults = order_seed_files(vector);
        for (position, entry) in clear.iter().enumerate() {
            let at = format!("/clear/{position}");
            let (Some(file), Some(schema)) = (
                entry.get("file").and_then(Json::as_str),
                entry.get("schema").and_then(Json::as_str),
            ) else {
                continue;
            };
            let by_carrier = carried.contains(file);
            if layer == "bytes" && !by_carrier {
                continue;
            }
            let may_fail = if by_carrier {
                negative
            } else {
                schema_negative
            };
            let fails_at = entry.get("fails_at").and_then(Json::as_str);
            if fails_at.is_some() && !may_fail {
                out.violations.push(Violation::new(
                    path,
                    RULE_ORACLE,
                    if by_carrier {
                        format!("{at}: `fails_at` is declared, for a file a byte input carries, by a negative only")
                    } else {
                        format!("{at}: `fails_at` is declared by a schema negative only")
                    },
                ));
            }
            if !self.in_roots.contains(file) {
                out.violations.push(Violation::new(
                    path,
                    RULE_ORACLE,
                    format!("{at}: `{file}` is no file the index holds"),
                ));
                continue;
            }
            let Some(role) = clear_role(file) else {
                out.violations.push(Violation::new(path, RULE_ORACLE, format!("{at}: `{file}` is no clear file: a schema judges a clear JSON file the repository authors")));
                continue;
            };
            let Some(document) = read(&self.dir.join(file), &shown(file), role, out) else {
                continue;
            };
            let failures = match self
                .registry
                .validate(schema, &document, Context::default())
            {
                Ok(failures) => failures,
                Err(error) => {
                    out.violations.push(Violation::new(
                        path,
                        RULE_ORACLE,
                        format!("{at}: `{file}` cannot be judged against `{schema}`: {error}"),
                    ));
                    continue;
                }
            };
            match fails_at {
                Some(place) if may_fail => {
                    if failures.is_empty() {
                        out.violations.push(Violation::new(path, RULE_ORACLE, format!("{at}: `{file}` validates against `{schema}`: a schema negative fails at its declared place `{place}`")));
                    }
                    // The seed of an order vector fails at the place of each
                    // twin, which [`Judged::order_seeds`] compares once every
                    // vector is read.
                    for failure in failures.iter().filter(|failure| {
                        failure.at != place && !of_two_faults.iter().any(|(_, seed)| seed == file)
                    }) {
                        out.violations.push(Violation::new(
                            path,
                            RULE_ORACLE,
                            format!("{at}: `{file}` fails elsewhere than its declared place `{place}`: {}", failure_text("", failure)),
                        ));
                    }
                }
                _ => {
                    for failure in failures {
                        out.violations.push(Violation::new(
                            path,
                            RULE_ORACLE,
                            format!("{at}: `{file}` fails `{schema}`, and a {kind} vector of the layer {layer} names only clear files that validate: {}", failure_text("", &failure)),
                        ));
                    }
                }
            }
        }
    }

    /// Lint rule 3 over the seeds of an order vector (record 0007, section 3,
    /// rule 2, row `twin`): the file fails its schema at exactly the places its
    /// twins declare for the seed of the same entry, and `fails_at` names one
    /// of them. A twin that is missing is named by lint rule 4.
    fn order_seeds(&self, vectors: &mut [relational::ReadVector], out: &mut Outcome) {
        let mut red = Vec::new();
        for (position, read) in vectors.iter().enumerate() {
            let clear = |vector: &Json, file: &str| -> Option<(Option<String>, String)> {
                let entry = vector
                    .get("clear")
                    .and_then(Json::as_array)?
                    .iter()
                    .find(|entry| entry.get("file").and_then(Json::as_str) == Some(file))?;
                Some((
                    entry
                        .get("fails_at")
                        .and_then(Json::as_str)
                        .map(str::to_string),
                    entry.get("schema").and_then(Json::as_str)?.to_string(),
                ))
            };
            for (at, file) in order_seed_files(&read.vector) {
                let twins: Vec<&Json> = read
                    .vector
                    .get("twin")
                    .and_then(Json::as_array)
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(|twin| twin.get("of").and_then(Json::as_str))
                    .filter_map(|of| {
                        vectors
                            .iter()
                            .map(|other| &other.vector)
                            .find(|other| other.get("id").and_then(Json::as_str) == Some(of))
                    })
                    .collect();
                let Some((fails_at, schema)) = clear(&read.vector, &file) else {
                    // Lint rule 9 names a file no entry of `clear` judges.
                    continue;
                };
                if twins.len() != 2 {
                    continue;
                }
                let declared: BTreeSet<String> = twins
                    .iter()
                    .filter_map(|twin| {
                        let seed = twin.pointer(&at)?.get("file")?.as_str()?;
                        clear(twin, seed)?.0
                    })
                    .collect();
                let Some(failing) = reader::read_file(&self.dir.join(&file), Role::Payload)
                    .ok()
                    .and_then(|document| {
                        self.registry
                            .validate(&schema, &document, Context::default())
                            .ok()
                    })
                    .map(|failures| {
                        failures
                            .into_iter()
                            .map(|failure| failure.at)
                            .collect::<BTreeSet<String>>()
                    })
                else {
                    // Named as the vector was read.
                    continue;
                };
                let shown = |places: &BTreeSet<String>| {
                    if places.is_empty() {
                        "nowhere".to_string()
                    } else {
                        let places: Vec<String> =
                            places.iter().map(|place| format!("`{place}`")).collect();
                        format!("at {}", places.join(", "))
                    }
                };
                if failing != declared {
                    red.push((
                        position,
                        format!(
                            "{at}: the seed `{file}` fails its schema {}, and its twins declare that theirs fail {}: the seed of an order vector holds the fault of each twin and no other",
                            shown(&failing),
                            shown(&declared)
                        ),
                    ));
                } else if fails_at.is_some_and(|place| !declared.contains(&place)) {
                    red.push((
                        position,
                        format!(
                            "{at}: the seed `{file}` fails its schema {}, and its `fails_at` names another place",
                            shown(&failing)
                        ),
                    ));
                }
            }
        }
        for (position, detail) in red {
            let read = &mut vectors[position];
            read.clean = false;
            out.violations
                .push(Violation::new(&read.path, RULE_ORACLE, detail));
        }
    }

    /// Lint rule 9 over one vector.
    fn consistency(&self, path: &str, vector: &Json, places: &[String], out: &mut Outcome) {
        self.admitted_entries(path, vector, out);
        let mut add = |detail: String| {
            out.violations
                .push(Violation::new(path, RULE_CONSISTENCY, detail))
        };
        let has = |name: &str| vector.get(name).is_some();
        let single = has("input") && has("expect") && !has("steps");
        let sequence = has("steps") && !has("input") && !has("expect");
        if !single && !sequence {
            add("a vector holds `input` and `expect`, or `steps`, and not both".to_string());
        }
        let steps = vector.get("steps").and_then(Json::as_array).unwrap_or(&[]);
        let mut timed = Vec::new();
        if vector
            .get("input")
            .and_then(|input| input.get("time"))
            .is_some()
        {
            timed.push("/input/time".to_string());
        }
        for (position, step) in steps.iter().enumerate() {
            if step
                .get("input")
                .and_then(|input| input.get("time"))
                .is_some()
            {
                timed.push(format!("/steps/{position}/input/time"));
            }
        }
        let requires_time = vector
            .get("requires")
            .and_then(Json::as_array)
            .is_some_and(|items| items.iter().any(|item| item.as_str() == Some("time")));
        match (timed.is_empty(), requires_time) {
            (false, false) => add(format!(
                "{} holds a time: the vector requires `time`",
                timed.join(", ")
            )),
            (true, true) => add("the vector requires `time` and no input holds one".to_string()),
            _ => {}
        }
        if let Some(build) = vector.get("build").and_then(Json::as_str) {
            match self.builds {
                Some(names) if names.contains_key(build) => {}
                Some(_) => add(format!("/build: `{build}` is no entry of build.json")),
                None => add(format!(
                    "/build: `{build}` names an entry of build.json, which does not exist"
                )),
            }
        }
        if let Some(at) = vector
            .get("bound")
            .and_then(|bound| bound.get("at"))
            .and_then(Json::as_str)
        {
            // A bound measures an input, the vector's or a step's, or the
            // generation file of the starting tree that a `padding` brings to
            // its size: an expectation is compared, never built, and a step's
            // other members are no input.
            let inside = at.starts_with("/input/")
                || crate::relational::is_step_input(at)
                || crate::trees::is_padded(vector, at);
            if !inside || vector.pointer(at).is_none() {
                add(format!(
                    "/bound/at: `{at}` is no place of the input of the vector or of a step, and no padded generation file of the starting tree"
                ));
            }
        }
        let clear: Vec<(&str, &str)> = vector
            .get("clear")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(|entry| {
                Some((
                    entry.get("file").and_then(Json::as_str)?,
                    entry.get("schema").and_then(Json::as_str)?,
                ))
            })
            .collect();
        for (at, file) in file_inputs(vector, places) {
            let schemas: Vec<&str> = clear
                .iter()
                .filter(|(named, _)| *named == file)
                .map(|(_, schema)| *schema)
                .collect();
            if !file.starts_with("payloads/") {
                add(format!(
                    "{at}/file: `{file}` is no output of the core under payloads/"
                ));
            } else if !self.in_roots.contains(&file) {
                add(format!("{at}/file: `{file}` is no file the index holds"));
            } else if schemas.is_empty() {
                add(format!(
                    "{at}/file: `{file}` is named in no entry of `clear`, with the schema that judges it"
                ));
            }
            // A carried file is accepted only in a role pinned to its exact
            // contract schema: the role names the document, and the document
            // its schema. A role with no pinned schema is refused until the
            // ticket that writes its vectors pins one. The pinned schema
            // must itself judge an object at its root, so that a pinned
            // schema rewritten into one of definitions only is refused too.
            // The role of a file in a tree is its key's: a seed at a
            // generation or orphan key is a generation file, and a file at
            // any other key is red by lint rule 1 ([`crate::trees`]).
            let tree_key = crate::trees::content_key(vector, &at);
            if let Some((_, _, kind)) = &tree_key
                && *kind == crate::trees::KeyKind::Other
            {
                continue;
            }
            let role = if tree_key.is_some() {
                "generation"
            } else {
                at.rsplit('/').next().unwrap_or("")
            };
            let pinned = if tree_key.is_some() {
                Some(crate::trees::GENERATION_FILE_SCHEMA)
            } else {
                CARRIER_SCHEMAS
                    .iter()
                    .find(|(member, _)| *member == role)
                    .map(|(_, schema)| *schema)
            };
            let Some(pinned) = pinned else {
                add(format!(
                    "{at}/file: `{file}` stands at `{role}`, a role with no pinned schema in `CARRIER_SCHEMAS`: a carried file is accepted only where the contract schema of its document is pinned"
                ));
                continue;
            };
            for schema in schemas {
                if schema != pinned {
                    add(format!(
                        "{at}/file: `{file}` is the `{role}` a tool hands back, which `clear` names with `{schema}`: it is judged by `{pinned}`"
                    ));
                }
            }
            if !self
                .registry
                .document(pinned)
                .is_some_and(judges_at_its_root)
            {
                add(format!(
                    "{at}/file: `{pinned}`, the pinned schema of `{role}`, judges no object at its root: a carried file is judged by a schema that does"
                ));
            }
        }
        // A record a carrier role holds as `b64u` or `repeat` is judged by
        // no schema unless its bytes are those of a file `clear` names
        // with the role's pinned schema, the JSON whitespace around each
        // set aside ([`Judged::carried_records`]); any other bytes are no
        // record and need no schema.
        for record in self.carried_records(vector, places) {
            if record.named.is_empty() {
                let CarriedRecord {
                    at,
                    form,
                    role,
                    pinned,
                    ..
                } = record;
                add(format!(
                    "{at}/{form}: the bytes are one JSON object, a record at `{role}`, and no file `clear` names with `{pinned}` holds them, the JSON whitespace around each set aside: a record stands at `{role}` as the bytes of a file its schema judges"
                ));
            }
        }
        // The checks of the command surface, on each operation the vector
        // runs, the vector's own and each step's.
        for (where_, operation, input, expect) in parts(vector) {
            // An argument list is a vector of cli.surface alone: no other
            // operation receives a command line (record 0007, section 3,
            // rule 2, row `build`, `input.time`).
            if operation != CLI_SURFACE {
                if input.get(ARGUMENTS).is_some() {
                    add(format!(
                        "{where_}/input/{ARGUMENTS}: an argument list in a vector of `{operation}`: only `{CLI_SURFACE}` holds arguments"
                    ));
                }
                continue;
            }
            // Each descriptor the binary inherits is written once.
            let mut numbers = BTreeSet::new();
            for (position, descriptor) in input
                .get("descriptors")
                .and_then(Json::as_array)
                .unwrap_or(&[])
                .iter()
                .enumerate()
            {
                if let Some(fd) = descriptor.get("fd").and_then(Json::as_integer)
                    && !numbers.insert(fd)
                {
                    add(format!(
                        "{where_}/input/descriptors/{position}/fd: the descriptor {fd} is written twice: a number names one descriptor"
                    ));
                }
            }
            // A version document of the test binary announces the root and
            // the floor of the vector's build (answer C2): its expectation
            // holds exactly those of the entry of build.json the vector
            // names.
            if expect.get("outcome").and_then(Json::as_str) == Some("version")
                && let Some(build) = vector.get("build").and_then(Json::as_str)
                && let Some(entry) = self.builds.and_then(|entries| entries.get(build))
            {
                for (member, pinned) in [
                    ("root_fingerprint", &entry.fingerprint),
                    ("snapshot_not_before", &entry.snapshot_not_before),
                ] {
                    let held = expect.get(member).and_then(Json::as_str).unwrap_or("");
                    if held != pinned {
                        add(format!(
                            "{where_}/expect/{member}: `{held}`, where the entry `{build}` of build.json pins `{pinned}`: the test binary of a build announces that build's"
                        ));
                    }
                }
            }
        }
        let mut operations: Vec<&str> = vector
            .get("operation")
            .and_then(Json::as_str)
            .into_iter()
            .collect();
        operations.extend(
            steps
                .iter()
                .filter_map(|step| step.get("operation").and_then(Json::as_str)),
        );
        let mut seen = BTreeSet::new();
        for operation in operations {
            if !seen.insert(operation) {
                continue;
            }
            let row = self
                .bindings
                .get(operation)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            if !row.iter().any(|(_, cell)| cell == "must-run") {
                add(format!(
                    "the operation `{operation}` is assigned to no binding in bindings.json: no runner would run the vector"
                ));
            }
        }
    }
}

/// The definitions of a byte input in the vector format: any of the four
/// forms; the `b64u` form alone, which a primitive's key takes; the
/// assembled form alone, which a signed container takes; and the repeated
/// form alone. Every definition of the format that holds a byte form is
/// one of these or refers to one (`tests/schemas.rs` holds it).
pub const BYTES_DEFINITIONS: [&str; 5] = [
    "urn:equipage:conformance:vector:1#/$defs/bytes",
    "urn:equipage:conformance:vector:1#/$defs/tree_content",
    "urn:equipage:conformance:vector:1#/$defs/b64u",
    "urn:equipage:conformance:vector:1#/$defs/assembled",
    "urn:equipage:conformance:vector:1#/$defs/repeated",
];
/// The schema of the applied record a byte input `applied` carries.
pub const APPLIED_RECORD_SCHEMA: &str = "urn:equipage:contract:applied-record:1";
/// The roles where a byte input `file` is accepted, by the member that
/// holds it, each with the exact contract schema of the document it
/// carries: an applied record is judged by its own schema alone. A file
/// at any other place is refused (lint rule 9); the ticket that writes the
/// vectors of another output of the core adds its role here.
pub const CARRIER_SCHEMAS: [(&str, &str); 1] = [("applied", APPLIED_RECORD_SCHEMA)];

/// The seeds of the starting tree of an order vector, each with the place
/// of its content; none for a vector of another kind, whose seed holds one
/// fault.
fn order_seed_files(vector: &Json) -> Vec<(String, String)> {
    if vector.get("kind").and_then(Json::as_str) != Some("order") {
        return Vec::new();
    }
    crate::seeds::seeds(vector)
        .into_iter()
        .filter(|(at, _, _)| at.starts_with("/tree/"))
        .map(|(at, file, _)| (at, file))
        .collect()
}

/// Whether a schema document judges a carried document, an object, at
/// its root: a root `type: object` that states its `properties` and its
/// `additionalProperties`, or a root `oneOf` each branch of which is such
/// an object, the form of every contract schema of an output of the core.
/// A root of definitions alone, or of a keyword an object ignores
/// (`minLength`), judges nothing.
pub fn judges_at_its_root(document: &Json) -> bool {
    fn object(schema: &Json) -> bool {
        schema.get("type").and_then(Json::as_str) == Some("object")
            && schema.get("properties").is_some()
            && schema.get("additionalProperties").is_some()
    }
    object(document)
        || document
            .get("oneOf")
            .and_then(Json::as_array)
            .is_some_and(|branches| !branches.is_empty() && branches.iter().all(object))
}

/// A sequence's label does not run in addition to its steps.
pub(crate) fn operations(vector: &Json) -> Vec<(String, &Json)> {
    match vector.get("steps").and_then(Json::as_array) {
        Some(steps) => steps
            .iter()
            .enumerate()
            .map(|(i, step)| (crate::value::index("/steps", i), step))
            .collect(),
        None => vec![(String::new(), vector)],
    }
}

/// The operations a vector runs: where (empty, or `/steps/<n>`), the
/// operation, its input and its expectation.
pub fn parts(vector: &Json) -> Vec<(String, &str, &Json, &Json)> {
    operations(vector)
        .into_iter()
        .filter_map(|(prefix, op)| {
            Some((
                prefix,
                op.get("operation")?.as_str()?,
                op.get("input")?,
                op.get("expect")?,
            ))
        })
        .collect()
}

/// Every byte input of a vector, by its pointer, sorted: the places the
/// schemas give the definition of a byte input, the vector format for the
/// entries of the starting tree and each operation's input and expect
/// schemas for theirs, through the branches of `oneOf` that match. The one
/// place byte inputs are found: an object that merely holds `b64u`,
/// `assemble`, `file` or `repeat` elsewhere, such as a signer table
/// `verify/table` takes whole, is none.
pub fn byte_inputs(registry: &Registry, vector: &Json) -> Vec<String> {
    let provisional = vector.get("provisional").and_then(Json::as_str);
    let marked = |id: &str, value: &Json, prefix: &str, places: &mut Vec<String>| {
        let log = RefCell::new(Vec::new());
        let context = Context {
            provisional,
            marks: Some((&BYTES_DEFINITIONS, &log)),
            ..Context::default()
        };
        if registry.validate(id, value, context).is_ok() {
            places.extend(
                log.into_inner()
                    .into_iter()
                    .map(|at| format!("{prefix}{at}")),
            );
        }
    };
    let mut places = Vec::new();
    marked(VECTOR_SCHEMA, vector, "", &mut places);
    for (prefix, operation, input, expect) in parts(vector) {
        for (part, value) in [("input", input), ("expect", expect)] {
            if let Some(id) = registry.id_at(&operation_schema(operation, part)) {
                marked(id, value, &format!("{prefix}/{part}"), &mut places);
            }
        }
    }
    places.sort();
    places.dedup();
    places
}

/// Every byte input `file` of a vector, among its byte inputs `places`:
/// where, and the file it names.
pub fn file_inputs(vector: &Json, places: &[String]) -> Vec<(String, String)> {
    places
        .iter()
        .filter_map(|at| {
            let file = vector.pointer(at)?.get("file")?.as_str()?;
            Some((at.clone(), file.to_string()))
        })
        .collect()
}

/// The two operations of the class `primitive` (record 0007, section 3,
/// rule 4): run by the core's own test target only (answer A6).
pub const PRIMITIVE: [&str; 2] = ["verify/table", "verify/primitive"];

/// One cell of the fixed matrix: the cell, and the rule or answer that
/// empties a `not-assigned` one.
pub type FixedCell = (&'static str, Option<&'static str>);

/// The binding matrix record 0007, section 3, rule 6 fixes, as the
/// owner's answers C1 (every cell of a host operation), N1 (those of
/// `state/list`, #173) and A6 (the class `primitive`) fix it: per operation, the cells of `in-process`, `binary`
/// and `core-test`, each with the rule or answer that empties a
/// `not-assigned` cell. It changes only with an owner's amendment of that
/// rule, in the same change as `bindings.json`.
pub const MATRIX: [(&str, [FixedCell; 3]); 18] = [
    (
        "verify/bundle",
        [("must-run", None), ("must-run", None), ("must-run", None)],
    ),
    (
        "resolve",
        [("must-run", None), ("must-run", None), ("must-run", None)],
    ),
    (
        "endpoint.canonical",
        [
            ("must-run", None),
            ("not-assigned", Some("C1")),
            ("must-run", None),
        ],
    ),
    (
        "endpoint.equal",
        [
            ("must-run", None),
            ("not-assigned", Some("C1")),
            ("must-run", None),
        ],
    ),
    (
        "id.slug",
        [("must-run", None), ("must-run", None), ("must-run", None)],
    ),
    (
        "bind",
        [
            ("must-run", None),
            ("not-assigned", Some("C1")),
            ("must-run", None),
        ],
    ),
    (
        "admit",
        [("must-run", None), ("must-run", None), ("must-run", None)],
    ),
    (
        "consent.cover",
        [
            ("must-run", None),
            ("not-assigned", Some("C1")),
            ("must-run", None),
        ],
    ),
    (
        "state/apply",
        [
            ("must-run", None),
            ("must-run", None),
            ("not-assigned", Some("0001#2.1")),
        ],
    ),
    (
        "state/import",
        [
            ("must-run", None),
            ("must-run", None),
            ("not-assigned", Some("0001#2.1")),
        ],
    ),
    (
        "state/read",
        [
            ("must-run", None),
            ("must-run", None),
            ("not-assigned", Some("0001#2.1")),
        ],
    ),
    (
        "state/list",
        [
            ("must-run", None),
            ("must-run", None),
            ("not-assigned", Some("0001#2.1")),
        ],
    ),
    (
        "state/verdict",
        [("must-run", None), ("must-run", None), ("must-run", None)],
    ),
    (
        "state/continuity",
        [("must-run", None), ("must-run", None), ("must-run", None)],
    ),
    (
        "state/tree",
        [
            ("must-run", None),
            ("must-run", None),
            ("not-assigned", Some("0001#2.1")),
        ],
    ),
    (
        "cli.surface",
        [
            ("not-assigned", Some("C1")),
            ("must-run", None),
            ("not-assigned", Some("0001#3")),
        ],
    ),
    (
        "verify/table",
        [
            ("not-assigned", Some("A6")),
            ("not-assigned", Some("A6")),
            ("must-run", None),
        ],
    ),
    (
        "verify/primitive",
        [
            ("not-assigned", Some("A6")),
            ("not-assigned", Some("A6")),
            ("must-run", None),
        ],
    ),
];

/// The answer that fixes the cells of an operation: A6 for the class
/// `primitive`, N1 for `state/list` (#173), C1 for every other host
/// operation.
fn source_of(operation: &str) -> &'static str {
    if PRIMITIVE.contains(&operation) {
        "A6"
    } else if operation == "state/list" {
        "N1"
    } else {
        "C1"
    }
}

/// Lint rule 9 on the matrix itself, whatever the vectors: every cell of
/// `bindings.json` holds the cell, the `by` and the `source` [`MATRIX`]
/// gives it. One finding per cell that differs, an `open` one included.
fn matrix_rules(document: &Json, out: &mut Outcome) {
    let path = shown("format/bindings.json");
    let cells = document.get("cells");
    for (operation, expected) in MATRIX {
        for (binding, (cell, by)) in BINDINGS.iter().zip(expected) {
            let found = cells
                .and_then(|cells| cells.get(operation))
                .and_then(|row| row.get(binding));
            let read = |name: &str| found.and_then(|cell| cell.get(name)).and_then(Json::as_str);
            let source = source_of(operation);
            let (found_cell, found_by, found_source) = (read("cell"), read("by"), read("source"));
            if found_cell != Some(cell) || found_by != by || found_source != Some(source) {
                let shown_cell = |cell: Option<&str>, by: Option<&str>, source: Option<&str>| {
                    let mut text = format!("`{}`", cell.unwrap_or("nothing"));
                    if let Some(by) = by {
                        text.push_str(&format!(" by {by}"));
                    }
                    text.push_str(&format!(", source {}", source.unwrap_or("none")));
                    text
                };
                out.violations.push(Violation::new(
                    &path,
                    RULE_CONSISTENCY,
                    format!(
                        "/cells/{operation}/{binding}: {}, where record 0007, section 3, rule 6 fixes {}",
                        shown_cell(found_cell, found_by, found_source),
                        shown_cell(Some(cell), by, Some(source))
                    ),
                ));
            }
        }
    }
}

/// The four forms of a byte input (record 0007, section 3, rule 2, row
/// "Bytes", as the owner's answers on the plan of #51 and on #132 amend
/// it).
pub const BYTE_FORMS: [&str; 4] = ["b64u", "assemble", "file", "repeat"];

/// The most bytes a `repeat` expands to (record 0007, section 3, rule 2,
/// row "Bytes"): a runner allocates no more for one input.
pub const REPEAT_MAX_BYTES: i128 = 1_048_576;

/// The parts of a `repeat` that hold bytes, each canonical base64url.
const REPEAT_PARTS: [&str; 3] = ["head", "unit", "tail"];

/// The length a `repeat` expands to, from its parts, never by expanding
/// it: `None` when a part is not canonical base64url or the count is not
/// an integer.
pub fn repeat_len(repeat: &Json) -> Option<i128> {
    let part = |name: &str| -> Option<i128> {
        match repeat.get(name) {
            None => Some(0),
            Some(Json::String(text)) => base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(text)
                .ok()
                .map(|bytes| bytes.len() as i128),
            Some(_) => None,
        }
    };
    let count = match repeat.get("count") {
        Some(Json::Integer(count)) => i128::from(*count),
        _ => return None,
    };
    let unit = part("unit")?;
    part("head")?
        .checked_add(unit.checked_mul(count)?)?
        .checked_add(part("tail")?)
}

/// A record a carrier role holds as `b64u` or `repeat`: bytes that are
/// one JSON object at a role [`CARRIER_SCHEMAS`] pins.
struct CarriedRecord {
    /// The place of the byte input.
    at: String,
    /// `b64u` or `repeat`.
    form: &'static str,
    /// The member that names the role, `applied` today.
    role: String,
    /// The contract schema pinned to the role.
    pinned: &'static str,
    /// The files `clear` names with that schema whose bytes are the
    /// record's, the JSON whitespace around each set aside.
    named: Vec<String>,
}

impl Judged<'_> {
    /// The records the vector carries at a carrier role, each with the
    /// clear files that hold it. The reader reads one JSON text (0002
    /// rule 5.7), so bytes that are one JSON object at such a role are a
    /// record, padded or not, and name their clear file by their bytes
    /// with the JSON whitespace around them set aside, the file's alike.
    fn carried_records(&self, vector: &Json, places: &[String]) -> Vec<CarriedRecord> {
        let clear: Vec<(&str, &str)> = vector
            .get("clear")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(|entry| {
                Some((
                    entry.get("file").and_then(Json::as_str)?,
                    entry.get("schema").and_then(Json::as_str)?,
                ))
            })
            .collect();
        let mut records = Vec::new();
        for at in places {
            let role = at.rsplit('/').next().unwrap_or("");
            let Some(pinned) = CARRIER_SCHEMAS
                .iter()
                .find(|(member, _)| *member == role)
                .map(|(_, schema)| *schema)
            else {
                continue;
            };
            let Some((form, bytes)) = carried_bytes(vector.pointer(at)) else {
                continue;
            };
            if !matches!(
                reader::parse_bytes(&bytes, Role::Payload),
                Ok(Json::Object(_))
            ) {
                continue;
            }
            let record = without_json_whitespace_around(&bytes);
            let named = clear
                .iter()
                .filter(|(file, schema)| {
                    *schema == pinned
                        && self.in_roots.contains(*file)
                        && std::fs::read(self.dir.join(file))
                            .is_ok_and(|held| without_json_whitespace_around(&held) == record)
                })
                .map(|(file, _)| (*file).to_string())
                .collect();
            records.push(CarriedRecord {
                at: at.clone(),
                form,
                role: role.to_string(),
                pinned,
                named,
            });
        }
        records
    }
}

impl Judged<'_> {
    /// Lint rule 9 over an admission: the entry the answer carries is the one
    /// the record handed in lists for the resource, member for member. An
    /// adapter compares its consents with that entry and nothing else (0003
    /// rule 41), so an entry of another resource would let a send through.
    fn admitted_entries(&self, path: &str, vector: &Json, out: &mut Outcome) {
        for (prefix, part) in operations(vector) {
            let operation = part.get("operation").or_else(|| vector.get("operation"));
            if operation.and_then(Json::as_str) != Some("admit")
                || part.pointer("/expect/outcome").and_then(Json::as_str) != Some("admitted")
            {
                continue;
            }
            let applied = part.pointer("/input/applied");
            let bytes = applied
                .and_then(|applied| applied.get("file"))
                .and_then(Json::as_str)
                .and_then(|file| std::fs::read(self.dir.join(file)).ok())
                .or_else(|| carried_bytes(applied).map(|(_, bytes)| bytes));
            let resource = part.pointer("/input/resource").and_then(Json::as_str);
            let listed: Vec<Json> = bytes
                .and_then(|bytes| reader::parse_bytes(&bytes, Role::Payload).ok())
                .and_then(|record| {
                    Some(
                        record
                            .get("resources")?
                            .as_array()?
                            .iter()
                            .filter(|entry| {
                                entry.get("resource").and_then(Json::as_str) == resource
                            })
                            .cloned()
                            .collect(),
                    )
                })
                .unwrap_or_default();
            let answered = part.pointer("/expect/entry");
            if !matches!(listed.as_slice(), [entry] if answered.is_some_and(|held| held.same(entry)))
            {
                out.violations.push(Violation::new(
                    path,
                    RULE_CONSISTENCY,
                    format!(
                        "{prefix}/expect/entry: not the one entry the record handed in lists for the resource `{}`: an admission answers that entry, which the consent covers",
                        resource.unwrap_or("")
                    ),
                ));
            }
        }
    }
}

/// The bytes a byte input holds as `repeat` or as `b64u`, and which of
/// the two; none for any other form.
pub(crate) fn carried_bytes(held: Option<&Json>) -> Option<(&'static str, Vec<u8>)> {
    if let Some(expanded) = held
        .and_then(|value| value.get("repeat"))
        .and_then(expand_repeat)
    {
        return Some(("repeat", expanded));
    }
    held.and_then(|value| value.get("b64u"))
        .and_then(Json::as_str)
        .and_then(|text| {
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(text)
                .ok()
        })
        .map(|bytes| ("b64u", bytes))
}

/// The bytes without the JSON whitespace (RFC 8259: space, tab, line
/// feed, carriage return) that leads or trails them: the JSON value a
/// reader of one JSON text reads.
fn without_json_whitespace_around(bytes: &[u8]) -> &[u8] {
    let json_whitespace = |byte: &u8| matches!(byte, b' ' | b'\t' | b'\n' | b'\r');
    let start = bytes
        .iter()
        .position(|byte| !json_whitespace(byte))
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|byte| !json_whitespace(byte))
        .map_or(start, |last| last + 1);
    &bytes[start..end]
}

/// The bytes a `repeat` expands to, when its parts are canonical
/// base64url and it expands to at most [`REPEAT_MAX_BYTES`]; none
/// otherwise, which lint rule 1 refuses on its own.
fn expand_repeat(repeat: &Json) -> Option<Vec<u8>> {
    if !repeat_len(repeat).is_some_and(|len| (0..=REPEAT_MAX_BYTES).contains(&len)) {
        return None;
    }
    let part = |name: &str| -> Option<Vec<u8>> {
        match repeat.get(name) {
            None => Some(Vec::new()),
            Some(Json::String(text)) => base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(text)
                .ok(),
            Some(_) => None,
        }
    };
    let count = usize::try_from(repeat.get("count").and_then(Json::as_integer)?).ok()?;
    let mut bytes = part("head")?;
    bytes.extend(part("unit")?.repeat(count));
    bytes.extend(part("tail")?);
    Some(bytes)
}

/// Lint rule 1 on byte inputs, the places [`byte_inputs`] finds: each
/// holds exactly one of the four forms; a `b64u`, and each part of a
/// `repeat`, is canonical base64url without padding; and a `repeat`
/// stands only at the place the vector's `bound` measures and expands to
/// at most [`REPEAT_MAX_BYTES`].
fn byte_forms(vector: &Json, places: &[String], path: &str, out: &mut Outcome) {
    for at in places {
        let Some(value) = vector.pointer(at) else {
            continue;
        };
        let forms = BYTE_FORMS
            .iter()
            .filter(|form| value.get(form).is_some())
            .count();
        if forms > 1 {
            out.violations.push(Violation::new(
                path,
                RULE_FORMAT,
                format!(
                    "{at}: a byte input holds exactly one of `b64u`, `assemble`, `file` or `repeat`"
                ),
            ));
        }
        if let Some(text) = value.get("b64u").and_then(Json::as_str)
            && base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(text)
                .is_err()
        {
            out.violations.push(Violation::new(
                path,
                RULE_FORMAT,
                format!("{at}/b64u: not canonical base64url without padding"),
            ));
        }
        if let Some(repeat) = value.get("repeat") {
            repeat_form(vector, at, repeat, path, out);
        }
    }
}

/// Whether `at` lies in an expectation, the vector's (`/expect`) or a
/// step's (`/steps/<n>/expect`): what a runner compares, never builds.
pub fn in_expectation(at: &str) -> bool {
    let under = |place: &str, root: &str| {
        place == root
            || place
                .strip_prefix(root)
                .is_some_and(|rest| rest.starts_with('/'))
    };
    if under(at, "/expect") {
        return true;
    }
    at.strip_prefix("/steps/")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(number, tail)| {
            !number.is_empty()
                && number.bytes().all(|b| b.is_ascii_digit())
                && under(&format!("/{tail}"), "/expect")
        })
}

/// The rules of a `repeat` at `at` that its schema cannot state: canonical
/// parts, never in an expectation (a runner expands what it builds, the
/// inputs and the starting tree, before the operation runs), the place a
/// `bound` measures, and the expanded ceiling.
fn repeat_form(vector: &Json, at: &str, repeat: &Json, path: &str, out: &mut Outcome) {
    let mut push = |detail: String| {
        out.violations
            .push(Violation::new(path, RULE_FORMAT, detail));
    };
    for name in REPEAT_PARTS {
        if let Some(text) = repeat.get(name).and_then(Json::as_str)
            && base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(text)
                .is_err()
        {
            push(format!(
                "{at}/repeat/{name}: not canonical base64url without padding"
            ));
        }
    }
    if in_expectation(at) {
        push(format!(
            "{at}: a `repeat` never stands in an expectation, which no runner expands"
        ));
        return;
    }
    let measured = vector
        .get("bound")
        .and_then(|bound| bound.get("at"))
        .and_then(Json::as_str);
    if measured != Some(at) {
        push(format!(
            "{at}: a `repeat` stands only at the place the vector's `bound` measures, {}",
            match measured {
                Some(place) => format!("which is `{place}`"),
                None => "and the vector declares no `bound`".to_string(),
            }
        ));
    }
    if let Some(len) = repeat_len(repeat)
        && len > REPEAT_MAX_BYTES
    {
        push(format!(
            "{at}: a `repeat` expands to {len} bytes, above the ceiling of {REPEAT_MAX_BYTES}"
        ));
    }
}

/// Lint rule 11 (a) over one vector whose expect schemas exist.
fn provisional_rule(path: &str, vector: &Json, contested: &[(String, bool)], out: &mut Outcome) {
    let Some(decision) = vector.get("provisional").and_then(Json::as_str) else {
        return;
    };
    if contested.is_empty() {
        out.violations.push(Violation::new(
            path,
            RULE_PROVISIONAL,
            format!("the vector waits for `{decision}`, and its expect holds no member whose property carries `x-provisional` `{decision}`: the contested member is present and `unset`"),
        ));
        return;
    }
    let written: Vec<&str> = contested
        .iter()
        .filter(|(_, written)| *written)
        .map(|(at, _)| at.as_str())
        .collect();
    for at in &written {
        out.violations.push(Violation::new(
            path,
            RULE_PROVISIONAL,
            format!("expect{at}: the contested member of `{decision}` is written: it holds `unset`, and no guess"),
        ));
    }
    if written.is_empty() {
        let id = vector
            .get("id")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        out.summary
            .blocked
            .push((path.to_string(), id, decision.to_string()));
    }
}

/// Lint rules 1 and 3 over one scalar table.
fn scalar_table(registry: &Registry, path: &str, grammar: &str, table: &Json, out: &mut Outcome) {
    if !validate_into(
        registry,
        SCALAR_SCHEMA,
        table,
        Context::default(),
        path,
        RULE_FORMAT,
        "",
        out,
    ) {
        return;
    }
    if table.get("grammar").and_then(Json::as_str) != Some(grammar) {
        out.violations.push(Violation::new(
            path,
            RULE_FORMAT,
            format!("/grammar: the table of scalars/{grammar}.json names the grammar `{grammar}`"),
        ));
    }
    let schema = table
        .get("definition")
        .and_then(|d| d.get("schema"))
        .and_then(Json::as_str)
        .unwrap_or("");
    let pointer = table
        .get("definition")
        .and_then(|d| d.get("pointer"))
        .and_then(Json::as_str)
        .unwrap_or("");
    let Some(definition) = registry
        .document(schema)
        .and_then(|document| document.pointer(pointer))
    else {
        out.violations.push(Violation::new(
            path,
            RULE_ORACLE,
            format!("/definition: `{schema}` `{pointer}` is no definition of a schema loaded"),
        ));
        return;
    };
    let keywords = definition_keywords(registry, schema, definition);
    let rows = table.get("rows").and_then(Json::as_array).unwrap_or(&[]);
    for (position, row) in rows.iter().enumerate() {
        if let Some(value) = row.get("value")
            && let Some(before) = rows[..position]
                .iter()
                .position(|other| other.get("value").is_some_and(|v| v.same(value)))
        {
            out.violations.push(Violation::new(
                path,
                RULE_FORMAT,
                format!(
                    "/rows/{position}/value: the value of /rows/{before} again: one row per value"
                ),
            ));
        }
    }
    for (position, row) in table
        .get("rows")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let at = format!("/rows/{position}");
        let (Some(value), Some(verdict), Some(kind)) = (
            row.get("value"),
            row.get("verdict").and_then(Json::as_str),
            row.get("kind").and_then(Json::as_str),
        ) else {
            continue;
        };
        if matches!(kind, "lexeme" | "calendar") {
            if value.as_str().is_none() {
                out.violations.push(Violation::new(
                    path,
                    RULE_FORMAT,
                    format!("{at}/value: a {kind} row writes its spelling as a string"),
                ));
            }
            out.summary.rows_without_oracle += 1;
            continue;
        }
        if kind == "pattern" && value.as_str().is_none() {
            out.violations.push(Violation::new(
                path,
                RULE_ORACLE,
                format!("{at}/value: a pattern row tests a string"),
            ));
            continue;
        }
        let judges = if kind == "pattern" {
            keywords.contains("pattern")
        } else {
            VALUE_KEYWORDS
                .iter()
                .any(|keyword| keywords.contains(*keyword) && applies(keyword, value))
        };
        if !judges {
            out.violations.push(Violation::new(
                path,
                RULE_ORACLE,
                format!(
                    "{at}: a {kind} row, and the definition holds no {}: nothing would judge it",
                    if kind == "pattern" {
                        "`pattern`".to_string()
                    } else {
                        format!(
                            "rule of {} that applies to {}",
                            VALUE_KEYWORDS.join(", "),
                            value.type_name()
                        )
                    }
                ),
            ));
            continue;
        }
        out.summary.rows_judged += 1;
        let failures = match registry.validate_value(schema, definition, value, Context::default())
        {
            Ok(failures) => failures,
            Err(error) => {
                out.violations.push(Violation::new(
                    path,
                    RULE_ORACLE,
                    format!("{at}: cannot be judged: {error}"),
                ));
                continue;
            }
        };
        let found = if failures.is_empty() {
            "accept"
        } else {
            "reject"
        };
        if found != verdict {
            let why = failures
                .iter()
                .map(|failure| failure_text("", failure))
                .collect::<Vec<_>>()
                .join("; ");
            out.violations.push(Violation::new(
                path,
                RULE_ORACLE,
                format!(
                    "{at}: the row states `{verdict}`, and the definition {} the value{}",
                    if found == "accept" {
                        "accepts"
                    } else {
                        "rejects"
                    },
                    if why.is_empty() {
                        String::new()
                    } else {
                        format!(": {why}")
                    }
                ),
            ));
            continue;
        }
        let allowed: &[&str] = if kind == "pattern" {
            &["pattern"]
        } else {
            &VALUE_KEYWORDS
        };
        if verdict == "accept" {
            let branches = match matched_branches(registry, schema, definition, value, 0) {
                Ok(branches) => branches,
                Err(error) => {
                    out.violations.push(Violation::new(
                        path,
                        RULE_ORACLE,
                        format!("{at}: cannot be judged: {error}"),
                    ));
                    continue;
                }
            };
            let decided = branches.iter().all(|(base, branch)| {
                let keywords = definition_keywords(registry, base, branch);
                allowed.iter().any(|keyword| {
                    keywords.contains(*keyword) && (kind == "pattern" || applies(keyword, value))
                })
            });
            if !decided {
                out.violations.push(Violation::new(
                    path,
                    RULE_ORACLE,
                    format!("{at}: an accepted {kind} row matches a branch of the definition that holds no rule of its kind: that rule does not decide its verdict"),
                ));
                continue;
            }
        }
        let reasons = match rejection_keywords(registry, schema, definition, value, 0) {
            Ok(reasons) => reasons,
            Err(error) => {
                out.violations.push(Violation::new(
                    path,
                    RULE_ORACLE,
                    format!("{at}: cannot be judged: {error}"),
                ));
                continue;
            }
        };
        for keyword in reasons.iter().filter(|keyword| !allowed.contains(*keyword)) {
            out.violations.push(Violation::new(
                path,
                RULE_ORACLE,
                format!("{at}: a {kind} row is rejected by `{keyword}`, which is not what a {kind} row is judged by"),
            ));
        }
    }
}

/// The keywords of a definition that can judge a value: its own, those of
/// the schema each `$ref` names and those of each `oneOf` branch, followed
/// to a depth of 16.
fn definition_keywords(registry: &Registry, base: &str, definition: &Json) -> BTreeSet<String> {
    let mut keywords = BTreeSet::new();
    collect_keywords(registry, base, definition, 0, &mut keywords);
    keywords
}

fn collect_keywords(
    registry: &Registry,
    base: &str,
    schema: &Json,
    depth: usize,
    keywords: &mut BTreeSet<String>,
) {
    if depth > 16 {
        return;
    }
    for (keyword, value) in schema.as_object().unwrap_or(&[]) {
        keywords.insert(keyword.clone());
        match keyword.as_str() {
            "$ref" => {
                if let Some(Ok((id, target))) = value
                    .as_str()
                    .map(|reference| registry.resolve(base, reference))
                {
                    collect_keywords(registry, &id, target, depth + 1, keywords);
                }
            }
            "oneOf" => {
                for branch in value.as_array().unwrap_or(&[]) {
                    collect_keywords(registry, base, branch, depth + 1, keywords);
                }
            }
            _ => {}
        }
    }
}

/// The keywords that reject `value`: a `oneOf` of the definition, its
/// `$ref` followed, that no branch matches gives the keywords that reject
/// it in each branch, so that a row is judged by the rules of the branches.
fn rejection_keywords(
    registry: &Registry,
    base: &str,
    schema: &Json,
    value: &Json,
    depth: usize,
) -> Result<BTreeSet<&'static str>, String> {
    let mut reasons = BTreeSet::new();
    let failures = registry.validate_value(base, schema, value, Context::default())?;
    let (mut target_base, mut target) = (base.to_string(), schema);
    for _ in 0..16 {
        let Some(reference) = target.get("$ref").and_then(Json::as_str) else {
            break;
        };
        let (id, next) = registry.resolve(&target_base, reference)?;
        target_base = id;
        target = next;
    }
    for failure in failures {
        let branches = target.get("oneOf").and_then(Json::as_array);
        match branches {
            Some(branches) if failure.keyword == "oneOf" && failure.at.is_empty() && depth < 16 => {
                for branch in branches {
                    reasons.extend(rejection_keywords(
                        registry,
                        &target_base,
                        branch,
                        value,
                        depth + 1,
                    )?);
                }
            }
            _ => {
                reasons.insert(failure.keyword);
            }
        }
    }
    Ok(reasons)
}

/// The branches of a definition that decide an accepted value: the
/// definition itself, or, when it is a `oneOf` (its `$ref` followed), each
/// branch the value matches, followed the same way. A row is judged by
/// the rule of its kind when it accepts: every branch the value matches
/// holds a rule of that kind, which therefore accepts it; when it refuses,
/// every keyword that refuses it, in each branch of a `oneOf`, is of that
/// kind ([`rejection_keywords`]).
fn matched_branches<'a>(
    registry: &'a Registry,
    base: &str,
    schema: &'a Json,
    value: &Json,
    depth: usize,
) -> Result<Vec<(String, &'a Json)>, String> {
    let (mut target_base, mut target) = (base.to_string(), schema);
    for _ in 0..16 {
        let Some(reference) = target.get("$ref").and_then(Json::as_str) else {
            break;
        };
        let (id, next) = registry.resolve(&target_base, reference)?;
        target_base = id;
        target = next;
    }
    let Some(branches) = target.get("oneOf").and_then(Json::as_array) else {
        return Ok(vec![(target_base, target)]);
    };
    let mut matched = Vec::new();
    for branch in branches {
        let failures = registry.validate_value(&target_base, branch, value, Context::default())?;
        if failures.is_empty() && depth < 16 {
            matched.extend(matched_branches(
                registry,
                &target_base,
                branch,
                value,
                depth + 1,
            )?);
        }
    }
    Ok(matched)
}

/// Whether a keyword of a `value` row can judge a value of this type:
/// `minimum` and `maximum` an integer, `minLength` and `maxLength` a
/// string, `enum` and `const` any value.
fn applies(keyword: &str, value: &Json) -> bool {
    match keyword {
        "minimum" | "maximum" => matches!(value, Json::Integer(_)),
        "minLength" | "maxLength" => matches!(value, Json::String(_)),
        "enum" | "const" => true,
        _ => false,
    }
}

/// The digests of the measured index entries, for a caller that writes
/// the index.
pub fn measured_entries(repo: &Repo, digester: &mut dyn Digester) -> Result<Vec<Entry>, String> {
    let dir = repo.conformance();
    let (found, _) = index::walk(&dir, CONFORMANCE)?;
    index::entries(&dir, &found, digester)
}
