//! The detail a refusal carries, read in the vocabulary its code names
//! ([`crate::code::CodeEntry::detail`]): a word of that vocabulary and of
//! no other. A code that names no vocabulary carries no detail.

use serde::{Serialize, Serializer};

use crate::vocab::{
    ConflictReason, EnvelopeRule, HeaderMember, ProfileRule, PublicationStep, SignerTableBound,
    Vocabulary,
};

/// One detail, tagged with its vocabulary. Serialised as its word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    EnvelopeRule(EnvelopeRule),
    HeaderMember(HeaderMember),
    SignerTableBound(SignerTableBound),
    ProfileRule(ProfileRule),
    ConflictReason(ConflictReason),
    PublicationStep(PublicationStep),
}

impl Detail {
    /// The detail `word` in `vocabulary`: `None` when the vocabulary holds
    /// no such word, or is no vocabulary of a detail.
    pub fn parse(vocabulary: Vocabulary, word: &str) -> Option<Detail> {
        match vocabulary {
            Vocabulary::EnvelopeRule => EnvelopeRule::parse(word).map(Detail::EnvelopeRule),
            Vocabulary::HeaderMember => HeaderMember::parse(word).map(Detail::HeaderMember),
            Vocabulary::SignerTableBound => {
                SignerTableBound::parse(word).map(Detail::SignerTableBound)
            }
            Vocabulary::ProfileRule => ProfileRule::parse(word).map(Detail::ProfileRule),
            Vocabulary::ConflictReason => ConflictReason::parse(word).map(Detail::ConflictReason),
            Vocabulary::PublicationStep => {
                PublicationStep::parse(word).map(Detail::PublicationStep)
            }
            Vocabulary::RootKind
            | Vocabulary::Effort
            | Vocabulary::Network
            | Vocabulary::Capability
            | Vocabulary::AuthKind
            | Vocabulary::MustUnderstandToken
            | Vocabulary::EnforcedKey
            | Vocabulary::LimitKey
            | Vocabulary::DocumentKind
            | Vocabulary::ReportKind => None,
        }
    }

    /// The vocabulary the detail belongs to.
    pub const fn vocabulary(self) -> Vocabulary {
        match self {
            Detail::EnvelopeRule(_) => Vocabulary::EnvelopeRule,
            Detail::HeaderMember(_) => Vocabulary::HeaderMember,
            Detail::SignerTableBound(_) => Vocabulary::SignerTableBound,
            Detail::ProfileRule(_) => Vocabulary::ProfileRule,
            Detail::ConflictReason(_) => Vocabulary::ConflictReason,
            Detail::PublicationStep(_) => Vocabulary::PublicationStep,
        }
    }

    /// The word of the detail.
    pub const fn as_str(self) -> &'static str {
        match self {
            Detail::EnvelopeRule(value) => value.as_str(),
            Detail::HeaderMember(value) => value.as_str(),
            Detail::SignerTableBound(value) => value.as_str(),
            Detail::ProfileRule(value) => value.as_str(),
            Detail::ConflictReason(value) => value.as_str(),
            Detail::PublicationStep(value) => value.as_str(),
        }
    }
}

impl Serialize for Detail {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
