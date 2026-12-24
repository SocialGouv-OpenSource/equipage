//! The wire form of a refusal (record 0002, rule 7.5; record 0007, section
//! 3, rule 2, row `expect`): its code, the kind of the document, the
//! signer's identifier when one is concerned, and its detail. A plain
//! record, every member public: it carries no guarantee once built by
//! hand. Deserialising it ties the detail to the code: the detail is read
//! in the vocabulary the code's entry names, a code that names none takes
//! `null` alone, and an unknown member, a member written twice or a
//! missing one fails.

use alloc::string::String;
use core::fmt;

use serde::de::{self, Deserialize, Deserializer, MapAccess, Visitor};
use serde::{Serialize, Serializer};

use crate::code::ErrorCode;
use crate::detail::Detail;
use crate::vocab::DocumentKind;

/// One refusal, as a host receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub code: ErrorCode,
    pub document: Option<DocumentKind>,
    pub signer: Option<String>,
    pub detail: Option<Detail>,
}

/// The members of a refusal, in the order it is written.
const MEMBERS: [&str; 4] = ["code", "document", "signer", "detail"];

impl Refusal {
    /// Whether the detail belongs to the vocabulary the code names: none
    /// for a code that names none.
    pub fn detail_fits(&self) -> bool {
        match (self.code.entry().detail, self.detail) {
            (None, None) => true,
            (Some(vocabulary), Some(detail)) => detail.vocabulary() == vocabulary,
            _ => false,
        }
    }
}

impl Serialize for Refusal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("Refusal", MEMBERS.len())?;
        state.serialize_field("code", &self.code)?;
        state.serialize_field("document", &self.document)?;
        state.serialize_field("signer", &self.signer)?;
        state.serialize_field("detail", &self.detail)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for Refusal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_struct("Refusal", &MEMBERS, RefusalVisitor)
    }
}

struct RefusalVisitor;

impl<'de> Visitor<'de> for RefusalVisitor {
    type Value = Refusal;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a refusal: code, document, signer and detail")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Refusal, A::Error> {
        let mut code: Option<ErrorCode> = None;
        let mut document: Option<Option<DocumentKind>> = None;
        let mut signer: Option<Option<String>> = None;
        let mut detail: Option<Option<String>> = None;
        while let Some(name) = map.next_key::<String>()? {
            let seen = match name.as_str() {
                "code" => code.replace(map.next_value()?).is_some(),
                "document" => document.replace(map.next_value()?).is_some(),
                "signer" => signer.replace(map.next_value()?).is_some(),
                "detail" => detail.replace(map.next_value()?).is_some(),
                _ => return Err(de::Error::unknown_field(&name, &MEMBERS)),
            };
            if seen {
                return Err(de::Error::custom(format_args!(
                    "the member `{name}` is written twice"
                )));
            }
        }
        let code = code.ok_or_else(|| de::Error::missing_field("code"))?;
        let document = document.ok_or_else(|| de::Error::missing_field("document"))?;
        let signer = signer.ok_or_else(|| de::Error::missing_field("signer"))?;
        let word = detail.ok_or_else(|| de::Error::missing_field("detail"))?;
        let detail = match (code.entry().detail, word) {
            (None, None) => None,
            (None, Some(word)) => {
                return Err(de::Error::custom(format_args!(
                    "the code `{}` carries no detail, and the refusal holds `{word}`",
                    code.as_str()
                )));
            }
            (Some(vocabulary), None) => {
                return Err(de::Error::custom(format_args!(
                    "the code `{}` carries a detail of `{}`, and the refusal holds none",
                    code.as_str(),
                    vocabulary.entry().name
                )));
            }
            (Some(vocabulary), Some(word)) => match Detail::parse(vocabulary, &word) {
                Some(detail) => Some(detail),
                None => {
                    return Err(de::Error::custom(format_args!(
                        "`{word}` is no word of `{}`, the detail of the code `{}`",
                        vocabulary.entry().name,
                        code.as_str()
                    )));
                }
            },
        };
        Ok(Refusal {
            code,
            document,
            signer,
            detail,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vocab::ConflictReason;
    use alloc::vec::Vec;
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, MapDeserializer};

    /// A JSON value as far as a refusal needs one: a string or `null`.
    #[derive(Clone, Copy)]
    enum Member {
        Text(&'static str),
        Null,
    }

    impl<'de> IntoDeserializer<'de, Error> for Member {
        type Deserializer = Member;
        fn into_deserializer(self) -> Member {
            self
        }
    }

    impl<'de> Deserializer<'de> for Member {
        type Error = Error;

        fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            match self {
                Member::Text(text) => visitor.visit_borrowed_str(text),
                Member::Null => visitor.visit_unit(),
            }
        }

        fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            match self {
                Member::Text(_) => visitor.visit_some(self),
                Member::Null => visitor.visit_none(),
            }
        }

        fn deserialize_enum<V: Visitor<'de>>(
            self,
            _name: &'static str,
            _variants: &'static [&'static str],
            visitor: V,
        ) -> Result<V::Value, Error> {
            match self {
                Member::Text(text) => visitor.visit_enum(text.into_deserializer()),
                Member::Null => visitor.visit_unit(),
            }
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf unit unit_struct newtype_struct seq tuple
            tuple_struct map struct identifier ignored_any
        }
    }

    fn read(members: &[(&'static str, Member)]) -> Result<Refusal, Error> {
        let members: Vec<(&'static str, Member)> = members.to_vec();
        Refusal::deserialize(MapDeserializer::new(members.into_iter()))
    }

    use Member::{Null, Text};

    #[test]
    fn a_refusal_whose_detail_is_a_word_of_its_code_reads() {
        let refusal = read(&[
            ("code", Text("state_conflict")),
            ("document", Null),
            ("signer", Null),
            ("detail", Text("behind")),
        ])
        .expect("a refusal");
        assert_eq!(refusal.code, ErrorCode::StateConflict);
        assert_eq!(
            refusal.detail,
            Some(Detail::ConflictReason(ConflictReason::Behind))
        );
        assert!(refusal.detail_fits());
        let plain = read(&[
            ("detail", Null),
            ("signer", Text("org-a-signer-2")),
            ("document", Null),
            ("code", Text("threshold_not_met")),
        ])
        .expect("members in any order");
        assert_eq!(plain.detail, None);
        assert!(plain.detail_fits());
    }

    #[test]
    fn a_detail_outside_the_vocabulary_of_its_code_fails() {
        for (code, detail) in [
            ("state_conflict", Text("other")),
            ("state_conflict", Null),
            ("header_member_forbidden", Text("behind")),
            ("expired", Text("behind")),
            ("profile_invalid", Text("rule-9")),
        ] {
            let result = read(&[
                ("code", Text(code)),
                ("document", Null),
                ("signer", Null),
                ("detail", detail),
            ]);
            assert!(result.is_err(), "{code}: {result:?}");
        }
    }

    #[test]
    fn an_unknown_code_or_member_and_a_missing_or_repeated_member_fail() {
        let complete = [
            ("code", Text("expired")),
            ("document", Null),
            ("signer", Null),
            ("detail", Null),
        ];
        assert!(read(&complete).is_ok());
        let mut unknown = complete;
        unknown[0] = ("code", Text("expired_soon"));
        assert!(read(&unknown).is_err());
        let mut extra = complete.to_vec();
        extra.push(("cause", Null));
        assert!(read(&extra).is_err());
        for missing in 0..complete.len() {
            let mut fewer = complete.to_vec();
            fewer.remove(missing);
            assert!(read(&fewer).is_err(), "{}", complete[missing].0);
        }
        let mut twice = complete.to_vec();
        twice.push(("signer", Null));
        assert!(read(&twice).is_err());
    }

    #[test]
    fn a_document_kind_fails_until_b2_names_one() {
        let result = read(&[
            ("code", Text("expired")),
            ("document", Text("delegation")),
            ("signer", Null),
            ("detail", Null),
        ]);
        assert!(result.is_err(), "{result:?}");
    }

    #[test]
    fn a_refusal_built_by_hand_says_whether_its_detail_fits() {
        let refusal = Refusal {
            code: ErrorCode::Expired,
            document: None,
            signer: None,
            detail: Some(Detail::ConflictReason(ConflictReason::Missing)),
        };
        assert!(!refusal.detail_fits());
    }
}
