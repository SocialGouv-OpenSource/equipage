//! The detail a refusal carries, in the shape its code names
//! ([`crate::code::CodeEntry::detail`]): a word of the vocabulary the code
//! names and of no other; for `state_io`, the object `{ step, uncertain }`
//! of record 0006, section 7; for `consent_required`, the consent entry
//! the consents handed in do not cover (record 0003, rule 41, as the
//! owner's answer on the plan of #51 amends it). A code that names no
//! shape carries no detail.

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::id::CONSENT;
use crate::vocab::{
    ConflictReason, EnvelopeRule, HeaderMember, HeaderRequiredMember, ProfileRule,
    SignerTableBound, Vocabulary,
};
use crate::wire::consent::ConsentEntry;

/// The shape of the detail a code carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailShape {
    /// One word of the vocabulary.
    Word(Vocabulary),
    /// The object `{ step, uncertain }` of `state_io` (record 0006,
    /// section 7): `step` an integer of [`PUBLICATION_STEPS`], `uncertain`
    /// a boolean.
    Publication,
    /// The consent entry `equipage.consent/1` of `consent_required`
    /// (record 0003, rules 41 and 42), closed: the entry of the applied
    /// record that no consent handed in covers.
    Consent,
}

impl DetailShape {
    /// The name of the shape in a message: its vocabulary's name,
    /// `publication` for the object of `state_io`, or the identifier of
    /// the consent entry, `equipage.consent/1`.
    pub const fn name(self) -> &'static str {
        match self {
            DetailShape::Word(vocabulary) => vocabulary.entry().name,
            DetailShape::Publication => "publication",
            DetailShape::Consent => CONSENT,
        }
    }
}

/// The steps of a publication (record 0006, section 7) whose failure
/// `state_io` answers, numbered as the record numbers them: the creations
/// of steps 2 and 3, and steps 6 to 8. The one list of the steps.
pub const PUBLICATION_STEPS: &[u8] = &[2, 3, 6, 7, 8];

/// The members of the object of [`DetailShape::Publication`], in the order
/// it is written.
pub const PUBLICATION_MEMBERS: [&str; 2] = ["step", "uncertain"];

/// A step of [`PUBLICATION_STEPS`]; no other number builds one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PublicationStep(u8);

impl PublicationStep {
    /// The step of a number, compared with the list: `None` for any other.
    pub fn new(number: u64) -> Option<Self> {
        PUBLICATION_STEPS
            .iter()
            .copied()
            .find(|step| u64::from(*step) == number)
            .map(PublicationStep)
    }

    /// The number of the step in record 0006, section 7.
    pub const fn number(self) -> u8 {
        self.0
    }

    /// Whether a publication that failed at this step is uncertain: only
    /// a failed flush of step 8 follows a rename that succeeded (record
    /// 0006, section 7), so `uncertain` is true at step 8 and false at
    /// every other step.
    pub const fn uncertain(self) -> bool {
        self.0 == 8
    }
}

/// The members of the consent entry, the object of [`DetailShape::Consent`]
/// (record 0003, rule 42), in the order it is written.
pub const CONSENT_MEMBERS: [&str; 6] = [
    "root",
    "organisation",
    "resource",
    "destination",
    "network",
    "notice",
];

/// One detail, tagged with its shape. A word is serialised as its word; a
/// publication as `{ "step": <integer>, "uncertain": <boolean> }`; a
/// consent entry as the entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detail {
    EnvelopeRule(EnvelopeRule),
    HeaderMember(HeaderMember),
    HeaderRequiredMember(HeaderRequiredMember),
    SignerTableBound(SignerTableBound),
    ProfileRule(ProfileRule),
    ConflictReason(ConflictReason),
    /// The step of a publication that failed, and whether the publication
    /// is uncertain: true only when the rename of step 7 succeeded and the
    /// flush of step 8 failed.
    Publication {
        step: PublicationStep,
        uncertain: bool,
    },
    /// The entry no consent handed in covers.
    Consent(ConsentEntry),
}

impl Detail {
    /// The detail `word` in `vocabulary`: `None` when the vocabulary holds
    /// no such word, or is no vocabulary of a detail.
    pub fn parse(vocabulary: Vocabulary, word: &str) -> Option<Detail> {
        match vocabulary {
            Vocabulary::EnvelopeRule => EnvelopeRule::parse(word).map(Detail::EnvelopeRule),
            Vocabulary::HeaderMember => HeaderMember::parse(word).map(Detail::HeaderMember),
            Vocabulary::HeaderRequiredMember => {
                HeaderRequiredMember::parse(word).map(Detail::HeaderRequiredMember)
            }
            Vocabulary::SignerTableBound => {
                SignerTableBound::parse(word).map(Detail::SignerTableBound)
            }
            Vocabulary::ProfileRule => ProfileRule::parse(word).map(Detail::ProfileRule),
            Vocabulary::ConflictReason => ConflictReason::parse(word).map(Detail::ConflictReason),
            Vocabulary::RootKind
            | Vocabulary::Effort
            | Vocabulary::Network
            | Vocabulary::Capability
            | Vocabulary::AuthKind
            | Vocabulary::MustUnderstandToken
            | Vocabulary::EnforcedKey
            | Vocabulary::LimitKey
            | Vocabulary::DocumentKind
            | Vocabulary::ReportKind
            | Vocabulary::ValidityState
            | Vocabulary::VerdictCause
            | Vocabulary::IdentityKind
            | Vocabulary::BindAnswer
            | Vocabulary::PublicationOutcome
            | Vocabulary::ReadOutcome
            | Vocabulary::ContinuityClass
            | Vocabulary::CliOutcome => None,
        }
    }

    /// The shape the detail has.
    pub const fn shape(&self) -> DetailShape {
        match self {
            Detail::EnvelopeRule(_) => DetailShape::Word(Vocabulary::EnvelopeRule),
            Detail::HeaderMember(_) => DetailShape::Word(Vocabulary::HeaderMember),
            Detail::HeaderRequiredMember(_) => DetailShape::Word(Vocabulary::HeaderRequiredMember),
            Detail::SignerTableBound(_) => DetailShape::Word(Vocabulary::SignerTableBound),
            Detail::ProfileRule(_) => DetailShape::Word(Vocabulary::ProfileRule),
            Detail::ConflictReason(_) => DetailShape::Word(Vocabulary::ConflictReason),
            Detail::Publication { .. } => DetailShape::Publication,
            Detail::Consent(_) => DetailShape::Consent,
        }
    }

    /// The word of a detail that is a word; `None` for an object.
    pub const fn word(&self) -> Option<&'static str> {
        match self {
            Detail::EnvelopeRule(value) => Some(value.as_str()),
            Detail::HeaderMember(value) => Some(value.as_str()),
            Detail::HeaderRequiredMember(value) => Some(value.as_str()),
            Detail::SignerTableBound(value) => Some(value.as_str()),
            Detail::ProfileRule(value) => Some(value.as_str()),
            Detail::ConflictReason(value) => Some(value.as_str()),
            Detail::Publication { .. } | Detail::Consent(_) => None,
        }
    }
}

impl Serialize for Detail {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match (self.word(), self) {
            (Some(word), _) => serializer.serialize_str(word),
            (None, Detail::Publication { step, uncertain }) => {
                let mut state = serializer.serialize_struct("Publication", 2)?;
                state.serialize_field(PUBLICATION_MEMBERS[0], &step.number())?;
                state.serialize_field(PUBLICATION_MEMBERS[1], uncertain)?;
                state.end()
            }
            (None, Detail::Consent(entry)) => entry.serialize(serializer),
            (None, other) => Err(serde::ser::Error::custom(format_args!(
                "a detail of no word and no object: {other:?}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_publication_step_is_one_of_the_steps_of_the_record_and_no_other() {
        let built: alloc::vec::Vec<u8> = (0..=10)
            .filter_map(PublicationStep::new)
            .map(PublicationStep::number)
            .collect();
        assert_eq!(built, [2, 3, 6, 7, 8]);
        assert_eq!(PublicationStep::new(256 + 6), None);
        assert_eq!(
            Detail::Publication {
                step: PublicationStep::new(8).expect("step 8"),
                uncertain: true
            }
            .shape(),
            DetailShape::Publication
        );
    }
}
