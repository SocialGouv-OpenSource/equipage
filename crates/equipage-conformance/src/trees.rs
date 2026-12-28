//! The trees of a vector (decision record 0007, section 3, rule 2, rows
//! "Bytes" and "Tree and environment", as the owner's answer on the plan
//! of #142 amends them), judged by lint rule 1:
//!
//! - each entry names its `root`, `XDG_STATE_HOME` or `HOME`, a variable
//!   whose value in the vector's environment is `scratch`; its key is that
//!   root and its path, and no two entries of one tree share a key, nor
//!   lies an entry below a file entry;
//! - the content of a file is one of three forms: `assemble` of a standard
//!   `generation/1` recipe, every recipe it reaches holding no operation
//!   and no pin; a seed (`file`) at a generation or orphan key alone; or
//!   `empty`. `b64u` and `repeat` never stand there, which the vector
//!   schema refuses.
//!
//! The base of the state tree is computed from the environment as record
//! 0006, section 2.1 does, and a generation key from that base.

use std::path::Path;

use crate::lint::Outcome;
use crate::recipes::Library;
use crate::report::Violation;
use crate::value::{Json, child, index};

pub const RULE_FORMAT: &str = "lint-1";

/// The schema of a generation file, the document a seed in a tree is.
pub const GENERATION_FILE_SCHEMA: &str = "urn:equipage:contract:generation-file:1";

/// The template a recipe in a tree fills.
pub const GENERATION_TEMPLATE: &str = "generation/1";

/// The two variables an entry's root may name.
pub const ROOTS: [&str; 2] = ["XDG_STATE_HOME", "HOME"];

/// The value of `name` in an environment: `unset` when it is not written.
fn value_of<'a>(environment: Option<&'a Json>, name: &str) -> &'a str {
    environment
        .and_then(|environment| environment.get(name))
        .and_then(Json::as_str)
        .unwrap_or("unset")
}

/// The base of the state tree, as record 0006, section 2.1 computes it:
/// the root variable that holds it and the path of the base under that
/// root. `None` when the environment gives no base.
pub fn base(environment: Option<&Json>) -> Option<(&'static str, &'static str)> {
    let xdg = value_of(environment, "XDG_STATE_HOME");
    if xdg == "scratch" {
        return Some(("XDG_STATE_HOME", ""));
    }
    if value_of(environment, "HOME") == "scratch" && matches!(xdg, "unset" | "empty" | "relative") {
        return Some(("HOME", ".local/state/"));
    }
    None
}

/// Whether `token` follows the identifier grammar of record 0003, rule 15.
pub(crate) fn is_identifier(token: &str) -> bool {
    let bytes = token.as_bytes();
    !bytes.is_empty()
        && bytes
            .iter()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
        && bytes.first() != Some(&b'-')
        && bytes.last() != Some(&b'-')
}

/// What a key is, under the base of `environment`: a generation file, its
/// orphan temporary file, or anything else. For a generation or orphan
/// key, the root fingerprint and the organisation its directories name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyKind {
    Generation { root: String, org: String },
    Orphan { root: String, org: String },
    Other,
}

pub fn key_kind(environment: Option<&Json>, root: &str, path: &str) -> KeyKind {
    let Some((base_root, prefix)) = base(environment) else {
        return KeyKind::Other;
    };
    if root != base_root {
        return KeyKind::Other;
    }
    let Some(rest) = path.strip_prefix(prefix) else {
        return KeyKind::Other;
    };
    let tokens: Vec<&str> = rest.split('/').collect();
    match tokens.as_slice() {
        ["equipage", "roots", fingerprint, "orgs", org, file]
            if fingerprint.len() == 96
                && fingerprint
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
                && is_identifier(org) =>
        {
            let (root, org) = (fingerprint.to_string(), org.to_string());
            match *file {
                "generation.json" => KeyKind::Generation { root, org },
                "generation.json.tmp" => KeyKind::Orphan { root, org },
                _ => KeyKind::Other,
            }
        }
        _ => KeyKind::Other,
    }
}

/// Every tree of a vector, by its place: the starting tree, the vector's
/// expected tree and each step's.
pub fn trees(vector: &Json) -> Vec<(String, &[Json])> {
    let mut places = vec![
        ("/tree".to_string(), vector.get("tree")),
        (
            "/expect/tree".to_string(),
            vector.get("expect").and_then(|expect| expect.get("tree")),
        ),
    ];
    for (position, step) in vector
        .get("steps")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        places.push((
            format!("{}/expect/tree", index("/steps", position)),
            step.get("expect").and_then(|expect| expect.get("tree")),
        ));
    }
    places
        .into_iter()
        .filter_map(|(at, value)| Some((at, value?.as_array()?)))
        .collect()
}

/// The key of the tree entry at `at` in `vector`, and its kind, when the
/// place is the content of a tree entry.
pub fn content_key(vector: &Json, at: &str) -> Option<(String, String, KeyKind)> {
    let entry_at = at.strip_suffix("/content")?;
    let (tree_at, _) = entry_at.rsplit_once('/')?;
    if !trees(vector).iter().any(|(place, _)| place == tree_at) {
        return None;
    }
    let entry = vector.pointer(entry_at)?;
    let root = entry.get("root")?.as_str()?.to_string();
    let path = entry.get("path")?.as_str()?.to_string();
    let kind = key_kind(vector.get("environment"), &root, &path);
    Some((root, path, kind))
}

/// Lint rule 1 over the trees of one vector.
pub fn tree_rules(library: &Library, dir: &Path, vector: &Json, path: &str, out: &mut Outcome) {
    let environment = vector.get("environment");
    let mut add = |detail: String| {
        out.violations
            .push(Violation::new(path, RULE_FORMAT, detail))
    };
    for (tree_at, entries) in trees(vector) {
        let mut keys: Vec<(&str, &str)> = Vec::new();
        let files: Vec<(&str, &str)> = entries
            .iter()
            .filter(|entry| entry.get("type").and_then(Json::as_str) == Some("file"))
            .filter_map(|entry| Some((entry.get("root")?.as_str()?, entry.get("path")?.as_str()?)))
            .collect();
        for (position, entry) in entries.iter().enumerate() {
            let at = index(&tree_at, position);
            let (Some(root), Some(entry_path)) = (
                entry.get("root").and_then(Json::as_str),
                entry.get("path").and_then(Json::as_str),
            ) else {
                continue;
            };
            let value = value_of(environment, root);
            if value != "scratch" {
                add(format!(
                    "{at}/root: `{root}` is `{value}` in the environment: an entry lies under a variable whose value is `scratch`"
                ));
            }
            if keys.contains(&(root, entry_path)) {
                add(format!(
                    "{at}/path: `{root}` and `{entry_path}` are the key of an entry before it: two entries of one tree never name one file"
                ));
            }
            keys.push((root, entry_path));
            if let Some((_, file)) = files.iter().find(|(file_root, file)| {
                *file_root == root && entry_path.starts_with(&format!("{file}/"))
            }) {
                add(format!(
                    "{at}/path: `{entry_path}` lies below `{file}`, a file of the same root"
                ));
            }
            let Some(content) = entry.get("content") else {
                continue;
            };
            let content_at = child(&at, "content");
            if let Some(name) = content.get("assemble").and_then(Json::as_str) {
                let Some(recipe) = library.recipes.get(name) else {
                    // Lint rule 8 names a recipe that does not exist.
                    continue;
                };
                if recipe.template() != GENERATION_TEMPLATE {
                    add(format!(
                        "{content_at}/assemble: `{name}` fills `{}`: a tree holds a generation file assembled from `{GENERATION_TEMPLATE}` alone",
                        recipe.template()
                    ));
                    continue;
                }
                let built = library.build(dir, name);
                for reached in &built.reached {
                    let Some(held) = library.recipes.get(reached) else {
                        continue;
                    };
                    for member in ["operation", "pinned"] {
                        if held.document.get(member).is_some() {
                            add(format!(
                                "{content_at}/assemble: `{name}` reaches `{reached}`, which holds `{member}`: every recipe a tree reaches is standard and unpinned"
                            ));
                        }
                    }
                }
            } else if content.get("file").is_some() {
                let kind = key_kind(environment, root, entry_path);
                if kind == KeyKind::Other {
                    add(format!(
                        "{content_at}/file: `{root}` and `{entry_path}` are no generation or orphan key under the base: a seed stands there alone, and any other file is `empty`"
                    ));
                }
            }
        }
    }
}

pub const RULE_CONSISTENCY: &str = "lint-9";

/// An operation that projects no tree and writes none (record 0002, rule
/// 7.1): the tree before the step after it is the tree before it.
pub const TREELESS: &str = "admit";

/// The operations of a command outside the state layer that a sequence of
/// state operations holds only once #144 judges what they publish.
const PUBLISHING_STEPS: [&str; 3] = ["bind", "cli.surface", "consent.cover"];

/// Whether the operation `operation` on `input` with the expectation
/// `expect` publishes: an import, or `state/tree` on an import's input,
/// whose outcome is `published`, or `state_io` at step 8.
pub fn publishes(operation: &str, input: Option<&Json>, expect: Option<&Json>) -> bool {
    let import = operation == "state/import"
        || (operation == "state/tree" && input.is_some_and(|input| input.get("bundle").is_some()));
    let Some(expect) = expect else {
        return false;
    };
    import
        && (expect.get("outcome").and_then(Json::as_str) == Some("published")
            || (expect.get("code").and_then(Json::as_str) == Some("state_io")
                && expect
                    .get("detail")
                    .and_then(|detail| detail.get("step"))
                    .and_then(Json::as_integer)
                    == Some(8)))
}

/// The entries of a tree by key, root and path.
fn by_key(entries: &[Json]) -> Vec<((String, String), &Json)> {
    entries
        .iter()
        .filter_map(|entry| {
            Some((
                (
                    entry.get("root")?.as_str()?.to_string(),
                    entry.get("path")?.as_str()?.to_string(),
                ),
                entry,
            ))
        })
        .collect()
}

/// The place of the tree before the operation of the part at `prefix`
/// (`""` for the vector): the tree the nearest step before it that
/// expects one leaves, over the steps that project no tree and write none
/// (`admit`); the starting tree when none does, `None` for an empty one;
/// or the finding of a step whose tree before cannot be told.
pub fn tree_before(vector: &Json, prefix: &str) -> Result<Option<String>, String> {
    let starting = || vector.get("tree").map(|_| "/tree".to_string());
    let steps = vector.get("steps").and_then(Json::as_array).unwrap_or(&[]);
    let Some(position) = prefix
        .strip_prefix("/steps/")
        .and_then(|position| position.parse::<usize>().ok())
    else {
        return Ok(starting());
    };
    let mut before = Ok(starting());
    for back in (0..position).rev() {
        let previous = &steps[back];
        if previous
            .get("expect")
            .and_then(|expect| expect.get("tree"))
            .is_some()
        {
            before = Ok(Some(format!("/steps/{back}/expect/tree")));
            break;
        }
        let operation = previous
            .get("operation")
            .and_then(Json::as_str)
            .unwrap_or("");
        if operation != TREELESS {
            before = Err(format!(
                "/steps/{back}: `{operation}` projects no tree, and a later operation needs one: the tree before an operation is the tree the step before it leaves, or, after `{TREELESS}`, the tree before `{TREELESS}`"
            ));
            break;
        }
    }
    before
}

/// The place of the tree before each operation of a vector that expects a
/// tree: `(the place of the expected tree, the place of the tree before
/// it)`, `None` for an empty tree; or the finding of a step whose tree
/// before cannot be told.
pub fn before_trees(vector: &Json) -> Vec<(String, Result<Option<String>, String>)> {
    let mut out = Vec::new();
    if vector
        .get("expect")
        .and_then(|expect| expect.get("tree"))
        .is_some()
    {
        out.push(("/expect/tree".to_string(), tree_before(vector, "")));
    }
    let steps = vector.get("steps").and_then(Json::as_array).unwrap_or(&[]);
    for (position, step) in steps.iter().enumerate() {
        if step
            .get("expect")
            .and_then(|expect| expect.get("tree"))
            .is_some()
        {
            let prefix = format!("/steps/{position}");
            out.push((
                format!("{prefix}/expect/tree"),
                tree_before(vector, &prefix),
            ));
        }
    }
    out
}

/// Lint rule 9 over the trees of one vector: until #144, every
/// expectation leaves its tree as it was (the rewrite guard,
/// [`generation_rewrites`]), and no vector or step publishes.
pub fn carry_rules(vector: &Json, path: &str, out: &mut Outcome) {
    let mut add = |detail: String| {
        out.violations
            .push(Violation::new(path, RULE_CONSISTENCY, detail))
    };
    let rewrites = generation_rewrites(vector);
    for detail in &rewrites {
        add(detail.clone());
    }
    let steps = vector.get("steps").and_then(Json::as_array).unwrap_or(&[]);
    let mut parts: Vec<(String, &Json)> = vec![(String::new(), vector)];
    parts.extend(
        steps
            .iter()
            .enumerate()
            .map(|(position, step)| (format!("/steps/{position}"), step)),
    );
    let in_state = vector
        .get("operation")
        .and_then(Json::as_str)
        .is_some_and(|operation| operation.starts_with("state/"))
        || steps.iter().any(|step| {
            step.get("operation")
                .and_then(Json::as_str)
                .is_some_and(|operation| operation.starts_with("state/"))
        });
    // Check the producer even when the next operation returns no tree or
    // carrier. A later tree consumer may report the same missing tree.
    if in_state
        || vector.get("layer").and_then(Json::as_str) == Some("state")
        || !trees(vector).is_empty()
    {
        for (position, step) in steps.iter().enumerate().take(steps.len().saturating_sub(1)) {
            if step.get("operation").and_then(Json::as_str) != Some(TREELESS)
                && let Err(detail) = tree_before(vector, &format!("/steps/{}", position + 1))
                && !rewrites.contains(&detail)
            {
                add(detail);
            }
        }
    }
    for (at, part) in parts {
        let operation = part.get("operation").and_then(Json::as_str).unwrap_or("");
        if publishes(operation, part.get("input"), part.get("expect")) {
            add(format!(
                "{}: a publication's tree is judged by #144",
                if at.is_empty() {
                    "/expect"
                } else {
                    at.as_str()
                }
            ));
        } else if !at.is_empty() && in_state && PUBLISHING_STEPS.contains(&operation) {
            add(format!(
                "{at}: `{operation}` in a sequence of state operations: a publication's tree is judged by #144"
            ));
        }
    }
}

/// The rewrite guard: each expected entry equals the entry of the same
/// key in the tree before the operation, and exists if and only if that
/// one does.
pub fn generation_rewrites(vector: &Json) -> Vec<String> {
    let mut findings = Vec::new();
    for (expected_at, before) in before_trees(vector) {
        let before_at = match before {
            Ok(before_at) => before_at,
            Err(detail) => {
                findings.push(detail);
                continue;
            }
        };
        let expected = vector
            .pointer(&expected_at)
            .and_then(Json::as_array)
            .unwrap_or(&[]);
        let before_entries = before_at
            .as_deref()
            .and_then(|at| vector.pointer(at))
            .and_then(Json::as_array)
            .unwrap_or(&[]);
        let (mine, theirs) = (by_key(expected), by_key(before_entries));
        let shown = before_at.as_deref().unwrap_or("the empty tree");
        for (key, entry) in &mine {
            match theirs.iter().find(|(held, _)| held == key) {
                Some((_, held)) if held.same(entry) => {}
                Some(_) => findings.push(format!(
                    "{expected_at}: the entry `{}` `{}` is not the entry of the same key in {shown}: until #144, an expectation leaves its tree as it was",
                    key.0, key.1
                )),
                None => findings.push(format!(
                    "{expected_at}: the entry `{}` `{}` is in no entry of {shown}: until #144, an expectation leaves its tree as it was",
                    key.0, key.1
                )),
            }
        }
        for (key, _) in &theirs {
            if !mine.iter().any(|(held, _)| held == key) {
                findings.push(format!(
                    "{expected_at}: the entry `{}` `{}` of {shown} is missing: until #144, an expectation leaves its tree as it was",
                    key.0, key.1
                ));
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn environment(pairs: &[(&str, &str)]) -> Json {
        Json::Object(
            pairs
                .iter()
                .map(|(name, value)| (name.to_string(), Json::String(value.to_string())))
                .collect(),
        )
    }

    fn parsed(text: &str) -> Json {
        crate::reader::parse_bytes(text.as_bytes(), crate::reader::Role::Vector).expect("JSON")
    }

    #[test]
    fn a_read_after_admit_uses_the_tree_before_admit() {
        let vector = parsed(
            r#"{ "tree": [], "steps": [
                { "operation": "state/read", "expect": { "tree": [] } },
                { "operation": "admit", "expect": { "outcome": "refused" } },
                { "operation": "state/read", "expect": { "tree": [] } } ] }"#,
        );
        assert_eq!(
            before_trees(&vector),
            vec![
                (
                    "/steps/0/expect/tree".to_string(),
                    Ok(Some("/tree".to_string()))
                ),
                (
                    "/steps/2/expect/tree".to_string(),
                    Ok(Some("/steps/0/expect/tree".to_string()))
                ),
            ]
        );
    }

    #[test]
    fn a_step_after_another_tree_less_step_is_red() {
        let vector = parsed(
            r#"{ "tree": [], "steps": [
                { "operation": "bind", "expect": { "outcome": "bound" } },
                { "operation": "state/read", "expect": { "tree": [] } } ] }"#,
        );
        let found = before_trees(&vector);
        assert_eq!(found.len(), 1);
        assert!(
            found[0]
                .1
                .as_ref()
                .is_err_and(|detail| detail.starts_with("/steps/0: `bind` projects no tree")),
            "{found:?}"
        );
    }

    #[test]
    fn a_state_sequence_needs_continuity_even_with_an_implicit_empty_tree() {
        for (layer, tree, expected) in [
            ("state", "", 1),
            ("state", r#""tree": [],"#, 1),
            ("semantic", "", 0),
        ] {
            let vector = parsed(&format!(
                r#"{{ "layer": "{layer}", {tree} "operation": "admit", "steps": [
                {{ "operation": "endpoint.equal", "expect": {{ "outcome": "compared" }} }},
                {{ "operation": "admit", "expect": {{ "outcome": "refused" }} }}
            ] }}"#
            ));
            let mut out = Outcome::default();
            carry_rules(&vector, "v.json", &mut out);
            assert_eq!(out.violations.len(), expected, "{layer}: {tree}");
            for violation in out.violations {
                assert!(
                    violation
                        .to_string()
                        .contains("/steps/0: `endpoint.equal` projects no tree")
                );
            }
        }
    }

    #[test]
    fn a_publication_is_red_until_144() {
        let red = |text: &str| {
            let mut out = Outcome::default();
            carry_rules(&parsed(text), "v.json", &mut out);
            out.violations
                .iter()
                .map(|violation| format!("{violation}"))
                .collect::<Vec<_>>()
        };
        for (vector, at) in [
            (
                r#"{ "operation": "state/import", "input": { "bundle": {} }, "expect": { "outcome": "published" } }"#,
                "/expect",
            ),
            (
                r#"{ "operation": "state/tree", "input": { "bundle": {} }, "expect": { "outcome": "refused", "code": "state_io", "detail": { "step": 8, "uncertain": false } } }"#,
                "/expect",
            ),
            (
                r#"{ "steps": [ { "operation": "state/read", "input": {}, "expect": { "outcome": "read", "tree": [] } }, { "operation": "bind", "input": {}, "expect": {} } ] }"#,
                "/steps/1",
            ),
        ] {
            let lines = red(vector);
            assert_eq!(lines.len(), 1, "{vector}: {lines:?}");
            assert!(
                lines[0].contains(&format!("{at}: "))
                    && lines[0].contains("a publication's tree is judged by #144"),
                "{lines:?}"
            );
        }
        for vector in [
            r#"{ "operation": "state/import", "input": { "bundle": {} }, "expect": { "outcome": "unchanged" } }"#,
            r#"{ "operation": "state/tree", "input": { "organisation": "org-a" }, "expect": { "outcome": "published" } }"#,
            r#"{ "operation": "state/import", "input": { "bundle": {} }, "expect": { "outcome": "refused", "code": "state_io", "detail": { "step": 7, "uncertain": false } } }"#,
            r#"{ "steps": [ { "operation": "cli.surface", "input": {}, "expect": {} }, { "operation": "bind", "input": {}, "expect": {} } ] }"#,
        ] {
            assert_eq!(red(vector), Vec::<String>::new(), "{vector}");
        }
    }

    #[test]
    fn the_base_follows_the_environment() {
        assert_eq!(
            base(Some(&environment(&[
                ("XDG_STATE_HOME", "scratch"),
                ("HOME", "scratch")
            ]))),
            Some(("XDG_STATE_HOME", ""))
        );
        for xdg in ["unset", "empty", "relative"] {
            assert_eq!(
                base(Some(&environment(&[
                    ("XDG_STATE_HOME", xdg),
                    ("HOME", "scratch")
                ]))),
                Some(("HOME", ".local/state/")),
                "{xdg}"
            );
        }
        assert_eq!(
            base(Some(&environment(&[("HOME", "scratch")]))),
            Some(("HOME", ".local/state/"))
        );
        assert_eq!(base(Some(&environment(&[("HOME", "relative")]))), None);
        assert_eq!(base(None), None);
    }
}
