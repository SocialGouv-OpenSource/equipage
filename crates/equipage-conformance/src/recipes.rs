//! Templates and recipes (decision record 0007, section 2, rules 1 to 5):
//! lint rule 8 but its derivations, which [`crate::relational`] judges, the
//! recipe share of rule 7, and the recipe share of rule 4 that
//! [`crate::relational`] calls.
//!
//! - **Templates** (`format/templates/<name>/<version>.json`, against
//!   `format/template.schema.json`): each, applied to the segments its
//!   accept fixture holds, reproduces the fixture byte for byte. The
//!   fixture is the one assembled container the lint opens as JSON
//!   (section 2, rule 3).
//! - **Recipes** (`recipes/<id>.json`, against
//!   `format/recipe.schema.json`): a template and the fill of each of its
//!   slots, or that and one structural operation with the reject fixture
//!   of its class. A payload slot encodes the exact bytes under `payloads/`
//!   as base64url; only a `slot-form` operation at that slot supplies an
//!   explicit payload segment of another form. A protected segment is
//!   that of its header literal; each signature declares the signing input
//!   of its slot in the template; a key of the manifest signs only for its
//!   signer, under its own `kid` and algorithm, in a document kind of its
//!   role, unless the manifest holds it for one negative alone, which it
//!   then serves alone; the root slot is the fingerprint of a root of kind
//!   `test`; a pinned recipe gives its pinned bytes; every file under
//!   `segments/` is a segment some recipe names.
//! - **Order, recipe share**: a recipe with two signature entries or more
//!   names its sibling in `permutation_of`, which names it back and holds
//!   the same slots, each envelope's entries in the reverse order.
//! - **Assembly by a vector**: each byte input `assemble` names a recipe
//!   whose assembled bytes have the declared digest and length.
//!
//! The assembled container is built by [`assembled::fill`] and only
//! measured, hashed and compared: no reader function receives it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use base64::Engine as _;

use crate::assembled::{self, AssembledBytes, Operation, Out, Text, entry_index};
use crate::crypto::from_b64u;
use crate::index::Digester;
use crate::lint::{Outcome, shown, validate_into};
use crate::reader::{self, Role};
use crate::report::Violation;
use crate::schema::{Context, Registry};
use crate::value::{Json, child, index};

pub const RULE_ASSEMBLY: &str = "lint-8";
pub const RULE_ORDER: &str = "lint-7";

pub const TEMPLATES: &str = "format/templates/";
pub const RECIPES: &str = "recipes/";
pub const SEGMENTS: &str = "segments/";
pub const TEMPLATE_SCHEMA: &str = "urn:equipage:conformance:template:1";
pub const RECIPE_SCHEMA: &str = "urn:equipage:conformance:recipe:1";
/// The one recipe whose assembled bytes are committed whole, the golden
/// envelope of #53 (record 0007, section 2, rule 3).
pub const PINNED_RECIPE: &str = "golden/envelope";

/// The role of a slot of a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotRole {
    Payload,
    Protected,
    Signature,
    Root,
    /// A string the recipe writes, JSON-escaped.
    Text,
    /// An integer written bare.
    Integer,
    /// A SHA-384 derived from the member or the payload `of` names.
    Digest,
}

impl SlotRole {
    fn from_word(word: &str) -> Option<SlotRole> {
        Some(match word {
            "payload" => SlotRole::Payload,
            "protected" => SlotRole::Protected,
            "signature" => SlotRole::Signature,
            "root" => SlotRole::Root,
            "text" => SlotRole::Text,
            "integer" => SlotRole::Integer,
            "digest" => SlotRole::Digest,
            _ => return None,
        })
    }

    fn word(self) -> &'static str {
        match self {
            SlotRole::Payload => "payload",
            SlotRole::Protected => "protected",
            SlotRole::Signature => "signature",
            SlotRole::Root => "root",
            SlotRole::Text => "text",
            SlotRole::Integer => "integer",
            SlotRole::Digest => "digest",
        }
    }

    /// Whether the slot holds an encoded segment, derived or stored.
    fn is_segment(self) -> bool {
        matches!(
            self,
            SlotRole::Payload | SlotRole::Protected | SlotRole::Signature
        )
    }
}

/// Other directories under `segments/` hold handwritten fixtures.
fn generated_role(path: &str) -> Option<SlotRole> {
    match path.strip_prefix(SEGMENTS)?.split_once('/')?.0 {
        "protected" => Some(SlotRole::Protected),
        "signature" => Some(SlotRole::Signature),
        _ => None,
    }
}

/// One part of a signing input: a slot by its role, or the byte `0x2E`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignPart {
    Protected,
    Dot,
    Payload,
}

fn sign_parts(value: Option<&Json>) -> Option<Vec<SignPart>> {
    value?
        .as_array()?
        .iter()
        .map(|part| match part.as_str()? {
            "protected" => Some(SignPart::Protected),
            "2E" => Some(SignPart::Dot),
            "payload" => Some(SignPart::Payload),
            _ => None,
        })
        .collect()
}

/// One node of a skeleton.
#[derive(Debug, Clone)]
pub enum Node {
    Slot {
        role: SlotRole,
        signs: Option<Vec<SignPart>>,
        /// For a digest slot, what it is the digest of.
        of: Option<String>,
        /// For a text slot, the bound of its bytes as written.
        max_bytes: Option<usize>,
    },
    Entries {
        min: usize,
        members: Vec<Member>,
    },
    Template(String),
    Literal(String),
    /// A fixed value written as it stands, between no quotes.
    Bare(String),
    /// A nested container of the template named, written as the strict
    /// base64url of its assembled bytes.
    Encoded(String),
    /// A nested object of the same template.
    Object(Vec<Member>),
}

#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub node: Node,
}

/// A template as loaded.
#[derive(Debug, Clone)]
pub struct Template {
    pub id: String,
    pub path: String,
    pub fixture: String,
    /// The schema of the contract that judges its containers.
    pub schema: String,
    pub text: Text,
    pub members: Vec<Member>,
}

/// A recipe as read.
#[derive(Debug, Clone)]
pub struct Recipe {
    pub id: String,
    pub path: String,
    pub document: Json,
}

impl Recipe {
    fn text(&self, name: &str) -> Option<&str> {
        self.document.get(name).and_then(Json::as_str)
    }

    pub fn template(&self) -> &str {
        self.text("template").unwrap_or("")
    }

    pub fn permutation_of(&self) -> Option<&str> {
        self.text("permutation_of")
    }

    pub fn pinned(&self) -> Option<&str> {
        self.text("pinned")
    }

    pub fn fixture(&self) -> Option<&str> {
        self.text("fixture")
    }

    /// Whether an operation breaks the shape of its container. JSON white
    /// space after it does not: every rule of a standard recipe stands.
    pub fn is_free_shape(&self) -> bool {
        self.document
            .get("operation")
            .is_some_and(|operation| !appends_white_space(operation))
    }
}

/// Every template and recipe that loaded.
#[derive(Debug, Clone, Default)]
pub struct Library {
    pub templates: BTreeMap<String, Template>,
    pub recipes: BTreeMap<String, Recipe>,
    /// The identifiers of recipes and templates whose file is red by
    /// format: a reference to one is not reported again.
    pub broken: BTreeSet<String>,
    pub found: BTreeSet<String>,
}

/// The path of a recipe.
pub fn recipe_path(id: &str) -> String {
    format!("{RECIPES}{id}.json")
}

fn validate(
    registry: &Registry,
    schema: &str,
    document: &Json,
    path: &str,
    violations: &mut Vec<Violation>,
) -> bool {
    let mut out = Outcome::default();
    let clean = validate_into(
        registry,
        schema,
        document,
        Context::default(),
        path,
        RULE_ASSEMBLY,
        "",
        &mut out,
    );
    violations.extend(out.violations);
    clean
}

/// Loads every template under `format/templates/` and every recipe under
/// `recipes/`, each against its schema.
pub fn load(
    dir: &Path,
    found: &BTreeSet<String>,
    registry: &Registry,
    violations: &mut Vec<Violation>,
) -> Library {
    let mut library = Library {
        found: found.clone(),
        ..Library::default()
    };
    for file in found {
        let (id, is_template) = if let Some(rest) = file.strip_prefix(TEMPLATES) {
            (rest, true)
        } else if let Some(rest) = file.strip_prefix(RECIPES) {
            (rest, false)
        } else {
            continue;
        };
        let path = shown(file);
        let Some(id) = id.strip_suffix(".json") else {
            violations.push(Violation::new(
                &path,
                RULE_ASSEMBLY,
                if is_template {
                    "a file under format/templates/ that is not <name>/<version>.json"
                } else {
                    "a file under recipes/ that is not a recipe: a recipe is a .json file"
                },
            ));
            continue;
        };
        let role = if is_template {
            Role::Registry
        } else {
            Role::Recipe
        };
        let document = match reader::read_file(&dir.join(file), role) {
            Ok(document) => document,
            Err(error) => {
                violations.push(Violation::new(&path, RULE_ASSEMBLY, error));
                library.broken.insert(id.to_string());
                continue;
            }
        };
        let schema = if is_template {
            TEMPLATE_SCHEMA
        } else {
            RECIPE_SCHEMA
        };
        if !validate(registry, schema, &document, &path, violations) {
            library.broken.insert(id.to_string());
            continue;
        }
        if is_template {
            if document.get("template").and_then(Json::as_str) != Some(id) {
                violations.push(Violation::new(
                    &path,
                    RULE_ASSEMBLY,
                    format!("`template` is not `{id}`, the name its path gives"),
                ));
                library.broken.insert(id.to_string());
                continue;
            }
            library
                .templates
                .insert(id.to_string(), template_of(id, file, &document));
        } else {
            library.recipes.insert(
                id.to_string(),
                Recipe {
                    id: id.to_string(),
                    path: file.clone(),
                    document,
                },
            );
        }
    }
    library
}

fn template_of(id: &str, path: &str, document: &Json) -> Template {
    let literal = |name: &str| {
        document
            .get("text")
            .and_then(|text| text.get(name))
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string()
    };
    Template {
        id: id.to_string(),
        path: path.to_string(),
        fixture: document
            .get("fixture")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string(),
        schema: document
            .get("schema")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string(),
        text: Text {
            object_open: literal("object_open"),
            object_close: literal("object_close"),
            array_open: literal("array_open"),
            array_close: literal("array_close"),
            separator: literal("separator"),
            name_open: literal("name_open"),
            name_close: literal("name_close"),
            string_open: literal("string_open"),
            string_close: literal("string_close"),
        },
        members: members_of(document.get("skeleton")),
    }
}

fn members_of(value: Option<&Json>) -> Vec<Member> {
    let mut members = Vec::new();
    for item in value.and_then(Json::as_array).unwrap_or_default() {
        let name = item
            .get("member")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        let node = if let Some(slot) = item.get("slot") {
            Node::Slot {
                role: slot
                    .get("role")
                    .and_then(Json::as_str)
                    .and_then(SlotRole::from_word)
                    .unwrap_or(SlotRole::Payload),
                signs: sign_parts(slot.get("signs")),
                of: slot.get("of").and_then(Json::as_str).map(str::to_string),
                max_bytes: slot
                    .get("max_bytes")
                    .and_then(Json::as_integer)
                    .and_then(|bound| usize::try_from(bound).ok()),
            }
        } else if let Some(entries) = item.get("entries") {
            Node::Entries {
                min: entries
                    .get("min")
                    .and_then(Json::as_integer)
                    .and_then(|min| usize::try_from(min).ok())
                    .unwrap_or(0),
                members: members_of(entries.get("object")),
            }
        } else if let Some(template) = item.get("template").and_then(Json::as_str) {
            Node::Template(template.to_string())
        } else if let Some(bare) = item.get("bare").and_then(Json::as_str) {
            Node::Bare(bare.to_string())
        } else if let Some(template) = item.get("encoded").and_then(Json::as_str) {
            Node::Encoded(template.to_string())
        } else if item.get("object").is_some() {
            Node::Object(members_of(item.get("object")))
        } else {
            Node::Literal(
                item.get("literal")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
            )
        };
        members.push(Member { name, node });
    }
    members
}

/// One filled slot.
#[derive(Debug, Clone)]
pub struct Slot {
    /// Its place from the top recipe's fill.
    pub pointer: String,
    /// The recipe that fills it, and its place in that recipe's fill.
    pub recipe: String,
    pub at: String,
    pub role: SlotRole,
    pub bytes: Vec<u8>,
    pub fill: Json,
    /// For a digest slot, what the template says it is the digest of.
    pub of: Option<String>,
    /// For a text slot, the bound of its bytes as written, if any.
    pub max_bytes: Option<usize>,
}

/// One signature entry, as the oracle receives it.
#[derive(Debug, Clone)]
pub struct Entry {
    /// The recipe that declares it, its place in that recipe's fill, and
    /// its place from the top recipe.
    pub recipe: String,
    pub at: String,
    pub pointer: String,
    /// The place of its array of entries, from the top recipe.
    pub envelope: String,
    pub fill: Json,
    pub signature: Vec<u8>,
    pub protected: Option<Vec<u8>>,
    pub payload: Option<Vec<u8>>,
    pub header: Option<String>,
    pub template_signs: Option<Vec<SignPart>>,
}

impl Entry {
    pub fn alg(&self) -> &str {
        self.fill.get("alg").and_then(Json::as_str).unwrap_or("")
    }

    pub fn signer(&self) -> Option<&str> {
        self.fill
            .get("key")
            .and_then(|key| key.get("signer"))
            .and_then(Json::as_str)
    }

    pub fn signs(&self) -> Option<Vec<SignPart>> {
        sign_parts(self.fill.get("signs"))
    }

    /// The signing input its `signs` declares, from its own segments;
    /// `None` when a part it names is missing.
    pub fn signing_input(&self) -> Option<Vec<u8>> {
        let mut input = Vec::new();
        for part in self.signs()? {
            match part {
                SignPart::Protected => input.extend_from_slice(self.protected.as_ref()?),
                SignPart::Dot => input.push(0x2E),
                SignPart::Payload => input.extend_from_slice(self.payload.as_ref()?),
            }
        }
        Some(input)
    }
}

/// A recipe built: the tree to write, its slots and its entries, every
/// recipe it reached, and what did not fit.
#[derive(Debug, Clone, Default)]
pub struct Built {
    pub out: Option<Out>,
    pub slots: Vec<Slot>,
    pub entries: Vec<Entry>,
    pub reached: BTreeSet<String>,
    /// Places, from the top, of the slots a `slot-form` operation names.
    pub waived: BTreeSet<String>,
    /// The structural operation of every recipe reached, with its place.
    pub operations: Vec<PlacedOperation>,
    /// Each finding with the recipe it belongs to.
    pub findings: Vec<(String, String)>,
    /// Each nested container written encoded, with its assembled bytes.
    pub encoded: Vec<EncodedMember>,
}

/// A member of a template written as the strict base64url of a nested
/// container's assembled bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedMember {
    /// Its place from the top recipe, the recipe that names the nested one,
    /// and the nested recipe.
    pub pointer: String,
    pub recipe: String,
    pub nested: String,
    /// The bytes it encodes, measured and hashed only.
    pub bytes: Vec<u8>,
}

/// The structural operation of a recipe, with the recipe that holds it and
/// the place of that recipe from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedOperation {
    pub recipe: String,
    pub prefix: String,
    pub operation: Json,
    pub fixture: Option<String>,
}

impl PlacedOperation {
    pub fn word(&self) -> &str {
        self.operation
            .get("op")
            .and_then(Json::as_str)
            .unwrap_or("")
    }

    /// The place the operation names, from the top recipe: the member added
    /// is the place of the member itself.
    pub fn place(&self) -> String {
        let at = self
            .operation
            .get("at")
            .and_then(Json::as_str)
            .unwrap_or("");
        match (
            self.word(),
            self.operation.get("name").and_then(Json::as_str),
        ) {
            ("member-added", Some(name)) => child(&format!("{}{at}", self.prefix), name),
            _ => format!("{}{at}", self.prefix),
        }
    }
}

impl Built {
    pub fn assembled(&self) -> Option<AssembledBytes> {
        self.out.as_ref().map(assembled::fill)
    }
}

/// What one object of a skeleton left once built.
struct Level {
    out: Out,
    scope: BTreeMap<String, Vec<u8>>,
    signatures: Vec<Entry>,
}

struct Builder<'a> {
    library: &'a Library,
    dir: &'a Path,
    built: Built,
    stack: Vec<String>,
}

impl Library {
    /// Builds the recipe `id` and every recipe it names.
    pub fn build(&self, dir: &Path, id: &str) -> Built {
        let mut builder = Builder {
            library: self,
            dir,
            built: Built::default(),
            stack: Vec::new(),
        };
        builder.built.out = builder.recipe(id, "", id);
        builder.built
    }
}

impl Builder<'_> {
    fn finding(&mut self, recipe: &str, detail: impl Into<String>) {
        self.built
            .findings
            .push((recipe.to_string(), detail.into()));
    }

    fn recipe(&mut self, id: &str, pointer: &str, referrer: &str) -> Option<Out> {
        if self.stack.iter().any(|seen| seen == id) {
            self.finding(
                referrer,
                format!("`{id}` names itself through its nested recipes"),
            );
            return None;
        }
        let Some(recipe) = self.library.recipes.get(id) else {
            if !self.library.broken.contains(id) {
                self.finding(referrer, format!("`{id}` is no recipe"));
            }
            return None;
        };
        let Some(template) = self.library.templates.get(recipe.template()) else {
            if !self.library.broken.contains(recipe.template()) {
                let detail = format!("`{}` is no template", recipe.template());
                self.finding(id, detail);
            }
            return None;
        };
        self.stack.push(id.to_string());
        self.built.reached.insert(id.to_string());
        let fill = recipe.document.get("fill").cloned().unwrap_or(Json::Null);
        let level = self.object(template, &template.members, &fill, pointer, "", id);
        let mut level = level?;
        let signatures = std::mem::take(&mut level.signatures);
        self.resolve(signatures, &level.scope);
        let mut out = level.out;
        if let Some(operation) = recipe.document.get("operation") {
            self.operate(id, operation, pointer, &mut out);
            self.built.operations.push(PlacedOperation {
                recipe: id.to_string(),
                prefix: pointer.to_string(),
                operation: operation.clone(),
                fixture: recipe.fixture().map(str::to_string),
            });
        }
        self.stack.pop();
        Some(out)
    }

    /// Completes each entry's signing input from the scope of the object
    /// that holds its array, and keeps it.
    fn resolve(&mut self, signatures: Vec<Entry>, scope: &BTreeMap<String, Vec<u8>>) {
        for mut entry in signatures {
            if entry.protected.is_none() {
                entry.protected = scope.get("protected").cloned();
            }
            if entry.payload.is_none() {
                entry.payload = scope.get("payload").cloned();
            }
            self.built.entries.push(entry);
        }
    }

    fn operate(&mut self, id: &str, operation: &Json, pointer: &str, out: &mut Out) {
        let op = operation.get("op").and_then(Json::as_str).unwrap_or("");
        let at = operation.get("at").and_then(Json::as_str).unwrap_or("");
        let tokens: Vec<String> = at.split('/').skip(1).map(str::to_string).collect();
        let edit = match op {
            "slot-form" => {
                let place = format!("{pointer}{at}");
                if self.built.slots.iter().any(|slot| slot.pointer == place) {
                    self.built.waived.insert(place);
                } else {
                    self.finding(
                        id,
                        format!("/operation/at: `{at}` names no slot of the recipe"),
                    );
                }
                return;
            }
            "member-added" | "literal-replaced" | "value-replaced"
                if operation_value(operation).is_err() =>
            {
                let why = operation_value(operation).err().unwrap_or_default();
                self.finding(id, format!("/operation/value: {why}"));
                return;
            }
            "member-added" => Operation::Added {
                name: operation
                    .get("name")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
                value: operation
                    .get("value")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .as_bytes()
                    .to_vec(),
            },
            "literal-replaced" => {
                // The target is a member the template fixes as a literal.
                let target = self
                    .library
                    .recipes
                    .get(id)
                    .and_then(|recipe| self.library.templates.get(recipe.template()))
                    .and_then(|template| match tokens.as_slice() {
                        [name] => template.members.iter().find(|member| &member.name == name),
                        _ => None,
                    });
                match target.map(|member| &member.node) {
                    Some(Node::Literal(held)) => {
                        // The value of the literal itself changes nothing: the
                        // container stays valid, and the recipe declares it broken.
                        let value = operation.get("value").and_then(Json::as_str).unwrap_or("");
                        let same = operation_value(operation)
                            .ok()
                            .is_some_and(|json| json.same(&Json::String(held.clone())));
                        if same {
                            self.finding(
                                id,
                                format!("/operation/value: `{value}` is the literal the template fixes at `{at}`: a literal replaced changes it"),
                            );
                            return;
                        }
                    }
                    Some(Node::Slot { .. }) => {
                        self.finding(
                            id,
                            format!("/operation/at: `{at}` names a slot: a literal replaced names a member the template fixes as a literal"),
                        );
                        return;
                    }
                    Some(_) => {
                        self.finding(
                            id,
                            format!("/operation/at: `{at}` names a nested container or entries: a literal replaced names a member the template fixes as a literal"),
                        );
                        return;
                    }
                    None => {
                        self.finding(
                            id,
                            format!("/operation/at: `{at}` names no member of the template: a literal replaced names a member the template fixes as a literal"),
                        );
                        return;
                    }
                }
                Operation::Replaced(
                    operation
                        .get("value")
                        .and_then(Json::as_str)
                        .unwrap_or("")
                        .as_bytes()
                        .to_vec(),
                )
            }
            "value-replaced" => {
                let place = format!("{pointer}{at}");
                let slot = self.built.slots.iter().any(|slot| slot.pointer == place);
                let value = operation_value(operation).unwrap_or(Json::Null);
                // Whether the value is of the type its place holds already; an
                // empty array empties the entries, which hold one at least.
                let same = match out.at_mut(&tokens) {
                    Some(Out::Str(..)) if slot => matches!(value, Json::String(_)),
                    Some(Out::Object(..)) if !tokens.is_empty() => {
                        matches!(value, Json::Object(_))
                    }
                    Some(Out::Array(..)) => {
                        matches!(&value, Json::Array(items) if !items.is_empty())
                    }
                    _ => {
                        self.finding(
                            id,
                            format!("/operation/at: `{at}` names no slot, no entry, no nested container and no array of entries: a value replaced names one of them"),
                        );
                        return;
                    }
                };
                let text = operation.get("value").and_then(Json::as_str).unwrap_or("");
                if same {
                    self.finding(
                        id,
                        format!("/operation/value: `{text}` is of the type `{at}` holds already: a value replaced is of another type, or the empty array in the place of the entries"),
                    );
                    return;
                }
                Operation::Valued(text.as_bytes().to_vec())
            }
            "member-removed" => Operation::Removed,
            "member-repeated" => Operation::Repeated,
            _ => Operation::Appended(
                operation
                    .get("text")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .as_bytes()
                    .to_vec(),
            ),
        };
        if let Err(why) = out.apply(&edit, &tokens) {
            self.finding(id, format!("/operation: `{op}` at `{at}` {why}"));
        }
    }

    fn object(
        &mut self,
        template: &Template,
        members: &[Member],
        fill: &Json,
        pointer: &str,
        at: &str,
        id: &str,
    ) -> Option<Level> {
        let place = |at: &str| format!("/fill{at}");
        let Some(given) = fill.as_object() else {
            self.finding(
                id,
                format!("{}: the fill of an object is no object", place(at)),
            );
            return None;
        };
        for (name, _) in given {
            if !members.iter().any(|member| &member.name == name) {
                self.finding(
                    id,
                    format!(
                        "{}: `{name}` is no member of the skeleton of `{}`",
                        place(at),
                        template.id
                    ),
                );
            }
        }
        let text = template.text.clone();
        let mut level = Level {
            out: Out::Object(text.clone(), Vec::new()),
            scope: BTreeMap::new(),
            signatures: Vec::new(),
        };
        let mut nested_signatures = Vec::new();
        let mut written = Vec::new();
        for member in members {
            let here = child(pointer, &member.name);
            let here_at = child(at, &member.name);
            let value = fill.get(&member.name);
            let node = match &member.node {
                Node::Literal(literal) => {
                    if value.is_some() {
                        self.finding(
                            id,
                            format!(
                                "{}: a member whose value is a literal of the template, which no recipe fills",
                                place(&here_at)
                            ),
                        );
                    }
                    Out::Str(text.clone(), literal.as_bytes().to_vec())
                }
                Node::Bare(bare) => {
                    if value.is_some() {
                        self.finding(
                            id,
                            format!(
                                "{}: a member whose value is a literal of the template, which no recipe fills",
                                place(&here_at)
                            ),
                        );
                    }
                    Out::Raw(bare.as_bytes().to_vec())
                }
                Node::Object(inner) => {
                    let Some(value) = value else {
                        self.finding(id, format!("{}: the object is not filled", place(&here_at)));
                        continue;
                    };
                    self.object(template, inner, value, &here, &here_at, id)?
                        .out
                }
                Node::Encoded(nested) => {
                    let Some(name) = value
                        .and_then(|value| value.get("recipe"))
                        .and_then(Json::as_str)
                    else {
                        self.finding(
                            id,
                            format!(
                                "{}: an encoded container is filled by a recipe (`recipe`)",
                                place(&here_at)
                            ),
                        );
                        continue;
                    };
                    let name = name.to_string();
                    if let Some(recipe) = self.library.recipes.get(&name)
                        && recipe.template() != nested
                    {
                        let detail = format!(
                            "{}: `{name}` fills `{}`, and the member is a `{nested}`",
                            place(&here_at),
                            recipe.template()
                        );
                        self.finding(id, detail);
                        continue;
                    }
                    let inner = self.recipe(&name, &here, id)?;
                    let bytes = assembled::fill(&inner).as_bytes().to_vec();
                    let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&bytes);
                    self.built.encoded.push(EncodedMember {
                        pointer: here.clone(),
                        recipe: id.to_string(),
                        nested: name,
                        bytes,
                    });
                    Out::Str(text.clone(), encoded.into_bytes())
                }
                Node::Slot {
                    role,
                    signs,
                    of,
                    max_bytes,
                } => {
                    let Some(value) = value else {
                        self.finding(id, format!("{}: the slot is not filled", place(&here_at)));
                        continue;
                    };
                    let bytes = self.slot(*role, value, &here, &here_at, id)?;
                    if let Some(slot) = self.built.slots.last_mut() {
                        slot.of.clone_from(of);
                        slot.max_bytes = *max_bytes;
                    }
                    level.scope.insert(member.name.clone(), bytes.clone());
                    if *role == SlotRole::Signature {
                        level.signatures.push(Entry {
                            recipe: id.to_string(),
                            at: here_at.clone(),
                            pointer: here.clone(),
                            envelope: pointer.to_string(),
                            fill: value.clone(),
                            signature: bytes.clone(),
                            protected: None,
                            payload: None,
                            header: None,
                            template_signs: signs.clone(),
                        });
                    }
                    if *role == SlotRole::Integer {
                        Out::Raw(bytes)
                    } else {
                        Out::Str(text.clone(), bytes)
                    }
                }
                Node::Entries { min, members } => {
                    let Some(items) = value.and_then(Json::as_array) else {
                        self.finding(
                            id,
                            format!("{}: the entries are not an array", place(&here_at)),
                        );
                        continue;
                    };
                    if items.len() < *min {
                        self.finding(
                            id,
                            format!(
                                "{}: {} entries, and the template asks {} at least",
                                place(&here_at),
                                items.len(),
                                min
                            ),
                        );
                    }
                    let mut outs = Vec::new();
                    for (position, item) in items.iter().enumerate() {
                        let entry = self.object(
                            template,
                            members,
                            item,
                            &index(&here, position),
                            &index(&here_at, position),
                            id,
                        )?;
                        for mut signature in entry.signatures {
                            signature.envelope = here.clone();
                            signature.protected = entry.scope.get("protected").cloned();
                            signature.payload = entry.scope.get("payload").cloned();
                            if let Some(header) = item
                                .get("protected")
                                .and_then(|protected| protected.get("header"))
                                .and_then(Json::as_str)
                            {
                                signature.header = Some(header.to_string());
                            }
                            nested_signatures.push(signature);
                        }
                        outs.push(entry.out);
                    }
                    Out::Array(text.clone(), outs)
                }
                Node::Template(nested) => {
                    let Some(name) = value
                        .and_then(|value| value.get("recipe"))
                        .and_then(Json::as_str)
                    else {
                        self.finding(
                            id,
                            format!(
                                "{}: a nested container is filled by a recipe (`recipe`)",
                                place(&here_at)
                            ),
                        );
                        continue;
                    };
                    let name = name.to_string();
                    if let Some(recipe) = self.library.recipes.get(&name)
                        && recipe.template() != nested
                    {
                        let detail = format!(
                            "{}: `{name}` fills `{}`, and the member is a `{nested}`",
                            place(&here_at),
                            recipe.template()
                        );
                        self.finding(id, detail);
                        continue;
                    }
                    self.recipe(&name, &here, id)?
                }
            };
            written.push((member.name.clone(), node));
        }
        // The entries of this object take their payload from it.
        self.resolve(nested_signatures, &level.scope);
        level.out = Out::Object(text, written);
        Some(level)
    }

    /// The bytes of one slot, its fill read; `None` when they cannot be
    /// read, which leaves the recipe unbuilt.
    fn slot(
        &mut self,
        role: SlotRole,
        value: &Json,
        pointer: &str,
        at: &str,
        id: &str,
    ) -> Option<Vec<u8>> {
        let shape = match role {
            SlotRole::Payload => "clear",
            SlotRole::Protected => "header",
            SlotRole::Signature => "alg",
            SlotRole::Root | SlotRole::Digest => "literal",
            SlotRole::Text => "text",
            SlotRole::Integer => "integer",
        };
        if value.get(shape).is_none() {
            self.finding(
                id,
                format!(
                    "/fill{at}: the fill of a {} slot holds `{shape}`",
                    role.word()
                ),
            );
            return None;
        }
        let bytes = if matches!(role, SlotRole::Root | SlotRole::Digest) {
            value.get("literal")?.as_str()?.as_bytes().to_vec()
        } else if role == SlotRole::Text {
            json_escaped(value.get("text")?.as_str()?)
        } else if role == SlotRole::Integer {
            value.get("integer")?.as_integer()?.to_string().into_bytes()
        } else {
            self.segment(role, value, at, id)?
        };
        self.built.slots.push(Slot {
            pointer: pointer.to_string(),
            recipe: id.to_string(),
            at: at.to_string(),
            role,
            bytes: bytes.clone(),
            fill: value.clone(),
            of: None,
            max_bytes: None,
        });
        Some(bytes)
    }

    fn segment(&mut self, role: SlotRole, value: &Json, at: &str, id: &str) -> Option<Vec<u8>> {
        if role == SlotRole::Payload {
            let Some(clear) = value.get("clear").and_then(Json::as_str) else {
                self.finding(id, format!("/fill{at}/clear: expected a file path"));
                return None;
            };
            if !clear.starts_with("payloads/") || !self.library.found.contains(clear) {
                self.finding(
                    id,
                    format!("/fill{at}: `{clear}` is no clear file under payloads/"),
                );
                return None;
            }
            if value.get("segment").is_none() {
                return match std::fs::read(self.dir.join(clear)) {
                    Ok(raw) => Some(crate::crypto::b64u(&raw).into_bytes()),
                    Err(error) => {
                        self.finding(
                            id,
                            format!("/fill{at}/clear: cannot read `{clear}`: {error}"),
                        );
                        None
                    }
                };
            }
            let operation = self.library.recipes[id].document.get("operation");
            if !operation.is_some_and(|op| {
                op.get("op").and_then(Json::as_str) == Some("slot-form")
                    && op.get("at").and_then(Json::as_str) == Some(at)
            }) {
                self.finding(id, format!("/fill{at}: an explicit payload segment requires a `slot-form` operation at this slot"));
                return None;
            }
        }
        let Some(segment) = value.get("segment").and_then(Json::as_str) else {
            self.finding(id, format!("/fill{at}/segment: expected a file path"));
            return None;
        };
        if generated_role(segment).is_some_and(|expected| expected != role) {
            self.finding(
                id,
                format!(
                    "/fill{at}/segment: `{segment}` is not a generated {} segment",
                    role.word()
                ),
            );
            return None;
        }
        if !segment.starts_with(SEGMENTS) || !self.library.found.contains(segment) {
            self.finding(
                id,
                format!("/fill{at}/segment: `{segment}` is no file under {SEGMENTS}"),
            );
            return None;
        }
        match std::fs::read(self.dir.join(segment)) {
            Ok(bytes) => Some(bytes),
            Err(error) => {
                self.finding(
                    id,
                    format!("/fill{at}/segment: cannot read `{segment}`: {error}"),
                );
                None
            }
        }
    }
}

/// The bytes of a JSON string's content: `"`, `\\` and U+0000 to U+001F
/// escaped as a core's JSON writer escapes them, every other character as
/// it stands (record 0007, section 2, rule 1).
pub fn json_escaped(text: &str) -> Vec<u8> {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            control if u32::from(control) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", u32::from(control)));
            }
            other => out.push(other),
        }
    }
    out.into_bytes()
}

/// The skeleton of `template` filled with the string values of `fixture`,
/// a clear JSON file of `format/fixtures/` (section 2, rule 3).
pub fn from_fixture(library: &Library, template: &Template, fixture: &Json) -> Result<Out, String> {
    fixture_object(library, template, &template.members, fixture, "", 0)
}

fn fixture_object(
    library: &Library,
    template: &Template,
    members: &[Member],
    value: &Json,
    at: &str,
    depth: usize,
) -> Result<Out, String> {
    if depth > 8 {
        return Err(format!("{at}: templates nested deeper than 8"));
    }
    if value.as_object().is_none() {
        return Err(format!("{at}: no object"));
    }
    let text = template.text.clone();
    let mut written = Vec::new();
    for member in members {
        let here = child(at, &member.name);
        let node = match &member.node {
            Node::Literal(literal) => Out::Str(text.clone(), literal.as_bytes().to_vec()),
            Node::Bare(bare) => Out::Raw(bare.as_bytes().to_vec()),
            Node::Slot {
                role: SlotRole::Integer,
                ..
            } => {
                let Some(integer) = value.get(&member.name).and_then(Json::as_integer) else {
                    return Err(format!("{here}: no integer for the slot"));
                };
                Out::Raw(integer.to_string().into_bytes())
            }
            Node::Slot { role, .. } => {
                let Some(string) = value.get(&member.name).and_then(Json::as_str) else {
                    return Err(format!("{here}: no string for the slot"));
                };
                if *role == SlotRole::Text {
                    Out::Str(text.clone(), json_escaped(string))
                } else {
                    Out::Str(text.clone(), string.as_bytes().to_vec())
                }
            }
            Node::Encoded(_) => {
                // The fixture holds the encoded member as a slot of strict
                // base64url: that it encodes the bytes of its nested
                // recipe is the builder's, which a miniature witnesses.
                let Some(string) = value.get(&member.name).and_then(Json::as_str) else {
                    return Err(format!("{here}: no string for the encoded container"));
                };
                if !is_strict_b64u(string.as_bytes()) {
                    return Err(format!(
                        "{here}: the encoded container is no strict base64url"
                    ));
                }
                Out::Str(text.clone(), string.as_bytes().to_vec())
            }
            Node::Object(inner) => {
                let Some(object) = value.get(&member.name) else {
                    return Err(format!("{here}: no member for the nested object"));
                };
                fixture_object(library, template, inner, object, &here, depth + 1)?
            }
            Node::Entries { members, .. } => {
                let Some(items) = value.get(&member.name).and_then(Json::as_array) else {
                    return Err(format!("{here}: no array for the entries"));
                };
                let mut outs = Vec::new();
                for (position, item) in items.iter().enumerate() {
                    outs.push(fixture_object(
                        library,
                        template,
                        members,
                        item,
                        &index(&here, position),
                        depth,
                    )?);
                }
                Out::Array(text.clone(), outs)
            }
            Node::Template(nested) => {
                let Some(inner) = library.templates.get(nested) else {
                    return Err(format!("{here}: `{nested}` is no template"));
                };
                let Some(object) = value.get(&member.name) else {
                    return Err(format!("{here}: no member for the nested container"));
                };
                fixture_object(library, inner, &inner.members, object, &here, depth + 1)?
            }
        };
        written.push((member.name.clone(), node));
    }
    Ok(Out::Object(text, written))
}

/// One signer of the manifest, as lint rule 8 reads it.
#[derive(Debug, Clone)]
pub struct Signer {
    pub kinds: Vec<&'static str>,
    pub held_for: Option<String>,
    /// `kid` by algorithm.
    pub kids: BTreeMap<String, String>,
    /// The raw public key, base64url, by algorithm.
    pub raw: BTreeMap<String, String>,
    /// The role a root's signer holds, or the organisation an
    /// organisation's signer belongs to.
    pub role: Option<String>,
    pub org: Option<String>,
}

/// The document kinds a signer's role signs (record 0002, rule 1.1): role
/// `root` signs the root and the delegations, `snapshot` the snapshots,
/// `release` the release manifests, an organisation its profiles.
pub fn kinds_of(issuer: &Json) -> Vec<&'static str> {
    match issuer.get("role").and_then(Json::as_str) {
        Some("root") => vec!["equipage-root-v1+json", "equipage-delegation-v1+json"],
        Some("snapshot") => vec!["equipage-snapshot-v1+json"],
        Some("release") => vec!["equipage-release-v1+json"],
        Some(_) => Vec::new(),
        None if issuer.get("org").is_some() => vec!["equipage-profile-v1+json"],
        None => Vec::new(),
    }
}

/// The signers of `keys/test/manifest.json`, by identifier; `None` when it
/// cannot be read, which `conformance:crypto` reports.
pub fn signers(dir: &Path) -> Option<BTreeMap<String, Signer>> {
    let manifest = reader::read_file(&dir.join(crate::crypto::MANIFEST), Role::Registry).ok()?;
    let mut signers = BTreeMap::new();
    for signer in manifest.get("signers")?.as_array()? {
        let id = signer.get("id")?.as_str()?.to_string();
        let mut kids = BTreeMap::new();
        let mut raw = BTreeMap::new();
        for (alg, key) in signer.get("keys")?.as_object()? {
            kids.insert(alg.clone(), key.get("kid")?.as_str()?.to_string());
            if let Some(text) = key.get("raw").and_then(Json::as_str) {
                raw.insert(alg.clone(), text.to_string());
            }
        }
        let issuer = signer.get("issuer")?;
        let text = |name: &str| issuer.get(name).and_then(Json::as_str).map(str::to_string);
        signers.insert(
            id,
            Signer {
                kinds: kinds_of(signer.get("issuer")?),
                held_for: signer
                    .get("held_for")
                    .and_then(Json::as_str)
                    .map(str::to_string),
                kids,
                raw,
                role: text("role"),
                org: text("org"),
            },
        );
    }
    Some(signers)
}

/// Whether `bytes` are base64url of the strict form of record 0002, rule
/// 1.3: the alphabet, no padding, zero unused bits.
pub fn is_strict_b64u(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes)
        .ok()
        .and_then(from_b64u)
        .is_some()
}

/// The value a segment of another form holds, by the five forms of record
/// 0002, rule 1.3: ASCII white space and line breaks removed, trailing `=`
/// removed, the characters `+` and `/` of the standard alphabet read as `-`
/// and `_`, and unused bits that are not zero allowed. `None` when what is
/// left is no base64url the lint can read: such a segment holds no value to
/// compare. `bytes` are the string as JSON reads it; the bytes of a segment
/// are read by [`value_of_segment`].
pub(crate) fn value_of_form(bytes: &[u8]) -> Option<Vec<u8>> {
    let kept: Vec<u8> = bytes
        .iter()
        .copied()
        .filter(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0c))
        .map(|byte| match byte {
            b'+' => b'-',
            b'/' => b'_',
            other => other,
        })
        .collect();
    let text = std::str::from_utf8(&kept).ok()?.trim_end_matches('=');
    let engine = base64::engine::GeneralPurpose::new(
        &base64::alphabet::URL_SAFE,
        base64::engine::GeneralPurposeConfig::new()
            .with_decode_allow_trailing_bits(true)
            .with_decode_padding_mode(base64::engine::DecodePaddingMode::RequireNone),
    );
    engine.decode(text).ok()
}

/// The value of a segment of another form, whose bytes stand between the
/// quotes of a JSON string as they are written: a line break, a carriage
/// return and a tab are their escapes `\n`, `\r` and `\t`. A raw control
/// character makes the container no JSON text (RFC 8259, section 7), which is
/// another refusal than that of record 0002, rule 1.3: such a segment holds
/// no value.
pub(crate) fn value_of_segment(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.iter().any(|byte| *byte < 0x20) {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let read = text
        .replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t");
    value_of_form(read.as_bytes())
}

fn is_root_literal(bytes: &[u8]) -> bool {
    bytes.len() == 96
        && bytes
            .iter()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// A signature kept over an input its vector's twin changes, found by the
/// recipe share of lint rule 4 in a twin pair that is clean: the entry, the
/// header member the change alters when it alters exactly one (`alg`, `kid`
/// or `typ`), and the vector it is kept for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptSignature {
    /// The recipe that declares the entry, and its place there.
    pub recipe: String,
    pub at: String,
    pub member: Option<String>,
    pub vector: String,
}

/// What lint rule 8 and the recipe share of rule 7 read beside the library.
pub struct Inputs<'a> {
    pub dir: &'a Path,
    pub registry: &'a Registry,
    pub signers: Option<&'a BTreeMap<String, Signer>>,
    /// Each vector by identifier, as the rules on recipes see it.
    pub vectors: &'a BTreeMap<String, VectorRecipes>,
}

/// A vector as the rules on recipes see it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VectorRecipes {
    /// Its `kind`.
    pub kind: String,
    /// The recipes its byte places name, expected trees too ([`assemblies`]).
    pub assembled: Vec<String>,
    /// The recipes its byte inputs name, those a runner builds before the
    /// operation runs ([`assembled_inputs`]).
    pub inputs: Vec<String>,
    /// Its sibling in the other order, the `permutation_of` it names.
    pub sibling: Option<String>,
}

/// What the rules judged.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Judged {
    pub templates: usize,
    pub recipes: usize,
    pub entries: usize,
    pub siblings: usize,
    pub assembled: usize,
    /// The largest assembled bundle, in bytes, and its recipe.
    pub largest_bundle: Option<(usize, String)>,
}

/// Lint rule 8 but its derivations, and the recipe share of rule 7.
pub fn check(
    library: &Library,
    inputs: &Inputs<'_>,
    digester: &mut dyn Digester,
    out: &mut Outcome,
) -> Result<Judged, String> {
    let mut judged = Judged::default();
    let finding = |out: &mut Outcome, path: &str, rule: &'static str, detail: String| {
        out.violations
            .push(Violation::new(shown(path), rule, detail));
    };
    for template in library.templates.values() {
        judged.templates += 1;
        let fixture = &template.fixture;
        if !fixture.starts_with("format/fixtures/") || !library.found.contains(fixture) {
            finding(
                out,
                &template.path,
                RULE_ASSEMBLY,
                format!("/fixture: `{fixture}` is no file under format/fixtures/"),
            );
            continue;
        }
        let bytes = std::fs::read(inputs.dir.join(fixture))
            .map_err(|error| format!("cannot read {}: {error}", shown(fixture)))?;
        let document = match reader::parse_bytes(&bytes, Role::FormatFixture) {
            Ok(document) => document,
            Err(error) => {
                finding(
                    out,
                    &template.path,
                    RULE_ASSEMBLY,
                    format!("/fixture: `{fixture}` does not read: {error}"),
                );
                continue;
            }
        };
        match from_fixture(library, template, &document) {
            Ok(tree) => {
                let assembled = assembled::fill(&tree);
                if assembled.as_bytes() != bytes.as_slice() {
                    finding(
                        out,
                        &template.path,
                        RULE_ASSEMBLY,
                        format!(
                            "applied to the segments of `{fixture}`, the template gives {} bytes that differ from the fixture's {} at byte {}",
                            assembled.as_bytes().len(),
                            bytes.len(),
                            first_difference(assembled.as_bytes(), &bytes)
                        ),
                    );
                }
            }
            Err(error) => finding(
                out,
                &template.path,
                RULE_ASSEMBLY,
                format!("`{fixture}` does not fill the skeleton: {error}"),
            ),
        }
    }

    let mut named_segments = BTreeSet::new();
    let mut generated = BTreeSet::new();
    let mut builds = BTreeMap::new();
    for recipe in library.recipes.values() {
        let built = library.build(inputs.dir, &recipe.id);
        for slot in &built.slots {
            if slot.role.is_segment()
                && let Some(segment) = slot.fill.get("segment").and_then(Json::as_str)
            {
                named_segments.insert(segment.to_string());
                if let Some(role) = generated_role(segment) {
                    generated.insert((segment.to_string(), role.word(), slot.bytes.clone()));
                }
            }
        }
        builds.insert(recipe.id.clone(), built);
    }
    // Hash the actual slot bytes, not a second read or a decoded signature.
    if !generated.is_empty() {
        let (names, bytes): (Vec<_>, Vec<_>) = generated
            .into_iter()
            .map(|(path, role, bytes)| ((path, role), bytes))
            .unzip();
        let digests = digester.sha384_of(&bytes)?;
        for ((path, role), digest) in names.into_iter().zip(digests) {
            if path != format!("{SEGMENTS}{role}/{digest}.b64u") {
                finding(
                    out,
                    &path,
                    RULE_ASSEMBLY,
                    format!(
                        "generated segment name does not match SHA-384 `{digest}` of its stored bytes"
                    ),
                );
            }
        }
    }
    let mut root_preimages: Vec<RootPreimage> = Vec::new();
    let mut digest_checks: Vec<DigestCheck> = Vec::new();
    for recipe in library.recipes.values() {
        judged.recipes += 1;
        let built = &builds[&recipe.id];
        let path = recipe.path.as_str();
        for (owner, detail) in &built.findings {
            if owner == &recipe.id {
                finding(out, path, RULE_ASSEMBLY, detail.clone());
            }
        }
        free_shape_rules(library, inputs, recipe, out);
        for slot in built.slots.iter().filter(|slot| slot.recipe == recipe.id) {
            slot_rules(
                inputs,
                slot,
                built.waived.contains(&slot.pointer),
                path,
                out,
                &mut root_preimages,
            )?;
        }
        for entry in built
            .entries
            .iter()
            .filter(|entry| entry.recipe == recipe.id)
        {
            judged.entries += 1;
            entry_rules(library, inputs, recipe, entry, out);
        }
        if built.findings.is_empty() {
            view_rules(library, inputs, recipe, built, out);
            digest_rules(inputs, recipe, built, out, &mut digest_checks)?;
        }
        if let (Some(pinned), Some(assembled)) = (recipe.pinned(), built.assembled()) {
            if !library.found.contains(pinned) {
                finding(
                    out,
                    path,
                    RULE_ASSEMBLY,
                    format!("/pinned: `{pinned}` is no file of the tree"),
                );
            } else {
                let bytes = std::fs::read(inputs.dir.join(pinned))
                    .map_err(|error| format!("cannot read {}: {error}", shown(pinned)))?;
                if bytes != assembled.as_bytes() {
                    finding(
                        out,
                        path,
                        RULE_ASSEMBLY,
                        format!(
                            "/pinned: the recipe assembles {} bytes that differ from the {} of `{pinned}` at byte {}",
                            assembled.as_bytes().len(),
                            bytes.len(),
                            first_difference(assembled.as_bytes(), &bytes)
                        ),
                    );
                }
            }
        }
        if recipe.template() == "bundle/1"
            && let Some(assembled) = built.assembled()
        {
            let len = assembled.as_bytes().len();
            if judged
                .largest_bundle
                .as_ref()
                .is_none_or(|(most, _)| len > *most)
            {
                judged.largest_bundle = Some((len, recipe.id.clone()));
            }
        }
        if sibling_rules(library, recipe, built, &builds, out) {
            judged.siblings += 1;
        }
    }
    // The root slots: each literal is the fingerprint of its root payload.
    if !root_preimages.is_empty() {
        let preimages: Vec<Vec<u8>> = root_preimages
            .iter()
            .map(|root| root.preimage.clone())
            .collect();
        let digests = digester.sha384_of(&preimages)?;
        for (root, digest) in root_preimages.iter().zip(digests) {
            let literal = &root.literal;
            match root.form.as_deref() {
                None if &digest != literal => finding(
                    out,
                    &root.path,
                    RULE_ASSEMBLY,
                    format!(
                        "the root literal `{literal}` is not the fingerprint `{digest}` of its root payload (record 0002, rule 3.1)"
                    ),
                ),
                Some(form) if malformed_root(form, &digest).as_ref() != Some(literal) => finding(
                    out,
                    &root.path,
                    RULE_ASSEMBLY,
                    format!(
                        "the root literal `{literal}` is not the `{form}` form of the fingerprint `{digest}` of its root payload (record 0007, section 2, rule 6)"
                    ),
                ),
                _ => {}
            }
        }
    }
    // The digest slots: each literal is the SHA-384 of its source.
    if !digest_checks.is_empty() {
        let preimages: Vec<Vec<u8>> = digest_checks
            .iter()
            .map(|check| check.preimage.clone())
            .collect();
        let digests = digester.sha384_of(&preimages)?;
        for (check, digest) in digest_checks.iter().zip(digests) {
            if digest != check.literal {
                finding(
                    out,
                    &check.path,
                    RULE_ASSEMBLY,
                    format!(
                        "/fill{}: the digest `{}` is not the SHA-384 `{digest}` of {} (record 0007, section 2, rule 6)",
                        check.at, check.literal, check.what
                    ),
                );
            }
        }
    }
    for file in library
        .found
        .iter()
        .filter(|file| file.starts_with(SEGMENTS))
    {
        if !named_segments.contains(file) {
            finding(
                out,
                file,
                RULE_ASSEMBLY,
                "a file under segments/ that no recipe names".to_string(),
            );
        }
    }
    Ok(judged)
}

/// A digest slot read: the recipe it is in, its place, the literal written,
/// what it is the digest of and the bytes of that source.
struct DigestCheck {
    path: String,
    at: String,
    literal: String,
    what: String,
    preimage: Vec<u8>,
}

/// The clear view of what a recipe writes, the value a reader of the
/// document would read, built from its fill and never from the assembled
/// bytes: `None` for a template that holds segments, entries or nested
/// templates, which a schema fixture judges instead.
pub fn clear_view(members: &[Member], fill: &Json, built: &Built, pointer: &str) -> Option<Json> {
    let mut view = Vec::new();
    for member in members {
        let here = child(pointer, &member.name);
        let value = fill.get(&member.name);
        let node = match &member.node {
            Node::Literal(literal) => Json::String(literal.clone()),
            Node::Bare(bare) => Json::Integer(bare.parse().ok()?),
            Node::Slot { role, .. } => {
                let value = value?;
                match role {
                    SlotRole::Text => Json::String(value.get("text")?.as_str()?.to_string()),
                    SlotRole::Integer => Json::Integer(value.get("integer")?.as_integer()?),
                    SlotRole::Root | SlotRole::Digest => {
                        Json::String(value.get("literal")?.as_str()?.to_string())
                    }
                    SlotRole::Payload | SlotRole::Protected | SlotRole::Signature => return None,
                }
            }
            Node::Encoded(_) => {
                let encoded = built.encoded.iter().find(|held| held.pointer == here)?;
                Json::String(
                    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&encoded.bytes),
                )
            }
            Node::Object(inner) => clear_view(inner, value?, built, &here)?,
            Node::Entries { .. } | Node::Template(_) => return None,
        };
        view.push((member.name.clone(), node));
    }
    Some(Json::Object(view))
}

/// A template whose document a recipe writes in clear: one of text,
/// integer or digest slots.
fn writes_in_clear(members: &[Member]) -> bool {
    members.iter().any(|member| match &member.node {
        Node::Slot { role, .. } => {
            matches!(role, SlotRole::Text | SlotRole::Integer | SlotRole::Digest)
        }
        Node::Object(inner) => writes_in_clear(inner),
        _ => false,
    })
}

/// A recipe that writes a document in clear: its view validates against
/// the template's schema, and each text slot keeps the bound of its bytes
/// as written (record 0007, section 2, rule 1).
fn view_rules(
    library: &Library,
    inputs: &Inputs<'_>,
    recipe: &Recipe,
    built: &Built,
    out: &mut Outcome,
) {
    let Some(template) = library.templates.get(recipe.template()) else {
        return;
    };
    if !writes_in_clear(&template.members) {
        return;
    }
    let path = shown(&recipe.path);
    for slot in built
        .slots
        .iter()
        .filter(|slot| slot.recipe == recipe.id && slot.role == SlotRole::Text)
    {
        if let Some(bound) = slot.max_bytes
            && slot.bytes.len() > bound
        {
            out.violations.push(Violation::new(
                &path,
                RULE_ASSEMBLY,
                format!(
                    "/fill{}: the text is written in {} bytes, over its bound of {bound} (record 0006, section 3)",
                    slot.at,
                    slot.bytes.len()
                ),
            ));
        }
    }
    let fill = recipe.document.get("fill").unwrap_or(&Json::Null);
    let Some(view) = clear_view(&template.members, fill, built, "") else {
        return;
    };
    match inputs
        .registry
        .validate(&template.schema, &view, Context::default())
    {
        Ok(failures) => {
            for failure in failures {
                out.violations.push(Violation::new(
                    &path,
                    RULE_ASSEMBLY,
                    format!(
                        "the document the recipe writes fails `{}` at `{}`: `{}`: {}",
                        template.schema, failure.at, failure.keyword, failure.detail
                    ),
                ));
            }
        }
        Err(error) => out.violations.push(Violation::new(
            &path,
            RULE_ASSEMBLY,
            format!(
                "`{}` cannot judge the document the recipe writes: {error}",
                template.schema
            ),
        )),
    }
}

/// The source of each digest slot of `recipe`: the bytes of the encoded
/// member `of` names, or the payload of the envelope of that kind, its own
/// or a payload file of the same kind, which the slot always names
/// (record 0007, section 2, rule 6).
fn digest_rules(
    inputs: &Inputs<'_>,
    recipe: &Recipe,
    built: &Built,
    out: &mut Outcome,
    checks: &mut Vec<DigestCheck>,
) -> Result<(), String> {
    let path = shown(&recipe.path);
    for slot in built
        .slots
        .iter()
        .filter(|slot| slot.recipe == recipe.id && slot.role == SlotRole::Digest)
    {
        let mut finding = |detail: String| {
            out.violations.push(Violation::new(
                &path,
                RULE_ASSEMBLY,
                format!("/fill{}: {detail}", slot.at),
            ));
        };
        let of = slot.of.as_deref().unwrap_or("");
        let source = slot.fill.get("source");
        let literal = String::from_utf8_lossy(&slot.bytes).into_owned();
        if of == "bundle" {
            if source.is_some() {
                finding("a digest of the bundle names no `source`: it is always the bytes of the encoded member beside it".to_string());
                continue;
            }
            let place = beside(&slot.pointer, of);
            let Some(encoded) = built.encoded.iter().find(|held| held.pointer == place) else {
                finding(format!("no encoded member `{of}` beside the digest"));
                continue;
            };
            checks.push(DigestCheck {
                path: recipe.path.clone(),
                at: slot.at.clone(),
                literal,
                what: format!("the bytes `{}` assembles", encoded.nested),
                preimage: encoded.bytes.clone(),
            });
            continue;
        }
        let Some(source) = source else {
            finding(format!(
                "the digest of the {of} payload names no `source`: it is written, `own` or a payload file, never implicit"
            ));
            continue;
        };
        let own = built
            .encoded
            .iter()
            .find(|held| held.recipe == recipe.id)
            .and_then(|encoded| {
                let place = format!("{}/{of}/payload", encoded.pointer);
                built.slots.iter().find(|held| held.pointer == place)
            })
            .and_then(|payload| payload.fill.get("clear").and_then(Json::as_str));
        let Some(own) = own else {
            finding(format!("no {of} payload in the encoded bundle"));
            continue;
        };
        let own_bytes = std::fs::read(inputs.dir.join(own))
            .map_err(|error| format!("cannot read {}: {error}", shown(own)))?;
        let (file, preimage) = if source.as_str() == Some("own") {
            (own.to_string(), own_bytes)
        } else {
            let file = source.get("payload").and_then(Json::as_str).unwrap_or("");
            if !file.starts_with("payloads/") || !inputs.dir.join(file).is_file() {
                finding(format!("`{file}` is no payload file under payloads/"));
                continue;
            }
            let bytes = std::fs::read(inputs.dir.join(file))
                .map_err(|error| format!("cannot read {}: {error}", shown(file)))?;
            if bytes == own_bytes {
                finding(format!(
                    "the payload `{file}` is the {of} payload of the encoded bundle: that source is `own`"
                ));
                continue;
            }
            let kind = |bytes: &[u8]| {
                reader::parse_bytes(bytes, Role::Payload)
                    .ok()
                    .and_then(|document| {
                        document
                            .get("schema")
                            .and_then(Json::as_str)
                            .map(str::to_string)
                    })
            };
            if kind(&bytes).is_none() || kind(&bytes) != kind(&own_bytes) {
                finding(format!(
                    "the payload `{file}` is not of the kind of the {of} payload `{own}`"
                ));
                continue;
            }
            (file.to_string(), bytes)
        };
        checks.push(DigestCheck {
            path: recipe.path.clone(),
            at: slot.at.clone(),
            literal,
            what: format!("the {of} payload `{file}`"),
            preimage,
        });
    }
    Ok(())
}

/// The schema of a root document.
pub const ROOT_SCHEMA: &str = "urn:equipage:contract:root:1";

/// Why `root` is no root document of its schema: each failure in words,
/// or why the schema cannot judge it; empty when it validates.
pub fn root_failures(registry: &Registry, root: &Json) -> Vec<String> {
    match registry.validate(ROOT_SCHEMA, root, Context::default()) {
        Ok(failures) => failures
            .iter()
            .map(|failure| {
                format!(
                    "{}: `{}`: {}",
                    if failure.at.is_empty() {
                        "(root)"
                    } else {
                        failure.at.as_str()
                    },
                    failure.keyword,
                    failure.detail
                )
            })
            .collect(),
        Err(error) => vec![format!("`{ROOT_SCHEMA}` cannot judge it: {error}")],
    }
}

fn first_difference(left: &[u8], right: &[u8]) -> usize {
    left.iter()
        .zip(right)
        .position(|(a, b)| a != b)
        .unwrap_or(left.len().min(right.len()))
}

/// Whether an operation appends JSON white space alone: the container is
/// then accepted (record 0002, rule 3.1), under other bytes.
fn appends_white_space(operation: &Json) -> bool {
    operation.get("op").and_then(Json::as_str) == Some("bytes-appended")
        && operation
            .get("text")
            .and_then(Json::as_str)
            .is_some_and(|text| {
                !text.is_empty()
                    && text
                        .bytes()
                        .all(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
            })
}

fn free_shape_rules(library: &Library, inputs: &Inputs<'_>, recipe: &Recipe, out: &mut Outcome) {
    let path = shown(&recipe.path);
    let accepted = recipe.document.get("operation").is_some() && !recipe.is_free_shape();
    match (recipe.document.get("operation").is_some(), recipe.fixture()) {
        (false, None) => {}
        (true, None) if accepted => {}
        (true, Some(_)) if accepted => out.violations.push(Violation::new(
            &path,
            RULE_ASSEMBLY,
            "/fixture: JSON white space after a container is accepted: its recipe names no reject fixture",
        )),
        (true, None) | (false, Some(_)) => out.violations.push(Violation::new(
            &path,
            RULE_ASSEMBLY,
            "`operation` and `fixture` go together: a free-shape recipe names the reject fixture of its operation, and a standard recipe neither",
        )),
        (true, Some(fixture)) => {
            let Some(template) = library.templates.get(recipe.template()) else {
                return;
            };
            let folder = template
                .fixture
                .rsplit_once('/')
                .map(|(folder, _)| folder)
                .unwrap_or("");
            let fits = fixture
                .strip_prefix(folder)
                .and_then(|rest| rest.strip_prefix('/'))
                .is_some_and(|name| name.starts_with("reject-") && !name.contains('/'));
            if !fits || !library.found.contains(fixture) {
                out.violations.push(Violation::new(
                    &path,
                    RULE_ASSEMBLY,
                    format!("/fixture: `{fixture}` is no reject fixture of `{}` under {folder}/", recipe.template()),
                ));
            } else if let Some(operation) = recipe.document.get("operation")
                && let Some(detail) = fixture_binding(
                    inputs,
                    template,
                    fixture,
                    operation,
                    recipe.document.get("fill").unwrap_or(&Json::Null),
                )
            {
                out.violations.push(Violation::new(
                    &path,
                    RULE_ASSEMBLY,
                    format!("/fixture: `{fixture}` is no reject fixture of the operation: {detail}"),
                ));
            }
        }
    }
    // The golden envelope is the one container committed whole (record
    // 0007, section 2, rule 3): no other recipe pins bytes.
    if !recipe.is_free_shape() && recipe.pinned().is_some() && recipe.id != PINNED_RECIPE {
        out.violations.push(Violation::new(
            &path,
            RULE_ASSEMBLY,
            format!("/pinned: `{PINNED_RECIPE}` is the one recipe that pins its bytes"),
        ));
    }
    if recipe.is_free_shape() && recipe.pinned().is_some() {
        out.violations.push(Violation::new(
            &path,
            RULE_ASSEMBLY,
            "/pinned: a free-shape recipe pins no bytes: only the golden envelope is committed whole",
        ));
    }
}

/// The value an operation holds, read as exactly one JSON value by the
/// lint's reader: trailing bytes, or no value at all, are no value.
fn operation_value(operation: &Json) -> Result<Json, String> {
    let text = operation.get("value").and_then(Json::as_str).unwrap_or("");
    reader::parse_bytes(text.as_bytes(), Role::Payload)
        .map_err(|error| format!("`{text}` is not one JSON value: {error}"))
}

/// What kind of object a place of a container is: the root, a nested
/// container (a member the template fills by another template), the array
/// of entries, an entry, or a member.
fn place_kind(template: &Template, pointer: &str) -> &'static str {
    let tokens: Vec<&str> = pointer.split('/').skip(1).collect();
    match tokens.as_slice() {
        [] => "the container",
        [.., "signatures", number] if number.bytes().all(|byte| byte.is_ascii_digit()) => {
            "an entry"
        }
        [.., "signatures"] => "the array of entries",
        [name]
            if template
                .members
                .iter()
                .any(|member| member.name == *name && matches!(member.node, Node::Template(_))) =>
        {
            "a nested container"
        }
        _ => "a member",
    }
}

/// Why `fixture` is no witness of the one fault the operation makes, which the
/// lint's reader refuses, when it is not: the member `name` written twice, or
/// bytes after the container when there is no name. Read past that fault, the
/// fixture is a whole container its schema accepts (section 2, rule 3).
fn reader_refusal(
    inputs: &Inputs<'_>,
    template: &Template,
    fixture: &str,
    name: Option<&str>,
) -> Option<String> {
    let twice = |name: &str| format!("the member `{name}` written twice in one object");
    let after = "bytes after the container".to_string();
    let owed = name.map_or(after.clone(), twice);
    let past = match std::fs::read(inputs.dir.join(fixture))
        .map_err(|error| error.to_string())
        .and_then(|bytes| reader::read_past(&bytes))
    {
        Ok(past) => past,
        Err(error) => return Some(format!("it does not read: {error}")),
    };
    let mut found: Vec<String> = past.repeated.iter().map(|name| twice(name)).collect();
    found.extend(past.trailing.then_some(after));
    if found != [owed.as_str()] {
        return Some(format!(
            "it owes {owed} and no other fault, and it holds {}",
            if found.is_empty() {
                "neither a member written twice nor bytes after the container".to_string()
            } else {
                found.join(", ")
            }
        ));
    }
    match inputs
        .registry
        .validate(&template.schema, &past.value, Context::default())
    {
        Ok(failures) => failures.first().map(|failure| {
            format!(
                "without {owed}, `{}` still refuses it by `{}` at `{}`: it is no whole container",
                template.schema, failure.keyword, failure.at
            )
        }),
        Err(error) => Some(format!("`{}` cannot judge it: {error}", template.schema)),
    }
}

/// Why `fixture` is no reject fixture of `operation`, when it is not: the
/// container schema refuses it, by the keyword the operation breaks, at the
/// kind of place the operation names (a member added where the schema
/// allows none, a member or an entry removed where it requires one, a slot
/// of another form, a value of another type). No schema keyword shows a member
/// repeated or bytes appended: the lint's reader refuses their fixture, for
/// that very fault. An entry repeated leaves a container the schema and the
/// reader accept, and binds nothing.
fn fixture_binding(
    inputs: &Inputs<'_>,
    template: &Template,
    fixture: &str,
    operation: &Json,
    fill: &Json,
) -> Option<String> {
    let word = operation.get("op").and_then(Json::as_str).unwrap_or("");
    let at = operation.get("at").and_then(Json::as_str).unwrap_or("");
    let name = at.rsplit('/').next().unwrap_or("");
    let keywords: &[&str] = match word {
        "member-added" => &["additionalProperties"],
        "member-removed" => &["required", "minItems"],
        "slot-form" => &["pattern"],
        "literal-replaced" => &["const", "enum"],
        "value-replaced" => &["type", "minItems"],
        "member-repeated" if entry_index(name).is_none() => {
            return reader_refusal(inputs, template, fixture, Some(name));
        }
        "bytes-appended" => return reader_refusal(inputs, template, fixture, None),
        _ => return None,
    };
    let document = match reader::read_file(&inputs.dir.join(fixture), Role::FormatFixture) {
        Ok(document) => document,
        Err(error) => return Some(format!("it does not read: {error}")),
    };
    let failures = match inputs
        .registry
        .validate(&template.schema, &document, Context::default())
    {
        Ok(failures) => failures,
        Err(error) => return Some(format!("`{}` cannot judge it: {error}", template.schema)),
    };
    if failures.is_empty() {
        return Some(format!("`{}` accepts it", template.schema));
    }
    // One operation, one fault: a second place refused is a second fault.
    if let Some(second) = failures.iter().find(|found| found.at != failures[0].at) {
        return Some(format!(
            "`{}` refuses it at `{}` and at `{}`: the operation makes one fault",
            template.schema, failures[0].at, second.at
        ));
    }
    // A literal replaced: the fixture holds the operation's value at the member,
    // so that its refusal by the schema is the refusal of the recipe's own value.
    if word == "literal-replaced"
        && let Ok(value) = operation_value(operation)
        && !document.pointer(at).is_some_and(|held| held.same(&value))
    {
        return Some(format!(
            "the fixture holds another value at `{at}` than the operation's: its refusal is not the refusal of the value the recipe writes"
        ));
    }
    // A value replaced: the same, at the place of each refusal, since the entry
    // the operation names stands elsewhere in the fixture.
    if word == "value-replaced"
        && let Ok(value) = operation_value(operation)
        && let Some(failure) = failures.iter().find(|failure| {
            !document
                .pointer(&failure.at)
                .is_some_and(|held| held.same(&value))
        })
    {
        return Some(format!(
            "the fixture is refused at `{}`, where it does not hold the value of the operation",
            failure.at
        ));
    }
    let parent = |pointer: &str| {
        pointer
            .rsplit_once('/')
            .map(|(parent, _)| parent.to_string())
            .unwrap_or_default()
    };
    let last = |pointer: &str| pointer.rsplit('/').next().unwrap_or("").to_string();
    for failure in &failures {
        let fits = keywords.contains(&failure.keyword)
            && match word {
                // The member the fixture adds is the one of the operation, at an
                // object of the same kind: a name the schema defines has no such
                // failure in any fixture.
                "member-added" => {
                    place_kind(template, &parent(&failure.at)) == place_kind(template, at)
                        && failure.subject.as_deref()
                            == operation.get("name").and_then(Json::as_str)
                }
                "member-removed" => {
                    place_kind(template, &failure.at) == place_kind(template, &parent(at))
                        && if last(at).parse::<usize>().is_ok() {
                            // An entry of an array: the array that remains holds as
                            // many items as the fixture's at its refusal.
                            let remains = fill
                                .pointer(&parent(at))
                                .and_then(Json::as_array)
                                .map(|items| items.len().saturating_sub(1));
                            failure.keyword == "minItems"
                                && remains
                                    == document
                                        .pointer(&failure.at)
                                        .and_then(Json::as_array)
                                        .map(<[Json]>::len)
                        } else {
                            // A member of an object: the one the fixture lacks.
                            failure.keyword == "required"
                                && failure.subject.as_deref() == Some(last(at).as_str())
                        }
                }
                // An entry replaced: the same kind of place, since the sibling
                // in the other order names it by another index.
                "value-replaced" if entry_index(name).is_some() => {
                    place_kind(template, &failure.at) == place_kind(template, at)
                }
                _ => last(&failure.at) == last(at),
            };
        if !fits {
            return Some(format!(
                "`{word}` at `{at}` is bound to a refusal by {} at {}, and the schema refuses it by `{}` at `{}`",
                keywords
                    .iter()
                    .map(|word| format!("`{word}`"))
                    .collect::<Vec<_>>()
                    .join(" or "),
                match word {
                    "member-added" => "an object of the kind the operation names",
                    "member-removed" => "the object or array that held the member",
                    _ => "the slot the operation names",
                },
                failure.keyword,
                failure.at
            ));
        }
    }
    None
}

/// A root slot read: the recipe it is in, the literal written, the form
/// that slot holds and the bytes of the root payload it names.
struct RootPreimage {
    path: String,
    literal: String,
    form: Option<String>,
    preimage: Vec<u8>,
}

/// What a form makes of a root fingerprint (record 0007, section 2, rule
/// 6): `uppercase` writes it in capitals, `one-short` drops its last
/// character, `non-hex` replaces its last character by `g`.
fn malformed_root(form: &str, fingerprint: &str) -> Option<String> {
    let mut kept = fingerprint.to_string();
    match form {
        "uppercase" => Some(kept.to_ascii_uppercase()),
        "one-short" => {
            kept.pop()?;
            Some(kept)
        }
        "non-hex" => {
            kept.pop()?;
            kept.push('g');
            Some(kept)
        }
        _ => None,
    }
}

fn slot_rules(
    inputs: &Inputs<'_>,
    slot: &Slot,
    waived: bool,
    path: &str,
    out: &mut Outcome,
    root_preimages: &mut Vec<RootPreimage>,
) -> Result<(), String> {
    let mut finding = |detail: String| {
        out.violations.push(Violation::new(
            shown(path),
            RULE_ASSEMBLY,
            format!("/fill{}: {detail}", slot.at),
        ));
    };
    // A text or an integer slot is judged with its document's view
    // ([`view_rules`]); a digest slot by its source ([`digest_rules`]).
    match slot.role {
        SlotRole::Text | SlotRole::Integer => return Ok(()),
        SlotRole::Digest => {
            if !is_root_literal(&slot.bytes) || waived {
                finding(
                    "the digest is not of its form, 96 lowercase hexadecimal characters"
                        .to_string(),
                );
            }
            return Ok(());
        }
        _ => {}
    }
    let form = if slot.role == SlotRole::Root {
        is_root_literal(&slot.bytes)
    } else {
        is_strict_b64u(&slot.bytes)
    };
    if !form && !waived {
        finding(format!(
            "the {} segment is not of its form ({}), and no `slot-form` operation names it",
            slot.role.word(),
            if slot.role == SlotRole::Root {
                "96 lowercase hexadecimal characters"
            } else {
                "base64url without padding, zero unused bits"
            }
        ));
    }
    if form && waived {
        finding("a `slot-form` operation names a segment of the slot's own form".to_string());
    }
    let decoded = |bytes: &[u8]| {
        if waived {
            value_of_segment(bytes)
        } else {
            std::str::from_utf8(bytes).ok().and_then(from_b64u)
        }
    };
    if waived && slot.role != SlotRole::Root && value_of_segment(&slot.bytes).is_none() {
        finding(format!(
            "the {} segment of another form holds no value the lint can read: removing white space, the escapes `\\n`, `\\r` and `\\t` and the padding, and reading `+` and `/` as `-` and `_`, what is left is no base64url (a raw control character is no JSON text)",
            slot.role.word()
        ));
        return Ok(());
    }
    match slot.role {
        SlotRole::Payload => {
            let clear = slot.fill.get("clear").and_then(Json::as_str).unwrap_or("");
            // Only a stored segment has an independent clear twin to compare.
            if slot.fill.get("segment").is_none() {
                return Ok(());
            }
            let twin = std::fs::read(inputs.dir.join(clear))
                .map_err(|error| format!("cannot read {}: {error}", shown(clear)))?;
            if decoded(&slot.bytes).as_deref() != Some(twin.as_slice()) {
                finding(format!(
                    "the payload segment is not the base64url of its clear twin `{clear}`: nothing readable is hidden from the public guards (record 0007, section 2, rule 4)"
                ));
            }
        }
        SlotRole::Protected => {
            let header = slot.fill.get("header").and_then(Json::as_str).unwrap_or("");
            if decoded(&slot.bytes).as_deref() != Some(header.as_bytes()) {
                finding(
                    "the protected segment is not the base64url of its header literal".to_string(),
                );
            }
        }
        SlotRole::Signature | SlotRole::Text | SlotRole::Integer | SlotRole::Digest => {}
        SlotRole::Root => {
            let part = slot
                .fill
                .get("parts")
                .and_then(Json::as_array)
                .and_then(|parts| parts.first())
                .and_then(|part| part.get("file"))
                .and_then(Json::as_str)
                .unwrap_or("");
            if !part.starts_with("payloads/") || !inputs.dir.join(part).is_file() {
                finding(format!(
                    "the root fingerprint names `{part}`, no root payload under payloads/"
                ));
                return Ok(());
            }
            let bytes = std::fs::read(inputs.dir.join(part))
                .map_err(|error| format!("cannot read {}: {error}", shown(part)))?;
            match reader::parse_bytes(&bytes, Role::Payload) {
                Ok(root) => {
                    for failure in root_failures(inputs.registry, &root) {
                        finding(format!(
                            "`{part}` is no root document of its schema: {failure}"
                        ));
                    }
                    if root.get("kind").and_then(Json::as_str) != Some("test") {
                        finding(format!(
                            "`{part}` is a root that does not say `kind: test`: every root of the vectors is a test root (record 0002, rule 9.3)"
                        ));
                    }
                }
                Err(error) => finding(format!("`{part}` does not read: {error}")),
            }
            // A slot of another form holds a form of the fingerprint, which a
            // `slot-form` operation names (record 0007, section 2, rule 6).
            let form = slot.fill.get("form").and_then(Json::as_str);
            match (waived, form) {
                (true, None) => finding(
                    "a `slot-form` operation names the root slot, and the slot holds no `form`: a malformed root is a form of the fingerprint, computed, never a literal written"
                        .to_string(),
                ),
                (false, Some(form)) => finding(format!(
                    "the root slot holds the form `{form}`, and no `slot-form` operation names it"
                )),
                _ => {}
            }
            if !waived || form.is_some() {
                root_preimages.push(RootPreimage {
                    path: path.to_string(),
                    literal: String::from_utf8_lossy(&slot.bytes).into_owned(),
                    form: form.map(str::to_string),
                    preimage: bytes,
                });
            }
        }
    }
    Ok(())
}

fn entry_rules(
    library: &Library,
    inputs: &Inputs<'_>,
    recipe: &Recipe,
    entry: &Entry,
    out: &mut Outcome,
) {
    let path = shown(&recipe.path);
    // The signatures kept over an input a clean twin pair changes, which the
    // pass of lint rule 4 found for this entry.
    let kept: Vec<KeptSignature> = out
        .summary
        .kept
        .iter()
        .filter(|kept| kept.recipe == recipe.id && kept.at == entry.at)
        .cloned()
        .collect();
    let mut finding = |detail: String| {
        out.violations.push(Violation::new(
            &path,
            RULE_ASSEMBLY,
            format!("/fill{}: {detail}", entry.at),
        ));
    };
    if entry.signs() != entry.template_signs {
        finding(
            "the declared signing input is not the template's: protected, the byte 0x2E, payload, of the same entry (record 0002, rule 1.9)"
                .to_string(),
        );
    }
    if entry.signing_input().is_none() {
        finding("a part of the declared signing input names no slot of the entry".to_string());
    }
    let Some(signer_id) = entry.signer() else {
        return;
    };
    let Some(signers) = inputs.signers else {
        return;
    };
    let Some(signer) = signers.get(signer_id) else {
        finding(format!("`{signer_id}` is no signer of the manifest"));
        return;
    };
    if let Some(vector) = &signer.held_for {
        // A key held for one negative signs for that vector alone.
        match inputs.vectors.get(vector) {
            None => finding(format!(
                "`{signer_id}` is held for `{vector}`, which is no vector"
            )),
            Some(held) if held.kind != "negative" => finding(format!(
                "`{signer_id}` is held for `{vector}`, a {} vector: a key is held for one negative alone",
                held.kind
            )),
            Some(held) => {
                // Every vector that assembles the recipe, directly or
                // through a recipe that names it, is the one it is held for
                // or that vector's sibling in the other order, the same
                // fixture, which rule 7 requires. The held-for vector and
                // its sibling assemble it as an input, the key signing what
                // the negative feeds the core; any other vector reaches it
                // anywhere, an expected tree too.
                let allowed: BTreeSet<&String> = std::iter::once(vector)
                    .chain(held.sibling.as_ref())
                    .collect();
                let reaching: BTreeSet<&String> = inputs
                    .vectors
                    .iter()
                    .filter(|(id, other)| {
                        let names = if allowed.contains(id) {
                            &other.inputs
                        } else {
                            &other.assembled
                        };
                        names.iter().any(|name| {
                            library.build(inputs.dir, name).reached.contains(&recipe.id)
                        })
                    })
                    .map(|(id, _)| id)
                    .collect();
                if reaching.is_disjoint(&allowed) {
                    finding(format!(
                        "`{signer_id}` is held for `{vector}` alone, and `{}` is no recipe that vector or its sibling in the other order assembles",
                        recipe.id
                    ));
                }
                for other in reaching.iter().filter(|other| !allowed.contains(*other)) {
                    finding(format!(
                        "`{signer_id}` is held for `{vector}` alone, and `{other}` assembles `{}` too",
                        recipe.id
                    ));
                }
            }
        }
        return;
    }
    let header = entry
        .header
        .as_deref()
        .and_then(|header| reader::parse_bytes(header.as_bytes(), Role::HeaderLiteral).ok());
    let member = |name: &str| {
        header
            .as_ref()
            .and_then(|header| header.get(name))
            .and_then(Json::as_str)
            .map(str::to_string)
    };
    // Section 4, rule 9 (a): a signature kept over an input its twin changes
    // and declared `fails` is exempt from the duty for the one header member
    // the change alters, for that negative and its sibling alone.
    let mut exempt: Option<&str> = None;
    if !kept.is_empty() && header.is_some() {
        let owners: BTreeSet<&String> = kept.iter().map(|kept| &kept.vector).collect();
        let allowed: BTreeSet<&String> = owners
            .iter()
            .copied()
            .chain(owners.iter().filter_map(|owner| {
                inputs
                    .vectors
                    .get(*owner)
                    .and_then(|vector| vector.sibling.as_ref())
            }))
            .collect();
        let foreign: BTreeSet<&String> = inputs
            .vectors
            .iter()
            .filter(|(id, other)| {
                !allowed.contains(id)
                    && other
                        .assembled
                        .iter()
                        .any(|name| library.build(inputs.dir, name).reached.contains(&recipe.id))
            })
            .map(|(id, _)| id)
            .collect();
        for other in &foreign {
            finding(format!(
                "a signature of `{signer_id}` is kept over an input its negative's twin changes, and `{other}` assembles `{}` too: the exemption of section 4, rule 9 (a) serves that negative and its sibling alone",
                recipe.id
            ));
        }
        let members: BTreeSet<&str> = kept
            .iter()
            .filter_map(|kept| kept.member.as_deref())
            .collect();
        let fails = entry.fill.get("expect").and_then(Json::as_str) == Some("fails");
        if foreign.is_empty()
            && fails
            && members.len() == 1
            && kept.iter().all(|kept| kept.member.is_some())
        {
            exempt = members.into_iter().next();
        }
    }
    let alg = entry.alg();
    let (header_alg, kid, typ) = (member("alg"), member("kid"), member("typ"));
    let detail = if [("alg", &header_alg), ("kid", &kid), ("typ", &typ)]
        .iter()
        .any(|(name, value)| value.is_none() && exempt != Some(name))
    {
        Some("its header literal is no object with the strings `alg`, `kid` and `typ`".to_string())
    } else {
        let mut wrong = Vec::new();
        if exempt != Some("alg") && header_alg.as_deref() != Some(alg) {
            wrong.push(format!(
                "its `alg` is `{}`",
                header_alg.as_deref().unwrap_or("")
            ));
        }
        if exempt != Some("kid") && signer.kids.get(alg) != kid.as_ref() {
            wrong.push("its `kid` is not the key's".to_string());
        }
        if exempt != Some("typ") && !signer.kinds.contains(&typ.as_deref().unwrap_or("")) {
            wrong.push(format!(
                "its `typ` `{}` is no document kind of the signer's role",
                typ.as_deref().unwrap_or("")
            ));
        }
        (!wrong.is_empty()).then(|| wrong.join(", "))
    };
    if let Some(detail) = detail {
        finding(format!(
            "the {alg} key of `{signer_id}` signs for its one signer and role (record 0007, section 4, rule 9), and {detail}: a key that breaks the rule on purpose is held for its one negative in the manifest"
        ));
    }
}

/// The signature entries that remain once the structural operations are
/// done: those not under the place of a `member-removed` or of a
/// `value-replaced` (a nested container or an entry removed, the array of
/// entries emptied, nested recipes' operations included). `Built` keeps
/// them all, the twin comparison and the oracle read them; the order of
/// the entries that remain is what asks a sibling.
fn remaining_entries(built: &Built) -> Vec<&Entry> {
    let removed: Vec<String> = built
        .operations
        .iter()
        .filter(|operation| matches!(operation.word(), "member-removed" | "value-replaced"))
        .map(PlacedOperation::place)
        .collect();
    built
        .entries
        .iter()
        .filter(|entry| {
            !removed.iter().any(|place| {
                entry.pointer == *place || entry.pointer.starts_with(&format!("{place}/"))
            })
        })
        .collect()
}

/// Whether the signature entries of every envelope of `built` are
/// byte-equal in their segments and declarations.
fn same_in_every_order(built: &Built) -> bool {
    let mut by_envelope: BTreeMap<&str, Vec<SiblingEntry>> = BTreeMap::new();
    for entry in remaining_entries(built) {
        by_envelope
            .entry(entry.envelope.as_str())
            .or_default()
            .push((
                entry.fill.clone(),
                entry.signature.clone(),
                entry.protected.clone(),
                entry.header.clone(),
            ));
    }
    by_envelope
        .values()
        .all(|list| list.windows(2).all(|pair| pair[0] == pair[1]))
}

/// `place` with the position of the entry it goes through, if any, taken
/// in the other order: entry `i` of `n` is `n-1-i`.
fn reindexed(place: &str, built: &Built) -> String {
    let mut by_envelope: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in &built.entries {
        *by_envelope.entry(entry.envelope.as_str()).or_default() += 1;
    }
    for (envelope, count) in by_envelope {
        let Some(rest) = place.strip_prefix(&format!("{envelope}/")) else {
            continue;
        };
        let (number, tail) = rest.split_once('/').unwrap_or((rest, ""));
        let Ok(position) = number.parse::<usize>() else {
            continue;
        };
        if position >= count {
            continue;
        }
        let mapped = format!("{envelope}/{}", count - 1 - position);
        return if tail.is_empty() {
            mapped
        } else {
            format!("{mapped}/{tail}")
        };
    }
    place.to_string()
}

/// What a sibling must hold of an entry: its declarations, its signature,
/// its protected segment and its header literal.
type SiblingEntry = (Json, Vec<u8>, Option<Vec<u8>>, Option<String>);

/// The recipe share of lint rule 7; whether a sibling was compared.
fn sibling_rules(
    library: &Library,
    recipe: &Recipe,
    built: &Built,
    builds: &BTreeMap<String, Built>,
    out: &mut Outcome,
) -> bool {
    let path = shown(&recipe.path);
    let mut finding = |detail: String| {
        out.violations
            .push(Violation::new(&path, RULE_ORDER, detail));
    };
    // A recipe that does not assemble is red by rule 8; its entries are
    // not known.
    if built.out.is_none() {
        return false;
    }
    let count = remaining_entries(built).len();
    // Every envelope's entries byte-equal in segments and declarations: the
    // recipe has the same bytes in every order, and no sibling.
    let alike = same_in_every_order(built);
    let Some(sibling) = recipe.permutation_of() else {
        if count >= 2 && !alike {
            finding(format!(
                "{count} signature entries and no `permutation_of`: a recipe with two entries or more has its sibling in the other order"
            ));
        }
        return false;
    };
    if count < 2 {
        finding(format!(
            "/permutation_of: a recipe of {count} signature entry has no other order"
        ));
        return false;
    }
    if alike {
        finding(
            "/permutation_of: the signature entries of every envelope are byte-equal in their segments and declarations: the recipe has the same bytes in every order, and no sibling"
                .to_string(),
        );
        return false;
    }
    if sibling == recipe.id {
        finding("/permutation_of: a recipe is not its own sibling".to_string());
        return false;
    }
    let Some(other) = library.recipes.get(sibling) else {
        if !library.broken.contains(sibling) {
            finding(format!("/permutation_of: `{sibling}` is no recipe"));
        }
        return false;
    };
    if other.permutation_of() != Some(recipe.id.as_str()) {
        finding(format!(
            "/permutation_of: `{sibling}` does not name `{}` back",
            recipe.id
        ));
    }
    let Some(theirs) = builds.get(sibling) else {
        return false;
    };
    if !built.findings.is_empty() || !theirs.findings.is_empty() {
        return false;
    }
    if other.template() != recipe.template() {
        finding(format!(
            "/permutation_of: `{sibling}` is of another template"
        ));
        return true;
    }
    // The graph of operations, nested recipes and their places included,
    // with each place under an array of entries naming the same entry in its
    // new place: the order is read after the operation.
    let operations = |built: &Built, reindex: bool| {
        let mut list: Vec<String> = built
            .operations
            .iter()
            .map(|held| {
                let place = if reindex {
                    reindexed(&held.place(), built)
                } else {
                    held.place()
                };
                // The complete descriptor: the place, every member of the
                // operation but its place, and the fixture.
                let mut members: Vec<String> = held
                    .operation
                    .as_object()
                    .unwrap_or(&[])
                    .iter()
                    .filter(|(name, _)| name != "at")
                    .map(|(name, value)| format!("{name}={value:?}"))
                    .collect();
                members.sort();
                format!(
                    "{place}\u{0}{}\u{0}{}",
                    members.join("\u{0}"),
                    held.fixture.as_deref().unwrap_or("")
                )
            })
            .collect();
        list.sort();
        list
    };
    if operations(built, true) != operations(theirs, false) {
        finding(format!(
            "/permutation_of: the operations of `{sibling}`, with those of the recipes it reaches, are not those of `{}` with each entry they name in its new place, and the same fixtures",
            recipe.id
        ));
    }
    let outside = |built: &Built| {
        let envelopes: BTreeSet<&str> = built
            .entries
            .iter()
            .map(|entry| entry.envelope.as_str())
            .collect();
        built
            .slots
            .iter()
            // The digest of an encoded bundle follows the bytes of its
            // sibling, and rule 8 recomputes it in each recipe.
            .filter(|slot| {
                !envelopes
                    .iter()
                    .any(|envelope| slot.pointer.starts_with(&format!("{envelope}/")))
                    && !(slot.role == SlotRole::Digest && slot.of.as_deref() == Some("bundle"))
            })
            .map(|slot| (slot.pointer.clone(), slot.bytes.clone()))
            .collect::<Vec<_>>()
    };
    if outside(built) != outside(theirs) {
        finding(format!(
            "/permutation_of: `{sibling}` differs outside the signature entries: a sibling holds the same payloads and slots"
        ));
    }
    let entries = |built: &Built| {
        let mut by_envelope: BTreeMap<String, Vec<SiblingEntry>> = BTreeMap::new();
        for entry in remaining_entries(built) {
            by_envelope
                .entry(entry.envelope.clone())
                .or_default()
                .push((
                    entry.fill.clone(),
                    entry.signature.clone(),
                    entry.protected.clone(),
                    entry.header.clone(),
                ));
        }
        by_envelope
    };
    let mine = entries(built);
    let mut reversed = entries(theirs);
    reversed.values_mut().for_each(|list| list.reverse());
    if mine != reversed {
        finding(format!(
            "/permutation_of: `{sibling}` does not hold the same entries in the reverse order, envelope by envelope"
        ));
    }
    true
}

/// The recipes the byte places of `vector` name, with the place of each:
/// every `assemble` among the byte inputs [`crate::lint::byte_inputs`]
/// finds, in its input, its expectation, its steps and its tree. Each is
/// held to its recipe, its length and its digest ([`vector_assemblies`]).
pub fn assemblies(registry: &Registry, vector: &Json) -> Vec<(String, String)> {
    crate::lint::byte_inputs(registry, vector)
        .into_iter()
        .filter_map(|at| {
            let name = vector.pointer(&at)?.get("assemble")?.as_str()?;
            Some((at, name.to_string()))
        })
        .collect()
}

/// The recipes a runner builds before the operation runs, with the place
/// of each: the [`assemblies`] of `vector` outside its expectations. A
/// recipe in an expected tree is an output the runner compares, never an
/// input: it asks for no sibling in the other order (lint rule 7). The
/// sibling vector holds there its sibling recipe when it has two entries
/// or more, the same recipe otherwise: the core stores a bundle in its own
/// input's order, so their `expect` differ there, which lint rule 7 allows
/// for a generation each leaves in place (record 0007, section 3, rule 2,
/// row `permutation_of`).
pub fn assembled_inputs(registry: &Registry, vector: &Json) -> Vec<(String, String)> {
    assemblies(registry, vector)
        .into_iter()
        .filter(|(at, _)| !crate::lint::in_expectation(at))
        .collect()
}

/// Digest and length of each assembled byte input of the vectors: each
/// names a recipe that builds, whose bytes have them, the spaces of a
/// `padding` after them included.
pub fn vector_assemblies(
    library: &Library,
    registry: &Registry,
    dir: &Path,
    vectors: &[(String, Json)],
    digester: &mut dyn Digester,
    out: &mut Outcome,
) -> Result<usize, String> {
    let mut pending = Vec::new();
    // One recipe under one count of spaces is one file, expanded and hashed
    // once however many places hold it.
    let mut held: BTreeMap<(String, usize), usize> = BTreeMap::new();
    let mut preimages: Vec<Vec<u8>> = Vec::new();
    for (path, vector) in vectors {
        for (at, name) in assemblies(registry, vector) {
            if !library.recipes.contains_key(&name) {
                if !library.broken.contains(&name) {
                    out.violations.push(Violation::new(
                        path,
                        RULE_ASSEMBLY,
                        format!("{at}/assemble: `{name}` is no recipe"),
                    ));
                }
                continue;
            }
            let built = library.build(dir, &name);
            let Some(assembled) = built.assembled().filter(|_| built.findings.is_empty()) else {
                continue;
            };
            let holder = vector.pointer(&at);
            let declared_len = holder
                .and_then(|holder| holder.get("len"))
                .and_then(Json::as_integer);
            let declared_digest = holder
                .and_then(|holder| holder.get("sha384"))
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_string();
            // The vector schema bounds the count; a vector it refuses is not
            // assembled.
            let spaces = holder
                .and_then(|holder| holder.get("padding"))
                .and_then(Json::as_integer)
                .and_then(|spaces| usize::try_from(spaces).ok())
                .unwrap_or(0);
            let len = assembled.as_bytes().len() + spaces;
            if declared_len != i64::try_from(len).ok() {
                out.violations.push(Violation::new(
                    path,
                    RULE_ASSEMBLY,
                    if spaces == 0 {
                        format!("{at}/len: `{name}` assembles {len} bytes")
                    } else {
                        format!("{at}/len: `{name}` assembles {len} bytes, its padding of {spaces} included")
                    },
                ));
            }
            let preimage = *held.entry((name.clone(), spaces)).or_insert_with(|| {
                let mut bytes = assembled.as_bytes().to_vec();
                bytes.resize(len, b' ');
                preimages.push(bytes);
                preimages.len() - 1
            });
            pending.push((path.clone(), at, name, declared_digest, preimage));
        }
    }
    let digests = if preimages.is_empty() {
        Vec::new()
    } else {
        digester.sha384_of(&preimages)?
    };
    for (path, at, name, declared, preimage) in &pending {
        let digest = &digests[*preimage];
        if declared != digest {
            out.violations.push(Violation::new(
                path,
                RULE_ASSEMBLY,
                format!("{at}/sha384: `{name}` assembles bytes of SHA-384 `{digest}`"),
            ));
        }
    }
    Ok(pending.len())
}

/// The signature entries the recipes `names` hold, those of the recipes
/// they name included, that have another order; a recipe that does not
/// build holds none, nor one whose entries are the same in every order.
pub fn entry_count(library: &Library, dir: &Path, names: &[String]) -> usize {
    names
        .iter()
        .map(|name| {
            let built = library.build(dir, name);
            // Entries that are the same in every order have no other one.
            if same_in_every_order(&built) {
                0
            } else {
                remaining_entries(&built).len()
            }
        })
        .sum()
}

/// The clear twins of the payload slots of the recipes `names` and of the
/// recipes they name.
pub fn clear_twins(library: &Library, dir: &Path, names: &[String]) -> BTreeSet<String> {
    let mut twins = BTreeSet::new();
    for name in names {
        for slot in library.build(dir, name).slots {
            if slot.role == SlotRole::Payload
                && let Some(clear) = slot.fill.get("clear").and_then(Json::as_str)
            {
                twins.insert(clear.to_string());
            }
        }
    }
    twins
}

/// The place of the member `name` beside the last token of `pointer`.
fn beside(pointer: &str, name: &str) -> String {
    let parent = pointer
        .rsplit_once('/')
        .map(|(parent, _)| parent)
        .unwrap_or("");
    child(parent, name)
}

/// A fill without its file names: two slots of the same bytes and the
/// same declarations are the same slot, whichever file holds them.
fn declared(slot: &Slot) -> Json {
    declared_fill(&slot.fill)
}

fn declared_fill(fill: &Json) -> Json {
    match fill {
        Json::Object(members) => Json::Object(
            members
                .iter()
                .filter(|(name, _)| !matches!(name.as_str(), "segment" | "clear"))
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

/// What a twin holds of an entry: its declaration without file names, its
/// signature, its protected segment and header literal. The payload it
/// signs over is a slot outside the entries, which `compare` holds to the
/// twin's.
type EntryKey = (Json, Vec<u8>, Option<Vec<u8>>, Option<String>);

fn entry_key(entry: &Entry) -> EntryKey {
    (
        declared_fill(&entry.fill),
        entry.signature.clone(),
        entry.protected.clone(),
        entry.header.clone(),
    )
}

/// The recipe share of lint rule 4: the recipes `mine` (the negative's)
/// and `theirs` (its twin's) differ by the declared change alone, and by
/// the signatures `follows` declares made again. Each finding is a
/// sentence of the twin's comparison.
pub fn compare_twin(
    library: &Library,
    dir: &Path,
    mine: &str,
    theirs: &str,
    change: &Json,
    follows: &[&str],
    valid_twin: bool,
) -> (Vec<String>, Vec<KeptSignature>) {
    let kept = RefCell::new(Vec::new());
    let findings = twin_findings(
        library, dir, mine, theirs, change, follows, valid_twin, &kept,
    );
    (findings, kept.into_inner())
}

/// What a signature of an entry is declared to give, as written.
fn expectation(slot: &Slot) -> Option<&Json> {
    slot.fill.get("expect")
}

/// A fill without its file names and its expectation.
fn declared_but_expect(slot: &Slot) -> Json {
    match declared(slot) {
        Json::Object(members) => Json::Object(
            members
                .into_iter()
                .filter(|(name, _)| name != "expect")
                .collect(),
        ),
        other => other,
    }
}

/// The members `alg`, `kid` and `typ` of two header literals that differ,
/// a member that is no string read as absent.
fn header_members_differing(mine: Option<&str>, theirs: Option<&str>) -> Vec<&'static str> {
    let read = |header: Option<&str>| {
        header.and_then(|header| reader::parse_bytes(header.as_bytes(), Role::HeaderLiteral).ok())
    };
    let (mine, theirs) = (read(mine), read(theirs));
    ["alg", "kid", "typ"]
        .into_iter()
        .filter(|name| {
            let text = |header: &Option<Json>| {
                header
                    .as_ref()
                    .and_then(|header| header.get(name))
                    .and_then(Json::as_str)
                    .map(str::to_string)
            };
            text(&mine) != text(&theirs)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn twin_findings(
    library: &Library,
    dir: &Path,
    mine: &str,
    theirs: &str,
    change: &Json,
    follows: &[&str],
    valid_twin: bool,
    kept: &RefCell<Vec<KeptSignature>>,
) -> Vec<String> {
    let mut findings = Vec::new();
    let (a, b) = (library.build(dir, mine), library.build(dir, theirs));
    if a.out.is_none() || b.out.is_none() || !a.findings.is_empty() || !b.findings.is_empty() {
        // Red by lint rule 8 already.
        return findings;
    }
    // The operations of every recipe each side reached: equal, the change is
    // another of the list; the negative's holding exactly one more, that
    // operation is the change; anything else is a second difference.
    // Two recipes of two files hold the same operation when its place, its
    // members and its fixture are the same.
    let same = |x: &PlacedOperation, y: &PlacedOperation| {
        x.prefix == y.prefix && x.operation == y.operation && x.fixture == y.fixture
    };
    // The multiset difference, once: the operations of the twin the negative
    // lacks, and those of the negative's the twin lacks.
    let mut rest = a.operations.clone();
    let mut missing = 0;
    for operation in &b.operations {
        match rest.iter().position(|held| same(held, operation)) {
            Some(position) => {
                rest.remove(position);
            }
            None => missing += 1,
        }
    }
    let extra: Option<PlacedOperation> = match (missing, rest.len()) {
        (0, 0) => None,
        (0, 1) => rest.pop(),
        _ => {
            findings.push(format!(
                "the structural operations of `{mine}` and of `{theirs}`, those of the recipes they reach, differ by more than one operation of the negative's ({} it holds that the twin's do not, {missing} of the twin's it lacks): a second difference",
                rest.len()
            ));
            return findings;
        }
    };
    let op = change.get("op").and_then(Json::as_str).unwrap_or("");
    let at = change.get("at").and_then(Json::as_str).unwrap_or("");
    let file = change.get("file").and_then(Json::as_str).unwrap_or("");
    let remade = follows.contains(&"signatures-remade");
    let reencoded = follows.contains(&"payload-reencoded");
    let slots = |built: &Built| -> BTreeMap<String, Slot> {
        built
            .slots
            .iter()
            .map(|slot| (slot.pointer.clone(), slot.clone()))
            .collect()
    };
    let (mine_slots, their_slots) = (slots(&a), slots(&b));
    // The signature slots whose signing input holds the slot at `place`.
    let dependents = |place: &str| -> BTreeSet<String> {
        a.entries
            .iter()
            .filter(|entry| {
                beside(&entry.pointer, "protected") == place
                    || beside(&entry.envelope, "payload") == place
            })
            .map(|entry| entry.pointer.clone())
            .collect()
    };
    let compare = |changed: &str,
                   skip: &dyn Fn(&str) -> bool,
                   findings: &mut Vec<String>|
     -> bool {
        let allowed = dependents(changed);
        let mut remade_seen = false;
        let places: BTreeSet<&String> = mine_slots.keys().chain(their_slots.keys()).collect();
        for place in places {
            if place == changed || skip(place) {
                continue;
            }
            match (mine_slots.get(place), their_slots.get(place)) {
                (Some(x), Some(y)) => {
                    let same_declared = declared(x) == declared(y);
                    if allowed.contains(place) && x.role == SlotRole::Signature && x.bytes == y.bytes {
                        // A signature kept over the changed input: a declared
                        // dependent of the slot, which fails (section 3, rule
                        // 2, row `twin`).
                        let mut wrong = Vec::new();
                        if declared_but_expect(x) != declared_but_expect(y) {
                            wrong.push("its declaration differs from the twin's beyond `expect`");
                        }
                        if expectation(x).and_then(Json::as_str) != Some("fails") {
                            wrong.push("it is not declared `fails`");
                        }
                        // A valid twin declares `verifies`; a twin that is itself a
                        // negative, the pair of an order vector, may hold the kept
                        // signature already, `fails`.
                        let twin_expect = expectation(y).and_then(Json::as_str);
                        if twin_expect != Some("verifies") && (valid_twin || twin_expect != Some("fails")) {
                            wrong.push(if valid_twin {
                                "the twin is valid and does not declare `verifies`"
                            } else {
                                "the twin declares neither `verifies` nor `fails`"
                            });
                        }
                        if remade {
                            wrong.push("`signatures-remade` is declared, and this signature is kept");
                        }
                        if wrong.is_empty() {
                            let found = |built: &Built| built.entries.iter().find(|entry| &entry.pointer == place).cloned();
                            if let (Some(mine_entry), Some(their_entry)) = (found(&a), found(&b)) {
                                let differing = header_members_differing(mine_entry.header.as_deref(), their_entry.header.as_deref());
                                kept.borrow_mut().push(KeptSignature {
                                    recipe: mine_entry.recipe.clone(),
                                    at: mine_entry.at.clone(),
                                    member: (differing.len() == 1).then(|| differing[0].to_string()),
                                    vector: String::new(),
                                });
                            }
                        } else {
                            findings.push(format!(
                                "the signature slot at `{place}` is kept over the changed `{changed}` and is no declared dependent of it: {}",
                                wrong.join(", ")
                            ));
                        }
                        continue;
                    }
                    if x.bytes == y.bytes && same_declared {
                        continue;
                    }
                    // Rule 8 checks each literal against its own encoded bytes.
                    // Only the bundle digest follows a change inside that bundle.
                    if x.role == SlotRole::Digest && y.role == SlotRole::Digest
                        && x.of.as_deref() == Some("bundle") && x.of == y.of
                        && follows.contains(&"digest-recomputed")
                    {
                        let bundle = beside(place, "bundle");
                        let left = a.encoded.iter().find(|item| item.pointer == bundle);
                        let right = b.encoded.iter().find(|item| item.pointer == bundle);
                        if matches!((left, right), (Some(l), Some(r)) if l.bytes != r.bytes) {
                            continue;
                        }
                    }
                    // The trust digest of the changed document follows it. Its
                    // source is `own` on both sides, so rule 8 recomputes each,
                    // and another document that differs is a finding at its own
                    // payload.
                    let own = |slot: &Slot| {
                        slot.fill.get("source").and_then(Json::as_str) == Some("own")
                    };
                    if x.role == SlotRole::Digest && y.role == SlotRole::Digest && x.of == y.of
                        && follows.contains(&"digest-recomputed") && own(x) && own(y)
                    {
                        continue;
                    }
                    if allowed.contains(place) && same_declared && x.role == SlotRole::Signature && remade {
                        remade_seen = true;
                        continue;
                    }
                    findings.push(format!(
                        "the {} slot at `{place}` differs from the twin's recipe `{theirs}`: a second difference, outside the declared change and the signatures it makes again",
                        x.role.word()
                    ));
                }
                _ => findings.push(format!(
                    "`{place}` is a slot of one of the recipes `{mine}` and `{theirs}` alone: a second difference"
                )),
            }
        }
        remade_seen
    };
    if let Some(operation) = extra {
        let word = operation.word().to_string();
        let place = operation.place();
        if appends_white_space(&operation.operation) {
            findings.push(format!(
                "`{}` appends JSON white space alone, which every reader accepts: it is no change a negative makes",
                operation.recipe
            ));
            return findings;
        }
        if word == "bytes-appended" && !operation.prefix.is_empty() {
            findings.push(format!(
                "`{}` appends bytes inside the container that nests it, which is then no JSON text: a twin appends them to the top recipe alone",
                operation.recipe
            ));
            return findings;
        }
        if op != word {
            findings.push(format!(
                "/change/op: the negative's recipes hold one more operation than the twin's, `{word}` in `{}`, and it is the change: `{op}` is another word",
                operation.recipe
            ));
        }
        if file != recipe_path(&operation.recipe) {
            findings.push(format!(
                "/change/file: an operation is a change of the recipe that holds it, `{}`",
                recipe_path(&operation.recipe)
            ));
        }
        if at != place {
            findings.push(format!(
                "/change/at: the operation names `{place}` from the top recipe, and the change names `{at}`"
            ));
        }
        // The change holds a value if and only if the operation holds one, and
        // the two are the same; the value of bytes appended is their text.
        let appended = operation.operation.get("text");
        match (
            operation.operation.get("value").or(appended),
            change.get("value"),
        ) {
            (Some(_), Some(declared)) => {
                let held = appended
                    .cloned()
                    .or_else(|| operation_value(&operation.operation).ok());
                if !held.as_ref().is_some_and(|held| held.same(declared)) {
                    findings.push(
                        "/change/value: the value the change gives is not the operation's"
                            .to_string(),
                    );
                }
            }
            (Some(_), None) => findings.push(format!(
                "/change/value: the operation `{word}` holds a value, and the change names none"
            )),
            (None, Some(_)) => findings.push(format!(
                "/change/value: the operation `{word}` holds no value, and the change names one"
            )),
            (None, None) => {}
        }
        if reencoded || remade {
            findings.push(
                "/follows: an operation re-encodes no payload and makes no signature again"
                    .to_string(),
            );
        }
        if word == "slot-form" {
            match (mine_slots.get(&place), their_slots.get(&place)) {
                (Some(x), Some(y)) if x.bytes != y.bytes => {
                    // A slot of another form holds the twin's value: the form
                    // changes, never the value (the root is judged by its form,
                    // `parts` and `derivation`).
                    if x.role != SlotRole::Root {
                        match (value_of_segment(&x.bytes), value_of_segment(&y.bytes)) {
                            (Some(held), Some(twin)) if held == twin => {}
                            (Some(_), Some(_)) => findings.push(format!(
                                "/change/at: the segment at `{place}` holds another value than the twin's under its form: a `slot-form` changes the form of a slot, never what it holds"
                            )),
                            _ => findings.push(format!(
                                "/change/at: the segment at `{place}` of `{mine}` or of `{theirs}` holds no value the lint can read: a `slot-form` slot is compared by the value it holds"
                            )),
                        }
                    }
                    // A malformed root: its `parts` and `derivation` are the
                    // twin's; the form, which the twin's slot holds none of,
                    // and the literal it computes are the difference.
                    if x.role == SlotRole::Root {
                        let rest = |slot: &Slot| match &slot.fill {
                            Json::Object(members) => Json::Object(
                                members
                                    .iter()
                                    .filter(|(name, _)| !matches!(name.as_str(), "literal" | "form"))
                                    .cloned()
                                    .collect(),
                            ),
                            other => other.clone(),
                        };
                        if rest(x) != rest(y) {
                            findings.push(format!(
                                "/change/at: the root slot `{place}` differs from the twin's beyond its `form` and the literal it computes: `parts` and `derivation` are the twin's"
                            ));
                        }
                        if x.fill.get("form").is_none() || y.fill.get("form").is_some() {
                            findings.push(format!(
                                "/change/at: the root slot `{place}` holds the form in the negative, and the twin's holds none"
                            ));
                        }
                    }
                }
                _ => findings.push(format!(
                    "/change/at: `{place}` is no slot whose segment tells `{mine}` from `{theirs}`: a `slot-form` operation names the slot that holds another form"
                )),
            }
            compare(&place, &|_| false, &mut findings);
        } else {
            compare("", &|_| false, &mut findings);
        }
        return findings;
    }
    let operation_places: Vec<String> = a.operations.iter().map(PlacedOperation::place).collect();
    let mut remade_seen = false;
    match op {
        "segment-replaced" => {
            if file != recipe_path(mine) {
                findings.push(format!(
                    "/change/file: a segment replaced is a change of the negative's recipe `{}`",
                    recipe_path(mine)
                ));
            }
            match (mine_slots.get(at), their_slots.get(at)) {
                (Some(x), Some(y)) if x.role.is_segment() && x.role == y.role && x.bytes != y.bytes => {
                    if x.role == SlotRole::Signature {
                        // A signature replaced is a change at its own slot: its
                        // declaration is the twin's but `expect`, which goes from
                        // `verifies` to `fails` for a signature of the same
                        // length, or to a `not-judged` case.
                        if declared_but_expect(x) != declared_but_expect(y) {
                            findings.push(format!(
                                "/change/at: the declaration of the signature slot `{at}` differs from the twin's beyond `expect`"
                            ));
                        }
                        match (expectation(y).and_then(Json::as_str), expectation(x)) {
                            (Some("verifies"), Some(Json::String(word))) if word == "fails" => {
                                if x.bytes.len() != y.bytes.len() {
                                    findings.push(format!(
                                        "/change/at: the signature at `{at}` is declared `fails` and is of another length than the twin's: a signature of another length is a case of `not-judged`, never of this change"
                                    ));
                                }
                            }
                            (Some("verifies"), Some(Json::Object(_))) => {}
                            _ => findings.push(format!(
                                "/change/at: the signature slot `{at}` replaced goes from `verifies` in the twin to `fails`, or to `not-judged`, in the negative"
                            )),
                        }
                    }
                }
                _ => findings.push(format!(
                    "/change/at: `{at}` is no slot whose segment tells `{mine}` from `{theirs}`"
                )),
            }
            if reencoded {
                findings.push("/follows: `payload-reencoded` is the dependent of a change of a clear payload, not of a segment replaced".to_string());
            }
            remade_seen = compare(at, &|_| false, &mut findings);
        }
        "signer-removed" | "entry-removed" | "entry-repeated" | "entry-added" => {
            let what = match op {
                "signer-removed" => "a signer removed",
                "entry-removed" => "an entry removed",
                "entry-added" => "an entry added",
                _ => "an entry repeated",
            };
            if file != recipe_path(mine) {
                findings.push(format!(
                    "/change/file: {what} is a change of the negative's recipe `{}`",
                    recipe_path(mine)
                ));
            }
            let signer = change.get("signer").and_then(Json::as_str).unwrap_or("");
            // The array of entries the change is at: every entry of the
            // envelope at `at` for a signer, the array holding the entry at
            // `at` for an entry.
            let (array, position) = match (op, at.rsplit_once('/')) {
                ("signer-removed", _) => (None, None),
                (_, Some((array, last))) => (Some(array), entry_index(last)),
                _ => (Some(""), None),
            };
            let under = |envelope: &str| match array {
                Some(array) => envelope == array,
                None => envelope.rsplit_once('/').map(|(parent, _)| parent) == Some(at),
            };
            let list = |built: &Built| {
                built
                    .entries
                    .iter()
                    .filter(|entry| under(&entry.envelope))
                    .map(|entry| (entry.signer().unwrap_or("").to_string(), entry_key(entry)))
                    .collect::<Vec<_>>()
            };
            let (left, right) = (list(&a), list(&b));
            let expected: Option<Vec<_>> = match op {
                "signer-removed" => {
                    let kept: Vec<_> = right.iter().filter(|entry| entry.0 != signer).cloned().collect();
                    (right.len() != kept.len() && !left.iter().any(|entry| entry.0 == signer)).then_some(kept)
                }
                // The place of an entry added is its own, in the negative.
                "entry-added" => position
                    .filter(|at| *at < left.len() && *at <= right.len())
                    .map(|at| {
                        let mut expected = right.clone();
                        expected.insert(at, left[at].clone());
                        expected
                    }),
                _ => position.filter(|at| *at < right.len()).map(|at| {
                    let mut expected = right.clone();
                    if op == "entry-removed" {
                        expected.remove(at);
                    } else {
                        let copy = expected[at].clone();
                        expected.insert(at + 1, copy);
                    }
                    expected
                }),
            };
            if expected.is_none_or(|expected| left != expected) {
                findings.push(match op {
                    "signer-removed" => format!(
                        "/change: `{mine}` at `{at}` is not `{theirs}` with every entry of `{signer}` removed and the others in their order"
                    ),
                    "entry-added" => format!(
                        "/change: `{mine}` is not `{theirs}` with one entry more, at `{at}`, and the others in their order, each with its segments and declarations"
                    ),
                    "entry-removed" => format!(
                        "/change: `{mine}` is not `{theirs}` with the entry at `{at}` removed and the others in their order, each with its segments and declarations"
                    ),
                    _ => format!(
                        "/change: `{mine}` is not `{theirs}` with the entry at `{at}` followed by an exact copy of itself and the others in their order, each with its segments and declarations"
                    ),
                });
            }
            // The entry added is a second signature under a key the twin's
            // entries hold already (record 0002, rule 2.4, step c).
            if op == "entry-added"
                && let Some((_, (fill, signature, protected, _))) =
                    position.and_then(|at| left.get(at))
            {
                let under_its_key: Vec<_> = right
                    .iter()
                    .filter(|(_, held)| held.0 == *fill && held.2 == *protected)
                    .collect();
                if fill.get("expect").and_then(Json::as_str) != Some("verifies") {
                    findings.push(format!(
                        "/change: the entry added at `{at}` does not declare `verifies`: it is another valid signature under a key of the twin"
                    ));
                } else if under_its_key.is_empty() {
                    findings.push(format!(
                        "/change: the entry added at `{at}` shares the key, the protected segment and the declarations of no entry of the twin: it is another valid signature under one of its keys"
                    ));
                } else if under_its_key.iter().any(|(_, held)| held.1 == *signature) {
                    findings.push(format!(
                        "/change: the entry added at `{at}` is the copy of an entry of the twin: that is an entry repeated"
                    ));
                }
            }
            let envelopes: BTreeSet<String> = a
                .entries
                .iter()
                .chain(&b.entries)
                .filter(|entry| under(&entry.envelope))
                .map(|entry| format!("{}/", entry.envelope))
                .collect();
            for place in &operation_places {
                if envelopes.iter().any(|envelope| place.starts_with(envelope.as_str())) {
                    findings.push(format!(
                        "the operation at `{place}` names an entry of an array this change moves: a change of the entries of a pair that holds such an operation is not defined"
                    ));
                }
            }
            // Every slot outside those entries, the envelope's payload
            // first, is the twin's: the entries themselves are compared
            // above, each with its whole declaration.
            compare("", &|place| envelopes.iter().any(|envelope| place.starts_with(envelope.as_str())), &mut findings);
            if reencoded || remade {
                findings.push(format!(
                    "/follows: {what} re-encodes no payload and makes no signature again"
                ));
            }
            return findings;
        }
        "member-set" if file.starts_with(RECIPES) => {
            // A refusal after the bundle is authenticated keeps an assembled
            // negative: one member of one slot of a generation recipe set,
            // the integer of a version or the source of a trust digest
            // (section 3, rule 2, row `twin`, as the owner's answer on the
            // plan of #142 amends it).
            if file != recipe_path(mine) {
                findings.push(format!(
                    "/change/file: a member set in a recipe is a change of the negative's recipe `{}`",
                    recipe_path(mine)
                ));
            }
            let generation = |id: &str| {
                library
                    .recipes
                    .get(id)
                    .is_some_and(|recipe| recipe.template() == "generation/1")
            };
            if !generation(mine) || !generation(theirs) {
                findings.push(format!(
                    "/change/file: `{mine}` and `{theirs}` are not both `generation/1` recipes: a member set in a recipe is a change of a generation file"
                ));
                return findings;
            }
            let target = at
                .strip_prefix("/fill")
                .and_then(|rest| rest.rsplit_once('/'));
            let slot = target.and_then(|(place, member)| {
                let x = mine_slots.get(place)?;
                let fits = match member {
                    "integer" => x.role == SlotRole::Integer,
                    "source" => x.role == SlotRole::Digest && place.starts_with("/trust/"),
                    _ => false,
                };
                fits.then_some((place, member, x))
            });
            let Some((place, member, x)) = slot else {
                findings.push(format!(
                    "/change/at: `{at}` names no `integer` of a version slot and no `source` of a trust digest of `{mine}`: a member set in a generation recipe changes one of those"
                ));
                return findings;
            };
            match their_slots.get(place) {
                Some(y) => {
                    // The fills differ at the member, and for a source at the
                    // literal it computes, alone.
                    let (left, right) = (declared(x), declared(y));
                    let mut found = Vec::new();
                    crate::relational::differences(&left, &right, &mut found);
                    let allowed = |differs: &String| {
                        differs == &format!("/{member}")
                            || (member == "source" && differs == "/literal")
                    };
                    if !found.iter().any(|differs| differs == &format!("/{member}")) {
                        findings.push(format!(
                            "/change/at: the `{member}` of the slot `{place}` is the twin's"
                        ));
                    }
                    for differs in found.iter().filter(|differs| !allowed(differs)) {
                        findings.push(format!(
                            "/change/at: the slot `{place}` differs from the twin's at `{differs}` too: a second difference"
                        ));
                    }
                    if let Some(declared_value) = change.get("value")
                        && !left.get(member).is_some_and(|held| held.same(declared_value))
                    {
                        findings.push(format!(
                            "/change/value: the negative's recipe holds another value at `{at}`"
                        ));
                    }
                }
                None => findings.push(format!(
                    "`{place}` is a slot of `{mine}` alone: a second difference"
                )),
            }
            if reencoded || remade {
                findings.push(
                    "/follows: a member set in a recipe re-encodes no payload and makes no signature again"
                        .to_string(),
                );
            }
            compare(place, &|_| false, &mut findings);
            return findings;
        }
        "member-set" | "member-added" | "member-removed" | "item-added" | "item-removed"
            if file.starts_with("payloads/") =>
        {
            let Some((place, x)) = mine_slots.iter().find(|(_, slot)| {
                slot.role == SlotRole::Payload && slot.fill.get("clear").and_then(Json::as_str) == Some(file)
            }) else {
                findings.push(format!(
                    "/change/file: `{file}` is the clear twin of no payload of `{mine}`"
                ));
                return findings;
            };
            let twin_file = their_slots
                .get(place)
                .and_then(|slot| slot.fill.get("clear"))
                .and_then(Json::as_str)
                .unwrap_or("");
            let read = |path: &str| {
                let bytes = std::fs::read(dir.join(path)).ok()?;
                let document = reader::parse_bytes(&bytes, Role::Payload).ok()?;
                Some((bytes, document))
            };
            match (read(file), read(twin_file)) {
                (Some((bytes, left)), Some((twin_bytes, right))) => {
                    // The one comparison of two clear documents, as the clear share
                    // judges a change; a clear payload of a recipe allows no other
                    // difference than the change: its dependents are the slots.
                    let result = crate::relational::clear_change(
                        &left,
                        &right,
                        op,
                        at,
                        change.get("value"),
                    );
                    // What is left once the members tell the change alone.
                    if result.findings.is_empty() && result.real && result.outside.is_empty() {
                        findings.extend(
                            crate::relational::other_bytes(&bytes, &twin_bytes, Some((op, at)), &[])
                                .map(|detail| format!("the clear payloads `{file}` and `{twin_file}` {detail}")),
                        );
                    }
                    findings.extend(result.findings);
                    if !result.real {
                        findings.push(format!(
                            "the clear payloads `{file}` and `{twin_file}` do not differ by the declared `{op}` at `{at}` alone"
                        ));
                    }
                    for place in &result.outside {
                        findings.push(format!(
                            "the clear payloads `{file}` and `{twin_file}` differ at `{place}`, outside the declared `{op}` at `{at}`: a second difference"
                        ));
                    }
                }
                _ => findings.push(format!("`{file}` or `{twin_file}` does not read as a payload")),
            }
            if x.bytes == their_slots.get(place).map(|slot| slot.bytes.clone()).unwrap_or_default() {
                findings.push(format!("the payload segment at `{place}` is the twin's: the change re-encodes it"));
            } else if !reencoded {
                findings.push(format!(
                    "the payload segment at `{place}` is re-encoded, and `follows` does not declare `payload-reencoded`"
                ));
            }
            let place = place.clone();
            remade_seen = compare(&place, &|_| false, &mut findings);
        }
        _ => findings.push(format!(
            "the change `{op}`{} is no change of the recipe share: a segment replaced or a signer removed in the negative's recipe, or a member of one of its clear payloads",
            if file.is_empty() { String::new() } else { format!(" of `{file}`") }
        )),
    }
    if remade && !remade_seen {
        findings.push("/follows: `signatures-remade` is declared, and no signature over the changed slot is made again".to_string());
    }
    findings
}
