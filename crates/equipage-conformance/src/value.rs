//! A JSON value as the lint reads it: members kept in their order, numbers
//! kept as integers (the reader refuses a fraction and an exponent).

use std::fmt::Write as _;

/// One JSON value of a clear file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Integer(i64),
    String(String),
    Array(Vec<Json>),
    /// Members in their order; the reader refuses a name written twice.
    Object(Vec<(String, Json)>),
}

impl Json {
    /// The member `name` of an object, or `None` when the value is not an
    /// object or lacks it.
    pub fn get(&self, name: &str) -> Option<&Json> {
        match self {
            Json::Object(members) => members
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Object(members) => Some(members),
            _ => None,
        }
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            Json::Integer(number) => Some(*number),
            _ => None,
        }
    }

    /// The JSON Schema type name of the value.
    pub fn type_name(&self) -> &'static str {
        match self {
            Json::Null => "null",
            Json::Bool(_) => "boolean",
            Json::Integer(_) => "integer",
            Json::String(_) => "string",
            Json::Array(_) => "array",
            Json::Object(_) => "object",
        }
    }

    /// The value at a JSON pointer (RFC 6901), `""` being the value itself.
    pub fn pointer(&self, pointer: &str) -> Option<&Json> {
        if pointer.is_empty() {
            return Some(self);
        }
        let rest = pointer.strip_prefix('/')?;
        let mut current = self;
        for raw in rest.split('/') {
            let token = unescape_token(raw)?;
            current = match current {
                Json::Object(_) => current.get(&token)?,
                Json::Array(items) => {
                    if token.is_empty()
                        || (token.len() > 1 && token.starts_with('0'))
                        || !token.bytes().all(|byte| byte.is_ascii_digit())
                    {
                        return None;
                    }
                    items.get(token.parse::<usize>().ok()?)?
                }
                _ => return None,
            };
        }
        Some(current)
    }

    /// Equality as JSON Schema's `const`, `enum` and `uniqueItems` read it:
    /// objects compare as sets of members.
    pub fn same(&self, other: &Json) -> bool {
        match (self, other) {
            (Json::Object(left), Json::Object(right)) => {
                left.len() == right.len()
                    && left.iter().all(|(key, value)| {
                        right
                            .iter()
                            .find(|(other_key, _)| other_key == key)
                            .is_some_and(|(_, other_value)| value.same(other_value))
                    })
            }
            (Json::Array(left), Json::Array(right)) => {
                left.len() == right.len() && left.iter().zip(right).all(|(l, r)| l.same(r))
            }
            _ => self == other,
        }
    }
}

/// One reference token of a JSON pointer, `~1` and `~0` decoded. A `~`
/// followed by anything else is no token.
fn unescape_token(raw: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '~' {
            match chars.next() {
                Some('0') => out.push('~'),
                Some('1') => out.push('/'),
                _ => return None,
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// A JSON pointer with one more reference token, `~` and `/` escaped.
pub fn child(pointer: &str, token: &str) -> String {
    let mut out = String::from(pointer);
    out.push('/');
    for c in token.chars() {
        match c {
            '~' => out.push_str("~0"),
            '/' => out.push_str("~1"),
            other => out.push(other),
        }
    }
    out
}

/// A JSON pointer with one more array index.
pub fn index(pointer: &str, at: usize) -> String {
    let mut out = String::from(pointer);
    let _ = write!(out, "/{at}");
    out
}

/// Whether the array of `longer` that holds the item at `at` is the array
/// of `shorter` at the same parent with that one item inserted, the rest
/// equal and in order.
pub fn items_differ_by_one(longer: &Json, shorter: &Json, at: &str) -> bool {
    let Some((parent, last)) = at.rsplit_once('/') else {
        return false;
    };
    let Ok(position) = last.parse::<usize>() else {
        return false;
    };
    let (Some(Json::Array(long)), Some(Json::Array(short))) =
        (longer.pointer(parent), shorter.pointer(parent))
    else {
        return false;
    };
    long.len() == short.len() + 1
        && position < long.len()
        && long
            .iter()
            .enumerate()
            .filter(|(at, _)| *at != position)
            .map(|(_, item)| item)
            .zip(short)
            .all(|(l, r)| l.same(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(members: &[(&str, Json)]) -> Json {
        Json::Object(
            members
                .iter()
                .map(|(key, value)| (key.to_string(), value.clone()))
                .collect(),
        )
    }

    #[test]
    fn a_pointer_finds_members_and_items_and_refuses_the_rest() {
        let value = object(&[
            ("a/b", Json::Integer(1)),
            ("c~", Json::Array(vec![Json::Null, Json::Bool(true)])),
        ]);
        assert_eq!(value.pointer(""), Some(&value));
        assert_eq!(value.pointer("/a~1b"), Some(&Json::Integer(1)));
        assert_eq!(value.pointer("/c~0/1"), Some(&Json::Bool(true)));
        for missing in ["a", "/x", "/c~0/2", "/c~0/01", "/c~0/-", "/a~2b", "/a~1b/0"] {
            assert_eq!(value.pointer(missing), None, "{missing}");
        }
        assert_eq!(child(&child("", "a/b"), "c~"), "/a~1b/c~0");
        assert_eq!(index("/x", 3), "/x/3");
    }

    #[test]
    fn objects_are_the_same_whatever_the_order_of_their_members() {
        let one = object(&[("a", Json::Integer(1)), ("b", Json::Null)]);
        let two = object(&[("b", Json::Null), ("a", Json::Integer(1))]);
        assert!(one.same(&two));
        assert!(!one.same(&object(&[("a", Json::Integer(1))])));
        assert!(!Json::Array(vec![one.clone()]).same(&Json::Array(vec![])));
    }
}
