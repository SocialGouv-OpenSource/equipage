//! The `contract-sources` guard: the contract crate holds wire types and no
//! host wording (decision record 0007, section 1, rules 9 and 10; record
//! 0005, rule 2.2; record 0003, rule 35 and its row "Tool-neutral view").
//!
//! The threat it answers is an honest contributor's mistake. A deliberate
//! bypass in a public, reviewed pull request is caught by review: a text
//! guard does not claim to stop it, and the limits below say where it
//! cannot see.
//!
//! Over every file under `crates/equipage-contract/`:
//!
//! - **C1** `src/lib.rs` carries `#![no_std]` as an active inner attribute
//!   of the crate root: at the top of the file, before any item, with only
//!   comments and other inner attributes before it. The same text inside a
//!   macro body or a block disables nothing.
//! - **C2** no `std` in the code of a Rust file: no `std::` path, no
//!   `extern crate std`, no `use std`. Comments and literals apart.
//! - **C3** no attribute or derive that opens a catch-all or a default:
//!   `serde(other)`, `serde(default)`, `serde(flatten)`, `non_exhaustive`,
//!   `Default` anywhere in the code (a derive or an implementation), and
//!   `IgnoredAny`, which is always a sink for arbitrary input.
//! - **C4** no type named `Endpoint` or `Destination`, whatever it derives:
//!   after `struct`, `enum`, `union`, `type`, `trait`, or `as` in an import.
//! - **C5** no host name: `alpaga`, `sepia`, `iterion`, in any case, as a
//!   word of the text: a whole run of letters and digits, and each part of
//!   it split at its case changes.
//! - **C6** no host word of [`HOST_WORDS`], in any case. A word of letters
//!   and digits alone (`saveProvider`) is compared as C5 compares a host
//!   name, against every join of the camel-case parts of a run, so that
//!   `SaveProvider` and `CHANGEPROFILES` are refused and `save_provider`,
//!   two runs, is not; a word that holds `_`, `.` or `-` (`models.json`) is
//!   found in the line, bounded by characters that cannot continue an
//!   identifier.
//! - **C7** neither "tamper-proof" nor "secure store", in any case, the two
//!   words joined by anything that is not a letter, a line break and a
//!   comment marker included.
//! - **C8** no Rust taken from a file the code rules do not read: no
//!   symbolic link anywhere in the crate, no `include` identifier (the
//!   macro under any alias), no `path` attribute (`path = "…"` on a module, in a
//!   `cfg_attr` too), and no file under `src/` that is not a `.rs` file.
//!   `include_str!` and `include_bytes!` stay allowed: they bring data, not
//!   code, and a data file of the crate is read by C5 to C7 like any other.
//!
//! C5 to C7 read every file, comments and literals included; C2 to C4 and
//! C8 read the code of `.rs` files only, comments and literals blanked.
//!
//! What C6 does not see: a host word that is not on its list. The list is a
//! closed sample of the vocabulary records 0001 to 0007 name as a host's
//! (settings keys, writer functions, file names), not the vocabulary of the
//! hosts; a host word absent from it passes, and only review catches it.
//! The guard is a tripwire, not a proof of record 0003's row "Tool-neutral
//! view". What C2 to C4 do not see: code a macro generates, and a name
//! brought in by a glob import.
//!
//! What C3 does not prove: "no catch-all variant" (record 0007, section 1,
//! rule 9). A text guard refuses the known sinks (`serde(other)`,
//! `serde(flatten)`, `IgnoredAny`); it cannot tell an untagged enum whose
//! last variant takes anything from one whose variants are the closed
//! shapes rule 9 asks for (`org` in its three shapes). The witness of the
//! rule is the rejection vectors (an unknown member or variant refused) of
//! the tickets that write the wire types and their schemas: #45, #47, #50,
//! #51 and #52.

use crate::tree::{Tree, Violation};

/// The crate the guard reads.
pub const CRATE_DIR: &str = "crates/equipage-contract/";
/// Its root module, which carries `#![no_std]`.
pub const LIB: &str = "crates/equipage-contract/src/lib.rs";

pub const RULE_NO_STD: &str = "C1";
pub const RULE_STD_PATH: &str = "C2";
pub const RULE_ATTRIBUTE: &str = "C3";
pub const RULE_RUNTIME_TYPE: &str = "C4";
pub const RULE_HOST_NAME: &str = "C5";
pub const RULE_HOST_WORD: &str = "C6";
pub const RULE_WORDING: &str = "C7";
pub const RULE_INCLUDED: &str = "C8";
/// Where the code of the crate lives: only `.rs` files there.
pub const SRC_DIR: &str = "crates/equipage-contract/src/";

/// The hosts Equipage configures (record 0001; the host repositories page),
/// lower case.
pub const HOST_NAMES: [&str; 3] = ["alpaga", "sepia", "iterion"];

/// Host words the records name, each with the record that cites it. A word
/// enters this list only from a record of this repository.
pub const HOST_WORDS: [(&str, &str); 16] = [
    ("saveProvider", "0004, rule 3"),
    ("removeProvider", "0004, rule 3"),
    ("changeProfiles", "0006, facts"),
    ("isPlainEndpoint", "0004, facts"),
    ("baseUrl", "0004, facts"),
    ("contextWindow", "0003, facts"),
    ("models.json", "0004, facts"),
    ("auth.json", "0004, facts"),
    ("provider-store.ts", "0003, facts"),
    ("pi-lock.ts", "0006, facts"),
    ("digest_configure", "0004, facts"),
    ("key_serves", "0004, facts"),
    ("StoredKey", "0004, facts"),
    ("StoredSession", "0002, facts"),
    ("email_candidates", "0002, facts"),
    ("compatgw", "0001, facts"),
];

/// The forbidden wordings of record 0005, rule 2.2 and its consequences:
/// pairs of words, the second matched as a prefix ("store", "stores",
/// "storage"), the joined spelling, and the wording as the record writes it.
const WORDINGS: [(&str, &str, &str, &str); 2] = [
    ("tamper", "proof", "tamperproof", "tamper-proof"),
    ("secure", "stor", "securestor", "secure store"),
];

/// The serde arguments that open a catch-all or a default.
const SERDE_FORBIDDEN: [&str; 3] = ["other", "default", "flatten"];
/// Identifiers refused anywhere in the code.
const IDENTIFIERS_FORBIDDEN: [&str; 3] = ["non_exhaustive", "Default", "IgnoredAny"];
/// Type names refused, whatever they derive.
const RUNTIME_TYPES: [&str; 2] = ["Endpoint", "Destination"];
/// The keywords after which an identifier names a type.
const TYPE_KEYWORDS: [&str; 6] = ["struct", "enum", "union", "type", "trait", "as"];

/// Judges every file of the tree under [`CRATE_DIR`]. A tree that holds no
/// such file is an error: the guard would judge nothing.
pub fn check(tree: &Tree) -> Result<Vec<Violation>, String> {
    let files: Vec<_> = tree
        .entries()
        .iter()
        .filter(|entry| entry.path.starts_with(CRATE_DIR))
        .collect();
    if files.is_empty() {
        return Err(format!(
            "the tree holds no file under {CRATE_DIR}: nothing would be judged"
        ));
    }
    let mut violations = Vec::new();
    match tree.get(LIB) {
        Some(lib) if has_no_std(&code_of(&lib.text())) => {}
        Some(_) => violations.push(Violation::new(
            LIB,
            None,
            RULE_NO_STD,
            "the inner attribute `#![no_std]` is missing".to_string(),
        )),
        None => violations.push(Violation::new(
            LIB,
            None,
            RULE_NO_STD,
            "the root module is missing: `#![no_std]` cannot be read".to_string(),
        )),
    }
    for entry in files {
        if entry.is_symlink {
            violations.push(Violation::new(
                &entry.path,
                None,
                RULE_INCLUDED,
                "a symbolic link: what it points to is not read as the file it names".to_string(),
            ));
            continue;
        }
        let text = entry.text();
        if entry.path.starts_with(SRC_DIR) && !entry.path.ends_with(".rs") {
            violations.push(Violation::new(
                &entry.path,
                None,
                RULE_INCLUDED,
                "a file under src/ that is not a `.rs` file: the code rules do not read it"
                    .to_string(),
            ));
        }
        if entry.path.ends_with(".rs") {
            violations.extend(code_rules(&entry.path, &code_of(&text)));
        }
        violations.extend(text_rules(&entry.path, &text));
    }
    violations.sort();
    Ok(violations)
}

/// The code of a Rust source: comments, string, byte-string and character
/// literals replaced by spaces, line breaks kept, so that a position keeps
/// its line.
pub fn code_of(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        let next = chars.get(at + 1).copied();
        let prev = at.checked_sub(1).map(|i| chars[i]);
        if c == '/' && next == Some('/') {
            while at < chars.len() && chars[at] != '\n' {
                out.push(' ');
                at += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0usize;
            while at < chars.len() {
                if chars[at] == '/' && chars.get(at + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    at += 2;
                } else if chars[at] == '*' && chars.get(at + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    at += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(blank(chars[at]));
                    at += 1;
                }
            }
        } else if c == 'r'
            && matches!(next, Some('"' | '#'))
            && raw_string_opens(&chars, at)
            && prev.is_none_or(|p| !ident(p) || matches!(p, 'b' | 'c'))
        {
            let hashes = chars[at + 1..].iter().take_while(|&&h| h == '#').count();
            out.push('r');
            for _ in 0..=hashes {
                out.push(' ');
            }
            at += 2 + hashes;
            while at < chars.len() {
                if chars[at] == '"'
                    && chars[at + 1..]
                        .iter()
                        .take(hashes)
                        .filter(|&&h| h == '#')
                        .count()
                        == hashes
                    && chars.len() >= at + 1 + hashes
                {
                    for _ in 0..=hashes {
                        out.push(' ');
                    }
                    at += 1 + hashes;
                    break;
                }
                out.push(blank(chars[at]));
                at += 1;
            }
        } else if c == '"' {
            out.push(' ');
            at += 1;
            while at < chars.len() {
                match chars[at] {
                    '\\' => {
                        out.push(' ');
                        if let Some(&escaped) = chars.get(at + 1) {
                            out.push(blank(escaped));
                        }
                        at += 2;
                    }
                    '"' => {
                        out.push(' ');
                        at += 1;
                        break;
                    }
                    other => {
                        out.push(blank(other));
                        at += 1;
                    }
                }
            }
        } else if c == '\'' {
            // A character literal, or a lifetime, which stays code.
            let close = if next == Some('\\') {
                chars
                    .get(at + 3..)
                    .and_then(|rest| rest.iter().position(|&q| q == '\''))
                    .map(|offset| at + 3 + offset)
            } else if chars.get(at + 2) == Some(&'\'') {
                Some(at + 2)
            } else {
                None
            };
            match close {
                Some(end) => {
                    for &inner in &chars[at..=end] {
                        out.push(blank(inner));
                    }
                    at = end + 1;
                }
                None => {
                    out.push(c);
                    at += 1;
                }
            }
        } else {
            out.push(c);
            at += 1;
        }
    }
    out
}

/// True when `r` at `at` opens a raw string: `r`, hashes, a quotation mark.
fn raw_string_opens(chars: &[char], at: usize) -> bool {
    let hashes = chars[at + 1..].iter().take_while(|&&h| h == '#').count();
    chars.get(at + 1 + hashes) == Some(&'"')
}

/// True when the code holds `#![no_std]`, blanks allowed between tokens.
/// True when the inner attributes that open the code hold `#![no_std]`,
/// blanks allowed between tokens. The scan stops at the first token that
/// opens no inner attribute: what follows is an item, a macro or a block.
fn has_no_std(code: &str) -> bool {
    let mut rest = code.trim_start();
    while let Some(after) = rest.strip_prefix('#') {
        let Some(after) = after.trim_start().strip_prefix('!') else {
            return false;
        };
        let Some(after) = after.trim_start().strip_prefix('[') else {
            return false;
        };
        let mut depth = 1usize;
        let mut end = None;
        for (offset, c) in after.char_indices() {
            match c {
                '[' | '(' | '{' => depth += 1,
                ']' | ')' | '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(offset);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            return false;
        };
        let inner: String = after[..end]
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        if inner == "no_std" {
            return true;
        }
        rest = after[end + 1..].trim_start();
    }
    false
}

/// The identifiers of the code with their line (1-based) and the byte
/// offset just after them. A raw identifier `r#name` is read as `name`.
pub fn identifiers(code: &str) -> Vec<(usize, usize, &str)> {
    let mut found = Vec::new();
    let mut line = 1;
    let mut start: Option<usize> = None;
    for (offset, c) in code.char_indices().chain([(code.len(), ' ')]) {
        let continues = c.is_alphanumeric() || c == '_';
        match (start, continues) {
            (None, true) => start = Some(offset),
            (Some(begin), false) => {
                let word = &code[begin..offset];
                if !word.starts_with(|first: char| first.is_ascii_digit()) {
                    found.push((line, offset, word));
                }
                start = None;
            }
            _ => {}
        }
        if c == '\n' {
            line += 1;
        }
    }
    // `r#name`: the `r` is an identifier followed by `#`; drop it.
    let bytes = code.as_bytes();
    found
        .into_iter()
        .filter(|&(_, end, word)| !(word == "r" && bytes.get(end) == Some(&b'#')))
        .collect()
}

/// C2, C3 and C4 over the code of one Rust file.
pub fn code_rules(path: &str, code: &str) -> Vec<Violation> {
    let mut violations = Vec::new();
    let words = identifiers(code);
    for (index, &(line, end, word)) in words.iter().enumerate() {
        let before = code[..end - word.len()].trim_end().chars().next_back();
        let after = code[end..].trim_start();
        let included = word == "include"
            || (word == "path"
                && matches!(before, Some('[' | '(' | ','))
                && after.starts_with('=')
                && !after.starts_with("=="));
        if included {
            violations.push(Violation::new(
                path,
                Some(line),
                RULE_INCLUDED,
                format!("`{word}` takes Rust from a file the code rules do not read"),
            ));
        }
        if word == "std" {
            violations.push(Violation::new(
                path,
                Some(line),
                RULE_STD_PATH,
                "`std` in the code of a `no_std` crate: use `core` or `alloc`".to_string(),
            ));
        }
        if IDENTIFIERS_FORBIDDEN.contains(&word) {
            violations.push(Violation::new(
                path,
                Some(line),
                RULE_ATTRIBUTE,
                format!("`{word}`: no catch-all and no default on a contract type"),
            ));
        }
        if word == "serde"
            && let Some(arguments) = parenthesised_after(code, end)
        {
            for argument in top_level_arguments(arguments) {
                let key: String = argument
                    .trim()
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if SERDE_FORBIDDEN.contains(&key.as_str()) {
                    violations.push(Violation::new(
                        path,
                        Some(line),
                        RULE_ATTRIBUTE,
                        format!("`serde({key})`: no catch-all and no default on a contract type"),
                    ));
                }
            }
        }
        if RUNTIME_TYPES.contains(&word) && index > 0 && TYPE_KEYWORDS.contains(&words[index - 1].2)
        {
            violations.push(Violation::new(
                path,
                Some(line),
                RULE_RUNTIME_TYPE,
                format!(
                    "a type named `{word}`: the runtime type is written in lot 2, with the function that builds it"
                ),
            ));
        }
    }
    violations
}

/// The text between the parenthesis that follows `end`, blanks apart, and
/// the one that closes it.
fn parenthesised_after(code: &str, end: usize) -> Option<&str> {
    let rest = &code[end..];
    let open = rest.len() - rest.trim_start().len();
    if !rest[open..].starts_with('(') {
        return None;
    }
    let inner_start = end + open + 1;
    let mut depth = 1usize;
    for (offset, c) in code[inner_start..].char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&code[inner_start..inner_start + offset]);
                }
            }
            _ => {}
        }
    }
    Some(&code[inner_start..])
}

/// The arguments of an attribute, split at the commas outside brackets.
fn top_level_arguments(arguments: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0usize, 0usize);
    for (offset, c) in arguments.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&arguments[start..offset]);
                start = offset + 1;
            }
            _ => {}
        }
    }
    parts.push(&arguments[start..]);
    parts
}

/// The words of a text with their line: every contiguous join of the parts
/// of each run of letters and digits, the whole run and each part alone
/// included. A run splits where a lower-case letter is followed by an
/// upper-case one, where an upper-case run ends before a capitalised word,
/// and between letters and digits: `SePiAView` gives `Se`, `Pi`, `A`,
/// `View`, and among its joins `SePiA`.
fn words(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for run in line.split(|c: char| !c.is_alphanumeric()) {
            let parts = camel_parts(run);
            for start in 0..parts.len() {
                for end in start + 1..=parts.len() {
                    found.push((index + 1, parts[start..end].concat()));
                }
            }
        }
    }
    found
}

/// The parts of one run of letters and digits, split at its case changes
/// and between letters and digits.
fn camel_parts(run: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let chars: Vec<char> = run.chars().collect();
    let mut start = 0;
    for at in 1..=chars.len() {
        let split = at == chars.len() || {
            let (before, here) = (chars[at - 1], chars[at]);
            let after = chars.get(at + 1).copied();
            (before.is_lowercase() && here.is_uppercase())
                || (before.is_uppercase()
                    && here.is_uppercase()
                    && after.is_some_and(char::is_lowercase))
                || (before.is_alphabetic() != here.is_alphabetic())
        };
        if split {
            if at > start {
                parts.push(chars[start..at].iter().collect());
            }
            start = at;
        }
    }
    parts
}

/// C5, C6 and C7 over the whole text of one file.
pub fn text_rules(path: &str, text: &str) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut named = std::collections::BTreeSet::new();
    let mut joined: std::collections::BTreeSet<(usize, String)> = std::collections::BTreeSet::new();
    for (line, word) in words(text) {
        let lower = word.to_lowercase();
        if HOST_NAMES.contains(&lower.as_str()) && named.insert((line, lower.clone())) {
            violations.push(Violation::new(
                path,
                Some(line),
                RULE_HOST_NAME,
                format!("`{word}` names a host: the contract is tool-neutral"),
            ));
        }
        joined.insert((line, lower));
    }
    for (line, number) in text.lines().zip(1..) {
        let lower_line = line.to_lowercase();
        for (host_word, record) in HOST_WORDS {
            let lower_word = host_word.to_lowercase();
            let found = if host_word.chars().all(char::is_alphanumeric) {
                joined.contains(&(number, lower_word))
            } else {
                holds_bounded(&lower_line, &lower_word)
            };
            if found {
                violations.push(Violation::new(
                    path,
                    Some(number),
                    RULE_HOST_WORD,
                    format!("`{host_word}` is a host's word (record {record}): the contract is tool-neutral"),
                ));
            }
        }
    }
    let lowered: Vec<(usize, String)> = text_words(text);
    for (index, (line, word)) in lowered.iter().enumerate() {
        for (first, second, joined, wording) in WORDINGS {
            let pair = word == first
                && lowered
                    .get(index + 1)
                    .is_some_and(|(_, next)| next.starts_with(second));
            if pair || word.starts_with(joined) {
                violations.push(Violation::new(
                    path,
                    Some(*line),
                    RULE_WORDING,
                    format!("\"{wording}\": record 0005, rule 2.2, forbids the promise"),
                ));
            }
        }
    }
    violations
}

/// The runs of letters of a text, lower case, with their line.
fn text_words(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for run in line.split(|c: char| !c.is_alphabetic()) {
            if !run.is_empty() {
                found.push((index + 1, run.to_lowercase()));
            }
        }
    }
    found
}

/// True when `line` holds `word` with no identifier character on either
/// side.
fn holds_bounded(line: &str, word: &str) -> bool {
    let continues = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    line.match_indices(word).any(|(at, _)| {
        !continues(line[..at].chars().next_back())
            && !continues(line[at + word.len()..].chars().next())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::Entry;

    const LIB_CLEAN: &str = "//! Contracts.\n\n#![no_std]\n\nextern crate alloc;\n";

    fn tree(files: &[(&str, &str)]) -> Tree {
        Tree::new(
            files
                .iter()
                .map(|(path, text)| Entry::file(*path, text.as_bytes().to_vec()))
                .collect(),
        )
        .expect("a tree")
    }

    fn rules_of(files: &[(&str, &str)]) -> Vec<(String, Option<usize>, &'static str)> {
        check(&tree(files))
            .expect("judged")
            .into_iter()
            .map(|violation| (violation.path, violation.line, violation.rule))
            .collect()
    }

    const WIRE: &str = "crates/equipage-contract/src/wire/view.rs";

    /// The crate with one more Rust file.
    fn with(text: &str) -> Vec<(String, Option<usize>, &'static str)> {
        rules_of(&[(LIB, LIB_CLEAN), (WIRE, text)])
    }

    fn one(rule: &'static str, line: usize) -> Vec<(String, Option<usize>, &'static str)> {
        vec![(WIRE.to_string(), Some(line), rule)]
    }

    #[test]
    fn a_clean_crate_passes() {
        let clean = "use alloc::string::String;\nuse serde::{Deserialize, Serialize};\n\n\
            /// The wire endpoint: three strings.\n\
            #[derive(Serialize, Deserialize)]\n#[serde(deny_unknown_fields, rename_all = \"snake_case\")]\n\
            pub struct WireEndpoint { pub root: String, pub host: String, pub path: String }\n";
        assert_eq!(with(clean), Vec::new());
        assert_eq!(
            rules_of(&[
                (LIB, LIB_CLEAN),
                (
                    "crates/equipage-contract/deps.allow",
                    "serde|MIT|build|all|\n"
                )
            ]),
            Vec::new()
        );
    }

    #[test]
    fn a_tree_without_the_crate_is_an_error() {
        let error = check(&tree(&[("README.md", "x")])).expect_err("nothing judged");
        assert!(error.contains("nothing would be judged"), "{error}");
    }

    #[test]
    fn c1_no_std_missing_is_red() {
        assert_eq!(
            rules_of(&[(LIB, "//! Contracts.\n\nextern crate alloc;\n")]),
            vec![(LIB.to_string(), None, RULE_NO_STD)]
        );
        assert_eq!(
            rules_of(&[(LIB, "// #![no_std]\nextern crate alloc;\n")]),
            vec![(LIB.to_string(), None, RULE_NO_STD)]
        );
        assert_eq!(
            rules_of(&[(LIB, "#![cfg_attr(not(test), no_std)]\n")]),
            vec![(LIB.to_string(), None, RULE_NO_STD)]
        );
        assert_eq!(rules_of(&[(LIB, "# ! [ no_std ]\n")]), Vec::new());
        assert_eq!(
            rules_of(&[(
                LIB,
                "//! Doc.\n#![doc = \"x\"]\n#![forbid(unsafe_code)]\n#![no_std]\n"
            )]),
            Vec::new()
        );
    }

    #[test]
    fn c1_no_std_inside_a_macro_or_after_an_item_is_inert_and_red() {
        for lib in [
            "macro_rules! unused {\n    () => {\n        #![no_std]\n    };\n}\n",
            "extern crate alloc;\n#![no_std]\n",
            "mod inner {\n    #![no_std]\n}\n",
            "#[cfg(any())]\n#![no_std]\n",
        ] {
            assert_eq!(
                rules_of(&[(LIB, lib)]),
                vec![(LIB.to_string(), None, RULE_NO_STD)],
                "{lib}"
            );
        }
        assert_eq!(
            rules_of(&[(WIRE, "pub struct A;\n")]),
            vec![(LIB.to_string(), None, RULE_NO_STD)]
        );
    }

    #[test]
    fn c2_a_std_path_is_red() {
        assert_eq!(with("use std::string::String;\n"), one(RULE_STD_PATH, 1));
        assert_eq!(
            with("\n\nfn f() { ::std::mem::drop(1) }\n"),
            one(RULE_STD_PATH, 3)
        );
        assert_eq!(with("extern crate std;\n"), one(RULE_STD_PATH, 1));
        assert_eq!(with("use r#std::vec;\n"), one(RULE_STD_PATH, 1));
    }

    #[test]
    fn c2_std_in_a_comment_or_a_literal_is_no_path() {
        assert_eq!(
            with(
                "// std::x\n/* std::y /* std */ */\nconst A: &str = \"std::z\";\nconst B: &str = r#\"std::\"#;\nconst C: char = 's';\nfn f<'a>(x: &'a u8) {}\n"
            ),
            Vec::new()
        );
    }

    #[test]
    fn c3_a_catch_all_serde_attribute_is_red() {
        for attribute in [
            "#[serde(other)]",
            "#[serde(default)]",
            "#[serde(default = \"x\")]",
            "#[serde(flatten)]",
            "#[serde(rename = \"a\", other)]",
            "#[cfg_attr(feature = \"x\", serde(flatten))]",
        ] {
            let text = format!("pub enum A {{\n    {attribute}\n    B,\n}}\n");
            assert_eq!(with(&text), one(RULE_ATTRIBUTE, 2), "{attribute}");
        }
        assert_eq!(
            with("#[serde(rename = \"default\", alias = \"other\")]\npub struct A;\n"),
            Vec::new()
        );
    }

    #[test]
    fn c3_non_exhaustive_and_default_are_red() {
        assert_eq!(
            with("#[non_exhaustive]\npub enum A { B }\n"),
            one(RULE_ATTRIBUTE, 1)
        );
        assert_eq!(
            with("#[derive(Debug, Default)]\npub struct A;\n"),
            one(RULE_ATTRIBUTE, 1)
        );
        assert_eq!(
            with("pub struct A;\nimpl Default for A { fn default() -> Self { A } }\n"),
            one(RULE_ATTRIBUTE, 2)
        );
    }

    #[test]
    fn c3_ignored_any_is_red() {
        assert_eq!(
            with(
                "#[serde(untagged)]\npub enum Wire {\n    Number(u8),\n    Any(serde::de::IgnoredAny),\n}\n"
            ),
            one(RULE_ATTRIBUTE, 4)
        );
        assert_eq!(
            with("#[serde(untagged)]\npub enum Org {\n    A(u8),\n    B(u16),\n}\n"),
            Vec::new()
        );
    }

    #[test]
    fn c4_a_type_named_destination_is_red() {
        assert_eq!(
            with("#[derive(Serialize)]\npub struct Destination { pub a: u8 }\n"),
            one(RULE_RUNTIME_TYPE, 2)
        );
        assert_eq!(
            with("pub type Destination = u8;\n"),
            one(RULE_RUNTIME_TYPE, 1)
        );
    }

    #[test]
    fn c4_a_type_named_endpoint_is_red() {
        assert_eq!(with("pub enum Endpoint { A }\n"), one(RULE_RUNTIME_TYPE, 1));
        assert_eq!(
            with("use crate::wire::WireEndpoint as Endpoint;\n"),
            one(RULE_RUNTIME_TYPE, 1)
        );
        assert_eq!(
            with("pub struct WireEndpoint;\npub struct EndpointText;\n"),
            Vec::new()
        );
    }

    #[test]
    fn c5_a_host_name_is_red_in_any_case_and_inside_an_identifier() {
        for text in [
            "// Read by Sepia.\n",
            "pub const SEPIA_KEY: u8 = 1;\n",
            "pub struct AlpagaView;\n",
            "const A: &str = \"iterion\";\n",
            "pub struct ITERIONView;\n",
        ] {
            assert_eq!(with(text), one(RULE_HOST_NAME, 1), "{text}");
        }
        assert_eq!(with("// A criterion, sepiatone.\n"), Vec::new());
        assert_eq!(
            with("// Twice: SepiaSepia, sepia.\n"),
            one(RULE_HOST_NAME, 1)
        );
    }

    #[test]
    fn c5_a_host_name_in_mixed_case_is_red_as_a_whole_run() {
        for text in [
            "pub struct SePiA;\n",
            "const ALPAGA: u8 = 1;\n",
            "// iTeRiOn\n",
        ] {
            assert_eq!(with(text), one(RULE_HOST_NAME, 1), "{text}");
        }
        assert_eq!(
            rules_of(&[
                (LIB, LIB_CLEAN),
                (
                    "crates/equipage-contract/schemas/view.schema.json",
                    "{\"title\": \"Alpaga\"}\n"
                )
            ]),
            vec![(
                "crates/equipage-contract/schemas/view.schema.json".to_string(),
                Some(1),
                RULE_HOST_NAME
            )]
        );
    }

    #[test]
    fn c6_a_listed_host_word_is_red() {
        for text in [
            "pub struct A { pub contextWindow: u32 }\n",
            "// written to models.json\n",
            "const A: &str = \"digest_configure\";\n",
        ] {
            assert_eq!(with(text), one(RULE_HOST_WORD, 1), "{text}");
        }
        assert_eq!(
            with(
                "pub struct A { pub context_window: u32, pub my_models.jsonx: u8 }\n// baseUrls\n"
            ),
            Vec::new()
        );
    }

    #[test]
    fn c6_a_listed_host_word_is_red_in_any_case() {
        for text in [
            "pub fn SaveProvider() {}\n",
            "const CHANGEPROFILES: u8 = 1;\n",
            "pub struct WireStoredSessionView;\n",
            "// MODELS.JSON\n",
        ] {
            assert_eq!(with(text), one(RULE_HOST_WORD, 1), "{text}");
        }
        assert_eq!(
            with("pub struct A { pub save_provider: u8, pub context_window: u32 }\n"),
            Vec::new()
        );
    }

    #[test]
    fn c7_tamper_proof_is_red() {
        for text in [
            "//! A tamper-proof history.\n",
            "//! A Tamper proof history.\n",
            "//! A tamperproof history.\n",
        ] {
            assert_eq!(with(text), one(RULE_WORDING, 1), "{text}");
        }
        assert_eq!(with("//! Tampering is detected.\n"), Vec::new());
    }

    #[test]
    fn c7_secure_store_is_red() {
        for text in [
            "//! Kept in a secure store.\n",
            "//! Kept in a Secure-Storage.\n",
        ] {
            assert_eq!(with(text), one(RULE_WORDING, 1), "{text}");
        }
        assert_eq!(
            with("//! Kept in a secure\n//! store.\n"),
            one(RULE_WORDING, 1)
        );
        assert_eq!(with("//! A secure channel; a store.\n"), Vec::new());
    }

    #[test]
    fn c5_a_host_name_spread_over_camel_case_parts_is_red() {
        for text in [
            "pub struct SePiAView;\n",
            "pub struct AlpagaX;\n",
            "let myIteRion = 1;\n",
        ] {
            assert_eq!(with(text), one(RULE_HOST_NAME, 1), "{text}");
        }
        assert_eq!(with("// criterion, CriterionView\n"), Vec::new());
    }

    #[test]
    fn c8_include_is_red() {
        // The macro is spelt in two parts: the inventory of the places that
        // start a program refuses its plain spelling anywhere in `src/`.
        let call = format!("{}!(\"wire.txt\");\n", "include");
        assert_eq!(with(&call), one(RULE_INCLUDED, 1));
        assert_eq!(with("\ninclude ! (\"wire.txt\");\n"), one(RULE_INCLUDED, 2));
        assert_eq!(
            with(
                "pub const S: &str = include_str!(\"../schemas/a.json\");\npub const B: &[u8] = include_bytes!(\"b.bin\");\n"
            ),
            Vec::new()
        );
    }

    #[test]
    fn c8_an_aliased_include_is_red() {
        assert_eq!(
            with("use core::include as x;\nx!(\"../schemas/wire.txt\");\n"),
            one(RULE_INCLUDED, 1)
        );
    }

    #[test]
    fn c8_a_symbolic_link_in_the_crate_is_red() {
        let link = "crates/equipage-contract/src/wire.rs";
        let files = Tree::new(vec![
            Entry::file(LIB, LIB_CLEAN.as_bytes().to_vec()),
            Entry::symlink(link, b"../schemas/wire.txt".to_vec()),
        ])
        .expect("a tree");
        let found: Vec<_> = check(&files)
            .expect("judged")
            .into_iter()
            .map(|violation| (violation.path, violation.line, violation.rule))
            .collect();
        assert_eq!(found, vec![(link.to_string(), None, RULE_INCLUDED)]);
    }

    #[test]
    fn c8_a_path_attribute_is_red() {
        assert_eq!(
            with("# [path = \"wire.txt\"]\nmod wire;\n"),
            one(RULE_INCLUDED, 1)
        );
        assert_eq!(
            with("#[cfg_attr(unix, path = \"w.txt\")]\nmod wire;\n"),
            one(RULE_INCLUDED, 1)
        );
        assert_eq!(
            with("fn f(path: u8) -> bool { let path = path; path == 1 }\n"),
            Vec::new()
        );
    }

    #[test]
    fn c8_a_file_under_src_that_is_not_rust_is_red() {
        let wire = "crates/equipage-contract/src/wire.txt";
        assert_eq!(
            rules_of(&[(LIB, LIB_CLEAN), (wire, "pub struct A;\n")]),
            vec![(wire.to_string(), None, RULE_INCLUDED)]
        );
        assert_eq!(
            rules_of(&[
                (LIB, LIB_CLEAN),
                ("crates/equipage-contract/schemas/a.schema.json", "{}\n")
            ]),
            Vec::new()
        );
    }

    #[test]
    fn every_listed_host_word_cites_a_record() {
        for (word, record) in HOST_WORDS {
            assert!(!word.is_empty());
            assert!(record.starts_with("000"), "{word}: {record}");
        }
    }
}
