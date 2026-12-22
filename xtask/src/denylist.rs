//! The deny-list scan of `publish-check`: no private word reaches a public
//! place.
//!
//! The deny-list is a local, untracked file: one entry per line, matched as
//! a substring. A line whose first character is `#` is a comment. An entry
//! is never printed, neither in a report nor in an error: a report names the
//! entry by its number and by its line in the deny-list.
//!
//! Entries and scanned text are compared in one normalised form (see
//! [`normalise`]), over the whole text and not line by line, in two views
//! (see [`View`]). A match that a line-by-line reading finds is found, and
//! so is an entry wrapped over a line break, also inside a comment or a
//! quotation whose lines each start with a marker, broken after its own
//! hyphen at a line end, or written with a no-break space, a soft hyphen,
//! another hyphen character or an underscore. The report gives the line
//! where the match starts.
//!
//! What no view puts back together: an entry wrapped behind a marker that
//! is not one of [`WRAP_MARKERS`], or cut in the middle of a word.

use std::fmt;

use crate::tree::{Entry, Tree, Violation};

pub const RULE: &str = "deny-list";

struct DenyEntry {
    /// The entry in normalised form.
    needle: String,
    /// 1-based rank among the entries.
    number: usize,
    /// 1-based line in the deny-list file.
    line: usize,
}

/// The parsed deny-list; it holds at least one entry.
pub struct DenyList {
    entries: Vec<DenyEntry>,
}

/// Shows how many entries there are, never what they are.
impl fmt::Debug for DenyList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DenyList({} entries)", self.entries.len())
    }
}

impl DenyList {
    /// Parses the deny-list. A leading byte-order mark is not part of the
    /// first entry. Three things are errors, each one named by its line and
    /// never by its text:
    ///
    /// - an empty list, because a scan against nothing passes whatever the
    ///   tree holds;
    /// - ` #` inside an entry: read as a comment or as text, one of the two
    ///   readers would be silently wrong;
    /// - an entry holding a control or an invisible format character, which
    ///   nobody sees in the file and which would never match.
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut entries = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let entry = raw.trim();
            if entry.is_empty() || entry.starts_with('#') {
                continue;
            }
            if entry.contains(" #") || entry.contains("\t#") {
                return Err(format!(
                    "line {}: `#` after an entry is ambiguous: a comment takes a whole line",
                    index + 1
                ));
            }
            if entry.chars().any(|c| c.is_control() || is_invisible(c)) {
                return Err(format!(
                    "line {}: the entry holds a control or an invisible format character",
                    index + 1
                ));
            }
            entries.push(DenyEntry {
                needle: normalise(entry, View::Plain).text,
                number: entries.len() + 1,
                line: index + 1,
            });
        }
        if entries.is_empty() {
            return Err("it holds no entry: nothing would be checked".to_string());
        }
        Ok(Self { entries })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Characters that take no room on the screen: the soft hyphen, zero-width
/// spaces and joiners, directional marks and isolates, the word joiner and
/// the byte-order mark. The list is the common ones, not the whole Unicode
/// category.
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00ad}'
            | '\u{061c}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{feff}'
    )
}

/// The hyphen, the characters drawn like one, and the underscore.
fn is_hyphen_like(c: char) -> bool {
    let dash = ('\u{2010}'..='\u{2015}').contains(&c);
    dash || matches!(
        c,
        '-' | '_' | '\u{2043}' | '\u{2212}' | '\u{fe58}' | '\u{fe63}' | '\u{ff0d}'
    )
}

/// What starts a line of a comment or of a quotation, in a run with white
/// space: `>` (a block quote), `/`, `#`, `*`, `!`, `-` and `;` (the comment
/// markers of the common languages, alone or repeated).
const WRAP_MARKERS: [char; 7] = ['>', '/', '#', '*', '!', '-', ';'];

/// How a line break reads in a normalised text. Every text is scanned in
/// each view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    /// A line break is white space and nothing else: every match a
    /// line-by-line reading finds is in this view, an entry that itself
    /// starts with a marker included.
    Plain,
    /// The text as a reader unwraps it. After a line break, the white space
    /// and the [`WRAP_MARKERS`] that start the next line are skipped; when
    /// the line before ends with a word and its hyphen, the two lines are
    /// joined without a space.
    Unwrapped,
}

const VIEWS: [View; 2] = [View::Plain, View::Unwrapped];

/// A text in the form entries are compared in, and where each of its lines
/// starts.
struct Normalised {
    text: String,
    /// Byte offset in `text` at which each source line starts, in order.
    line_starts: Vec<usize>,
}

impl Normalised {
    /// 1-based source line holding the byte at `offset`.
    fn line_of(&self, offset: usize) -> usize {
        self.line_starts.partition_point(|&start| start <= offset)
    }
}

/// Length of `folded` without its last space when what is left ends with a
/// letter or a digit and a hyphen: a word broken after its hyphen.
fn word_and_hyphen(folded: &str) -> Option<usize> {
    let kept = folded.strip_suffix(' ').unwrap_or(folded);
    let mut end = kept.chars().rev();
    let broken = end.next() == Some('-') && end.next().is_some_and(char::is_alphanumeric);
    broken.then_some(kept.len())
}

/// Folds a text: lower case; every run of white space, line breaks and
/// Unicode spaces included, becomes one space; invisible characters are
/// dropped; every hyphen-like character becomes `-`. The view says what
/// else a line break does.
fn normalise(text: &str, view: View) -> Normalised {
    let mut out = String::with_capacity(text.len());
    let mut line_starts = Vec::new();
    for (index, mut line) in text.split('\n').enumerate() {
        if index > 0 {
            let mut joined = None;
            if view == View::Unwrapped {
                line = line
                    .trim_start_matches(|c: char| c.is_whitespace() || WRAP_MARKERS.contains(&c));
                joined = word_and_hyphen(&out);
            }
            match joined {
                Some(length) => out.truncate(length),
                None if out.ends_with(' ') => {}
                None => out.push(' '),
            }
        }
        line_starts.push(out.len());
        for c in line.chars() {
            if c.is_whitespace() {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
            } else if is_hyphen_like(c) {
                out.push('-');
            } else if !is_invisible(c) {
                out.extend(c.to_lowercase());
            }
        }
    }
    Normalised {
        text: out,
        line_starts,
    }
}

/// Every match of an entry in `text`, in each view: the entry and the
/// 1-based line where the match starts.
fn matches<'a>(text: &str, deny: &'a DenyList) -> Vec<(&'a DenyEntry, usize)> {
    let mut found = Vec::new();
    for view in VIEWS {
        let folded = normalise(text, view);
        for entry in &deny.entries {
            let offsets = folded.text.match_indices(&entry.needle);
            found.extend(offsets.map(|(offset, _)| (entry, folded.line_of(offset))));
        }
    }
    found
}

fn detail(entry: &DenyEntry, place: &str) -> String {
    format!(
        "entry #{} (line {} of the deny-list){place}",
        entry.number, entry.line
    )
}

/// Scans the path and the content of every file of the tree, then the
/// content of every extra text (an issue or a pull request about to be
/// posted, a commit message, the identity of an author).
pub fn check(tree: &Tree, texts: &[Entry], deny: &DenyList) -> Vec<Violation> {
    let mut violations = Vec::new();
    for entry in tree.entries() {
        violations.extend(scan_path(&entry.path, deny));
        violations.extend(scan_content(entry, deny));
    }
    for text in texts {
        violations.extend(scan_content(text, deny));
    }
    violations.sort();
    violations
}

/// A private word in a file name is as public as one in its content. An
/// entry is reported once per path.
fn scan_path(path: &str, deny: &DenyList) -> Vec<Violation> {
    let mut violations: Vec<Violation> = matches(path, deny)
        .into_iter()
        .map(|(entry, _)| Violation::new(path, None, RULE, detail(entry, " in the path")))
        .collect();
    violations.sort();
    violations.dedup();
    violations
}

/// Every reading of the content is scanned; an entry is reported once per
/// line on which a match starts.
pub fn scan_content(entry: &Entry, deny: &DenyList) -> Vec<Violation> {
    let mut violations = Vec::new();
    for reading in entry.readings() {
        let found = matches(&reading, deny);
        violations.extend(found.into_iter().map(|(denied, line)| {
            Violation::new(&entry.path, Some(line), RULE, detail(denied, ""))
        }));
    }
    violations.sort();
    violations.dedup();
    violations
}

#[cfg(test)]
mod tests {
    use super::*;

    const DENY: &str = "# private words\nNebula-Realm\n\n  # indented comment\nteam orion\n#hash-channel is a comment\n";

    fn deny() -> DenyList {
        DenyList::parse(DENY).expect("two entries")
    }

    fn tree(files: &[(&str, &str)]) -> Tree {
        Tree::new(
            files
                .iter()
                .map(|(path, content)| Entry::file(*path, *content))
                .collect(),
        )
        .expect("distinct paths")
    }

    /// The pieces of a fixture, joined at run time: this source then holds
    /// no line the public guard reads as a URL.
    fn cat(pieces: &[&str]) -> String {
        pieces.concat()
    }

    fn found(tree: &Tree, texts: &[Entry]) -> Vec<String> {
        check(tree, texts, &deny())
            .iter()
            .map(Violation::to_string)
            .collect()
    }

    #[test]
    fn a_clean_tree_and_clean_texts_pass() {
        let clean = tree(&[
            (
                "README.md",
                "# Project\n\nNothing private: nebula, realm, team, orion.\n",
            ),
            ("src/main.rs", "fn main() {}\n"),
        ]);
        let texts = [Entry::file("issue.md", "A public issue text.\n")];
        assert_eq!(found(&clean, &texts), Vec::<String>::new());
    }

    #[test]
    fn an_entry_in_a_file_is_reported_by_number_without_the_entry() {
        let broken = tree(&[("docs/a.md", "line one\nlogin on nebula-realm today\n")]);
        assert_eq!(
            found(&broken, &[]),
            vec!["docs/a.md:2: deny-list: entry #1 (line 2 of the deny-list)"]
        );
    }

    #[test]
    fn matching_ignores_case_and_needs_no_word_boundary() {
        let broken = tree(&[("a.txt", "xNEBULA-realmx\nTeam Orion\n")]);
        assert_eq!(
            found(&broken, &[]),
            vec![
                "a.txt:1: deny-list: entry #1 (line 2 of the deny-list)",
                "a.txt:2: deny-list: entry #2 (line 5 of the deny-list)",
            ]
        );
    }

    #[test]
    fn an_entry_in_a_text_about_to_be_posted_is_reported() {
        let texts = [Entry::file("pr-body.md", "Summary\n\nAsk team orion.\n")];
        assert_eq!(
            found(&tree(&[("README.md", "clean\n")]), &texts),
            vec!["pr-body.md:3: deny-list: entry #2 (line 5 of the deny-list)"]
        );
    }

    #[test]
    fn an_entry_in_a_file_name_is_reported() {
        let broken = tree(&[("docs/Nebula-Realm-setup.md", "clean\n")]);
        assert_eq!(
            found(&broken, &[]),
            vec![
                "docs/Nebula-Realm-setup.md: deny-list: entry #1 (line 2 of the deny-list) in the path"
            ]
        );
    }

    #[test]
    fn an_entry_in_a_file_holding_nul_bytes_is_reported() {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0, 0xff];
        bytes.extend(b"author=NEBULA-REALM");
        bytes.push(0);
        let broken = Tree::new(vec![Entry::file("logo.png", bytes)]).expect("one path");
        assert_eq!(
            found(&broken, &[]),
            vec!["logo.png:2: deny-list: entry #1 (line 2 of the deny-list)"]
        );
    }

    fn utf16le(text: &str, mark: bool) -> Vec<u8> {
        let mark = mark.then_some(0xfeff_u16);
        mark.into_iter()
            .chain(text.encode_utf16())
            .flat_map(u16::to_le_bytes)
            .collect()
    }

    #[test]
    fn an_entry_in_a_utf16_file_is_reported_at_its_line() {
        for mark in [true, false] {
            let bytes = utf16le("first line\nlogin on nebula-realm\n", mark);
            let broken = Tree::new(vec![Entry::file("utf16.txt", bytes)]).expect("one path");
            assert_eq!(
                found(&broken, &[]),
                vec!["utf16.txt:2: deny-list: entry #1 (line 2 of the deny-list)"],
                "byte-order mark: {mark}"
            );
        }
    }

    #[test]
    fn an_entry_wrapped_over_a_line_break_is_reported_where_it_starts() {
        let broken = tree(&[("a.md", "intro\nAsk team\norion about it.\n")]);
        assert_eq!(
            found(&broken, &[]),
            vec!["a.md:2: deny-list: entry #2 (line 5 of the deny-list)"]
        );
        let indented = tree(&[("a.md", "Ask team   \r\n\t  orion.\n")]);
        assert_eq!(
            found(&indented, &[]),
            vec!["a.md:1: deny-list: entry #2 (line 5 of the deny-list)"]
        );
        let over_a_blank_line = tree(&[("a.md", "x\n\nAsk team\n\n  orion.\n")]);
        assert_eq!(
            found(&over_a_blank_line, &[]),
            vec!["a.md:3: deny-list: entry #2 (line 5 of the deny-list)"]
        );
    }

    /// The report of an entry wrapped after its first word, when each of
    /// its two lines starts with `marker`.
    fn wrapped_behind(marker: &str) -> Vec<String> {
        let text = format!("intro\n{marker}Ask team\n{marker}orion about it.\n");
        found(&tree(&[("a.md", &text)]), &[])
    }

    const WRAPPED: [&str; 1] = ["a.md:2: deny-list: entry #2 (line 5 of the deny-list)"];

    #[test]
    fn an_entry_wrapped_inside_a_block_quote_is_reported_where_it_starts() {
        for marker in ["> ", ">", "> > ", ">> "] {
            assert_eq!(wrapped_behind(marker), WRAPPED, "{marker:?}");
        }
    }

    #[test]
    fn an_entry_wrapped_inside_a_slash_comment_is_reported_where_it_starts() {
        for marker in [cat(&["/", "/ "]), cat(&["/", "/"]), cat(&["/", "/", "/ "])] {
            assert_eq!(wrapped_behind(&marker), WRAPPED, "{marker:?}");
        }
    }

    #[test]
    fn an_entry_wrapped_inside_a_hash_comment_is_reported_where_it_starts() {
        for marker in ["# ", "#", "## "] {
            assert_eq!(wrapped_behind(marker), WRAPPED, "{marker:?}");
        }
    }

    #[test]
    fn an_entry_wrapped_inside_a_star_comment_is_reported_where_it_starts() {
        for marker in ["* ", "*", "** "] {
            assert_eq!(wrapped_behind(marker), WRAPPED, "{marker:?}");
        }
    }

    #[test]
    fn an_entry_wrapped_inside_a_bang_comment_is_reported_where_it_starts() {
        for marker in ["! ", "!", "!! "] {
            assert_eq!(wrapped_behind(marker), WRAPPED, "{marker:?}");
        }
    }

    #[test]
    fn an_entry_wrapped_inside_a_dash_comment_is_reported_where_it_starts() {
        for marker in ["-- ", "--", "- "] {
            assert_eq!(wrapped_behind(marker), WRAPPED, "{marker:?}");
        }
    }

    #[test]
    fn an_entry_wrapped_inside_a_semicolon_comment_is_reported_where_it_starts() {
        for marker in ["; ", ";", ";; "] {
            assert_eq!(wrapped_behind(marker), WRAPPED, "{marker:?}");
        }
    }

    #[test]
    fn white_space_among_the_markers_of_a_wrapped_line_is_skipped_with_them() {
        for marker in [" * ", "\t# ", "  > ", "\u{a0}; "] {
            assert_eq!(wrapped_behind(marker), WRAPPED, "{marker:?}");
        }
        let mixed = tree(&[("a.md", "/* Ask team\r\n * orion.\r\n */\n")]);
        assert_eq!(
            found(&mixed, &[]),
            vec!["a.md:1: deny-list: entry #2 (line 5 of the deny-list)"]
        );
    }

    #[test]
    fn a_marker_that_belongs_to_an_entry_still_matches_at_the_start_of_a_line() {
        let list = DenyList::parse("--orion\n/srv/realm\n# c\nteam > orion\n").expect("entries");
        let text = "x\n--orion\n/srv/realm\nteam\n> orion\n";
        let lines: Vec<_> = check(&tree(&[("a.md", text)]), &[], &list)
            .iter()
            .map(|violation| (violation.line, violation.detail.clone()))
            .collect();
        assert_eq!(
            lines,
            vec![
                (Some(2), "entry #1 (line 1 of the deny-list)".to_string()),
                (Some(3), "entry #2 (line 2 of the deny-list)".to_string()),
                (Some(4), "entry #3 (line 4 of the deny-list)".to_string()),
            ]
        );
    }

    #[test]
    fn an_entry_broken_after_its_hyphen_at_a_line_end_is_reported_where_it_starts() {
        for text in [
            "intro\non nebula-\nrealm today\n",
            "intro\non Nebula- \r\n   Realm today\n",
            "intro\non nebula\u{2010}\nrealm\n",
            "intro\n# on nebula-\n# realm today\n",
            "intro\n> on nebula-\n>\n> realm today\n",
        ] {
            assert_eq!(
                found(&tree(&[("a.md", text)]), &[]),
                vec!["a.md:2: deny-list: entry #1 (line 2 of the deny-list)"],
                "{text:?}"
            );
        }
        // A hyphen that ends no word is punctuation: the space stays.
        let list = DenyList::parse("alpha - beta\n").expect("one entry");
        let spaced = tree(&[("a.md", "# alpha -\n# beta\n")]);
        let lines: Vec<_> = check(&spaced, &[], &list).iter().map(|v| v.line).collect();
        assert_eq!(lines, vec![Some(1)]);
    }

    #[test]
    fn white_space_of_any_kind_and_amount_matches_one_space() {
        for between in [
            "  ", "\t", "\u{a0}", "\u{2009}", "\u{202f}", "\u{3000}", " \u{a0} ",
        ] {
            let broken = tree(&[("a.md", &format!("x\ny\nAsk team{between}orion.\n"))]);
            assert_eq!(
                found(&broken, &[]),
                vec!["a.md:3: deny-list: entry #2 (line 5 of the deny-list)"],
                "{between:?}"
            );
        }
    }

    #[test]
    fn a_hyphen_variant_or_an_underscore_matches_a_hyphen() {
        for hyphen in [
            "\u{2010}", "\u{2011}", "\u{2013}", "\u{2014}", "\u{2212}", "_",
        ] {
            let broken = tree(&[("a.md", &format!("on Nebula{hyphen}Realm\n"))]);
            assert_eq!(
                found(&broken, &[]),
                vec!["a.md:1: deny-list: entry #1 (line 2 of the deny-list)"],
                "{hyphen:?}"
            );
        }
        let list = DenyList::parse("nebula_realm\n").expect("one entry");
        let dashed = tree(&[("a.md", "on Nebula-Realm\n")]);
        assert_eq!(check(&dashed, &[], &list).len(), 1);
    }

    #[test]
    fn an_invisible_character_inside_a_word_does_not_hide_it() {
        for invisible in ["\u{ad}", "\u{200b}", "\u{200d}", "\u{2060}", "\u{feff}"] {
            let broken = tree(&[("a.md", &format!("on Neb{invisible}ula-Re{invisible}alm\n"))]);
            assert_eq!(
                found(&broken, &[]),
                vec!["a.md:1: deny-list: entry #1 (line 2 of the deny-list)"],
                "{invisible:?}"
            );
        }
    }

    #[test]
    fn an_entry_found_on_several_lines_is_reported_once_per_line() {
        let broken = tree(&[(
            "a.md",
            "nebula-realm and nebula-realm\nclean\nnebula-realm\n",
        )]);
        assert_eq!(
            found(&broken, &[]),
            vec![
                "a.md:1: deny-list: entry #1 (line 2 of the deny-list)",
                "a.md:3: deny-list: entry #1 (line 2 of the deny-list)",
            ]
        );
    }

    #[test]
    fn an_entry_in_a_file_name_is_matched_in_normalised_form() {
        let broken = tree(&[("docs/Nebula_Realm setup.md", "clean\n")]);
        assert_eq!(
            found(&broken, &[]),
            vec![
                "docs/Nebula_Realm setup.md: deny-list: entry #1 (line 2 of the deny-list) in the path"
            ]
        );
    }

    #[test]
    fn a_leading_byte_order_mark_is_not_part_of_the_first_entry() {
        let marked = DenyList::parse("\u{feff}Nebula-Realm\nteam orion\n");
        assert_eq!(marked.as_ref().map(DenyList::len), Ok(2));
        let list = marked.expect("two entries");
        let broken = tree(&[("a.md", "login on nebula-realm\n")]);
        let lines: Vec<_> = check(&broken, &[], &list).iter().map(|v| v.line).collect();
        assert_eq!(lines, vec![Some(1)]);
    }

    #[test]
    fn an_entry_holding_a_control_or_invisible_character_is_refused_by_line() {
        for (text, line) in [
            ("ok\nNebula\u{ad}Realm\n", 2),
            ("Nebula\u{200b}Realm\n", 1),
            ("ok\n\nteam\torion\n", 3),
            ("ok\nNebula\u{feff}Realm\n", 2),
            ("\u{feff}\u{feff}Nebula\n", 1),
            ("Nebula\u{1b}Realm\n", 1),
            ("ok\nNebula\u{202e}Realm\n", 2),
        ] {
            assert_eq!(
                DenyList::parse(text).map(|list| list.len()),
                Err(format!(
                    "line {line}: the entry holds a control or an invisible format character"
                )),
                "{text:?}"
            );
        }
    }

    #[test]
    fn an_entry_after_bytes_that_are_not_utf8_is_reported() {
        let mut bytes = vec![0xff, 0xfe, b'\n'];
        bytes.extend(b"caf\xe9 nebula-realm");
        let broken = Tree::new(vec![Entry::file("latin1.txt", bytes)]).expect("one path");
        assert_eq!(
            found(&broken, &[]),
            vec!["latin1.txt:2: deny-list: entry #1 (line 2 of the deny-list)"]
        );
    }

    #[test]
    fn crlf_and_a_missing_final_newline_are_read_in_files_and_in_the_list() {
        let list = DenyList::parse("# c\r\nNebula-Realm\r\nteam orion").expect("two entries");
        assert_eq!(list.len(), 2);
        let broken = tree(&[("a.txt", "one\r\ntwo nebula-realm\r\nteam orion")]);
        let lines: Vec<_> = check(&broken, &[], &list).iter().map(|v| v.line).collect();
        assert_eq!(lines, vec![Some(2), Some(3)]);
    }

    #[test]
    fn an_empty_deny_list_is_an_error_not_a_pass() {
        for text in ["", "\n\n", "# only a comment\n   \n"] {
            assert_eq!(
                DenyList::parse(text).map(|list| list.len()),
                Err("it holds no entry: nothing would be checked".to_string()),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_trailing_comment_is_refused_without_printing_the_entry() {
        for text in [
            "ok\nNebula-Realm # the realm\n",
            "ok\nNebula-Realm\t# the realm\n",
        ] {
            assert_eq!(
                DenyList::parse(text).map(|list| list.len()),
                Err(
                    "line 2: `#` after an entry is ambiguous: a comment takes a whole line"
                        .to_string()
                ),
                "a trailing comment"
            );
        }
    }

    #[test]
    fn the_deny_list_never_prints_its_entries() {
        let list = deny();
        assert_eq!(format!("{list:?}"), "DenyList(2 entries)");
        let broken = tree(&[("Team Orion/a.txt", "nebula-realm and team orion\n")]);
        let report = found(&broken, &[]).join("\n").to_lowercase();
        assert_eq!(report.matches("deny-list: entry #").count(), 3);
        // The path is the author's own text; the report adds no entry to it.
        let without_paths = report.replace("team orion/a.txt", "");
        assert!(!without_paths.contains("nebula"), "{without_paths}");
        assert!(!without_paths.contains("orion"), "{without_paths}");
    }
}
