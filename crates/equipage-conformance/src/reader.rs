//! The lint's JSON reader (decision record 0007, section 2, rule 8): the
//! one module of the crate that calls `serde_json`.
//!
//! It reads a clear file the repository authors, by its path and a role of
//! the closed list [`Role`], and refuses what a clear file never holds: a
//! byte-order mark, bytes that are not UTF-8, bytes after the value, a
//! member name written twice in one object, and a number written with a
//! fraction or an exponent. Each of those is a `bytes` vector's business: a
//! clear twin plus one declared byte operation, never a committed clear
//! file. No function of this module takes the bytes of an assembled
//! container ([`crate::assembled::AssembledBytes`]); the source rule of
//! `conformance:check` holds that, and review holds that no assembled bytes
//! reach it by another road (section 2, rule 9).

use std::fmt;
use std::path::Path;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

use crate::value::Json;

/// The closed list of clear-file roles of section 2, rule 8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// A vector, and a scalar table, which holds vectors of one grammar.
    Vector,
    /// A registry or a table of the format: `bindings.json`,
    /// `reductions.json`, `build.json`, `index.json`.
    Registry,
    Recipe,
    Triple,
    HeaderLiteral,
    Payload,
    Schema,
    FormatFixture,
    HostTable,
}

impl Role {
    pub fn word(self) -> &'static str {
        match self {
            Role::Vector => "vector",
            Role::Registry => "registry",
            Role::Recipe => "recipe",
            Role::Triple => "triple",
            Role::HeaderLiteral => "header literal",
            Role::Payload => "payload",
            Role::Schema => "schema",
            Role::FormatFixture => "format fixture",
            Role::HostTable => "host table",
        }
    }
}

/// Reads the clear file at `path` in `role`. The error names the role and
/// says what was refused, with its line when the reader knows it.
pub fn read_file(path: &Path, role: Role) -> Result<Json, String> {
    let bytes = std::fs::read(path)
        .map_err(|error| format!("cannot read it as a {}: {error}", role.word()))?;
    parse_bytes(&bytes, role)
}

/// Reads the bytes of a clear file in `role`.
pub fn parse_bytes(bytes: &[u8], role: Role) -> Result<Json, String> {
    let refuse = |what: String| format!("refused as a {}: {what}", role.word());
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(refuse("it starts with a byte-order mark".to_string()));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|error| refuse(format!("it is not UTF-8 (at byte {})", error.valid_up_to())))?;
    if let Some((line, number)) = number_with_fraction_or_exponent(text) {
        return Err(refuse(format!(
            "line {line}: the number `{number}` has a fraction or an exponent"
        )));
    }
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let parsed =
        Parsed::deserialize(&mut deserializer).map_err(|error| refuse(error.to_string()))?;
    deserializer
        .end()
        .map_err(|error| refuse(error.to_string()))?;
    Ok(parsed.0)
}

/// Reads the bytes of a clear payload into a wire type of the contract
/// crate. The bytes are read as a clear payload first, so that a member
/// written twice or a number with a fraction is refused as it is anywhere
/// else; the type then reads them as a host's `serde_json` would.
pub fn read_wire<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    parse_bytes(bytes, Role::Payload)?;
    serde_json::from_slice(bytes).map_err(|error| error.to_string())
}

/// Writes a wire type as the clear value it stands for, members in the
/// order the type writes them.
pub fn write_wire<T: serde::Serialize>(value: &T) -> Result<Json, String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    parse_bytes(&bytes, Role::Payload)
}

/// The exact bytes of the value of the member `name` of the object a
/// document is: the span a host extracts and stores, never a value read
/// and written again. The applied record an `org apply` document of the
/// command surface carries is the record's bytes as the core wrote them,
/// compact UTF-8 with no escaping beyond JSON's own (record 0002, rule
/// 5.7): reading it into a value and writing it back would reorder its
/// members and change its escapes. The document is read as a clear
/// payload first, so that it is one JSON value with each name once.
pub fn raw_member(document: &[u8], name: &str) -> Result<Vec<u8>, String> {
    parse_bytes(document, Role::Payload)?;
    let text = std::str::from_utf8(document).map_err(|error| error.to_string())?;
    let bytes = text.as_bytes();
    let skip_space = |mut at: usize| {
        while at < bytes.len() && matches!(bytes[at], b' ' | b'\t' | b'\n' | b'\r') {
            at += 1;
        }
        at
    };
    // The end of the value that starts at `at`: past a string, or past the
    // bracket that closes the one it opens, or at the next delimiter.
    let value_end = |start: usize| {
        let mut depth = 0usize;
        let mut in_string = false;
        let mut escaped = false;
        let mut at = start;
        while at < bytes.len() {
            let byte = bytes[at];
            if in_string {
                match (escaped, byte) {
                    (true, _) => escaped = false,
                    (false, b'\\') => escaped = true,
                    (false, b'"') => {
                        in_string = false;
                        if depth == 0 {
                            return at + 1;
                        }
                    }
                    _ => {}
                }
            } else {
                match byte {
                    b'"' => in_string = true,
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' if depth > 0 => {
                        depth -= 1;
                        if depth == 0 {
                            return at + 1;
                        }
                    }
                    b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r' if depth == 0 => return at,
                    _ => {}
                }
            }
            at += 1;
        }
        at
    };
    let mut at = skip_space(0);
    if bytes.get(at) != Some(&b'{') {
        return Err("the document is no object".to_string());
    }
    at = skip_space(at + 1);
    while bytes.get(at) == Some(&b'"') {
        let key_end = value_end(at);
        let key: String = serde_json::from_str(&text[at..key_end])
            .map_err(|error| format!("a member name: {error}"))?;
        at = skip_space(key_end);
        if bytes.get(at) != Some(&b':') {
            return Err(format!("no `:` after the member name `{key}`"));
        }
        let start = skip_space(at + 1);
        let end = value_end(start);
        if key == name {
            return Ok(bytes[start..end].to_vec());
        }
        at = skip_space(end);
        if bytes.get(at) == Some(&b',') {
            at = skip_space(at + 1);
        }
    }
    Err(format!("the document has no member `{name}`"))
}

/// The first number outside a string that holds `.`, `e` or `E`, with its
/// line. Anything else the grammar refuses is left to `serde_json`.
fn number_with_fraction_or_exponent(text: &str) -> Option<(usize, String)> {
    let mut line = 1;
    let mut in_string = false;
    let mut escaped = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            line += 1;
        }
        if in_string {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_string = false,
                _ => {}
            }
            continue;
        }
        if c == '"' {
            in_string = true;
        } else if c == '-' || c.is_ascii_digit() {
            let mut number = String::from(c);
            while let Some(&next) = chars.peek() {
                if next.is_ascii_digit() || matches!(next, '.' | 'e' | 'E' | '+' | '-') {
                    number.push(next);
                    chars.next();
                } else {
                    break;
                }
            }
            if number.contains(['.', 'e', 'E']) {
                return Some((line, number));
            }
        }
    }
    None
}

/// A value read with duplicate names refused.
struct Parsed(Json);

impl<'de> Deserialize<'de> for Parsed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ValueVisitor).map(Parsed)
    }
}

struct ValueVisitor;

impl<'de> Visitor<'de> for ValueVisitor {
    type Value = Json;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Json, E> {
        Ok(Json::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Json, E> {
        Ok(Json::Integer(value))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Json, E> {
        i64::try_from(value)
            .map(Json::Integer)
            .map_err(|_| E::custom(format!("the integer {value} is out of range")))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Json, E> {
        Err(E::custom(format!(
            "the number {value} is not an integer of the signed 64-bit range"
        )))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Json, E> {
        Ok(Json::String(value.to_string()))
    }

    fn visit_string<E: de::Error>(self, value: String) -> Result<Json, E> {
        Ok(Json::String(value))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Json, A::Error> {
        let mut items = Vec::new();
        while let Some(Parsed(item)) = seq.next_element()? {
            items.push(item);
        }
        Ok(Json::Array(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Json, A::Error> {
        let mut members: Vec<(String, Json)> = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if members.iter().any(|(seen, _)| *seen == key) {
                return Err(de::Error::custom(format!(
                    "the member `{key}` is written twice in one object"
                )));
            }
            let Parsed(value) = map.next_value()?;
            members.push((key, value));
        }
        Ok(Json::Object(members))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The refusal of the contract crate through `serde_json`, which only
    // this module of the crate calls: the detail of `state_io` read and
    // written as the wire carries it.
    #[test]
    fn a_refusal_of_state_io_reads_and_writes_its_detail_as_json() {
        use equipage_contract::detail::{Detail, PublicationStep};
        use equipage_contract::refusal::Refusal;
        let text = r#"{"code":"state_io","document":null,"signer":null,"detail":{"step":8,"uncertain":true}}"#;
        let refusal: Refusal = serde_json::from_str(text).expect("a refusal");
        assert_eq!(
            refusal.detail,
            Some(Detail::Publication {
                step: PublicationStep::new(8).expect("step 8"),
                uncertain: true
            })
        );
        assert_eq!(serde_json::to_string(&refusal).expect("JSON"), text);
        for detail in [
            r#"{"step":8.0,"uncertain":true}"#,
            r#"{"step":-6,"uncertain":true}"#,
            r#"{"step":"6","uncertain":true}"#,
            r#"{"step":6,"uncertain":1}"#,
        ] {
            let text =
                format!(r#"{{"code":"state_io","document":null,"signer":null,"detail":{detail}}}"#);
            let result = serde_json::from_str::<Refusal>(&text);
            assert!(result.is_err(), "{detail}: {result:?}");
        }
    }

    // The detail of `consent_required` read and written as the wire carries
    // it: the entry, closed, and nothing else.
    #[test]
    fn a_refusal_of_consent_required_reads_and_writes_its_entry_as_json() {
        use equipage_contract::detail::Detail;
        use equipage_contract::refusal::Refusal;
        let entry = r#"{"root":"c716527a99265a149a1882ade6190e3437cb7986e84b8cfbc8dfef3a39c4596ff55ff35caae7cc1e2a312619f5ebc003","organisation":{"id":"example-org","name":"Example Organisation"},"resource":"llm-main","destination":"https://llm.example.org/gateway","network":"public","notice":null}"#;
        let text = format!(
            r#"{{"code":"consent_required","document":null,"signer":null,"detail":{entry}}}"#
        );
        let refusal: Refusal = serde_json::from_str(&text).expect("a refusal");
        assert!(
            matches!(&refusal.detail, Some(Detail::Consent(found)) if found.resource == "llm-main")
        );
        assert_eq!(serde_json::to_string(&refusal).expect("JSON"), text);
        for detail in [
            entry.replace(r#","notice":null"#, ""),
            entry.replace(
                r#""notice":null"#,
                r#""notice":null,"schema":"equipage.consent/1""#,
            ),
            entry.replace(r#""network":"public""#, r#""network":"Public""#),
            "null".to_string(),
            r#""llm-main""#.to_string(),
        ] {
            let text = format!(
                r#"{{"code":"consent_required","document":null,"signer":null,"detail":{detail}}}"#
            );
            let result = serde_json::from_str::<Refusal>(&text);
            assert!(result.is_err(), "{detail}: {result:?}");
        }
    }

    fn read(text: &[u8]) -> Result<Json, String> {
        parse_bytes(text, Role::Vector)
    }

    #[test]
    fn a_clear_file_is_read_with_its_members_in_order() {
        let value =
            read(b"{\"b\": [1, -2, true, null], \"a\": \"\\u00e9\\\"1.5e3\"}\n").expect("clear");
        assert_eq!(
            value,
            Json::Object(vec![
                (
                    "b".to_string(),
                    Json::Array(vec![
                        Json::Integer(1),
                        Json::Integer(-2),
                        Json::Bool(true),
                        Json::Null
                    ])
                ),
                ("a".to_string(), Json::String("\u{e9}\"1.5e3".to_string())),
            ])
        );
    }

    #[test]
    fn a_name_written_twice_is_refused() {
        let result = read(b"{\"a\": {\"x\": 1, \"x\": 2}}");
        assert!(result.is_err(), "a name written twice is read: {result:?}");
        let error = result.unwrap_err();
        assert!(error.contains("the member `x` is written twice"), "{error}");
        assert!(error.starts_with("refused as a vector: "), "{error}");
    }

    #[test]
    fn what_a_clear_file_never_holds_is_refused() {
        for (bytes, said) in [
            (&b"\xEF\xBB\xBF{}"[..], "byte-order mark"),
            (&b"{\"a\": \"\xFF\"}"[..], "not UTF-8"),
            (&b"{} {}"[..], "trailing"),
            (&b"{\"a\": 1.0}"[..], "`1.0` has a fraction or an exponent"),
            (&b"{\"a\": 1e3}"[..], "`1e3` has a fraction or an exponent"),
            (
                &b"{\"a\": -2E+1}"[..],
                "`-2E+1` has a fraction or an exponent",
            ),
            (&b"{\"a\": 18446744073709551615}"[..], "out of range"),
            (&b"{\"a\": 01}"[..], "line 1"),
            (&b""[..], "EOF"),
        ] {
            let result = read(bytes);
            assert!(result.is_err(), "{said}: read as {result:?}");
            let error = result.unwrap_err();
            assert!(error.contains(said), "{said}: {error}");
        }
    }

    #[test]
    fn the_role_is_named_in_every_refusal() {
        let error = parse_bytes(b"{,}", Role::HostTable).expect_err("malformed");
        assert!(error.starts_with("refused as a host table: "), "{error}");
    }
}
