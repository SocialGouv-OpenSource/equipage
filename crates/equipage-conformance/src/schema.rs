//! The restricted JSON Schema 2020-12 subset: its profile (lint rule 2 of
//! decision record 0007, section 6) and its validator.
//!
//! Every schema of the repository is hand-written in this subset, never
//! generated (section 1). The profile is closed: a keyword outside
//! [`KEYWORDS`] is red, and so is a pattern construct outside the subset
//! [`pattern_profile`] accepts.
//!
//! - **Keywords.** `$id` and `$defs` at the root of a document only;
//!   `$ref`, with `$comment` and `x-provisional` as its only siblings;
//!   `$comment`; `type`; `enum`; `const`; `properties`; `required`;
//!   `additionalProperties`; `propertyNames`; `minProperties`;
//!   `maxProperties`; `items`; `minItems`; `maxItems`; `uniqueItems`;
//!   `pattern`; `minLength`; `maxLength`; `minimum`; `maximum`; `oneOf`;
//!   and the one annotation, `x-provisional`. `$schema` is not written: the
//!   dialect is this profile, which the validator alone implements.
//! - **Every property cites its rule.** Each schema under `properties`
//!   carries a `$comment` that starts with a rule citation,
//!   `<record>#<rule>` (`0007#3.2`, `0002#2.4.f`).
//! - **The one annotation** is `x-provisional`, on a property only, holding
//!   a decision identifier (`A5`, `B1`). No other annotation (`title`,
//!   `description`, `default`, `examples`, any `x-` keyword).
//! - **Closed objects.** A schema whose `type` names `object` states
//!   `additionalProperties`; a name in `required` is one of its
//!   `properties`.
//! - **References.** `$ref` is `#/$defs/<name>`, `<id>` or
//!   `<id>#/$defs/<name>`, and resolves among the schemas loaded together.
//! - **Patterns.** Anchored at both ends (`^…$`); printable ASCII
//!   literals, escaped metacharacters, classes of literals and ranges
//!   (never negated, never nested, no `&&`, `--` or `~~`), groups and
//!   non-capturing groups, alternation, greedy quantifiers. No `.`, no
//!   class escape (`\d`, `\w`, `\s`), no assertion inside, no lazy
//!   quantifier, no back-reference, no look-around, no Unicode escape. In
//!   this subset an ECMA-262 pattern and the Rust `regex` crate match the
//!   same strings, which is why the subset is closed.
//!
//! The validator reports each failure at the instance location (a JSON
//! pointer) where the failing keyword applies: `required` at the object,
//! `additionalProperties: false` at the member it refuses, `oneOf` at the
//! value none or several branches matched, every other keyword at the
//! value it judges.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};

use regex::Regex;

use crate::report::{RULE_PROFILE, Violation};
use crate::value::{Json, child, index};

/// The keywords of the subset.
pub const KEYWORDS: [&str; 24] = [
    "$id",
    "$defs",
    "$ref",
    "$comment",
    "type",
    "enum",
    "const",
    "properties",
    "required",
    "additionalProperties",
    "propertyNames",
    "minProperties",
    "maxProperties",
    "items",
    "minItems",
    "maxItems",
    "uniqueItems",
    "pattern",
    "minLength",
    "maxLength",
    "minimum",
    "maximum",
    "oneOf",
    ANNOTATION,
];

/// The one annotation of the profile.
pub const ANNOTATION: &str = "x-provisional";

/// Annotation keywords of JSON Schema 2020-12 the profile refuses, named
/// as annotations in the finding.
const OTHER_ANNOTATIONS: [&str; 7] = [
    "title",
    "description",
    "default",
    "examples",
    "deprecated",
    "readOnly",
    "writeOnly",
];

/// The type names of the subset.
pub const TYPES: [&str; 6] = ["null", "boolean", "integer", "string", "array", "object"];

/// The regex every `$comment` of a property starts with.
pub const CITATION: &str = r"^[0-9]{4}#[0-9]+(\.[0-9a-z]+)*( |$)";
/// The regex of a decision identifier.
pub const DECISION: &str = r"^[A-Z][0-9]+[a-z]?$";

/// One failure of an instance against a schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The instance location, a JSON pointer.
    pub at: String,
    pub keyword: &'static str,
    pub detail: String,
    /// The member a `required` or an `additionalProperties` failure is
    /// about; none for another keyword.
    pub subject: Option<String>,
}

/// What a validation knows beyond the schema: the decision a provisional
/// vector names, whose contested members may hold `"unset"`, and where to
/// note each contested member met.
#[derive(Debug, Clone, Copy, Default)]
pub struct Context<'a> {
    pub provisional: Option<&'a str>,
    /// Each member met whose property carries `x-provisional` equal to
    /// `provisional`: its instance location, and whether it is written
    /// (anything but `"unset"`).
    pub contested: Option<&'a RefCell<Vec<(String, bool)>>>,
    /// How many contested members passed as `"unset"` without their
    /// schema being judged: a `oneOf` branch that matched through one did
    /// not discriminate.
    pub unset_skips: Option<&'a Cell<usize>>,
    /// Definitions, each `<$id>#<fragment>`, and where to note each
    /// instance location a `$ref` to one of them judges: the places a
    /// schema gives those definitions, such as the byte inputs of a vector.
    /// A place met only in a `oneOf` branch that did not match is not
    /// noted.
    pub marks: Option<(&'a [&'a str], &'a RefCell<Vec<String>>)>,
}

/// The value a contested member holds in a provisional vector.
pub const UNSET: &str = "unset";

/// The schemas loaded together, by `$id`, each with the path it was read
/// from.
pub struct Registry {
    schemas: BTreeMap<String, (String, Json)>,
    patterns: RefCell<HashMap<String, Regex>>,
}

/// Deeper than this, a chain of `$ref` is refused as a loop.
const MAX_DEPTH: usize = 64;

impl Registry {
    /// Profiles every schema (lint rule 2) and registers each under its
    /// `$id`. A schema that breaks the profile is reported and still
    /// registered when it has a usable `$id`, so that the rules that use it
    /// say what they can; the gate is red either way.
    pub fn load(documents: Vec<(String, Json)>) -> (Registry, Vec<Violation>) {
        let mut violations = Vec::new();
        let mut schemas: BTreeMap<String, (String, Json)> = BTreeMap::new();
        for (path, document) in documents {
            let mut found = Vec::new();
            profile_document(&document, &mut found);
            for (at, detail) in found {
                violations.push(Violation::new(&path, RULE_PROFILE, located(&at, &detail)));
            }
            match document.get("$id").and_then(Json::as_str) {
                Some(id) if !id.is_empty() => {
                    if let Some((other, _)) = schemas.get(id) {
                        violations.push(Violation::new(
                            &path,
                            RULE_PROFILE,
                            format!("the `$id` `{id}` is also the `$id` of {other}"),
                        ));
                    } else {
                        schemas.insert(id.to_string(), (path, document));
                    }
                }
                _ => {}
            }
        }
        let registry = Registry {
            schemas,
            patterns: RefCell::new(HashMap::new()),
        };
        for (id, (path, document)) in &registry.schemas {
            let mut references = Vec::new();
            collect_references(document, "", &mut references);
            for (at, reference) in references {
                if let Err(error) = registry.resolve(id, &reference) {
                    violations.push(Violation::new(path, RULE_PROFILE, located(&at, &error)));
                }
            }
        }
        (registry, violations)
    }

    pub fn len(&self) -> usize {
        self.schemas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty()
    }

    /// The path a schema was read from.
    pub fn path_of(&self, id: &str) -> Option<&str> {
        self.schemas.get(id).map(|(path, _)| path.as_str())
    }

    /// The document whose `$id` is `id`.
    pub fn document(&self, id: &str) -> Option<&Json> {
        self.schemas.get(id).map(|(_, document)| document)
    }

    /// Resolves a reference written in the document `base`: the document it
    /// names and the schema it points at.
    pub fn resolve(&self, base: &str, reference: &str) -> Result<(String, &Json), String> {
        let (id, fragment) = match reference.split_once('#') {
            Some(("", fragment)) => (base, fragment),
            Some((id, fragment)) => (id, fragment),
            None => (reference, ""),
        };
        let document = self
            .document(id)
            .ok_or_else(|| format!("`$ref` `{reference}` names no schema loaded: `{id}`"))?;
        let target = if fragment.is_empty() {
            document
        } else {
            let name = fragment
                .strip_prefix("/$defs/")
                .filter(|name| !name.is_empty() && !name.contains('/'))
                .ok_or_else(|| {
                    format!("`$ref` `{reference}` points elsewhere than `#/$defs/<name>`")
                })?;
            document
                .get("$defs")
                .and_then(|defs| defs.get(name))
                .ok_or_else(|| format!("`$ref` `{reference}` points at no definition"))?
        };
        Ok((id.to_string(), target))
    }

    /// Validates `instance` against the schema `reference` (`<id>` or
    /// `<id>#/$defs/<name>`). An error means nothing could be judged: the
    /// reference resolves to nothing, or a pattern does not compile.
    pub fn validate(
        &self,
        reference: &str,
        instance: &Json,
        context: Context<'_>,
    ) -> Result<Vec<Failure>, String> {
        if !reference.contains('#') && self.document(reference).is_none() {
            return Err(format!("no schema loaded has the `$id` `{reference}`"));
        }
        let (id, schema) = self.resolve("", reference)?;
        let mut failures = Vec::new();
        self.walk(&id, schema, instance, "", context, 0, &mut failures)?;
        Ok(failures)
    }

    /// Validates `instance` against `schema`, a schema value of the
    /// document whose `$id` is `base`.
    pub fn validate_value(
        &self,
        base: &str,
        schema: &Json,
        instance: &Json,
        context: Context<'_>,
    ) -> Result<Vec<Failure>, String> {
        let mut failures = Vec::new();
        self.walk(base, schema, instance, "", context, 0, &mut failures)?;
        Ok(failures)
    }

    /// The `$id` of the schema read from `path`.
    pub fn id_at(&self, path: &str) -> Option<&str> {
        self.schemas
            .iter()
            .find(|(_, (from, _))| from == path)
            .map(|(id, _)| id.as_str())
    }

    /// Validates against a schema value of the document `base`.
    #[allow(clippy::too_many_arguments)]
    fn walk(
        &self,
        base: &str,
        schema: &Json,
        instance: &Json,
        at: &str,
        context: Context<'_>,
        depth: usize,
        out: &mut Vec<Failure>,
    ) -> Result<(), String> {
        if depth > MAX_DEPTH {
            return Err(format!("`$ref` nests deeper than {MAX_DEPTH}: a loop"));
        }
        let fail = |out: &mut Vec<Failure>, keyword: &'static str, detail: String| {
            out.push(Failure {
                at: at.to_string(),
                keyword,
                detail,
                subject: None,
            });
        };
        let members = match schema {
            Json::Bool(true) => return Ok(()),
            Json::Bool(false) => {
                fail(out, "false", "no value is allowed here".to_string());
                return Ok(());
            }
            Json::Object(members) => members,
            _ => return Err("a schema that is neither an object nor a boolean".to_string()),
        };
        for (keyword, value) in members {
            match keyword.as_str() {
                "$ref" => {
                    let reference = value.as_str().ok_or("`$ref` is not a string")?;
                    let (id, target) = self.resolve(base, reference)?;
                    if let Some((marked, log)) = context.marks {
                        let fragment = reference.split_once('#').map_or("", |(_, f)| f);
                        let named = format!("{id}#{fragment}");
                        if marked.contains(&named.as_str()) {
                            log.borrow_mut().push(at.to_string());
                        }
                    }
                    self.walk(&id, target, instance, at, context, depth + 1, out)?;
                }
                "type" => {
                    let names: Vec<&str> = match value {
                        Json::String(name) => vec![name.as_str()],
                        Json::Array(items) => items.iter().filter_map(Json::as_str).collect(),
                        _ => Vec::new(),
                    };
                    if !names.contains(&instance.type_name()) {
                        fail(
                            out,
                            "type",
                            format!(
                                "{} where {} is expected",
                                instance.type_name(),
                                names.join(" or ")
                            ),
                        );
                    }
                }
                "enum" => {
                    let items = value.as_array().unwrap_or(&[]);
                    if !items.iter().any(|item| item.same(instance)) {
                        fail(out, "enum", "a value outside the enumeration".to_string());
                    }
                }
                "const" => {
                    if !value.same(instance) {
                        fail(out, "const", "a value other than the constant".to_string());
                    }
                }
                "properties" => {
                    let (Some(defined), Json::Object(present)) = (value.as_object(), instance)
                    else {
                        continue;
                    };
                    for (name, sub) in defined {
                        let Some((_, member)) = present.iter().find(|(key, _)| key == name) else {
                            continue;
                        };
                        let contested = sub.get(ANNOTATION).and_then(Json::as_str);
                        if contested.is_some() && contested == context.provisional {
                            let unset = member.as_str() == Some(UNSET);
                            if let Some(log) = context.contested {
                                log.borrow_mut().push((child(at, name), !unset));
                            }
                            if unset {
                                if let Some(skips) = context.unset_skips {
                                    skips.set(skips.get() + 1);
                                }
                                continue;
                            }
                        }
                        self.walk(base, sub, member, &child(at, name), context, depth, out)?;
                    }
                }
                "required" => {
                    let Json::Object(present) = instance else {
                        continue;
                    };
                    for name in value
                        .as_array()
                        .unwrap_or(&[])
                        .iter()
                        .filter_map(Json::as_str)
                    {
                        if !present.iter().any(|(key, _)| key == name) {
                            out.push(Failure {
                                at: at.to_string(),
                                keyword: "required",
                                detail: format!("the member `{name}` is missing"),
                                subject: Some(name.to_string()),
                            });
                        }
                    }
                }
                "additionalProperties" => {
                    let Json::Object(present) = instance else {
                        continue;
                    };
                    let defined = schema
                        .get("properties")
                        .and_then(Json::as_object)
                        .unwrap_or(&[]);
                    for (name, member) in present {
                        if defined.iter().any(|(key, _)| key == name) {
                            continue;
                        }
                        let place = child(at, name);
                        if value == &Json::Bool(false) {
                            out.push(Failure {
                                at: place,
                                keyword: "additionalProperties",
                                detail: format!("the member `{name}` is not allowed"),
                                subject: Some(name.clone()),
                            });
                        } else {
                            self.walk(base, value, member, &place, context, depth, out)?;
                        }
                    }
                }
                "propertyNames" => {
                    let Json::Object(present) = instance else {
                        continue;
                    };
                    for (name, _) in present {
                        let mut inner = Vec::new();
                        let place = child(at, name);
                        self.walk(
                            base,
                            value,
                            &Json::String(name.clone()),
                            &place,
                            context,
                            depth,
                            &mut inner,
                        )?;
                        if !inner.is_empty() {
                            out.push(Failure {
                                at: place,
                                keyword: "propertyNames",
                                detail: format!("the member name `{name}` is refused"),
                                subject: None,
                            });
                        }
                    }
                }
                "minProperties" | "maxProperties" => {
                    let (Json::Object(present), Some(bound)) = (instance, value.as_integer())
                    else {
                        continue;
                    };
                    let count = present.len() as i64;
                    let (keyword, broken) = if keyword == "minProperties" {
                        ("minProperties", count < bound)
                    } else {
                        ("maxProperties", count > bound)
                    };
                    if broken {
                        fail(
                            out,
                            keyword,
                            format!("{count} member(s) against a bound of {bound}"),
                        );
                    }
                }
                "items" => {
                    let Json::Array(items) = instance else {
                        continue;
                    };
                    for (position, item) in items.iter().enumerate() {
                        self.walk(base, value, item, &index(at, position), context, depth, out)?;
                    }
                }
                "minItems" | "maxItems" => {
                    let (Json::Array(items), Some(bound)) = (instance, value.as_integer()) else {
                        continue;
                    };
                    let count = items.len() as i64;
                    let (keyword, broken) = if keyword == "minItems" {
                        ("minItems", count < bound)
                    } else {
                        ("maxItems", count > bound)
                    };
                    if broken {
                        fail(
                            out,
                            keyword,
                            format!("{count} item(s) against a bound of {bound}"),
                        );
                    }
                }
                "uniqueItems" => {
                    let Json::Array(items) = instance else {
                        continue;
                    };
                    if value == &Json::Bool(true) {
                        let repeated = items
                            .iter()
                            .enumerate()
                            .any(|(i, item)| items[..i].iter().any(|before| before.same(item)));
                        if repeated {
                            fail(out, "uniqueItems", "an item is repeated".to_string());
                        }
                    }
                }
                "pattern" => {
                    let (Json::String(text), Some(pattern)) = (instance, value.as_str()) else {
                        continue;
                    };
                    if !self.matches(pattern, text)? {
                        fail(
                            out,
                            "pattern",
                            format!("the string does not match `{pattern}`"),
                        );
                    }
                }
                "minLength" | "maxLength" => {
                    let (Json::String(text), Some(bound)) = (instance, value.as_integer()) else {
                        continue;
                    };
                    let count = text.chars().count() as i64;
                    let (keyword, broken) = if keyword == "minLength" {
                        ("minLength", count < bound)
                    } else {
                        ("maxLength", count > bound)
                    };
                    if broken {
                        fail(
                            out,
                            keyword,
                            format!("{count} character(s) against a bound of {bound}"),
                        );
                    }
                }
                "minimum" | "maximum" => {
                    let (Json::Integer(number), Some(bound)) = (instance, value.as_integer())
                    else {
                        continue;
                    };
                    let (keyword, broken) = if keyword == "minimum" {
                        ("minimum", *number < bound)
                    } else {
                        ("maximum", *number > bound)
                    };
                    if broken {
                        fail(out, keyword, format!("{number} against a bound of {bound}"));
                    }
                }
                "oneOf" => {
                    // A branch that matches only because a contested member
                    // is `"unset"` cannot be told from another: the value
                    // passes when exactly one branch matches strictly, or
                    // none strictly and at least one through `"unset"`.
                    let branches = value.as_array().unwrap_or(&[]);
                    let (mut matched, mut through_unset) = (0, 0);
                    for branch in branches {
                        let mut inner = Vec::new();
                        let skips = Cell::new(0);
                        let marked = RefCell::new(Vec::new());
                        let branch_context = Context {
                            unset_skips: Some(&skips),
                            marks: context.marks.map(|(mark, _)| (mark, &marked)),
                            ..context
                        };
                        self.walk(
                            base,
                            branch,
                            instance,
                            at,
                            branch_context,
                            depth,
                            &mut inner,
                        )?;
                        if let Some(outer) = context.unset_skips {
                            outer.set(outer.get() + skips.get());
                        }
                        if inner.is_empty() {
                            if let Some((_, log)) = context.marks {
                                log.borrow_mut().extend(marked.into_inner());
                            }
                            if skips.get() == 0 {
                                matched += 1;
                            } else {
                                through_unset += 1;
                            }
                        }
                    }
                    if !(matched == 1 || (matched == 0 && through_unset > 0)) {
                        fail(
                            out,
                            "oneOf",
                            format!(
                                "the value matches {matched} of the {} branches, not one ({through_unset} more through `unset`)",
                                branches.len()
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether `text` matches `pattern`, compiled once.
    fn matches(&self, pattern: &str, text: &str) -> Result<bool, String> {
        if let Some(regex) = self.patterns.borrow().get(pattern) {
            return Ok(regex.is_match(text));
        }
        let regex = Regex::new(pattern)
            .map_err(|error| format!("the pattern `{pattern}` does not compile: {error}"))?;
        let matched = regex.is_match(text);
        self.patterns
            .borrow_mut()
            .insert(pattern.to_string(), regex);
        Ok(matched)
    }
}

/// A detail prefixed by the place it was found at.
pub fn located(at: &str, detail: &str) -> String {
    if at.is_empty() {
        format!("(root): {detail}")
    } else {
        format!("{at}: {detail}")
    }
}

/// How a walk over a schema reads one member of a schema object.
pub(crate) enum Member<'a> {
    /// The value of the keyword `const` or `enum`: data, never a schema.
    Data,
    /// The value of `properties` or `$defs`: its keys are names, not
    /// keywords, and each of its values is a schema.
    Named(&'a [(String, Json)]),
    /// Any other member, read as it stands.
    Walked,
}

/// How the member `key` of a schema object, of value `value`, is read:
/// the one place a walk decides between a keyword and a name.
pub(crate) fn member<'a>(key: &str, value: &'a Json) -> Member<'a> {
    match (key, value) {
        ("const" | "enum", _) => Member::Data,
        ("properties" | "$defs", Json::Object(named)) => Member::Named(named),
        _ => Member::Walked,
    }
}

/// Every `$ref` of a document with the pointer of the schema that holds it.
pub(crate) fn collect_references(value: &Json, at: &str, out: &mut Vec<(String, String)>) {
    match value {
        Json::Object(members) => {
            for (key, value) in members {
                let here = child(at, key);
                match member(key, value) {
                    Member::Data => {}
                    Member::Named(named) => {
                        for (name, schema) in named {
                            collect_references(schema, &child(&here, name), out);
                        }
                    }
                    Member::Walked => {
                        if key == "$ref"
                            && let Some(reference) = value.as_str()
                        {
                            out.push((at.to_string(), reference.to_string()));
                        } else {
                            collect_references(value, &here, out);
                        }
                    }
                }
            }
        }
        Json::Array(items) => {
            for (position, item) in items.iter().enumerate() {
                collect_references(item, &index(at, position), out);
            }
        }
        _ => {}
    }
}

/// Lint rule 2 over one schema document: each finding with the pointer of
/// the schema it concerns.
pub fn profile_document(document: &Json, out: &mut Vec<(String, String)>) {
    if !matches!(document, Json::Object(_)) {
        out.push((String::new(), "a schema document is an object".to_string()));
        return;
    }
    match document.get("$id") {
        Some(Json::String(id)) if !id.is_empty() => {}
        _ => out.push((
            String::new(),
            "the document has no `$id` string".to_string(),
        )),
    }
    profile_schema(document, "", Position::Root, out);
}

/// Where a schema sits: the root of its document, the value of a property,
/// or anywhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Position {
    Root,
    Property,
    Inner,
}

fn profile_schema(schema: &Json, at: &str, position: Position, out: &mut Vec<(String, String)>) {
    let Json::Object(members) = schema else {
        note(out, at, "a schema here is an object".to_string());
        return;
    };
    let names: Vec<&str> = members.iter().map(|(key, _)| key.as_str()).collect();
    for (keyword, value) in members {
        let keyword = keyword.as_str();
        if keyword.starts_with("x-") && keyword != ANNOTATION
            || OTHER_ANNOTATIONS.contains(&keyword)
        {
            note(
                out,
                at,
                format!(
                    "the annotation `{keyword}`: the one annotation of the profile is `{ANNOTATION}`"
                ),
            );
            continue;
        }
        if !KEYWORDS.contains(&keyword) {
            note(
                out,
                at,
                format!("the keyword `{keyword}` is outside the restricted subset"),
            );
            continue;
        }
        match keyword {
            "$id" | "$defs" if position != Position::Root => {
                note(
                    out,
                    at,
                    format!("`{keyword}` is written at the root of a document only"),
                );
            }
            "$id" | "$comment" => {
                if value.as_str().is_none() {
                    note(out, at, format!("`{keyword}` is a string"));
                }
            }
            "$defs" | "properties" => match value {
                Json::Object(defined) => {
                    let inner = if keyword == "properties" {
                        Position::Property
                    } else {
                        Position::Inner
                    };
                    for (name, sub) in defined {
                        profile_schema(sub, &child(&child(at, keyword), name), inner, out);
                    }
                }
                _ => note(out, at, format!("`{keyword}` is an object of schemas")),
            },
            "$ref" => {
                let allowed = ["$ref", "$comment", ANNOTATION];
                if let Some(other) = names.iter().find(|name| !allowed.contains(name)) {
                    note(
                        out,
                        at,
                        format!(
                            "`$ref` has the sibling `{other}`: its only siblings are `$comment` and `{ANNOTATION}`"
                        ),
                    );
                }
                match value.as_str() {
                    Some(reference) if reference_shape_is_valid(reference) => {}
                    _ => note(
                        out,
                        at,
                        "`$ref` is `#/$defs/<name>`, `<id>` or `<id>#/$defs/<name>`".to_string(),
                    ),
                }
            }
            "type" => {
                let valid = match value {
                    Json::String(name) => TYPES.contains(&name.as_str()),
                    Json::Array(items) => {
                        !items.is_empty()
                            && items.iter().enumerate().all(|(i, item)| {
                                item.as_str().is_some_and(|name| TYPES.contains(&name))
                                    && !items[..i].contains(item)
                            })
                    }
                    _ => false,
                };
                if !valid {
                    note(
                        out,
                        at,
                        format!(
                            "`type` names one or more distinct types of {}",
                            TYPES.join(", ")
                        ),
                    );
                }
            }
            "enum" => {
                let valid = value.as_array().is_some_and(|items| {
                    !items.is_empty()
                        && items
                            .iter()
                            .enumerate()
                            .all(|(i, item)| !items[..i].iter().any(|before| before.same(item)))
                });
                if !valid {
                    note(
                        out,
                        at,
                        "`enum` is a non-empty array of distinct values".to_string(),
                    );
                }
            }
            "required" => {
                let defined = schema
                    .get("properties")
                    .and_then(Json::as_object)
                    .unwrap_or(&[]);
                match value.as_array() {
                    Some(items) => {
                        for (i, item) in items.iter().enumerate() {
                            match item.as_str() {
                                Some(name) if items[..i].contains(item) => {
                                    note(out, at, format!("`required` names `{name}` twice"));
                                }
                                Some(name) if !defined.iter().any(|(key, _)| key == name) => note(
                                    out,
                                    at,
                                    format!(
                                        "`required` names `{name}`, which `properties` does not define"
                                    ),
                                ),
                                Some(_) => {}
                                None => {
                                    note(out, at, "`required` is an array of strings".to_string())
                                }
                            }
                        }
                    }
                    None => note(out, at, "`required` is an array of strings".to_string()),
                }
            }
            "additionalProperties" => match value {
                Json::Bool(false) => {}
                Json::Object(_) => profile_schema(value, &child(at, keyword), Position::Inner, out),
                _ => note(
                    out,
                    at,
                    "`additionalProperties` is `false` or a schema".to_string(),
                ),
            },
            "propertyNames" | "items" => {
                profile_schema(value, &child(at, keyword), Position::Inner, out);
            }
            "minProperties" | "maxProperties" | "minItems" | "maxItems" | "minLength"
            | "maxLength" => {
                if !value.as_integer().is_some_and(|bound| bound >= 0) {
                    note(out, at, format!("`{keyword}` is a non-negative integer"));
                }
            }
            "minimum" | "maximum" => {
                if value.as_integer().is_none() {
                    note(out, at, format!("`{keyword}` is an integer"));
                }
            }
            "uniqueItems" => {
                if value != &Json::Bool(true) {
                    note(
                        out,
                        at,
                        "`uniqueItems` is written `true` or not at all".to_string(),
                    );
                }
            }
            "pattern" => match value.as_str() {
                Some(pattern) => {
                    if let Err(error) = pattern_profile(pattern) {
                        note(out, at, format!("the pattern `{pattern}`: {error}"));
                    } else if let Err(error) = Regex::new(pattern) {
                        note(
                            out,
                            at,
                            format!("the pattern `{pattern}` does not compile: {error}"),
                        );
                    }
                }
                None => note(out, at, "`pattern` is a string".to_string()),
            },
            "oneOf" => match value.as_array() {
                Some(branches) if branches.len() >= 2 => {
                    for (position, branch) in branches.iter().enumerate() {
                        profile_schema(
                            branch,
                            &index(&child(at, keyword), position),
                            Position::Inner,
                            out,
                        );
                    }
                }
                _ => note(
                    out,
                    at,
                    "`oneOf` is an array of two schemas or more".to_string(),
                ),
            },
            ANNOTATION => {
                if position != Position::Property {
                    note(
                        out,
                        at,
                        format!("`{ANNOTATION}` is written on a property only"),
                    );
                } else if !value.as_str().is_some_and(is_decision) {
                    note(
                        out,
                        at,
                        format!("`{ANNOTATION}` holds a decision identifier (`A5`, `B1`)"),
                    );
                }
            }
            _ => {}
        }
    }
    let typed_object = match schema.get("type") {
        Some(Json::String(name)) => name == "object",
        Some(Json::Array(items)) => items.iter().any(|item| item.as_str() == Some("object")),
        _ => false,
    };
    let object_applicator = [
        "properties",
        "required",
        "propertyNames",
        "minProperties",
        "maxProperties",
    ]
    .iter()
    .any(|keyword| schema.get(keyword).is_some());
    if (typed_object || object_applicator) && schema.get("additionalProperties").is_none() {
        out.push((
            at.to_string(),
            "an object schema states `additionalProperties`".to_string(),
        ));
    }
    if position == Position::Property {
        let cites = schema
            .get("$comment")
            .and_then(Json::as_str)
            .is_some_and(cites_a_rule);
        if !cites {
            out.push((
                at.to_string(),
                "the property cites no rule: its `$comment` starts with `<record>#<rule>`"
                    .to_string(),
            ));
        }
    }
}

/// One finding of the profile at `at`.
fn note(out: &mut Vec<(String, String)>, at: &str, detail: String) {
    out.push((at.to_string(), detail));
}

/// Whether a `$ref` has one of the three shapes of the profile.
fn reference_shape_is_valid(reference: &str) -> bool {
    let definition = |fragment: &str| {
        fragment
            .strip_prefix("/$defs/")
            .is_some_and(|name| !name.is_empty() && !name.contains('/'))
    };
    match reference.split_once('#') {
        Some((id, fragment)) => !id.contains(char::is_whitespace) && definition(fragment),
        None => !reference.is_empty() && !reference.contains(char::is_whitespace),
    }
}

/// Whether a `$comment` starts with a rule citation.
pub fn cites_a_rule(comment: &str) -> bool {
    Regex::new(CITATION).is_ok_and(|regex| regex.is_match(comment))
}

/// Whether a text is a decision identifier.
pub fn is_decision(text: &str) -> bool {
    Regex::new(DECISION).is_ok_and(|regex| regex.is_match(text))
}

/// The pattern constructs of the subset: `Ok` when `pattern` uses them
/// alone, otherwise the first construct outside it.
pub fn pattern_profile(pattern: &str) -> Result<(), String> {
    let chars: Vec<char> = pattern.chars().collect();
    if chars.first() != Some(&'^') {
        return Err("it is not anchored at its start with `^`".to_string());
    }
    let ends_anchored = chars.len() >= 2 && chars[chars.len() - 1] == '$' && {
        let backslashes = chars[1..chars.len() - 1]
            .iter()
            .rev()
            .take_while(|c| **c == '\\')
            .count();
        backslashes % 2 == 0
    };
    if !ends_anchored {
        return Err("it is not anchored at its end with `$`".to_string());
    }
    let body = &chars[1..chars.len() - 1];
    let mut at = 0;
    let mut depth = 0usize;
    // Whether the previous construct is an atom a quantifier may follow.
    let mut quantifiable = false;
    while at < body.len() {
        let c = body[at];
        match c {
            '\\' => {
                let Some(&escaped) = body.get(at + 1) else {
                    return Err("it ends with a lone `\\`".to_string());
                };
                if !"\\.*+?()[]{}|^$/-".contains(escaped) {
                    return Err(format!("the escape `\\{escaped}` is outside the subset"));
                }
                at += 2;
                quantifiable = true;
            }
            '(' => {
                if body.get(at + 1) == Some(&'?') {
                    if body.get(at + 2) != Some(&':') {
                        return Err("a group other than `(...)` and `(?:...)`".to_string());
                    }
                    at += 3;
                } else {
                    at += 1;
                }
                depth += 1;
                quantifiable = false;
            }
            ')' => {
                if depth == 0 {
                    return Err("a `)` closes no group".to_string());
                }
                depth -= 1;
                at += 1;
                quantifiable = true;
            }
            '|' => {
                if depth == 0 {
                    return Err(
                        "a `|` outside a group: the anchors would bind one alternative each; write `^(a|b)$`"
                            .to_string(),
                    );
                }
                at += 1;
                quantifiable = false;
            }
            '[' => {
                at = class_end(body, at + 1)?;
                quantifiable = true;
            }
            '*' | '+' | '?' | '{' => {
                if !quantifiable {
                    return Err(format!(
                        "the quantifier `{c}` follows nothing it can repeat"
                    ));
                }
                at = if c == '{' {
                    counted_end(body, at + 1)?
                } else {
                    at + 1
                };
                if matches!(body.get(at), Some('?' | '+')) {
                    return Err("a lazy or possessive quantifier".to_string());
                }
                if matches!(body.get(at), Some('*' | '{')) {
                    return Err("a quantifier follows a quantifier".to_string());
                }
                quantifiable = false;
            }
            '.' => return Err("`.` is outside the subset: write a class".to_string()),
            '^' | '$' => {
                return Err(format!("the assertion `{c}` is written at an end only"));
            }
            ']' | '}' => return Err(format!("an unescaped `{c}`")),
            ' '..='~' => {
                at += 1;
                quantifiable = true;
            }
            _ => {
                return Err(format!(
                    "the character `{}` is not printable ASCII",
                    c.escape_default()
                ));
            }
        }
    }
    if depth != 0 {
        return Err("a group is not closed".to_string());
    }
    Ok(())
}

/// The position after the `]` that closes a class opened before `at`.
fn class_end(body: &[char], mut at: usize) -> Result<usize, String> {
    if body.get(at) == Some(&'^') {
        return Err("a negated class".to_string());
    }
    let mut items = 0;
    let mut previous: Option<char> = None;
    loop {
        let Some(&c) = body.get(at) else {
            return Err("a class is not closed".to_string());
        };
        let literal = match c {
            ']' => {
                if items == 0 {
                    return Err("an empty class".to_string());
                }
                return Ok(at + 1);
            }
            '[' => return Err("a `[` inside a class: escape it".to_string()),
            '\\' => {
                let Some(&escaped) = body.get(at + 1) else {
                    return Err("a class ends with a lone `\\`".to_string());
                };
                if !"\\[]^-".contains(escaped) {
                    return Err(format!(
                        "the escape `\\{escaped}` inside a class is outside the subset"
                    ));
                }
                at += 2;
                escaped
            }
            '&' | '~' | '-' if body.get(at + 1) == Some(&c) => {
                return Err(format!("`{c}{c}` inside a class"));
            }
            '-' if items > 0 && body.get(at + 1).is_some_and(|next| *next != ']') => {
                let Some(low) = previous else {
                    return Err("a `-` follows a range inside a class".to_string());
                };
                let high = match body.get(at + 1) {
                    Some('\\') => *body.get(at + 2).ok_or("a class ends with a lone `\\`")?,
                    Some(&next) => next,
                    None => return Err("a class is not closed".to_string()),
                };
                if !(' '..='~').contains(&high) || high < low {
                    return Err(format!("the range `{low}-{high}` is reversed or not ASCII"));
                }
                at += if body.get(at + 1) == Some(&'\\') {
                    3
                } else {
                    2
                };
                previous = None;
                items += 1;
                continue;
            }
            ' '..='~' => {
                at += 1;
                c
            }
            _ => {
                return Err(format!(
                    "the character `{}` inside a class is not printable ASCII",
                    c.escape_default()
                ));
            }
        };
        previous = Some(literal);
        items += 1;
    }
}

/// The position after the `}` of a counted quantifier opened before `at`:
/// `{n}`, `{n,}` or `{n,m}` with `n <= m`.
fn counted_end(body: &[char], at: usize) -> Result<usize, String> {
    let close = body[at..]
        .iter()
        .position(|c| *c == '}')
        .ok_or("a `{` that opens no counted quantifier")?;
    let inside: String = body[at..at + close].iter().collect();
    let number = |text: &str| {
        (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.parse::<u32>().ok())
            .flatten()
    };
    let valid = match inside.split_once(',') {
        None => number(&inside).is_some(),
        Some((low, "")) => number(low).is_some(),
        Some((low, high)) => matches!((number(low), number(high)), (Some(l), Some(h)) if l <= h),
    };
    if !valid {
        return Err(format!("`{{{inside}}}` is not a counted quantifier"));
    }
    Ok(at + close + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::{Role, parse_bytes};

    fn json(text: &str) -> Json {
        parse_bytes(text.as_bytes(), Role::Schema).expect("clear JSON")
    }

    #[test]
    fn patterns_of_the_subset_pass() {
        for pattern in [
            "^[a-z0-9][a-z0-9-]*$",
            "^[0-9a-f]{96}$",
            "^(/[A-Za-z0-9._~-]*)*$",
            "^(?:ab|cd)?x{2,}y{1,3}$",
            "^\\.\\$\\-\\/$",
            "^[-a]$",
            "^[a-]$",
            "^[\\]\\[\\\\\\^\\-]$",
            "^$",
            "^[A-Za-z0-9_-]*$",
            "^(a|b)$",
            "^(?:ab|cd)e$",
        ] {
            assert_eq!(pattern_profile(pattern), Ok(()), "{pattern}");
            assert!(Regex::new(pattern).is_ok(), "{pattern} compiles");
        }
    }

    #[test]
    fn constructs_outside_the_subset_are_refused() {
        for (pattern, said) in [
            ("[a-z]+$", "start"),
            ("^[a-z]+", "end"),
            ("^[a-z]+\\$", "end"),
            ("^\\d+$", "\\d"),
            ("^\\w$", "\\w"),
            ("^\\s$", "\\s"),
            ("^\\bx$", "\\b"),
            ("^\\u0041$", "\\u"),
            ("^\\1$", "\\1"),
            ("^a.b$", "`.`"),
            ("^[^a]$", "negated"),
            ("^[[a]]$", "inside a class"),
            ("^[a&&b]$", "&&"),
            ("^[a--b]$", "--"),
            ("^[a~~b]$", "~~"),
            ("^[z-a]$", "reversed"),
            ("^[a-c-e]$", "follows a range"),
            ("^[]$", "empty"),
            ("^[a$", "not closed"),
            ("^(?=a)$", "group other"),
            ("^(?<n>a)$", "group other"),
            ("^(?i)a$", "group other"),
            ("^a*?$", "lazy"),
            ("^a+?$", "lazy"),
            ("^a{2}?$", "lazy"),
            ("^a**$", "follows a quantifier"),
            ("^*a$", "follows nothing"),
            ("^(*)$", "follows nothing"),
            ("^(a|*)$", "follows nothing"),
            ("^a|b$", "a `|` outside a group"),
            ("^ab|$", "a `|` outside a group"),
            ("^a{x}$", "counted"),
            ("^a{3,2}$", "counted"),
            ("^a{$", "counted"),
            ("^a}$", "unescaped"),
            ("^a]$", "unescaped"),
            ("^a^b$", "at an end"),
            ("^a$b$", "at an end"),
            ("^(a$", "not closed"),
            ("^a)$", "closes no group"),
            ("^\u{e9}$", "not printable ASCII"),
            ("^[\u{e9}]$", "not printable ASCII"),
            ("^a\\", "end"),
        ] {
            let result = pattern_profile(pattern);
            assert!(result.is_err(), "{pattern} is accepted");
            let error = result.unwrap_err();
            assert!(error.contains(said), "{pattern}: {error}");
        }
    }

    fn profile(text: &str) -> Vec<String> {
        let mut found = Vec::new();
        profile_document(&json(text), &mut found);
        found
            .into_iter()
            .map(|(at, detail)| located(&at, &detail))
            .collect()
    }

    #[test]
    fn a_document_in_the_profile_has_no_finding() {
        let clean = r##"{ "$id": "urn:t", "$comment": "x", "type": "object", "additionalProperties": false,
            "required": ["a"],
            "properties": { "a": { "$comment": "0007#3.2 a", "x-provisional": "B1", "$ref": "#/$defs/d" } },
            "$defs": { "d": { "oneOf": [ { "type": "null" }, { "type": ["string", "null"], "minLength": 1 } ] } } }"##;
        assert_eq!(profile(clean), Vec::<String>::new());
    }

    #[test]
    fn each_rule_of_the_profile_is_red_alone() {
        let base = |properties: &str, rest: &str| {
            format!(
                r##"{{ "$id": "urn:t", "type": "object", "additionalProperties": false, "properties": {{ {properties} }}{rest} }}"##
            )
        };
        for (text, said) in [
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "description": "d" }"##,
                    "",
                ),
                "the annotation `description`",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "x-other": 1 }"##, ""),
                "the annotation `x-other`",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "format": "uri" }"##, ""),
                "keyword `format` is outside",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "$schema": "s" }"##, ""),
                "keyword `$schema` is outside",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "allOf": [] }"##, ""),
                "keyword `allOf` is outside",
            ),
            (base(r##""a": { "type": "string" }"##, ""), "cites no rule"),
            (
                base(r##""a": { "$comment": "see 0007#1" }"##, ""),
                "cites no rule",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "x-provisional": "soon" }"##,
                    "",
                ),
                "holds a decision identifier",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "$id": "urn:u" }"##, ""),
                "at the root of a document only",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "$ref": "#/$defs/d", "type": "string" }"##,
                    r##", "$defs": { "d": {} }"##,
                ),
                "has the sibling `type`",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "$ref": "#/properties/b" }"##,
                    "",
                ),
                "`$ref` is `#/$defs/<name>`",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "type": "number" }"##, ""),
                "`type` names",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "type": ["string", "string"] }"##,
                    "",
                ),
                "`type` names",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "enum": [] }"##, ""),
                "`enum` is a non-empty array",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "enum": [1, 1] }"##, ""),
                "`enum` is a non-empty array",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "minLength": -1 }"##, ""),
                "non-negative integer",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "uniqueItems": false }"##,
                    "",
                ),
                "`uniqueItems` is written `true`",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "oneOf": [ {} ] }"##, ""),
                "two schemas or more",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "properties": {} }"##, ""),
                "states `additionalProperties`",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "propertyNames": { "pattern": "^a$" } }"##,
                    "",
                ),
                "states `additionalProperties`",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "minProperties": 1 }"##,
                    "",
                ),
                "states `additionalProperties`",
            ),
            (
                base(r##""a": { "$comment": "0007#1 a", "type": "object" }"##, ""),
                "states `additionalProperties`",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "additionalProperties": true }"##,
                    "",
                ),
                "`additionalProperties` is `false` or a schema",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a" }"##,
                    r##", "required": ["b"]"##,
                ),
                "`required` names `b`, which `properties` does not define",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a" }"##,
                    r##", "required": ["a", "a"]"##,
                ),
                "`required` names `a` twice",
            ),
            (
                base(
                    r##""a": { "$comment": "0007#1 a", "pattern": "^\\d$" }"##,
                    "",
                ),
                "the escape `\\d`",
            ),
            (r##"{ "type": "string" }"##.to_string(), "no `$id`"),
            (
                r##"{ "$id": "urn:t", "x-provisional": "B1" }"##.to_string(),
                "on a property only",
            ),
            (r##"[1]"##.to_string(), "a schema document is an object"),
        ] {
            let found = profile(&text);
            assert!(
                found.iter().any(|finding| finding.contains(said)),
                "{text}\n{said}\n{found:#?}"
            );
        }
    }

    fn registry(texts: &[&str]) -> Registry {
        let (registry, violations) = Registry::load(
            texts
                .iter()
                .enumerate()
                .map(|(i, text)| (format!("s{i}.schema.json"), json(text)))
                .collect(),
        );
        assert_eq!(violations, Vec::new());
        registry
    }

    fn failures(
        registry: &Registry,
        reference: &str,
        instance: &str,
    ) -> Vec<(String, &'static str)> {
        registry
            .validate(reference, &json(instance), Context::default())
            .expect("judged")
            .into_iter()
            .map(|failure| (failure.at, failure.keyword))
            .collect()
    }

    const OBJECT: &str = r##"{ "$id": "urn:o", "type": "object", "additionalProperties": false,
        "required": ["n", "s"],
        "properties": {
            "n": { "$comment": "0007#1 n", "type": "integer", "minimum": 1, "maximum": 3 },
            "s": { "$comment": "0007#1 s", "type": "string", "minLength": 2, "maxLength": 3, "pattern": "^[a-z]+$" },
            "e": { "$comment": "0007#1 e", "enum": ["x", "y"] },
            "c": { "$comment": "0007#1 c", "const": { "k": [1] } },
            "a": { "$comment": "0007#1 a", "type": "array", "minItems": 1, "maxItems": 2, "uniqueItems": true, "items": { "$ref": "urn:other#/$defs/flag" } },
            "m": { "$comment": "0007#1 m", "type": "object", "minProperties": 1, "maxProperties": 1,
                   "propertyNames": { "pattern": "^[A-Z]+$" }, "additionalProperties": { "type": "null" } },
            "o": { "$comment": "0007#1 o", "oneOf": [ { "type": "integer" }, { "type": "integer", "minimum": 0 } ] },
            "p": { "$comment": "0007#1 p", "type": "string", "x-provisional": "B1" }
        } }"##;
    const OTHER: &str = r#"{ "$id": "urn:other", "$defs": { "flag": { "type": "boolean" } } }"#;

    #[test]
    fn each_keyword_fails_at_the_place_it_judges() {
        let registry = registry(&[OBJECT, OTHER]);
        assert_eq!(
            failures(&registry, "urn:o", r#"{ "n": 2, "s": "ab" }"#),
            Vec::new()
        );
        for (instance, expected) in [
            (r#"{ "s": "ab" }"#, vec![("", "required")]),
            (
                r#"{ "n": 2, "s": "ab", "z": 1 }"#,
                vec![("/z", "additionalProperties")],
            ),
            (r#"{ "n": "2", "s": "ab" }"#, vec![("/n", "type")]),
            (r#"{ "n": 0, "s": "ab" }"#, vec![("/n", "minimum")]),
            (r#"{ "n": 4, "s": "ab" }"#, vec![("/n", "maximum")]),
            (r#"{ "n": 2, "s": "a" }"#, vec![("/s", "minLength")]),
            (r#"{ "n": 2, "s": "abcd" }"#, vec![("/s", "maxLength")]),
            (r#"{ "n": 2, "s": "aB" }"#, vec![("/s", "pattern")]),
            (r#"{ "n": 2, "s": "ab", "e": "z" }"#, vec![("/e", "enum")]),
            (
                r#"{ "n": 2, "s": "ab", "c": { "k": [2] } }"#,
                vec![("/c", "const")],
            ),
            (
                r#"{ "n": 2, "s": "ab", "a": [] }"#,
                vec![("/a", "minItems")],
            ),
            (
                r#"{ "n": 2, "s": "ab", "a": [true, false, true] }"#,
                vec![("/a", "maxItems"), ("/a", "uniqueItems")],
            ),
            (r#"{ "n": 2, "s": "ab", "a": [1] }"#, vec![("/a/0", "type")]),
            (
                r#"{ "n": 2, "s": "ab", "m": {} }"#,
                vec![("/m", "minProperties")],
            ),
            (
                r#"{ "n": 2, "s": "ab", "m": { "A": null, "B": null } }"#,
                vec![("/m", "maxProperties")],
            ),
            (
                r#"{ "n": 2, "s": "ab", "m": { "a": null } }"#,
                vec![("/m/a", "propertyNames")],
            ),
            (
                r#"{ "n": 2, "s": "ab", "m": { "A": 1 } }"#,
                vec![("/m/A", "type")],
            ),
            (r#"{ "n": 2, "s": "ab", "o": 1 }"#, vec![("/o", "oneOf")]),
            (r#"{ "n": 2, "s": "ab", "o": "x" }"#, vec![("/o", "oneOf")]),
        ] {
            let expected: Vec<(String, &str)> = expected
                .into_iter()
                .map(|(at, k)| (at.to_string(), k))
                .collect();
            assert_eq!(
                failures(&registry, "urn:o", instance),
                expected,
                "{instance}"
            );
        }
        assert_eq!(
            failures(&registry, "urn:o", r#"{ "n": 2, "s": "ab", "o": -1 }"#),
            Vec::new()
        );
    }

    #[test]
    fn unset_passes_a_contested_property_of_the_decision_named_alone() {
        let registry = registry(&[OBJECT, OTHER]);
        let instance = json(r#"{ "n": 2, "s": "ab", "p": "unset" }"#);
        let log = RefCell::new(Vec::new());
        let context = Context {
            provisional: Some("B1"),
            contested: Some(&log),
            ..Context::default()
        };
        assert_eq!(
            registry.validate("urn:o", &instance, context),
            Ok(Vec::new())
        );
        assert_eq!(log.into_inner(), vec![("/p".to_string(), false)]);
        let written = json(r#"{ "n": 2, "s": "ab", "p": "x" }"#);
        let log = RefCell::new(Vec::new());
        let context = Context {
            provisional: Some("B1"),
            contested: Some(&log),
            ..Context::default()
        };
        assert_eq!(
            registry.validate("urn:o", &written, context),
            Ok(Vec::new())
        );
        assert_eq!(log.into_inner(), vec![("/p".to_string(), true)]);
        let log = RefCell::new(Vec::new());
        let other = Context {
            provisional: Some("B2"),
            contested: Some(&log),
            ..Context::default()
        };
        let number = json(r#"{ "n": 2, "s": "ab", "p": 1 }"#);
        assert_eq!(
            registry.validate("urn:o", &number, other).map(|f| f.len()),
            Ok(1)
        );
        assert!(log.into_inner().is_empty());
    }

    #[test]
    fn a_reference_to_nothing_is_a_profile_finding_and_never_a_pass() {
        let (registry, violations) = Registry::load(vec![(
            "s.schema.json".to_string(),
            json(
                r#"{ "$id": "urn:r", "additionalProperties": false, "properties": { "a": { "$comment": "0007#1 a", "$ref": "urn:none" } } }"#,
            ),
        )]);
        assert_eq!(violations.len(), 1, "{violations:?}");
        assert!(
            violations[0].detail.contains("names no schema loaded"),
            "{violations:?}"
        );
        assert!(
            registry
                .validate("urn:r", &json(r#"{ "a": 1 }"#), Context::default())
                .is_err()
        );
        assert!(
            registry
                .validate("urn:absent", &json("1"), Context::default())
                .is_err()
        );
    }

    #[test]
    fn a_reference_beneath_a_property_named_const_is_read_and_one_in_a_const_value_is_data() {
        let (_, violations) = Registry::load(vec![(
            "s.schema.json".to_string(),
            json(
                r#"{ "$id": "urn:r", "additionalProperties": false, "properties": { "const": { "$comment": "0007#1 a", "$ref": "urn:none" } } }"#,
            ),
        )]);
        let details: Vec<String> = violations.iter().map(|v| v.detail.clone()).collect();
        assert_eq!(
            details,
            ["/properties/const: `$ref` `urn:none` names no schema loaded: `urn:none`"]
        );
        let (_, violations) = Registry::load(vec![(
            "s.schema.json".to_string(),
            json(
                r#"{ "$id": "urn:r", "additionalProperties": false, "properties": { "a": { "$comment": "0007#1 a", "const": { "$ref": "urn:none" } } } }"#,
            ),
        )]);
        assert!(violations.is_empty(), "{violations:?}");
    }

    #[test]
    fn a_reference_loop_is_an_error_never_a_pass() {
        let (registry, _) = Registry::load(vec![(
            "s.schema.json".to_string(),
            json(
                r##"{ "$id": "urn:l", "$ref": "#/$defs/a", "$defs": { "a": { "$ref": "#/$defs/a" } } }"##,
            ),
        )]);
        let error = registry
            .validate("urn:l", &json("1"), Context::default())
            .expect_err("a loop");
        assert!(error.contains("a loop"), "{error}");
    }

    const MARKED: &str = r##"{ "$id": "urn:m", "type": "object", "additionalProperties": false,
        "properties": {
            "a": { "$comment": "0007#1 a", "$ref": "#/$defs/bytes" },
            "b": { "$comment": "0007#1 b", "oneOf": [{ "type": "null" }, { "$ref": "#/$defs/bytes" }] },
            "c": { "$comment": "0007#1 c", "oneOf": [{ "type": "string" }, { "type": "object", "additionalProperties": {}, "properties": { "d": { "$comment": "0007#1 d", "$ref": "#/$defs/bytes" } } }] }
        },
        "$defs": { "bytes": { "type": "object", "additionalProperties": false, "required": ["b64u"], "properties": { "b64u": { "$comment": "0007#1 b64u", "type": "string" } } } } }"##;

    /// A `$ref` to the marked definition notes where it judges, but not
    /// from a `oneOf` branch that did not match.
    #[test]
    fn a_mark_notes_the_places_a_definition_judges_through_the_branches_that_match() {
        let registry = registry(&[MARKED]);
        let marks = |text: &str| {
            let log = RefCell::new(Vec::new());
            let context = Context {
                marks: Some((&["urn:m#/$defs/bytes"], &log)),
                ..Context::default()
            };
            registry
                .validate("urn:m", &json(text), context)
                .expect("judged");
            log.into_inner()
        };
        assert_eq!(
            marks(r#"{ "a": { "b64u": "" }, "b": { "b64u": "" }, "c": { "d": { "b64u": "" } } }"#),
            ["/a", "/b", "/c/d"]
        );
        assert_eq!(marks(r#"{ "b": null, "c": "x" }"#), Vec::<String>::new());
        // The place a branch that failed would have given is not noted.
        assert_eq!(marks(r#"{ "b": { "file": "x" } }"#), Vec::<String>::new());
    }

    const BRANCHES: &str = r##"{ "$id": "urn:b", "oneOf": [
        { "type": "object", "additionalProperties": false, "required": ["k", "p"], "properties": {
            "k": { "$comment": "0007#1 k", "const": 1 },
            "p": { "$comment": "0007#1 p", "const": "a", "x-provisional": "B1" } } },
        { "type": "object", "additionalProperties": false, "required": ["k", "p"], "properties": {
            "k": { "$comment": "0007#1 k", "const": 1 },
            "p": { "$comment": "0007#1 p", "const": "b", "x-provisional": "B1" } } } ] }"##;

    fn branch_failures(instance: &str, provisional: Option<&str>) -> Vec<(String, &'static str)> {
        let registry = registry(&[BRANCHES]);
        let log = RefCell::new(Vec::new());
        let context = Context {
            provisional,
            contested: Some(&log),
            ..Context::default()
        };
        registry
            .validate("urn:b", &json(instance), context)
            .expect("judged")
            .into_iter()
            .map(|failure| (failure.at, failure.keyword))
            .collect()
    }

    #[test]
    fn branches_told_apart_by_a_contested_member_pass_a_provisional_vector() {
        assert_eq!(
            branch_failures(r#"{ "k": 1, "p": "unset" }"#, Some("B1")),
            Vec::new()
        );
        assert_eq!(
            branch_failures(r#"{ "k": 1, "p": "a" }"#, Some("B1")),
            Vec::new()
        );
        assert_eq!(branch_failures(r#"{ "k": 1, "p": "a" }"#, None), Vec::new());
        assert_eq!(
            branch_failures(r#"{ "k": 1, "p": "unset" }"#, None),
            vec![(String::new(), "oneOf")]
        );
        assert_eq!(
            branch_failures(r#"{ "k": 2, "p": "unset" }"#, Some("B1")),
            vec![(String::new(), "oneOf")]
        );
        assert_eq!(
            branch_failures(r#"{ "k": 1, "p": "c" }"#, Some("B1")),
            vec![(String::new(), "oneOf")]
        );
    }
}
