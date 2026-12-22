//! The in-memory tree every guard judges, and the violation a guard reports.
//!
//! A guard never reads the disk: the loader in [`crate::git`] builds a
//! [`Tree`] once, and every rule is a pure function over it.

use std::borrow::Cow;
use std::fmt;

/// One listed file: its repository-relative path and its content.
///
/// For a symbolic link, `bytes` holds the link target and nothing is followed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub bytes: Vec<u8>,
    pub is_symlink: bool,
}

impl Entry {
    /// A regular file.
    pub fn file(path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            path: path.into(),
            bytes: bytes.into(),
            is_symlink: false,
        }
    }

    /// A symbolic link pointing at `target`.
    pub fn symlink(path: impl Into<String>, target: impl Into<Vec<u8>>) -> Self {
        Self {
            path: path.into(),
            bytes: target.into(),
            is_symlink: true,
        }
    }

    /// The content as the markdown guards and the allow-list read it: the
    /// last of [`Entry::readings`].
    pub fn text(&self) -> Cow<'_, str> {
        let mut readings = self.readings();
        readings.pop().unwrap_or_default()
    }

    /// Every way the content reads as text. A rule that looks for something
    /// to refuse scans each of them, so that no encoding hides a value.
    ///
    /// The first reading is always the bytes as UTF-8: a sequence that is
    /// not UTF-8 becomes U+FFFD and the rest is still read. A file that
    /// looks like UTF-16 (see [`utf16_order`]) has a second reading, decoded.
    /// In every reading a NUL is a line break: no file is "binary" and left
    /// unread.
    pub fn readings(&self) -> Vec<Cow<'_, str>> {
        let mut readings = vec![nul_as_line_break(String::from_utf8_lossy(&self.bytes))];
        if let Some((order, skip)) = utf16_order(&self.bytes) {
            let decoded = decode_utf16(&self.bytes[skip..], order);
            readings.push(nul_as_line_break(Cow::Owned(decoded)));
        }
        readings
    }

    pub fn is_markdown(&self) -> bool {
        is_markdown(&self.path)
    }
}

fn nul_as_line_break(text: Cow<'_, str>) -> Cow<'_, str> {
    if text.contains('\0') {
        Cow::Owned(text.replace('\0', "\n"))
    } else {
        text
    }
}

/// The byte order of UTF-16 text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteOrder {
    Little,
    Big,
}

/// Tells whether `bytes` look like UTF-16, and how many bytes of byte-order
/// mark to skip. Two signs are accepted:
///
/// - a byte-order mark (`FF FE` or `FE FF`);
/// - the NUL pattern of UTF-16 text mostly made of Latin letters: the NUL
///   bytes at one parity of offsets fill at least a quarter of the 16-bit
///   units and outnumber those at the other parity four to one.
///
/// UTF-16 text mostly outside Latin-1 and without a byte-order mark is not
/// recognised, and UTF-32 is not decoded: both are read as UTF-8 only.
pub fn utf16_order(bytes: &[u8]) -> Option<(ByteOrder, usize)> {
    match bytes {
        [0xff, 0xfe, ..] => return Some((ByteOrder::Little, 2)),
        [0xfe, 0xff, ..] => return Some((ByteOrder::Big, 2)),
        _ => {}
    }
    let units = bytes.len() / 2;
    let nul_at = |parity: usize| {
        bytes
            .iter()
            .enumerate()
            .filter(|(index, byte)| index % 2 == parity && **byte == 0)
            .count()
    };
    let (even, odd) = (nul_at(0), nul_at(1));
    let dominant = |many: usize, few: usize| many > 0 && many * 4 >= units && many >= few * 4;
    if dominant(odd, even) {
        Some((ByteOrder::Little, 0))
    } else if dominant(even, odd) {
        Some((ByteOrder::Big, 0))
    } else {
        None
    }
}

/// Decodes UTF-16; an unpaired surrogate or a trailing odd byte becomes
/// U+FFFD.
fn decode_utf16(bytes: &[u8], order: ByteOrder) -> String {
    let (pairs, odd_byte) = bytes.as_chunks::<2>();
    let units = pairs.iter().map(|&pair| match order {
        ByteOrder::Little => u16::from_le_bytes(pair),
        ByteOrder::Big => u16::from_be_bytes(pair),
    });
    let mut text: String = char::decode_utf16(units)
        .map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect();
    if !odd_byte.is_empty() {
        text.push(char::REPLACEMENT_CHARACTER);
    }
    text
}

/// A markdown file is recognised by its extension, whatever its case.
pub fn is_markdown(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

/// The listed files, sorted by path, each path present once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    entries: Vec<Entry>,
}

impl Tree {
    /// Sorts the entries; a path listed twice is an error because a rule
    /// could then judge one content and report the other.
    pub fn new(mut entries: Vec<Entry>) -> Result<Self, String> {
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        if let Some(pair) = entries.windows(2).find(|pair| pair[0].path == pair[1].path) {
            return Err(format!("path listed twice: {}", pair[0].path));
        }
        Ok(Self { entries })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry stored at exactly `path`.
    pub fn get(&self, path: &str) -> Option<&Entry> {
        self.entries
            .binary_search_by(|entry| entry.path.as_str().cmp(path))
            .ok()
            .map(|index| &self.entries[index])
    }

    /// True when at least one listed file lives under the directory `dir`.
    /// The empty path names the top level.
    pub fn contains_dir(&self, dir: &str) -> bool {
        if dir.is_empty() {
            return !self.entries.is_empty();
        }
        let prefix = format!("{dir}/");
        let first = self
            .entries
            .partition_point(|entry| entry.path.as_str() < prefix.as_str());
        self.entries
            .get(first)
            .is_some_and(|entry| entry.path.starts_with(&prefix))
    }
}

/// One broken rule at one place.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub path: String,
    pub line: Option<usize>,
    pub rule: &'static str,
    pub detail: String,
}

impl Violation {
    pub fn new(path: &str, line: Option<usize>, rule: &'static str, detail: String) -> Self {
        Self {
            path: path.to_string(),
            line,
            rule,
            detail,
        }
    }
}

/// `<path>[:<line>]: <rule-id>: <detail>`, on one line whatever the path holds.
impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", one_line(&self.path))?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
        }
        write!(f, ": {}: {}", self.rule, one_line(&self.detail))
    }
}

/// Escapes control characters so that a report line stays one line.
pub fn one_line(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<char>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_refuses_a_path_listed_twice() {
        let error = Tree::new(vec![Entry::file("a.md", "one"), Entry::file("a.md", "two")])
            .expect_err("a duplicate path is refused");
        assert_eq!(error, "path listed twice: a.md");
    }

    #[test]
    fn tree_finds_an_entry_by_its_exact_path_only() {
        let tree = Tree::new(vec![
            Entry::file("docs/a.md", ""),
            Entry::file("docs/a.md.bak", ""),
        ])
        .expect("distinct paths");
        assert!(tree.get("docs/a.md").is_some());
        assert!(tree.get("docs/a").is_none());
        assert!(tree.get("docs").is_none());
    }

    #[test]
    fn a_directory_exists_only_through_a_listed_file_under_it() {
        let tree = Tree::new(vec![
            Entry::file("docs-old/a.md", ""),
            Entry::file("docs/sub/a.md", ""),
        ])
        .expect("distinct paths");
        assert!(tree.contains_dir("docs"));
        assert!(tree.contains_dir("docs/sub"));
        assert!(tree.contains_dir(""));
        assert!(!tree.contains_dir("doc"));
        assert!(!tree.contains_dir("docs/sub/a.md"));
        assert!(!tree.contains_dir("other"));
    }

    #[test]
    fn a_violation_prints_path_line_rule_and_detail() {
        let with_line = Violation::new("a b.md", Some(3), "L1", "target not found".to_string());
        assert_eq!(with_line.to_string(), "a b.md:3: L1: target not found");
        let without_line = Violation::new("CLAUDE.md", None, "A2", "no import".to_string());
        assert_eq!(without_line.to_string(), "CLAUDE.md: A2: no import");
    }

    #[test]
    fn a_violation_stays_on_one_line_when_the_path_holds_a_newline() {
        let violation = Violation::new("a\nb.md", None, "L1", "x".to_string());
        assert_eq!(violation.to_string(), "a\\nb.md: L1: x");
    }

    #[test]
    fn markdown_is_recognised_by_extension_in_any_case() {
        assert!(is_markdown("README.md"));
        assert!(is_markdown("docs/GUIDE.MD"));
        assert!(is_markdown("notes.markdown"));
        assert!(!is_markdown("notes.md.txt"));
        assert!(!is_markdown("md"));
    }

    fn utf16(text: &str, order: ByteOrder, mark: bool) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut push = |unit: u16| match order {
            ByteOrder::Little => bytes.extend(unit.to_le_bytes()),
            ByteOrder::Big => bytes.extend(unit.to_be_bytes()),
        };
        if mark {
            push(0xfeff);
        }
        text.encode_utf16().for_each(&mut push);
        bytes
    }

    #[test]
    fn a_nul_byte_is_a_line_break_in_every_reading() {
        let entry = Entry::file("a.bin", b"one\0two\n\0three".to_vec());
        assert_eq!(entry.readings(), vec!["one\ntwo\n\nthree"]);
        assert_eq!(entry.text(), "one\ntwo\n\nthree");
        let plain = Entry::file("a.txt", "no nul here\n");
        assert!(matches!(plain.readings()[..], [Cow::Borrowed(_)]));
    }

    #[test]
    fn bytes_that_are_not_utf8_are_read_around() {
        let entry = Entry::file("latin1.txt", b"caf\xe9 au lait".to_vec());
        assert_eq!(entry.readings(), vec!["caf\u{fffd} au lait"]);
    }

    #[test]
    fn utf16_with_a_byte_order_mark_has_a_decoded_reading() {
        for order in [ByteOrder::Little, ByteOrder::Big] {
            let entry = Entry::file("a.txt", utf16("été\nline two 𝄞\n", order, true));
            let readings = entry.readings();
            assert_eq!(readings.len(), 2, "{order:?}");
            assert_eq!(readings[1], "été\nline two 𝄞\n", "{order:?}");
            assert_eq!(entry.text(), "été\nline two 𝄞\n", "{order:?}");
        }
    }

    #[test]
    fn utf16_without_a_byte_order_mark_is_recognised_by_its_nul_pattern() {
        for order in [ByteOrder::Little, ByteOrder::Big] {
            let bytes = utf16("plain words\nmore words\n", order, false);
            assert_eq!(utf16_order(&bytes), Some((order, 0)), "{order:?}");
            let entry = Entry::file("a.txt", bytes);
            assert_eq!(entry.text(), "plain words\nmore words\n", "{order:?}");
        }
    }

    #[test]
    fn a_file_with_few_or_scattered_nul_bytes_is_not_utf16() {
        assert_eq!(utf16_order(b"plain text\n"), None);
        assert_eq!(utf16_order(b""), None);
        assert_eq!(utf16_order(b"text with one nul\0 in the middle"), None);
        // As many NUL bytes at even offsets as at odd ones.
        assert_eq!(utf16_order(b"a\0\0b\0\0c\0\0d\0\0"), None);
        assert_eq!(utf16_order(&[0u8; 16]), None);
    }

    #[test]
    fn a_wrong_guess_of_utf16_never_removes_the_utf8_reading() {
        // Starts like a byte-order mark, yet the rest is plain bytes.
        let entry = Entry::file("a.txt", b"\xff\xfeplain text".to_vec());
        let readings = entry.readings();
        assert_eq!(readings.len(), 2);
        assert_eq!(readings[0], "\u{fffd}\u{fffd}plain text");
    }

    #[test]
    fn broken_utf16_is_decoded_around() {
        let mut bytes = utf16("ab", ByteOrder::Little, true);
        bytes.extend([0x00, 0xd8]); // a lone high surrogate
        bytes.extend(utf16("c", ByteOrder::Little, false));
        bytes.push(b'x'); // half a unit
        let entry = Entry::file("a.txt", bytes);
        assert_eq!(entry.text(), "ab\u{fffd}c\u{fffd}");
    }
}
