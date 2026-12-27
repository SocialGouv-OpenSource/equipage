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
fn is_identifier(token: &str) -> bool {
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
