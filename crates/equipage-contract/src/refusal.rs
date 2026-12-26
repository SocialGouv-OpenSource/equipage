//! The wire form of a refusal (record 0002, rule 7.5; record 0007, section
//! 3, rule 2, row `expect`): its code, the kind of the document, the
//! signer's identifier when one is concerned, and its detail. A plain
//! record, every member public: it carries no guarantee once built by
//! hand. Deserialising it ties the detail to the code: the detail is read
//! in the shape the code's entry names (a word of its vocabulary, the
//! object of `state_io`, the consent entry of `consent_required`), a code
//! that names none takes `null` alone, and an unknown member, a member
//! written twice or a missing one fails.

use alloc::string::String;
use core::fmt;

use serde::de::{self, Deserialize, Deserializer, MapAccess, Visitor};
use serde::{Serialize, Serializer};

use crate::code::ErrorCode;
use crate::detail::{
    CONSENT_MEMBERS, Detail, DetailShape, PUBLICATION_MEMBERS, PUBLICATION_STEPS, PublicationStep,
};
use crate::vocab::{DocumentKind, Network};
use crate::wire::consent::{ConsentEntry, ConsentOrganisation, NoticeRef};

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
    /// Whether the detail has the shape the code names: none for a code
    /// that names none.
    pub fn detail_fits(&self) -> bool {
        match (self.code.entry().detail, &self.detail) {
            (None, None) => true,
            (Some(DetailShape::Publication), Some(Detail::Publication { step, uncertain })) => {
                step.uncertain() == *uncertain
            }
            (Some(shape), Some(detail)) => detail.shape() == shape,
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
        let mut members = RefusalMembers::new();
        while let Some(name) = map.next_key::<String>()? {
            if !members.read(&name, &mut map)? {
                return Err(de::Error::unknown_field(&name, &MEMBERS));
            }
        }
        members.finish()
    }
}

/// The four members of a refusal as a map gives them, read by every
/// document that carries a refusal: each at most once, each required, and
/// the detail in the shape its code names.
pub(crate) struct RefusalMembers {
    code: Option<ErrorCode>,
    document: Option<Option<DocumentKind>>,
    signer: Option<Option<String>>,
    detail: Option<Option<RawDetail>>,
}

impl RefusalMembers {
    /// No member read yet.
    pub(crate) const fn new() -> Self {
        RefusalMembers {
            code: None,
            document: None,
            signer: None,
            detail: None,
        }
    }

    /// Reads the value of the member `name` when it is one of the four,
    /// and says whether it was; a member written twice fails.
    pub(crate) fn read<'de, A: MapAccess<'de>>(
        &mut self,
        name: &str,
        map: &mut A,
    ) -> Result<bool, A::Error> {
        let seen = match name {
            "code" => self.code.replace(map.next_value()?).is_some(),
            "document" => self.document.replace(map.next_value()?).is_some(),
            "signer" => self.signer.replace(map.next_value()?).is_some(),
            "detail" => self.detail.replace(map.next_value()?).is_some(),
            _ => return Ok(false),
        };
        if seen {
            return Err(twice(name));
        }
        Ok(true)
    }

    /// The refusal the four members make: each present, the detail read in
    /// the shape of the code.
    pub(crate) fn finish<E: de::Error>(self) -> Result<Refusal, E> {
        let code = self.code.ok_or_else(|| E::missing_field("code"))?;
        let document = self.document.ok_or_else(|| E::missing_field("document"))?;
        let signer = self.signer.ok_or_else(|| E::missing_field("signer"))?;
        let raw = self.detail.ok_or_else(|| E::missing_field("detail"))?;
        let detail = detail_of(code, raw)?;
        Ok(Refusal {
            code,
            document,
            signer,
            detail,
        })
    }
}

/// The error of a member written twice.
pub(crate) fn twice<E: de::Error>(name: &str) -> E {
    E::custom(format_args!("the member `{name}` is written twice"))
}

/// The detail of a refusal of `code`, read in the shape the code's entry
/// names: a word of its vocabulary, the object of `state_io` with its step
/// and its flag in agreement, or a consent entry; `null` for a code that
/// names none. Every document that carries a refusal reads its detail
/// here.
fn detail_of<E: de::Error>(code: ErrorCode, raw: Option<RawDetail>) -> Result<Option<Detail>, E> {
    let detail = match (code.entry().detail, raw) {
        (None, None) => None,
        (None, Some(raw)) => {
            return Err(E::custom(format_args!(
                "the code `{}` carries no detail, and the refusal holds {raw}",
                code.as_str()
            )));
        }
        (Some(shape), None) => {
            return Err(E::custom(format_args!(
                "the code `{}` carries a detail of `{}`, and the refusal holds none",
                code.as_str(),
                shape.name()
            )));
        }
        (Some(DetailShape::Word(vocabulary)), Some(RawDetail::Word(word))) => {
            match Detail::parse(vocabulary, &word) {
                Some(detail) => Some(detail),
                None => {
                    return Err(E::custom(format_args!(
                        "`{word}` is no word of `{}`, the detail of the code `{}`",
                        vocabulary.entry().name,
                        code.as_str()
                    )));
                }
            }
        }
        (Some(DetailShape::Publication), Some(RawDetail::Publication { step, uncertain })) => {
            match PublicationStep::new(step) {
                Some(step) if step.uncertain() == uncertain => {
                    Some(Detail::Publication { step, uncertain })
                }
                Some(step) => {
                    return Err(E::custom(format_args!(
                        "`uncertain` is {uncertain} at step {}: a publication is uncertain \
                         at step 8 alone, the detail of the code `{}`",
                        step.number(),
                        code.as_str()
                    )));
                }
                None => {
                    return Err(E::custom(format_args!(
                        "`step` {step} is no step of a publication {PUBLICATION_STEPS:?}, \
                         the detail of the code `{}`",
                        code.as_str()
                    )));
                }
            }
        }
        (Some(DetailShape::Consent), Some(RawDetail::Consent(entry))) => {
            Some(Detail::Consent(*entry))
        }
        (Some(shape), Some(raw)) => {
            return Err(E::custom(format_args!(
                "the code `{}` carries a detail of `{}`, and the refusal holds {raw}",
                code.as_str(),
                shape.name()
            )));
        }
    };
    Ok(detail)
}

/// A detail as written, before it is read in the shape of its code: a
/// word, the object `{ step, uncertain }`, or a consent entry; an object
/// holds the members of one shape alone, each once and of its type, and
/// no other.
pub(crate) enum RawDetail {
    Word(String),
    Publication { step: u64, uncertain: bool },
    Consent(alloc::boxed::Box<ConsentEntry>),
}

impl fmt::Display for RawDetail {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RawDetail::Word(word) => write!(formatter, "`{word}`"),
            RawDetail::Publication { step, uncertain } => {
                write!(formatter, "{{ step: {step}, uncertain: {uncertain} }}")
            }
            RawDetail::Consent(entry) => {
                write!(formatter, "the consent entry of `{}`", entry.resource)
            }
        }
    }
}

impl<'de> Deserialize<'de> for RawDetail {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(RawDetailVisitor)
    }
}

struct RawDetailVisitor;

impl<'de> Visitor<'de> for RawDetailVisitor {
    type Value = RawDetail;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a detail: a word, the object { step, uncertain }, or a consent entry")
    }

    fn visit_str<E: de::Error>(self, word: &str) -> Result<RawDetail, E> {
        Ok(RawDetail::Word(String::from(word)))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawDetail, A::Error> {
        let mut step: Option<u64> = None;
        let mut uncertain: Option<bool> = None;
        let mut root: Option<String> = None;
        let mut organisation: Option<ConsentOrganisation> = None;
        let mut resource: Option<String> = None;
        let mut destination: Option<String> = None;
        let mut network: Option<Network> = None;
        let mut notice: Option<Option<NoticeRef>> = None;
        // The members of the two objects, as one closed list: a member of
        // neither is unknown.
        const ALL: [&str; 8] = [
            PUBLICATION_MEMBERS[0],
            PUBLICATION_MEMBERS[1],
            CONSENT_MEMBERS[0],
            CONSENT_MEMBERS[1],
            CONSENT_MEMBERS[2],
            CONSENT_MEMBERS[3],
            CONSENT_MEMBERS[4],
            CONSENT_MEMBERS[5],
        ];
        while let Some(name) = map.next_key::<String>()? {
            let seen = match name.as_str() {
                "step" => step.replace(map.next_value()?).is_some(),
                "uncertain" => uncertain.replace(map.next_value()?).is_some(),
                "root" => root.replace(map.next_value()?).is_some(),
                "organisation" => organisation.replace(map.next_value()?).is_some(),
                "resource" => resource.replace(map.next_value()?).is_some(),
                "destination" => destination.replace(map.next_value()?).is_some(),
                "network" => network.replace(map.next_value()?).is_some(),
                "notice" => notice.replace(map.next_value()?).is_some(),
                _ => return Err(de::Error::unknown_field(&name, &ALL)),
            };
            if seen {
                return Err(de::Error::custom(format_args!(
                    "the member `{name}` of the detail is written twice"
                )));
            }
        }
        let publication = step.is_some() || uncertain.is_some();
        let consent = root.is_some()
            || organisation.is_some()
            || resource.is_some()
            || destination.is_some()
            || network.is_some()
            || notice.is_some();
        if publication && consent {
            return Err(de::Error::custom(
                "a detail holds the members of the object of `state_io` and of a consent entry",
            ));
        }
        if consent {
            return Ok(RawDetail::Consent(alloc::boxed::Box::new(ConsentEntry {
                root: root.ok_or_else(|| de::Error::missing_field("root"))?,
                organisation: organisation
                    .ok_or_else(|| de::Error::missing_field("organisation"))?,
                resource: resource.ok_or_else(|| de::Error::missing_field("resource"))?,
                destination: destination.ok_or_else(|| de::Error::missing_field("destination"))?,
                network: network.ok_or_else(|| de::Error::missing_field("network"))?,
                notice: notice.ok_or_else(|| de::Error::missing_field("notice"))?,
            })));
        }
        Ok(RawDetail::Publication {
            step: step.ok_or_else(|| de::Error::missing_field("step"))?,
            uncertain: uncertain.ok_or_else(|| de::Error::missing_field("uncertain"))?,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::detail::PublicationStep;
    use crate::vocab::{ConflictReason, HeaderRequiredMember};
    use alloc::vec::Vec;
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, MapDeserializer};

    /// A JSON value as far as a refusal needs one: a string, an integer,
    /// a boolean, an object or `null`.
    #[derive(Clone, Copy)]
    pub(crate) enum Member {
        Text(&'static str),
        Int(u64),
        Flag(bool),
        Object(&'static [(&'static str, Member)]),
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
                Member::Int(number) => visitor.visit_u64(number),
                Member::Flag(flag) => visitor.visit_bool(flag),
                Member::Object(members) => {
                    visitor.visit_map(MapDeserializer::new(members.iter().copied()))
                }
                Member::Null => visitor.visit_unit(),
            }
        }

        fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            match self {
                Member::Null => visitor.visit_none(),
                _ => visitor.visit_some(self),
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
                _ => self.deserialize_any(visitor),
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

    use Member::{Flag, Int, Null, Object, Text};

    fn state_io(detail: Member) -> Result<Refusal, Error> {
        read(&[
            ("code", Text("state_io")),
            ("document", Null),
            ("signer", Null),
            ("detail", detail),
        ])
    }

    #[test]
    fn the_detail_of_state_io_is_a_step_of_the_record_and_a_flag() {
        let refusal = state_io(Object(&[("uncertain", Flag(true)), ("step", Int(8))]))
            .expect("a refusal of step 8, uncertain");
        assert_eq!(
            refusal.detail,
            Some(Detail::Publication {
                step: PublicationStep::new(8).expect("step 8"),
                uncertain: true
            })
        );
        assert!(refusal.detail_fits());
        for (step, detail) in [
            (2, Object(&[("step", Int(2)), ("uncertain", Flag(false))])),
            (3, Object(&[("step", Int(3)), ("uncertain", Flag(false))])),
            (6, Object(&[("step", Int(6)), ("uncertain", Flag(false))])),
            (7, Object(&[("step", Int(7)), ("uncertain", Flag(false))])),
        ] {
            let refusal = state_io(detail);
            assert!(refusal.is_ok(), "step {step}: {refusal:?}");
        }
    }

    #[test]
    fn a_detail_of_state_io_off_its_shape_fails() {
        for (case, detail) in [
            (
                "step 5",
                Object(&[("step", Int(5)), ("uncertain", Flag(false))]),
            ),
            (
                "step 8 certain",
                Object(&[("step", Int(8)), ("uncertain", Flag(false))]),
            ),
            (
                "step 6 uncertain",
                Object(&[("step", Int(6)), ("uncertain", Flag(true))]),
            ),
            (
                "step 2 uncertain",
                Object(&[("step", Int(2)), ("uncertain", Flag(true))]),
            ),
            (
                "step 1",
                Object(&[("step", Int(1)), ("uncertain", Flag(false))]),
            ),
            (
                "step as text",
                Object(&[("step", Text("6")), ("uncertain", Flag(false))]),
            ),
            (
                "flag as text",
                Object(&[("step", Int(6)), ("uncertain", Text("false"))]),
            ),
            ("no step", Object(&[("uncertain", Flag(false))])),
            ("no flag", Object(&[("step", Int(6))])),
            (
                "a third member",
                Object(&[("step", Int(6)), ("uncertain", Flag(false)), ("path", Null)]),
            ),
            (
                "step twice",
                Object(&[
                    ("step", Int(6)),
                    ("uncertain", Flag(false)),
                    ("step", Int(7)),
                ]),
            ),
            ("a word", Text("step-6")),
            ("none", Null),
        ] {
            let result = state_io(detail);
            assert!(result.is_err(), "{case}: {result:?}");
        }
        let result = read(&[
            ("code", Text("state_conflict")),
            ("document", Null),
            ("signer", Null),
            (
                "detail",
                Object(&[("step", Int(6)), ("uncertain", Flag(false))]),
            ),
        ]);
        assert!(result.is_err(), "an object on a code of words: {result:?}");
    }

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
    fn a_document_kind_of_the_vocabulary_reads_and_another_fails() {
        let refusal = read(&[
            ("code", Text("expired")),
            ("document", Text("delegation")),
            ("signer", Null),
            ("detail", Null),
        ])
        .expect("a refusal that names its document");
        assert_eq!(refusal.document, Some(DocumentKind::Delegation));
        for kind in ["Delegation", "payload", ""] {
            let result = read(&[
                ("code", Text("expired")),
                ("document", Text(kind)),
                ("signer", Null),
                ("detail", Null),
            ]);
            assert!(result.is_err(), "`{kind}`: {result:?}");
        }
    }

    #[test]
    fn a_missing_header_member_is_named_in_its_own_vocabulary() {
        let refusal = read(&[
            ("code", Text("header_member_invalid")),
            ("document", Text("profile")),
            ("signer", Null),
            ("detail", Text("kid")),
        ])
        .expect("a refusal");
        assert_eq!(
            refusal.detail,
            Some(Detail::HeaderRequiredMember(HeaderRequiredMember::Kid))
        );
        assert!(refusal.detail_fits());
        for (code, word) in [
            ("header_member_invalid", "crit"),
            ("header_member_invalid", "other"),
            ("header_member_forbidden", "alg"),
        ] {
            let result = read(&[
                ("code", Text(code)),
                ("document", Null),
                ("signer", Null),
                ("detail", Text(word)),
            ]);
            assert!(result.is_err(), "{code} `{word}`: {result:?}");
        }
    }

    #[test]
    fn a_publication_built_by_hand_fits_only_when_uncertain_is_true_at_step_8_alone() {
        for (number, uncertain, fits) in [
            (8, true, true),
            (8, false, false),
            (7, false, true),
            (7, true, false),
            (3, true, false),
        ] {
            let refusal = Refusal {
                code: ErrorCode::StateIo,
                document: None,
                signer: None,
                detail: Some(Detail::Publication {
                    step: PublicationStep::new(number).expect("a step"),
                    uncertain,
                }),
            };
            assert_eq!(
                refusal.detail_fits(),
                fits,
                "step {number}, uncertain {uncertain}"
            );
        }
    }

    const ORGANISATION: &[(&str, Member)] = &[
        ("id", Text("example-org")),
        ("name", Text("Example Organisation")),
    ];
    const NOTICE: &[(&str, Member)] = &[("id", Text("llm-content")), ("version", Int(3))];
    const ENTRY: &[(&str, Member)] = &[
        (
            "root",
            Text(
                "c716527a99265a149a1882ade6190e3437cb7986e84b8cfbc8dfef3a39c4596ff55ff35caae7cc1e2a312619f5ebc003",
            ),
        ),
        ("organisation", Object(ORGANISATION)),
        ("resource", Text("llm-main")),
        ("destination", Text("https://llm.example.org/gateway")),
        ("network", Text("public")),
        ("notice", Object(NOTICE)),
    ];

    fn consent_required(detail: Member) -> Result<Refusal, Error> {
        read(&[
            ("code", Text("consent_required")),
            ("document", Null),
            ("signer", Null),
            ("detail", detail),
        ])
    }

    #[test]
    fn the_detail_of_consent_required_is_the_entry_no_consent_covers() {
        let refusal = consent_required(Object(ENTRY)).expect("a refusal with its entry");
        let Some(Detail::Consent(entry)) = &refusal.detail else {
            panic!("{refusal:?}");
        };
        assert_eq!(entry.resource, "llm-main");
        assert_eq!(entry.notice.as_ref().map(|notice| notice.version), Some(3));
        assert!(refusal.detail_fits());
        let mut without_notice = ENTRY.to_vec();
        without_notice[5] = ("notice", Null);
        let members: &'static [(&'static str, Member)] = without_notice.leak();
        assert!(consent_required(Object(members)).is_ok());
    }

    #[test]
    fn a_detail_of_consent_required_off_the_entry_fails() {
        let mut cases: Vec<(&str, Member)> = alloc::vec![
            ("none", Null),
            ("a word", Text("llm-main")),
            (
                "the object of state_io",
                Object(&[("step", Int(6)), ("uncertain", Flag(false))]),
            ),
        ];
        // Each member of the entry left out, the notice included: a null
        // notice is written, never read from its absence.
        for (position, (name, _)) in ENTRY.iter().enumerate() {
            let mut fewer = ENTRY.to_vec();
            fewer.remove(position);
            cases.push((name, Object(fewer.leak())));
        }
        let mut added = ENTRY.to_vec();
        added.push(("given_at", Text("2026-12-20T09:00:00Z")));
        cases.push(("a member added", Object(added.leak())));
        let mut mixed = ENTRY.to_vec();
        mixed.push(("step", Int(6)));
        cases.push(("a member of state_io beside", Object(mixed.leak())));
        let mut organisation = ENTRY.to_vec();
        organisation[1] = (
            "organisation",
            Object(&[
                ("id", Text("example-org")),
                ("name", Text("Example Organisation")),
                ("domain", Text("example.org")),
            ]),
        );
        cases.push(("an organisation member added", Object(organisation.leak())));
        let mut network = ENTRY.to_vec();
        network[4] = ("network", Text("intranet"));
        cases.push(("a network unknown", Object(network.leak())));
        for (case, detail) in cases {
            let result = consent_required(detail);
            assert!(result.is_err(), "{case}: {result:?}");
        }
        // An entry on a code of another shape fails.
        for code in ["state_io", "state_conflict", "resource_unknown"] {
            let result = read(&[
                ("code", Text(code)),
                ("document", Null),
                ("signer", Null),
                ("detail", Object(ENTRY)),
            ]);
            assert!(result.is_err(), "{code}: {result:?}");
        }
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
