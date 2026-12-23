//! The `conformance-sources` guard: the source rule of `conformance:check`
//! (decision record 0007, section 2, rules 8 and 9). The lint's JSON reader
//! is the one module of the conformance crate that calls `serde_json`; it
//! takes a role from a closed list; and none of its functions takes the
//! type that holds assembled bytes.
//!
//! The threat it answers is an honest contributor's mistake. A deliberate
//! bypass in a public, reviewed pull request is caught by review: a text
//! guard sees call sites and signatures, not where bytes flow. That no
//! reader function is handed the bytes of an assembled container by
//! another road is a review rule, held by the reviewer of #45 and of every
//! later ticket that touches the lint (section 2, rule 9).
//!
//! Over the Rust files of `crates/equipage-conformance/`, comments and
//! literals blanked:
//!
//! - **S1** `serde_json` appears in the code of no file but the reader
//!   module [`READER`], and the reader does not re-export it: no `use` or
//!   `extern crate` item that names it carries a visibility, `pub`,
//!   `pub(crate)`, `pub(super)` or `pub(in …)`.
//! - **S2** the reader defines `enum Role`, and its variants are exactly
//!   the closed list [`ROLES`] of rule 8: a role added or removed is red.
//! - **S3** the code of the reader names neither [`ASSEMBLED`] nor the
//!   module `assembled` that defines it: no signature takes it, and no
//!   alias (`use … as`, `type`, a glob import) brings it in under another
//!   name.
//!
//! What it does not see: a macro that generates a call, a function of the
//! reader that takes the bytes as `Vec<u8>` handed over from an
//! [`ASSEMBLED`] value elsewhere, and a `Role` built by a conversion.

use crate::contract_sources::{code_of, identifiers};
use crate::tree::{Tree, Violation};

/// The crate the guard reads.
pub const CRATE_DIR: &str = "crates/equipage-conformance/";
/// The lint's JSON reader.
pub const READER: &str = "crates/equipage-conformance/src/reader.rs";
/// The closed list of clear-file roles of section 2, rule 8, as variants.
pub const ROLES: [&str; 9] = [
    "Vector",
    "Registry",
    "Recipe",
    "Triple",
    "HeaderLiteral",
    "Payload",
    "Schema",
    "FormatFixture",
    "HostTable",
];
/// The type that holds the bytes of an assembled container.
pub const ASSEMBLED: &str = "AssembledBytes";

pub const RULE_SERDE_JSON: &str = "S1";
pub const RULE_ROLES: &str = "S2";
pub const RULE_ASSEMBLED: &str = "S3";

/// Judges every Rust file of the tree under [`CRATE_DIR`]. A tree without
/// the reader is an error: the guard would judge nothing it exists for.
pub fn check(tree: &Tree) -> Result<Vec<Violation>, String> {
    let Some(reader) = tree.get(READER) else {
        return Err(format!(
            "the tree holds no {READER}: nothing would be judged"
        ));
    };
    let mut violations = Vec::new();
    for entry in tree.entries() {
        if !entry.path.starts_with(CRATE_DIR)
            || !entry.path.ends_with(".rs")
            || entry.path == READER
        {
            continue;
        }
        let code = code_of(&entry.text());
        for (line, _, word) in identifiers(&code) {
            if word == "serde_json" {
                violations.push(Violation::new(
                    &entry.path,
                    Some(line),
                    RULE_SERDE_JSON,
                    format!("`serde_json` outside the reader module {READER}: the reader alone parses a clear file"),
                ));
            }
        }
    }
    violations.extend(reader_rules(&code_of(&reader.text())));
    violations.sort();
    Ok(violations)
}

/// S1 to S3 over the code of the reader.
pub fn reader_rules(code: &str) -> Vec<Violation> {
    let mut violations = Vec::new();
    let words = identifiers(code);
    for &(line, end, word) in &words {
        if word != "use" && word != "crate" {
            continue;
        }
        let start = end - word.len();
        let item_end = code[end..]
            .find(';')
            .map_or(code.len(), |offset| end + offset);
        let names_serde_json = identifiers(&code[end..item_end])
            .iter()
            .any(|(_, _, name)| *name == "serde_json");
        let before = code[..start].trim_end();
        let before = if word == "crate" {
            match before.strip_suffix("extern") {
                Some(rest) => rest.trim_end(),
                None => continue,
            }
        } else {
            before
        };
        if names_serde_json && has_visibility(before) {
            violations.push(Violation::new(
                READER,
                Some(line),
                RULE_SERDE_JSON,
                "`serde_json` re-exported by the reader: another module would call it".to_string(),
            ));
        }
    }
    match enum_variants(code, "Role") {
        None => violations.push(Violation::new(
            READER,
            None,
            RULE_ROLES,
            "the reader defines no `enum Role`: the closed list of roles cannot be read"
                .to_string(),
        )),
        Some((line, variants)) => {
            for variant in &variants {
                if !ROLES.contains(&variant.as_str()) {
                    violations.push(Violation::new(
                        READER,
                        Some(line),
                        RULE_ROLES,
                        format!("the role `{variant}` is outside the closed list of record 0007, section 2, rule 8"),
                    ));
                }
            }
            for role in ROLES {
                if !variants.iter().any(|variant| variant == role) {
                    violations.push(Violation::new(
                        READER,
                        Some(line),
                        RULE_ROLES,
                        format!("the role `{role}` of the closed list is missing"),
                    ));
                }
            }
        }
    }
    let mut reported = Vec::new();
    for &(line, _, word) in &words {
        if (word == ASSEMBLED || word == "assembled") && !reported.contains(&line) {
            reported.push(line);
            violations.push(Violation::new(
                READER,
                Some(line),
                RULE_ASSEMBLED,
                format!("the reader names `{word}`: it never reads assembled bytes, under that name or another"),
            ));
        }
    }
    violations
}

/// The line of `enum <name>` and the names of its variants: the first
/// identifier of each top-level item of its body, attributes skipped.
fn enum_variants(code: &str, name: &str) -> Option<(usize, Vec<String>)> {
    let words = identifiers(code);
    let position = words
        .windows(2)
        .position(|pair| pair[0].2 == "enum" && pair[1].2 == name)?;
    let (line, end, _) = words[position + 1];
    let rest = &code[end..];
    let open = rest.find('{')?;
    let body = &rest[open + 1..];
    let mut depth = 0usize;
    let mut close = None;
    for (offset, c) in body.char_indices() {
        match c {
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' if depth > 0 => depth -= 1,
            '}' => {
                close = Some(offset);
                break;
            }
            _ => {}
        }
    }
    let body = &body[..close?];
    let mut variants = Vec::new();
    let mut item = String::new();
    let mut depth = 0usize;
    for c in body.chars().chain([',']) {
        match c {
            '{' | '(' | '[' => {
                depth += 1;
                item.push(c);
            }
            '}' | ')' | ']' => {
                depth = depth.saturating_sub(1);
                item.push(c);
            }
            ',' if depth == 0 => {
                let without_attributes = strip_attributes(&item);
                if let Some((_, _, first)) = identifiers(&without_attributes).first() {
                    variants.push(first.to_string());
                }
                item.clear();
            }
            _ => item.push(c),
        }
    }
    Some((line, variants))
}

/// An item with its `#[...]` attributes blanked.
fn strip_attributes(item: &str) -> String {
    let chars: Vec<char> = item.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] == '#' && chars.get(at + 1) == Some(&'[') {
            let mut depth = 0usize;
            while at < chars.len() {
                match chars[at] {
                    '[' => depth += 1,
                    ']' => {
                        depth -= 1;
                        if depth == 0 {
                            at += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                at += 1;
            }
            out.push(' ');
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

/// Whether the text before an item ends with a visibility: `pub`, or
/// `pub` followed by a parenthesised scope.
fn has_visibility(before: &str) -> bool {
    let ends_with_pub = |text: &str| {
        text.strip_suffix("pub")
            .is_some_and(|rest| !rest.ends_with(|c: char| c.is_alphanumeric() || c == '_'))
    };
    if ends_with_pub(before) {
        return true;
    }
    let Some(inside) = before.strip_suffix(')') else {
        return false;
    };
    let mut depth = 1usize;
    for (offset, c) in inside.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' => {
                depth -= 1;
                if depth == 0 {
                    return ends_with_pub(inside[..offset].trim_end());
                }
            }
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::Entry;

    const READER_CLEAN: &str = "use serde_json::Deserializer;\n\
        /// Roles.\n\
        pub enum Role {\n    /// A vector.\n    Vector,\n    Registry,\n    Recipe,\n    Triple,\n    HeaderLiteral,\n    Payload,\n    Schema,\n    #[doc = \"x\"]\n    FormatFixture,\n    HostTable,\n}\n\
        pub fn read_file(path: &Path, role: Role) -> Result<Json, String> { todo() }\n\
        pub fn parse_bytes(bytes: &[u8], role: Role) -> Result<Json, String> { let _ = \"AssembledBytes\"; todo() }\n";

    fn rules_of(files: &[(&str, &str)]) -> Vec<(String, Option<usize>, &'static str)> {
        let tree = Tree::new(
            files
                .iter()
                .map(|(path, text)| Entry::file(*path, text.as_bytes().to_vec()))
                .collect(),
        )
        .expect("a tree");
        check(&tree)
            .expect("judged")
            .into_iter()
            .map(|violation| (violation.path, violation.line, violation.rule))
            .collect()
    }

    const LINT: &str = "crates/equipage-conformance/src/lint.rs";

    #[test]
    fn a_clean_crate_passes() {
        assert_eq!(
            rules_of(&[
                (READER, READER_CLEAN),
                (
                    LINT,
                    "use crate::reader;\n// serde_json is the reader's.\nfn f() { let s = \"serde_json\"; }\n"
                ),
                (
                    "crates/equipage-conformance/Cargo.toml",
                    "serde_json = \"1\"\n"
                ),
            ]),
            Vec::new()
        );
    }

    #[test]
    fn a_tree_without_the_reader_is_an_error() {
        let tree = Tree::new(vec![Entry::file(LINT, b"fn f() {}\n".to_vec())]).expect("a tree");
        let error = check(&tree).expect_err("nothing judged");
        assert!(error.contains("nothing would be judged"), "{error}");
    }

    #[test]
    fn s1_serde_json_outside_the_reader_is_red() {
        assert_eq!(
            rules_of(&[
                (READER, READER_CLEAN),
                (
                    LINT,
                    "fn bundle(text: &str) {\n    let _ = serde_json::from_str::<u8>(text);\n}\n"
                ),
            ]),
            vec![(LINT.to_string(), Some(2), RULE_SERDE_JSON)]
        );
        assert_eq!(
            rules_of(&[
                (READER, READER_CLEAN),
                (
                    "crates/equipage-conformance/tests/lint.rs",
                    "use serde_json as j;\n"
                ),
            ]),
            vec![(
                "crates/equipage-conformance/tests/lint.rs".to_string(),
                Some(1),
                RULE_SERDE_JSON
            )]
        );
    }

    #[test]
    fn s1_serde_json_re_exported_by_the_reader_is_red() {
        for export in [
            "pub use serde_json;\n",
            "pub(crate) use serde_json::from_str;\n",
            "pub(super) use serde_json as json;\n",
            "pub(in crate::lint) use serde_json::Value;\n",
            "pub ( crate ) use ::serde_json;\n",
            "pub use self::{serde_json as j};\n",
            "pub extern crate serde_json;\n",
        ] {
            let reader = format!("{READER_CLEAN}{export}");
            assert_eq!(
                rules_of(&[(READER, &reader)]),
                vec![(READER.to_string(), Some(18), RULE_SERDE_JSON)],
                "{export}"
            );
        }
    }

    #[test]
    fn s2_a_role_outside_the_closed_list_is_red() {
        let reader = READER_CLEAN.replace("    HostTable,\n", "    HostTable,\n    Bundle,\n");
        assert_eq!(
            rules_of(&[(READER, &reader)]),
            vec![(READER.to_string(), Some(3), RULE_ROLES)]
        );
        let reader = READER_CLEAN.replace("    Triple,\n", "");
        assert_eq!(
            rules_of(&[(READER, &reader)]),
            vec![(READER.to_string(), Some(3), RULE_ROLES)]
        );
        let reader = READER_CLEAN.replace("pub enum Role {", "pub enum Kind {");
        assert_eq!(
            rules_of(&[(READER, &reader)]),
            vec![(READER.to_string(), None, RULE_ROLES)]
        );
    }

    #[test]
    fn s3_a_reader_function_that_takes_the_assembled_bytes_is_red() {
        let reader = format!(
            "{READER_CLEAN}pub fn parse_assembled(\n    bytes: &crate::assembled::AssembledBytes,\n) -> Result<Json, String> {{ todo() }}\n"
        );
        assert_eq!(
            rules_of(&[(READER, &reader)]),
            vec![(READER.to_string(), Some(19), RULE_ASSEMBLED)]
        );
        let generic = format!(
            "{READER_CLEAN}fn g<T: Into<Vec<u8>>>(t: T, a: Option<AssembledBytes>) -> u8 {{ 0 }}\n"
        );
        assert_eq!(
            rules_of(&[(READER, &generic)]),
            vec![(READER.to_string(), Some(18), RULE_ASSEMBLED)]
        );
    }

    #[test]
    fn s3_an_alias_of_the_assembled_bytes_in_the_reader_is_red() {
        for alias in [
            "use crate::assembled::AssembledBytes as Container;\n",
            "type Container = crate::assembled::AssembledBytes;\n",
            "use crate::assembled::*;\n",
            "use crate::assembled as container;\n",
        ] {
            let reader = format!("{READER_CLEAN}{alias}");
            let found = rules_of(&[(READER, &reader)]);
            assert!(
                !found.is_empty()
                    && found.iter().all(|(path, line, rule)| path == READER
                        && *line == Some(18)
                        && *rule == RULE_ASSEMBLED),
                "{alias}: {found:?}"
            );
        }
    }

    #[test]
    fn s1_a_private_use_of_serde_json_in_the_reader_passes() {
        let reader = format!(
            "{READER_CLEAN}use serde_json as json;\npub(crate) fn f() {{ let _ = json::from_str::<u8>(\"1\"); }}\n"
        );
        assert_eq!(rules_of(&[(READER, &reader)]), Vec::new());
    }
}
