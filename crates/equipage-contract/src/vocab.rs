//! The closed vocabularies of the first slice, each from one list: the
//! [`vocab!`] invocation that defines a type is the only place its words are
//! written, and [`Vocabulary`] names every vocabulary once, with its rules
//! and its status. A vocabulary whose names wait for the owner (answer B2)
//! holds no word until the owner confirms one: no spelling is guessed, and
//! nothing deserialises into it.

use serde::{Deserialize, Serialize};

use crate::Status;

/// Defines one closed vocabulary: a unit enum whose serde names are its
/// words, its words in order, and the conversions. An unknown word fails to
/// deserialise and parses to `None`.
macro_rules! vocab {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $word:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $word)] $variant,)*
        }

        impl $name {
            /// Every value, in the order of the vocabulary.
            pub const ALL: &'static [$name] = &[$($name::$variant,)*];
            /// Every word, in the order of the vocabulary.
            pub const WORDS: &'static [&'static str] = &[$($word,)*];

            /// The word of the value.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $word,)*
                }
            }

            /// The value of a word, compared byte for byte.
            pub fn parse(word: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|value| value.as_str() == word)
            }
        }
    };
}

vocab! {
    /// The kind of a root document (record 0002, rule 3.1; record 0001,
    /// section 3, rule 2).
    RootKind { Test = "test", Pilot = "pilot", Production = "production" }
}

vocab! {
    /// The effort vocabulary, closed and ordered (record 0003, rule 26).
    Effort {
        None = "none",
        Minimal = "minimal",
        Low = "low",
        Medium = "medium",
        High = "high",
        Xhigh = "xhigh",
        Max = "max",
    }
}

vocab! {
    /// Where a resource's endpoint answers (record 0003, rules 2 and 3).
    Network { Public = "public", Private = "private" }
}

vocab! {
    /// The capability identifiers the first slice knows (record 0003, rule
    /// 2; record 0001, section 7), each at the versions of
    /// [`crate::limits`].
    Capability { LlmGateway = "llm.gateway" }
}

vocab! {
    /// The authentication kinds the first slice knows (record 0003, rule 4;
    /// record 0004, rule 11).
    AuthKind { TypedKey = "typed-key" }
}

vocab! {
    /// The feature tokens of `must_understand` the first slice defines:
    /// none (record 0003, rules 2 and 12).
    MustUnderstandToken {}
}

vocab! {
    /// The keys of `policy.enforced` the first slice knows: none (record
    /// 0003, rules 2 and 12).
    EnforcedKey {}
}

vocab! {
    /// The keys of a role's `limits` the first slice defines: none (record
    /// 0003, rule 27).
    LimitKey {}
}

vocab! {
    /// The detail of `header_member_forbidden`: the forbidden member's name
    /// when it is on the list of record 0002, rule 1.6, else `other`. The
    /// record spells each word; the traceability annex has them confirmed
    /// under B2 (0002-D08).
    HeaderMember {
        Crit = "crit",
        Jwk = "jwk",
        Jku = "jku",
        X5c = "x5c",
        X5u = "x5u",
        X5t = "x5t",
        X5tS256 = "x5t#S256",
        Cty = "cty",
        Other = "other",
    }
}

vocab! {
    /// The detail of `state_conflict` (record 0006, section 13).
    ConflictReason { Missing = "missing", Behind = "behind", Diverged = "diverged" }
}

vocab! {
    /// The detail of `envelope_invalid`: the name of the rule broken
    /// (record 0002, rules 1.2 and 1.3). Its names wait for B2.
    EnvelopeRule {}
}

vocab! {
    /// The detail of `profile_invalid`: the name of the rule broken (record
    /// 0003, rules 9 and 40). Its names wait for B2.
    ProfileRule {}
}

vocab! {
    /// The detail of `signer_table_invalid`: the bound broken (record 0002,
    /// rule 2.2). Its names wait for B2.
    SignerTableBound {}
}

vocab! {
    /// The kind of document a refusal names (record 0002, rule 7.5). Its
    /// names wait for B2.
    DocumentKind {}
}

vocab! {
    /// The `kind` of an entry of `reports` in the resolved view (record
    /// 0003, rule 34). Its names wait for B2.
    ReportKind {}
}

vocab! {
    /// The detail of `state_io`: the step of a publication that failed, and
    /// whether the publication is uncertain (record 0006, section 7). No
    /// record names its words; they wait for the owner beside B2.
    PublicationStep {}
}

/// Every vocabulary of the registry, once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Vocabulary {
    RootKind,
    Effort,
    Network,
    Capability,
    AuthKind,
    MustUnderstandToken,
    EnforcedKey,
    LimitKey,
    HeaderMember,
    ConflictReason,
    EnvelopeRule,
    ProfileRule,
    SignerTableBound,
    DocumentKind,
    ReportKind,
    PublicationStep,
}

/// One vocabulary as the registry publishes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VocabularyEntry {
    pub vocabulary: Vocabulary,
    /// Its name in the published registry.
    pub name: &'static str,
    /// Its words, from the one list of its type.
    pub words: &'static [&'static str],
    /// Whether the order of the words is part of the contract.
    pub ordered: bool,
    pub rules: &'static [&'static str],
    pub status: Status,
}

impl Vocabulary {
    /// Every vocabulary, in the order of the published registry.
    pub const ALL: &'static [Vocabulary] = &[
        Vocabulary::RootKind,
        Vocabulary::Effort,
        Vocabulary::Network,
        Vocabulary::Capability,
        Vocabulary::AuthKind,
        Vocabulary::MustUnderstandToken,
        Vocabulary::EnforcedKey,
        Vocabulary::LimitKey,
        Vocabulary::HeaderMember,
        Vocabulary::ConflictReason,
        Vocabulary::EnvelopeRule,
        Vocabulary::ProfileRule,
        Vocabulary::SignerTableBound,
        Vocabulary::DocumentKind,
        Vocabulary::ReportKind,
        Vocabulary::PublicationStep,
    ];

    /// The vocabulary's entry of the registry.
    pub const fn entry(self) -> VocabularyEntry {
        let (name, words, ordered, rules, status): (_, _, _, &'static [&'static str], _) =
            match self {
                Vocabulary::RootKind => (
                    "root_kind",
                    RootKind::WORDS,
                    false,
                    &["0001#3.2", "0002#3.1"],
                    Status::Confirmed,
                ),
                Vocabulary::Effort => (
                    "effort",
                    Effort::WORDS,
                    true,
                    &["0003#24", "0003#26"],
                    Status::Confirmed,
                ),
                Vocabulary::Network => (
                    "network",
                    Network::WORDS,
                    false,
                    &["0003#2", "0003#3"],
                    Status::Confirmed,
                ),
                Vocabulary::Capability => (
                    "capability",
                    Capability::WORDS,
                    false,
                    &["0001#7", "0003#2"],
                    Status::Confirmed,
                ),
                Vocabulary::AuthKind => (
                    "auth_kind",
                    AuthKind::WORDS,
                    false,
                    &["0003#2", "0003#4", "0004#11"],
                    Status::Confirmed,
                ),
                Vocabulary::MustUnderstandToken => (
                    "must_understand_token",
                    MustUnderstandToken::WORDS,
                    false,
                    &["0003#2", "0003#12"],
                    Status::Confirmed,
                ),
                Vocabulary::EnforcedKey => (
                    "enforced_key",
                    EnforcedKey::WORDS,
                    false,
                    &["0003#2", "0003#12"],
                    Status::Confirmed,
                ),
                Vocabulary::LimitKey => (
                    "limit_key",
                    LimitKey::WORDS,
                    false,
                    &["0003#27"],
                    Status::Confirmed,
                ),
                Vocabulary::HeaderMember => (
                    "header_member",
                    HeaderMember::WORDS,
                    false,
                    &["0002#1.6", "0002#7.5", "0002#11"],
                    Status::Provisional("B2"),
                ),
                Vocabulary::ConflictReason => (
                    "conflict_reason",
                    ConflictReason::WORDS,
                    false,
                    &["0006#10", "0006#13"],
                    Status::Confirmed,
                ),
                Vocabulary::EnvelopeRule => (
                    "envelope_rule",
                    EnvelopeRule::WORDS,
                    false,
                    &["0002#1.2", "0002#1.3", "0002#11"],
                    Status::Provisional("B2"),
                ),
                Vocabulary::ProfileRule => (
                    "profile_rule",
                    ProfileRule::WORDS,
                    false,
                    &["0003#9", "0003#40"],
                    Status::Provisional("B2"),
                ),
                Vocabulary::SignerTableBound => (
                    "signer_table_bound",
                    SignerTableBound::WORDS,
                    false,
                    &["0002#2.2", "0002#11"],
                    Status::Provisional("B2"),
                ),
                Vocabulary::DocumentKind => (
                    "document_kind",
                    DocumentKind::WORDS,
                    false,
                    &["0002#7.5"],
                    Status::Provisional("B2"),
                ),
                Vocabulary::ReportKind => (
                    "report_kind",
                    ReportKind::WORDS,
                    false,
                    &["0003#34"],
                    Status::Provisional("B2"),
                ),
                Vocabulary::PublicationStep => (
                    "publication_step",
                    PublicationStep::WORDS,
                    false,
                    &["0006#7", "0006#13"],
                    Status::Provisional("B2"),
                ),
            };
        VocabularyEntry {
            vocabulary: self,
            name,
            words,
            ordered,
            rules,
            status,
        }
    }

    /// The vocabulary of a published name.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|vocabulary| vocabulary.entry().name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, StrDeserializer};

    fn from_word<'de, T: Deserialize<'de>>(word: &'de str) -> Result<T, Error> {
        let deserializer: StrDeserializer<'de, Error> = word.into_deserializer();
        T::deserialize(deserializer)
    }

    #[test]
    fn every_word_deserialises_to_its_value_and_an_unknown_word_fails() {
        for effort in Effort::ALL {
            assert_eq!(from_word::<Effort>(effort.as_str()), Ok(*effort));
        }
        assert!(from_word::<Effort>("ultra").is_err());
        assert!(from_word::<Effort>("High").is_err());
        assert_eq!(Effort::parse("xhigh"), Some(Effort::Xhigh));
        assert_eq!(Effort::parse("x-high"), None);
    }

    #[test]
    fn a_vocabulary_that_waits_for_its_names_holds_none_and_takes_nothing() {
        assert!(ProfileRule::WORDS.is_empty());
        assert!(from_word::<ProfileRule>("rule-9").is_err());
        assert_eq!(ProfileRule::parse(""), None);
        for vocabulary in Vocabulary::ALL {
            let entry = vocabulary.entry();
            if entry.words.is_empty() && entry.status != Status::Confirmed {
                assert_eq!(entry.status.decision(), Some("B2"), "{}", entry.name);
            }
        }
    }

    #[test]
    fn each_vocabulary_is_listed_once_and_found_by_its_name() {
        for (position, vocabulary) in Vocabulary::ALL.iter().enumerate() {
            let entry = vocabulary.entry();
            assert_eq!(entry.vocabulary, *vocabulary);
            assert_eq!(Vocabulary::parse(entry.name), Some(*vocabulary));
            assert!(
                Vocabulary::ALL[..position]
                    .iter()
                    .all(|other| other.entry().name != entry.name),
                "{}",
                entry.name
            );
        }
    }
}
