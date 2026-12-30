//! The rules of evolution of each contract (record 0001, rule 1.1): what a
//! reader does when it meets what its version does not know, and what a
//! writer may change inside a major, row by row as the records write them.
//! [`EVOLUTION`] is the one list; the published form is the member
//! `evolution` of `registry/contracts.json`, which lint rule 6 compares
//! with it both ways. A row names the code a record gives it, never one
//! this table chooses: where a record gives none, the row holds none, and
//! where the refusal waits for an owner's answer, the row names the pending
//! refusal.

use crate::code::ErrorCode;
use crate::id::{APPLIED_FORMAT, CLI, DELEGATION, PROFILE, RESOLVED, ROOT, SNAPSHOT, STATE_FORMAT};

/// Who the row binds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Reader,
    Writer,
}

impl Side {
    pub const fn word(self) -> &'static str {
        match self {
            Side::Reader => "reader",
            Side::Writer => "writer",
        }
    }
}

/// What the row has a reader do, or what a writer's change needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The document is refused.
    Refuse,
    /// The resource and what names it are skipped, each reported.
    SkipAndReport,
    /// The role is dropped and reported.
    DropAndReport,
    /// Carried unchanged.
    Carry,
    /// Ignored and preserved.
    IgnoreAndPreserve,
    /// Ignored.
    Ignore,
    /// Its grammar is checked, its content ignored.
    CheckGrammar,
    /// Read, and published over, the result at the write format.
    ReadAndPublish,
    /// Read, and never published over.
    ReadNeverPublish,
    /// Read until a decision record retires the format.
    ReadUntilRetired,
    /// Read.
    Read,
    /// A writer's change carried by nothing.
    NeedsNothing,
    /// A writer's change carried by a token of `must_understand` or the
    /// unknown enforced key itself.
    NeedsToken,
    /// A writer's change that needs a new major.
    NeedsNewMajor,
    /// A writer's change that needs a new format.
    NeedsNewFormat,
}

impl Action {
    pub const fn word(self) -> &'static str {
        match self {
            Action::Refuse => "refuse",
            Action::SkipAndReport => "skip-and-report",
            Action::DropAndReport => "drop-and-report",
            Action::Carry => "carry",
            Action::IgnoreAndPreserve => "ignore-and-preserve",
            Action::Ignore => "ignore",
            Action::CheckGrammar => "check-grammar",
            Action::ReadAndPublish => "read-and-publish",
            Action::ReadNeverPublish => "read-never-publish",
            Action::ReadUntilRetired => "read-until-retired",
            Action::Read => "read",
            Action::NeedsNothing => "needs-nothing",
            Action::NeedsToken => "needs-token",
            Action::NeedsNewMajor => "needs-new-major",
            Action::NeedsNewFormat => "needs-new-format",
        }
    }
}

/// The answer a row gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The record gives no code.
    None,
    Code(ErrorCode),
    /// The refusal waits for an owner's answer: a name of
    /// [`crate::code::PENDING`].
    Pending(&'static str),
}

/// One row of the rules of evolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub contract: &'static str,
    pub rule: &'static str,
    pub side: Side,
    /// What the reader meets, or the writer changes, in the record's words
    /// cut to a name; unique within its contract.
    pub meets: &'static str,
    pub does: Action,
    pub answer: Answer,
}

const fn row(
    contract: &'static str,
    rule: &'static str,
    side: Side,
    meets: &'static str,
    does: Action,
    answer: Answer,
) -> Row {
    Row {
        contract,
        rule,
        side,
        meets,
        does,
        answer,
    }
}

use Action as A;
use Answer::{Code, None as NoCode};
use ErrorCode as C;
use Side::{Reader, Writer};

/// Every row, contract by contract, in the order of the records.
pub const EVOLUTION: &[Row] = &[
    // Record 0003, rule 12: what a reader of the profile does.
    row(
        PROFILE,
        "0003#12",
        Reader,
        "schema-other",
        A::Refuse,
        Code(C::SchemaUnsupported),
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "must-understand-token-unknown",
        A::Refuse,
        Code(C::MustUnderstandUnknown),
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "enforced-key-unknown",
        A::Refuse,
        Code(C::EnforcedKeyUnknown),
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "closed-vocabulary-value-unknown",
        A::Refuse,
        Code(C::ProfileInvalid),
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "capability-unknown",
        A::SkipAndReport,
        Code(C::CapabilityUnknown),
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "auth-kinds-all-unknown",
        A::SkipAndReport,
        Code(C::AuthUnknown),
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "limit-key-unknown",
        A::DropAndReport,
        Code(C::LimitUnknown),
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "role-name-unknown",
        A::Carry,
        NoCode,
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "member-unknown",
        A::IgnoreAndPreserve,
        NoCode,
    ),
    row(
        PROFILE,
        "0003#12",
        Reader,
        "extension-key",
        A::CheckGrammar,
        Code(C::ProfileInvalid),
    ),
    // Record 0003, rule 14: what a writer may do inside major 1.
    row(
        PROFILE,
        "0003#14",
        Writer,
        "optional-member-or-capability-or-auth-kind-or-role-name-added",
        A::NeedsNothing,
        NoCode,
    ),
    row(
        PROFILE,
        "0003#14",
        Writer,
        "what-a-reader-must-not-ignore-added",
        A::NeedsToken,
        NoCode,
    ),
    row(
        PROFILE,
        "0003#14",
        Writer,
        "member-removed-or-retyped-or-rule-changed",
        A::NeedsNewMajor,
        NoCode,
    ),
    // Record 0003, rule 38: the resolved view.
    row(
        RESOLVED,
        "0003#38",
        Reader,
        "member-unknown",
        A::Ignore,
        NoCode,
    ),
    row(
        RESOLVED,
        "0003#38",
        Reader,
        "major-unknown",
        A::Refuse,
        Code(C::ViewUnsupported),
    ),
    row(
        RESOLVED,
        "0003#38",
        Writer,
        "member-added",
        A::NeedsNothing,
        NoCode,
    ),
    row(
        RESOLVED,
        "0003#38",
        Writer,
        "member-a-reader-must-honour",
        A::NeedsNewMajor,
        NoCode,
    ),
    // Record 0002, rule 1.11: the closed schemas of the other payloads.
    row(
        ROOT,
        "0002#1.11",
        Reader,
        "member-unknown",
        A::Refuse,
        Code(C::DocumentInvalid),
    ),
    row(
        ROOT,
        "0002#1.11",
        Reader,
        "schema-other",
        A::Refuse,
        Code(C::DocumentInvalid),
    ),
    row(
        DELEGATION,
        "0002#1.11",
        Reader,
        "member-unknown",
        A::Refuse,
        Code(C::DocumentInvalid),
    ),
    row(
        DELEGATION,
        "0002#1.11",
        Reader,
        "schema-other",
        A::Refuse,
        Code(C::DocumentInvalid),
    ),
    row(
        SNAPSHOT,
        "0002#1.11",
        Reader,
        "member-unknown",
        A::Refuse,
        Code(C::DocumentInvalid),
    ),
    row(
        SNAPSHOT,
        "0002#1.11",
        Reader,
        "schema-other",
        A::Refuse,
        Code(C::DocumentInvalid),
    ),
    // Record 0002, rule 5.7: the applied record.
    row(
        APPLIED_FORMAT,
        "0002#5.7",
        Reader,
        "format-up-to-own",
        A::Read,
        NoCode,
    ),
    row(
        APPLIED_FORMAT,
        "0002#5.7",
        Reader,
        "format-later",
        A::Refuse,
        Code(C::AppliedRecordInvalid),
    ),
    row(
        APPLIED_FORMAT,
        "0002#5.7",
        Reader,
        "not-this-object",
        A::Refuse,
        Code(C::AppliedRecordInvalid),
    ),
    row(
        APPLIED_FORMAT,
        "0002#5.7",
        Writer,
        "member-changed",
        A::NeedsNewFormat,
        NoCode,
    ),
    // Record 0006, section 9, and section 3 points 2, 3 and 6: the
    // generation file, its format row by row.
    row(
        STATE_FORMAT,
        "0006#9",
        Reader,
        "format-older-than-w-minus-1",
        A::ReadUntilRetired,
        Code(C::StateFormatUnsupported),
    ),
    row(
        STATE_FORMAT,
        "0006#9",
        Reader,
        "format-w-minus-1",
        A::ReadAndPublish,
        NoCode,
    ),
    row(
        STATE_FORMAT,
        "0006#9",
        Reader,
        "format-w",
        A::ReadAndPublish,
        NoCode,
    ),
    row(
        STATE_FORMAT,
        "0006#9",
        Reader,
        "format-w-plus-1-known",
        A::ReadNeverPublish,
        Code(C::StateFormatUnsupported),
    ),
    row(
        STATE_FORMAT,
        "0006#9",
        Reader,
        "format-w-plus-1-unknown",
        A::Refuse,
        Code(C::StateFormatUnsupported),
    ),
    row(
        STATE_FORMAT,
        "0006#9",
        Reader,
        "format-later",
        A::Refuse,
        Code(C::StateFormatUnsupported),
    ),
    row(
        STATE_FORMAT,
        "0006#3.6",
        Reader,
        "format-absent-or-not-integer",
        A::Refuse,
        Code(C::StateCorrupt),
    ),
    row(
        STATE_FORMAT,
        "0006#3.2",
        Reader,
        "member-unknown",
        A::Refuse,
        Code(C::StateCorrupt),
    ),
    row(
        STATE_FORMAT,
        "0006#3.3",
        Writer,
        "member-changed",
        A::NeedsNewFormat,
        NoCode,
    ),
    // Record 0001, section 3, rule 2: a verb added to the command surface.
    row(
        CLI,
        "0001#3.2",
        Writer,
        "verb-added",
        A::NeedsNothing,
        NoCode,
    ),
    row(
        CLI,
        "0001#3.2",
        Reader,
        "verb-unknown",
        A::Refuse,
        Code(C::UsageInvalid),
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::Pending as PendingRefusal;
    use crate::id::{CONTRACTS, identifier};

    #[test]
    fn each_row_is_unique_in_its_contract_and_names_what_exists() {
        for (position, entry) in EVOLUTION.iter().enumerate() {
            assert!(identifier(entry.contract).is_some(), "{}", entry.contract);
            assert!(
                CONTRACTS.iter().any(|row| row.contract == entry.contract),
                "{} has no contract row",
                entry.contract
            );
            assert!(
                EVOLUTION[..position]
                    .iter()
                    .all(|other| (other.contract, other.meets) != (entry.contract, entry.meets)),
                "{} {}",
                entry.contract,
                entry.meets
            );
            if let Answer::Pending(name) = entry.answer {
                assert!(PendingRefusal::parse(name).is_some(), "{name}");
            }
        }
    }
}
