//! Where the values of a clear file stand in its bytes, and the comparison
//! of two clear files outside one declared change (decision record 0007,
//! section 3, rule 2, row `twin`: everything else is byte-equal).
//!
//! The bytes of a clear file are signed, hashed and measured: white space,
//! an escape or the order of two members can be what makes a vector fail,
//! and no comparison of values shows them.
//!
//! The bytes are those [`crate::reader`] has read. Its grammar is not judged
//! again here: what this module does not recognise is an error, never a
//! guess.

use crate::reader;
use crate::value::{child, index};

/// A value and its bytes, `start..end`. A scalar has no entry.
struct Node {
    start: usize,
    end: usize,
    entries: Vec<Entry>,
}

/// A member of an object or an item of an array. Its bytes begin at `start`,
/// at the name of a member, and end with its value.
struct Entry {
    /// Its reference token with the `/` before it.
    token: String,
    start: usize,
    value: Node,
}

/// How a span of a file leaves the comparison.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cut {
    /// Its value is another on each side; what stands around it is compared.
    Value,
    /// The other side does not hold it.
    Whole,
}

/// The exact bytes of the member `name` of the object `document` is.
pub(crate) fn member_bytes<'a>(document: &'a [u8], name: &str) -> Result<&'a [u8], String> {
    let root = node(document, space(document, 0))?;
    if document.get(root.start) != Some(&b'{') {
        return Err("the document is no object".to_string());
    }
    let token = child("", name);
    root.entries
        .iter()
        .find(|entry| entry.token == token)
        .map(|entry| &document[entry.value.start..entry.value.end])
        .ok_or_else(|| format!("the document has no member `{name}`"))
}

/// Whether the clear files `mine` (the negative's) and `theirs` (its twin's)
/// hold the same bytes but for the change `op` at `at`, when it is in them,
/// and the values at `dependents`, which both hold.
///
/// A member or an item one side holds more leaves with one comma, the one
/// before it or the one after, and the white space that follows this comma.
/// White space before a comma or beside a bracket is the layout of what
/// stays. Alone in its object or array, the unit leaves with all that stands
/// between the two brackets.
pub(crate) fn same_outside(
    mine: &[u8],
    theirs: &[u8],
    change: Option<(&str, &str)>,
    dependents: &[&str],
) -> Result<bool, String> {
    let (left, right) = (node(mine, space(mine, 0))?, node(theirs, space(theirs, 0))?);
    let mut values = dependents.to_vec();
    let mut units = (vec![None], vec![None]);
    match change {
        None => {}
        Some(("member-set", at)) => values.push(at),
        Some(("member-added" | "item-added", at)) => units.0 = without(mine, &left, at)?,
        Some(("member-removed" | "item-removed", at)) => units.1 = without(theirs, &right, at)?,
        Some((op, _)) => return Err(format!("`{op}` is no change of one clear file")),
    }
    let kept = |bytes: &[u8], root: &Node, units: &[Option<(usize, usize)>]| {
        units
            .iter()
            .map(|unit| {
                let mut cuts = Vec::new();
                for at in &values {
                    let held = find(root, at)?;
                    cuts.push((held.start, held.end, Cut::Value));
                }
                cuts.extend(unit.map(|(start, end)| (start, end, Cut::Whole)));
                rest(bytes, cuts)
            })
            .collect::<Result<Vec<_>, String>>()
    };
    let left = kept(mine, &left, &units.0)?;
    let right = kept(theirs, &right, &units.1)?;
    Ok(left.iter().any(|side| right.contains(side)))
}

/// The spans whose removal leaves the container of the entry at `at` without
/// it, one comma included; none when white space parts it from the only comma
/// it can take.
fn without(bytes: &[u8], root: &Node, at: &str) -> Result<Vec<Option<(usize, usize)>>, String> {
    let (parent, token) = at
        .rfind('/')
        .map(|cut| at.split_at(cut))
        .ok_or_else(|| format!("`{at}` names no member and no item"))?;
    let holder = find(root, parent)?;
    let entries = &holder.entries;
    let position = entries
        .iter()
        .position(|entry| entry.token == token)
        .ok_or_else(|| format!("the bytes hold nothing at `{at}`"))?;
    if entries.len() == 1 {
        return Ok(vec![Some((holder.start + 1, holder.end - 1))]);
    }
    let entry = &entries[position];
    // What follows the white space after an entry that is not the last.
    let comma = |entry: &Entry| space(bytes, entry.value.end);
    let before = position
        .checked_sub(1)
        .map(|held| (comma(&entries[held]), entry.value.end));
    let after = entries
        .get(position + 1)
        .filter(|_| comma(entry) == entry.value.end)
        .map(|next| (entry.start, next.start));
    Ok([before, after]
        .into_iter()
        .filter(Option::is_some)
        .collect())
}

/// The bytes the cuts leave, in one piece more than there are values cut:
/// a value moved past other bytes is no value in its place.
fn rest(bytes: &[u8], mut cuts: Vec<(usize, usize, Cut)>) -> Result<Vec<Vec<u8>>, String> {
    cuts.sort_by_key(|(start, _, _)| *start);
    let mut pieces = vec![Vec::new()];
    let mut from = 0;
    for (start, end, cut) in cuts {
        let kept = bytes
            .get(from..start)
            .ok_or("a dependent stands inside the change or inside another")?;
        if let Some(piece) = pieces.last_mut() {
            piece.extend_from_slice(kept);
        }
        if cut == Cut::Value {
            pieces.push(Vec::new());
        }
        from = end;
    }
    if let Some(piece) = pieces.last_mut() {
        piece.extend_from_slice(&bytes[from..]);
    }
    Ok(pieces)
}

/// The value at a JSON pointer.
fn find<'a>(root: &'a Node, pointer: &str) -> Result<&'a Node, String> {
    let mut held = root;
    for token in pointer.split('/').skip(1) {
        let token = format!("/{token}");
        held = held
            .entries
            .iter()
            .find(|entry| entry.token == token)
            .map(|entry| &entry.value)
            .ok_or_else(|| format!("the bytes hold nothing at `{pointer}`"))?;
    }
    Ok(held)
}

/// The value that begins at `start`.
fn node(bytes: &[u8], start: usize) -> Result<Node, String> {
    let close = match bytes.get(start) {
        Some(b'{') => b'}',
        Some(b'[') => b']',
        Some(b'"') => return Ok(scalar(start, text_end(bytes, start)?)),
        _ => {
            let ends =
                |byte: &u8| matches!(byte, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r');
            let length = bytes[start.min(bytes.len())..]
                .iter()
                .position(ends)
                .unwrap_or(bytes.len().saturating_sub(start));
            if length == 0 {
                return Err(format!("no value at byte {start}"));
            }
            return Ok(scalar(start, start + length));
        }
    };
    let mut entries = Vec::new();
    let mut at = space(bytes, start + 1);
    while bytes.get(at) != Some(&close) {
        if !entries.is_empty() {
            at = space(bytes, expect(bytes, at, b',')?);
        }
        let from = at;
        let token = if close == b'}' {
            let end = text_end(bytes, at)?;
            let name = reader::parse_bytes(&bytes[at..end], reader::Role::Payload)?;
            at = space(bytes, expect(bytes, space(bytes, end), b':')?);
            child("", name.as_str().ok_or("a member name is no string")?)
        } else {
            index("", entries.len())
        };
        let value = node(bytes, at)?;
        at = space(bytes, value.end);
        entries.push(Entry {
            token,
            start: from,
            value,
        });
    }
    Ok(Node {
        start,
        end: at + 1,
        entries,
    })
}

fn scalar(start: usize, end: usize) -> Node {
    Node {
        start,
        end,
        entries: Vec::new(),
    }
}

/// The first byte at or after `at` that is no white space.
fn space(bytes: &[u8], mut at: usize) -> usize {
    while matches!(bytes.get(at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        at += 1;
    }
    at
}

/// The place after `byte`, which stands at `at`.
fn expect(bytes: &[u8], at: usize, byte: u8) -> Result<usize, String> {
    if bytes.get(at) == Some(&byte) {
        Ok(at + 1)
    } else {
        Err(format!("no `{}` at byte {at}", char::from(byte)))
    }
}

/// The end of the string that begins at `start`, its quote included.
fn text_end(bytes: &[u8], start: usize) -> Result<usize, String> {
    let mut at = expect(bytes, start, b'"')?;
    loop {
        match bytes.get(at) {
            Some(b'"') => return Ok(at + 1),
            Some(b'\\') => at += 2,
            Some(_) => at += 1,
            None => return Err(format!("the string at byte {start} does not end")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(mine: &str, theirs: &str, op: &str, at: &str) -> Result<bool, String> {
        same_outside(mine.as_bytes(), theirs.as_bytes(), Some((op, at)), &[])
    }

    #[test]
    fn a_member_or_an_item_more_leaves_the_other_file_whole_wherever_it_stands() {
        for (longer, shorter, at) in [
            // First, between two, last, alone.
            (r#"{ "n": 0, "a": 1 }"#, r#"{ "a": 1 }"#, "/n"),
            (
                r#"{ "a": 1, "n": 0, "b": 2 }"#,
                r#"{ "a": 1, "b": 2 }"#,
                "/n",
            ),
            (r#"{ "a": 1, "n": 0 }"#, r#"{ "a": 1 }"#, "/n"),
            (r#"{ "n": 0 }"#, "{}", "/n"),
            ("[\n  1,\n  2\n]\n", "[\n  2\n]\n", "/0"),
            ("[\n  1,\n  2,\n  3\n]\n", "[\n  1,\n  3\n]\n", "/1"),
            ("[\n  1,\n  2\n]\n", "[\n  1\n]\n", "/1"),
            ("[\n  1\n]\n", "[]\n", "/0"),
            // On a line of its own, or at the end of the line before.
            ("[1, 2,\n  3]", "[1,\n  3]", "/1"),
            ("[1, 2,\n  3]", "[1, 3]", "/1"),
            // What the unit holds is the change.
            (
                r#"{"a":[{"k": [1, {"x":"}],"}]},2]}"#,
                r#"{"a":[2]}"#,
                "/a/0",
            ),
            (r#"{"k":"\"}],\\","n":0}"#, r#"{"k":"\"}],\\"}"#, "/n"),
            // One name inside another place, and a name a pointer escapes.
            (
                r#"{"a":{"a":1,"b/~":2},"b":3}"#,
                r#"{"a":{"a":1},"b":3}"#,
                "/a/b~1~0",
            ),
            (r#"{"\u0061":1,"b":2}"#, r#"{"b":2}"#, "/a"),
        ] {
            for (more, less) in [
                ("member-added", "member-removed"),
                ("item-added", "item-removed"),
            ] {
                assert_eq!(same(longer, shorter, more, at), Ok(true), "{longer} {at}");
                assert_eq!(same(shorter, longer, less, at), Ok(true), "{longer} {at}");
            }
        }
    }

    #[test]
    fn one_byte_more_than_the_member_or_the_item_is_seen_at_each_place() {
        for (longer, shorters, at) in [
            (
                r#"{ "a": 1, "n": 0, "b": 2 }"#,
                &[
                    r#"{"a": 1, "b": 2 }"#,
                    r#"{ "a":1, "b": 2 }"#,
                    r#"{ "a": 1 , "b": 2 }"#,
                    r#"{ "a": 1,  "b": 2 }"#,
                    r#"{ "a": 1, "b": 2}"#,
                    r#"{ "a": 1, "b": 2 } "#,
                    r#" { "a": 1, "b": 2 }"#,
                    r#"{ "b": 2, "a": 1 }"#,
                    r#"{ "\u0061": 1, "b": 2 }"#,
                ][..],
                "/n",
            ),
            (r#"{ "n": 0 }"#, &["{ }", "{}\n", " {}"][..], "/n"),
            (
                r#"["a", "b", "c"]"#,
                &[
                    r#"["a","c"]"#,
                    r#"["a", "c" ]"#,
                    r#"["\u0061", "c"]"#,
                    r#"["c", "a"]"#,
                ][..],
                "/1",
            ),
        ] {
            for shorter in shorters {
                assert_eq!(
                    same(longer, shorter, "member-added", at),
                    Ok(false),
                    "{shorter}"
                );
                assert_eq!(
                    same(shorter, longer, "item-removed", at),
                    Ok(false),
                    "{shorter}"
                );
            }
        }
    }

    #[test]
    fn a_unit_takes_one_comma_and_the_white_space_after_it_alone() {
        for (longer, shorter, at, expected) in [
            (r#"["a" , "b"]"#, r#"["a"]"#, "/1", false),
            (r#"["a" , "b"]"#, r#"["a" ]"#, "/1", true),
            (r#"["a" , "b", "c"]"#, r#"["a", "c"]"#, "/1", false),
            (r#"["a", "b" , "c"]"#, r#"["a", "c"]"#, "/1", false),
            (r#"["a", "b" , "c"]"#, r#"["a" , "c"]"#, "/1", true),
            (r#"["b" , "a"]"#, r#"["a"]"#, "/0", false),
            (r#"[ "b","a"]"#, r#"["a"]"#, "/0", false),
            (r#"[ "b","a"]"#, r#"[ "a"]"#, "/0", true),
            (r#"["a", "b" ]"#, r#"["a"]"#, "/1", false),
            (r#"{"a":1 ,"b":2}"#, r#"{"a":1}"#, "/b", false),
        ] {
            assert_eq!(
                same(longer, shorter, "item-added", at),
                Ok(expected),
                "{longer} {shorter}"
            );
            assert_eq!(
                same(shorter, longer, "member-removed", at),
                Ok(expected),
                "{longer} {shorter}"
            );
        }
    }

    #[test]
    fn a_value_set_and_a_dependent_are_compared_by_what_stands_around_them() {
        let twin = br#"{ "a": 1, "d": "00", "b": [true, null] }"#;
        let judged = |mine: &str, change: Option<(&str, &str)>, dependents: &[&str]| {
            same_outside(mine.as_bytes(), twin, change, dependents)
        };
        let set = Some(("member-set", "/a"));
        for mine in [
            r#"{ "a": 22, "d": "00", "b": [true, null] }"#,
            r#"{ "a": {"x" : [ ]}, "d": "00", "b": [true, null] }"#,
        ] {
            assert_eq!(judged(mine, set, &[]), Ok(true), "{mine}");
            assert_eq!(judged(mine, None, &["/a"]), Ok(true), "{mine}");
            assert_eq!(judged(mine, None, &[]), Ok(false), "{mine}");
        }
        let both = r#"{ "a": 2, "d": "1111", "b": [true, null] }"#;
        assert_eq!(judged(both, set, &["/d"]), Ok(true));
        assert_eq!(judged(both, set, &[]), Ok(false));
        assert_eq!(judged(both, None, &["/d"]), Ok(false));
        for mine in [
            r#"{ "a":  2, "d": "11", "b": [true, null] }"#,
            r#"{ "a": 2 , "d": "11", "b": [true, null] }"#,
            r#"{ "\u0061": 2, "d": "11", "b": [true, null] }"#,
            r#"{ "a": 2, "d": "11", "b": [true,null] }"#,
            r#"{ "d": "11", "a": 2, "b": [true, null] }"#,
        ] {
            assert_eq!(judged(mine, set, &["/d"]), Ok(false), "{mine}");
        }
        assert_eq!(
            same_outside(b"[1, 2]", b"[1, 3]", Some(("member-set", "/1")), &[]),
            Ok(true)
        );
        // The same bytes left, a space on the other side of a value.
        assert_eq!(
            same_outside(b"[ 1,2]", b"[1 ,2]", None, &["/0", "/1"]),
            Ok(false)
        );
    }

    #[test]
    fn what_cannot_be_compared_is_an_error() {
        for (mine, theirs, op, at, error) in [
            (
                "[1]",
                "[1]",
                "member-set",
                "/1",
                "the bytes hold nothing at `/1`",
            ),
            (
                "[1]",
                "[]",
                "item-added",
                "/1",
                "the bytes hold nothing at `/1`",
            ),
            (
                "[1]",
                "[]",
                "item-added",
                "/x/0",
                "the bytes hold nothing at `/x`",
            ),
            (
                "[1]",
                "[]",
                "item-added",
                "",
                "`` names no member and no item",
            ),
            (
                "[1]",
                "[1]",
                "option-set",
                "/0",
                "`option-set` is no change of one clear file",
            ),
            ("[1", "[1]", "member-set", "/0", "no `,` at byte 2"),
            ("[1]", "[1,]", "member-set", "/0", "no value at byte 3"),
            (
                "[1]",
                r#"["1]"#,
                "member-set",
                "/0",
                "the string at byte 1 does not end",
            ),
            ("[1]", r#"{"a" 1}"#, "member-set", "/0", "no `:` at byte 5"),
            ("", "[1]", "member-set", "/0", "no value at byte 0"),
        ] {
            assert_eq!(
                same(mine, theirs, op, at),
                Err(error.to_string()),
                "{mine} {theirs}"
            );
        }
        assert!(same_outside(b"[[1]]", b"[[2]]", Some(("member-set", "/0")), &["/0/0"]).is_err());
    }
}
