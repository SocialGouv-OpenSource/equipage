//! The type that holds the bytes of an assembled container: a bundle, an
//! envelope, an encoded protected header, as a recipe assembles them
//! (decision record 0007, section 2). A tool of lot 1 compares such bytes
//! with pinned bytes, a digest and a length; it never opens them as JSON.
//! No function of [`crate::reader`] takes this type, which the source rule
//! of `conformance:check` holds.
//!
//! [`fill`] is the one way to build it: a template's skeleton, filled with
//! segments into a tree of [`Out`] nodes, written out with the
//! template's literals. The structural operations of a free-shape recipe
//! (section 2, rule 2) edit that tree before it is written, never the
//! bytes after.

/// The literals of a template's skeleton (`text` of a template).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub object_open: String,
    pub object_close: String,
    pub array_open: String,
    pub array_close: String,
    pub separator: String,
    pub name_open: String,
    pub name_close: String,
    pub string_open: String,
    pub string_close: String,
}

/// One node of a container about to be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    /// An object: its members in their order, each written as
    /// `name_open name name_close value`.
    Object(Text, Vec<(String, Out)>),
    /// The array of entries.
    Array(Text, Vec<Out>),
    /// A string value: a segment or a literal, between `string_open` and
    /// `string_close`.
    Str(Text, Vec<u8>),
    /// Bytes written as they stand: the value of a member added by a
    /// free-shape operation.
    Raw(Vec<u8>),
    /// Nodes written one after the other: a container with bytes appended.
    Seq(Vec<Out>),
}

impl Out {
    /// The node at `tokens`, a JSON pointer split into its tokens: an
    /// object's member by name, an array's entry by index.
    pub fn at_mut(&mut self, tokens: &[String]) -> Option<&mut Out> {
        let Some((first, rest)) = tokens.split_first() else {
            return Some(self);
        };
        match self {
            Out::Object(_, members) => members
                .iter_mut()
                .find(|(name, _)| name == first)
                .and_then(|(_, value)| value.at_mut(rest)),
            Out::Array(_, items) => entry_index(first)
                .and_then(|at| items.get_mut(at))
                .and_then(|value| value.at_mut(rest)),
            _ => None,
        }
    }

    /// Applies one structural operation at `tokens`; `Err` says why the
    /// place does not fit the operation.
    pub fn apply(&mut self, operation: &Operation, tokens: &[String]) -> Result<(), String> {
        match operation {
            Operation::Appended(text) => {
                let node = std::mem::replace(self, Out::Seq(Vec::new()));
                *self = Out::Seq(vec![node, Out::Raw(text.clone())]);
                Ok(())
            }
            Operation::Replaced(value) => match self.at_mut(tokens) {
                Some(node @ Out::Str(..)) => {
                    *node = Out::Raw(value.clone());
                    Ok(())
                }
                _ => Err("names no literal of the container".to_string()),
            },
            Operation::Valued(value) => match self.at_mut(tokens) {
                Some(node @ (Out::Str(..) | Out::Object(..) | Out::Array(..)))
                    if !tokens.is_empty() =>
                {
                    *node = Out::Raw(value.clone());
                    Ok(())
                }
                _ => Err("names no member and no entry of the container".to_string()),
            },
            Operation::Added { name, value } => match self.at_mut(tokens) {
                Some(Out::Object(_, members)) => {
                    // A member the object holds already, written again, is a member
                    // repeated, not a member added.
                    if members.iter().any(|(held, _)| held == name) {
                        return Err(format!(
                            "adds `{name}`, which the object holds already: that is a member repeated"
                        ));
                    }
                    members.push((name.clone(), Out::Raw(value.clone())));
                    Ok(())
                }
                _ => Err("names no object of the container".to_string()),
            },
            Operation::Removed | Operation::Repeated => {
                let Some((last, parent)) = tokens.split_last() else {
                    return Err("names the container itself, not one of its members".to_string());
                };
                let repeat = matches!(operation, Operation::Repeated);
                match self.at_mut(parent) {
                    Some(Out::Object(_, members)) => {
                        let Some(at) = members.iter().position(|(name, _)| name == last) else {
                            return Err("names no member of the container".to_string());
                        };
                        if repeat {
                            let copy = members[at].clone();
                            members.insert(at + 1, copy);
                        } else {
                            members.remove(at);
                        }
                        Ok(())
                    }
                    Some(Out::Array(_, items)) => {
                        let Some(at) = entry_index(last).filter(|at| *at < items.len()) else {
                            return Err("names no entry of the array".to_string());
                        };
                        if repeat {
                            let copy = items[at].clone();
                            items.insert(at + 1, copy);
                        } else {
                            items.remove(at);
                        }
                        Ok(())
                    }
                    _ => Err("names no member of the container".to_string()),
                }
            }
        }
    }

    fn write(&self, bytes: &mut Vec<u8>) {
        match self {
            Out::Object(text, members) => {
                bytes.extend_from_slice(text.object_open.as_bytes());
                for (position, (name, value)) in members.iter().enumerate() {
                    if position > 0 {
                        bytes.extend_from_slice(text.separator.as_bytes());
                    }
                    bytes.extend_from_slice(text.name_open.as_bytes());
                    bytes.extend_from_slice(name.as_bytes());
                    bytes.extend_from_slice(text.name_close.as_bytes());
                    value.write(bytes);
                }
                bytes.extend_from_slice(text.object_close.as_bytes());
            }
            Out::Array(text, items) => {
                bytes.extend_from_slice(text.array_open.as_bytes());
                for (position, item) in items.iter().enumerate() {
                    if position > 0 {
                        bytes.extend_from_slice(text.separator.as_bytes());
                    }
                    item.write(bytes);
                }
                bytes.extend_from_slice(text.array_close.as_bytes());
            }
            Out::Str(text, value) => {
                bytes.extend_from_slice(text.string_open.as_bytes());
                bytes.extend_from_slice(value);
                bytes.extend_from_slice(text.string_close.as_bytes());
            }
            Out::Raw(value) => bytes.extend_from_slice(value),
            Out::Seq(nodes) => nodes.iter().for_each(|node| node.write(bytes)),
        }
    }
}

/// An array index token of a JSON pointer: digits, no leading zero.
pub(crate) fn entry_index(token: &str) -> Option<usize> {
    if token.is_empty()
        || (token.len() > 1 && token.starts_with('0'))
        || !token.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    token.parse().ok()
}

/// The structural operations of a free-shape recipe (section 2, rule 2),
/// but `slot-form`, which changes no structure: it only lets one slot hold
/// a segment of another form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Added {
        name: String,
        value: Vec<u8>,
    },
    Removed,
    Repeated,
    Appended(Vec<u8>),
    /// A literal of the skeleton replaced, in place, by the JSON text.
    Replaced(Vec<u8>),
    /// The value of a slot, of an entry, of a nested container or of the array
    /// of entries replaced, in place, by the JSON text.
    Valued(Vec<u8>),
}

/// The bytes of one assembled container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssembledBytes {
    bytes: Vec<u8>,
}

impl AssembledBytes {
    /// The bytes, to hash, measure and compare.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Writes a filled skeleton out.
pub fn fill(out: &Out) -> AssembledBytes {
    let mut bytes = Vec::new();
    out.write(&mut bytes);
    AssembledBytes { bytes }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text() -> Text {
        Text {
            object_open: "{".into(),
            object_close: "}".into(),
            array_open: "[".into(),
            array_close: "]".into(),
            separator: ",".into(),
            name_open: "\"".into(),
            name_close: "\":".into(),
            string_open: "\"".into(),
            string_close: "\"".into(),
        }
    }

    fn envelope() -> Out {
        let entry = |p: &str, s: &str| {
            Out::Object(
                text(),
                vec![
                    ("protected".into(), Out::Str(text(), p.as_bytes().to_vec())),
                    ("signature".into(), Out::Str(text(), s.as_bytes().to_vec())),
                ],
            )
        };
        Out::Object(
            text(),
            vec![
                ("payload".into(), Out::Str(text(), b"cA".to_vec())),
                (
                    "signatures".into(),
                    Out::Array(text(), vec![entry("p1", "s1"), entry("p2", "s2")]),
                ),
            ],
        )
    }

    fn tokens(pointer: &str) -> Vec<String> {
        pointer.split('/').skip(1).map(str::to_string).collect()
    }

    #[test]
    fn a_filled_skeleton_is_written_with_its_literals() {
        assert_eq!(
            fill(&envelope()).as_bytes(),
            br#"{"payload":"cA","signatures":[{"protected":"p1","signature":"s1"},{"protected":"p2","signature":"s2"}]}"#
        );
    }

    #[test]
    fn each_operation_edits_the_tree_at_its_place() {
        let cases: [(Operation, &str, &[u8]); 11] = [
            (
                Operation::Added { name: "header".into(), value: b"{}".to_vec() },
                "/signatures/0",
                br#"{"payload":"cA","signatures":[{"protected":"p1","signature":"s1","header":{}},{"protected":"p2","signature":"s2"}]}"#,
            ),
            (
                Operation::Removed,
                "/payload",
                br#"{"signatures":[{"protected":"p1","signature":"s1"},{"protected":"p2","signature":"s2"}]}"#,
            ),
            (
                Operation::Removed,
                "/signatures/1",
                br#"{"payload":"cA","signatures":[{"protected":"p1","signature":"s1"}]}"#,
            ),
            (
                Operation::Repeated,
                "/payload",
                br#"{"payload":"cA","payload":"cA","signatures":[{"protected":"p1","signature":"s1"},{"protected":"p2","signature":"s2"}]}"#,
            ),
            (
                Operation::Repeated,
                "/signatures/0/signature",
                br#"{"payload":"cA","signatures":[{"protected":"p1","signature":"s1","signature":"s1"},{"protected":"p2","signature":"s2"}]}"#,
            ),
            (
                Operation::Repeated,
                "/signatures/1",
                br#"{"payload":"cA","signatures":[{"protected":"p1","signature":"s1"},{"protected":"p2","signature":"s2"},{"protected":"p2","signature":"s2"}]}"#,
            ),
            (
                Operation::Replaced(b"\"other\"".to_vec()),
                "/payload",
                br#"{"payload":"other","signatures":[{"protected":"p1","signature":"s1"},{"protected":"p2","signature":"s2"}]}"#,
            ),
            (
                Operation::Valued(b"1".to_vec()),
                "/payload",
                br#"{"payload":1,"signatures":[{"protected":"p1","signature":"s1"},{"protected":"p2","signature":"s2"}]}"#,
            ),
            (
                Operation::Valued(b"[]".to_vec()),
                "/signatures",
                br#"{"payload":"cA","signatures":[]}"#,
            ),
            (
                Operation::Valued(b"null".to_vec()),
                "/signatures/1",
                br#"{"payload":"cA","signatures":[{"protected":"p1","signature":"s1"},null]}"#,
            ),
            (
                Operation::Appended(b" x".to_vec()),
                "",
                br#"{"payload":"cA","signatures":[{"protected":"p1","signature":"s1"},{"protected":"p2","signature":"s2"}]} x"#,
            ),
        ];
        for (operation, at, expected) in cases {
            let mut out = envelope();
            out.apply(&operation, &tokens(at)).unwrap();
            assert_eq!(fill(&out).as_bytes(), expected, "{operation:?} at {at}");
        }
    }

    #[test]
    fn an_operation_at_no_place_of_its_kind_is_refused() {
        let cases: [(Operation, &str); 9] = [
            (
                Operation::Added {
                    name: "x".into(),
                    value: b"1".to_vec(),
                },
                "/payload",
            ),
            (Operation::Removed, ""),
            (Operation::Removed, "/absent"),
            (Operation::Repeated, "/signatures/2"),
            (
                Operation::Added {
                    name: "payload".into(),
                    value: b"1".to_vec(),
                },
                "",
            ),
            (Operation::Replaced(b"1".to_vec()), "/signatures"),
            (Operation::Replaced(b"1".to_vec()), "/absent"),
            (Operation::Valued(b"1".to_vec()), ""),
            (Operation::Valued(b"1".to_vec()), "/absent"),
        ];
        for (operation, at) in cases {
            assert!(
                envelope().apply(&operation, &tokens(at)).is_err(),
                "{operation:?} at {at}"
            );
        }
    }
}
