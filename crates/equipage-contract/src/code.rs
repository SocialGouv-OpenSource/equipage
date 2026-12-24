//! The closed registry of error codes (record 0001, rule 1.3), its Rust
//! form. [`codes!`] is the one list: it defines [`ErrorCode`], whose serde
//! names are the codes, and the entry of each code, with its class, its
//! emitter, the vocabulary of its detail, its status, the rules that name
//! it, its witness and the lines of the traceability annex of record 0007
//! that point at it. The published form is `registry/errors.json`, which
//! lint rule 6 of record 0007, section 6, compares with this one both ways.
//!
//! The 58 codes are those records 0002 (section 11), 0003 (rule 40) and
//! 0006 (section 13) name; their spellings are accepted with those records.
//! A refusal the records leave unnamed has no code here: it is a
//! [`Pending`] entry that waits for the owner's answer B1, and no spelling
//! is guessed for it.

use serde::{Deserialize, Serialize};

use crate::Status;
use crate::vocab::Vocabulary;

/// What a code is: the answer of a refusal, an entry of the resolved
/// view's `reports`, or a failure a host reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// A refusal: the operation answers it and applies nothing (record
    /// 0002, section 7).
    Refusal,
    /// An entry of `reports`: what the core skipped or dropped (record
    /// 0003, rules 12 and 34).
    Report,
    /// A failure a host reports from its own code, never the core's
    /// (record 0003, rules 23, 28, 37 and 39).
    Host,
}

impl Class {
    pub const fn word(self) -> &'static str {
        match self {
            Class::Refusal => "refusal",
            Class::Report => "report",
            Class::Host => "host",
        }
    }
}

/// Which code answers with the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emitter {
    /// `equipage-core` (record 0001, section 2).
    Core,
    /// The state layer of record 0006, in `equipage-host-std`.
    StateLayer,
    /// A host's adapter.
    Host,
}

impl Emitter {
    pub const fn word(self) -> &'static str {
        match self {
            Emitter::Core => "core",
            Emitter::StateLayer => "state-layer",
            Emitter::Host => "host",
        }
    }
}

/// How a code is witnessed, as the traceability annex of record 0007
/// disposes of it: the tickets of its executable vectors, the ticket of
/// the host data that holds it, or the lots a written waiver names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Witness {
    Vector(&'static [u16]),
    HostData(&'static [u16]),
    Waiver(&'static [u16]),
}

impl Witness {
    /// `vector`, `host-data` or `waiver`.
    pub const fn word(self) -> &'static str {
        match self {
            Witness::Vector(_) => "vector",
            Witness::HostData(_) => "host-data",
            Witness::Waiver(_) => "waiver",
        }
    }
}

/// The entry of one code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeEntry {
    pub code: ErrorCode,
    pub class: Class,
    pub emitter: Emitter,
    /// The vocabulary of the detail the code carries, or `None` when it
    /// carries none.
    pub detail: Option<Vocabulary>,
    pub status: Status,
    /// The rules that name the code, `<record>#<rule>`.
    pub rules: &'static [&'static str],
    pub witness: Witness,
    /// The code entries of the traceability annex of record 0007 that name
    /// it, `<record>-C<nn>`.
    pub entries: &'static [&'static str],
}

macro_rules! detail_of {
    () => {
        None
    };
    ($vocabulary:ident) => {
        Some(Vocabulary::$vocabulary)
    };
}

macro_rules! codes {
    ($(
        $variant:ident = $code:literal {
            class: $class:ident, emitter: $emitter:ident, detail: [$($detail:ident)?],
            status: $status:expr,
            rules: [$($rule:literal),* $(,)?],
            witness: $witness:expr,
            entries: [$($entry:literal),* $(,)?],
        },
    )*) => {
        /// A code of the closed registry. An unknown string fails to
        /// deserialise: there is no catch-all variant.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum ErrorCode {
            $(#[serde(rename = $code)] $variant,)*
        }

        impl ErrorCode {
            /// Every code, in the order of the registry.
            pub const ALL: &'static [ErrorCode] = &[$(ErrorCode::$variant,)*];

            /// The code as the registry spells it.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(ErrorCode::$variant => $code,)*
                }
            }

            /// The code of a string, compared byte for byte.
            pub fn parse(code: &str) -> Option<ErrorCode> {
                Self::ALL.iter().copied().find(|known| known.as_str() == code)
            }

            /// The entry of the code.
            pub const fn entry(self) -> CodeEntry {
                match self {
                    $(ErrorCode::$variant => CodeEntry {
                        code: ErrorCode::$variant,
                        class: Class::$class,
                        emitter: Emitter::$emitter,
                        detail: detail_of!($($detail)?),
                        status: $status,
                        rules: &[$($rule),*],
                        witness: $witness,
                        entries: &[$($entry),*],
                    },)*
                }
            }
        }
    };
}

codes! {
    BundleInvalid = "bundle_invalid" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#3.6", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C01"],
    },
    RootMismatch = "root_mismatch" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#3.6", "0002#5.7", "0002#8.5", "0002#11", "0003#41"],
        witness: Witness::Vector(&[56, 59, 61]),
        entries: ["0002-C02", "0003-C24"],
    },
    EnvelopeInvalid = "envelope_invalid" {
        class: Refusal, emitter: Core, detail: [EnvelopeRule],
        status: Status::Confirmed,
        rules: ["0002#1.2", "0002#1.3", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C03"],
    },
    HeaderUnprotected = "header_unprotected" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.5", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C04"],
    },
    HeaderMemberForbidden = "header_member_forbidden" {
        class: Refusal, emitter: Core, detail: [HeaderMember],
        status: Status::Confirmed,
        rules: ["0002#1.6", "0002#7.5", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C05"],
    },
    DocumentTooLarge = "document_too_large" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C06", "0003-C01"],
    },
    TypMismatch = "typ_mismatch" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.7", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C07"],
    },
    AlgUnsupported = "alg_unsupported" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.8", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C08"],
    },
    KidUnknown = "kid_unknown" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.a", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C09"],
    },
    AlgKeyMismatch = "alg_key_mismatch" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.b", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C10"],
    },
    SignatureDuplicate = "signature_duplicate" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.c", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C11"],
    },
    SignerIncomplete = "signer_incomplete" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.d", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C12"],
    },
    SignatureInvalid = "signature_invalid" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.10", "0002#2.4.e", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C13"],
    },
    ThresholdNotMet = "threshold_not_met" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.f", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C14"],
    },
    SignerTableInvalid = "signer_table_invalid" {
        class: Refusal, emitter: Core, detail: [SignerTableBound],
        status: Status::Confirmed,
        rules: ["0002#2.2", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C15"],
    },
    DocumentInvalid = "document_invalid" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C16"],
    },
    ChainMismatch = "chain_mismatch" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#3.3", "0002#3.9", "0002#11"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C17"],
    },
    HostNotDelegated = "host_not_delegated" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#3.3", "0002#11"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C18"],
    },
    IdentityMismatch = "identity_mismatch" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#4", "0002#5.4", "0002#11", "0003#41"],
        witness: Witness::Vector(&[57, 61]),
        entries: ["0002-C19", "0003-C30"],
    },
    NotYetValid = "not_yet_valid" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#11"],
        witness: Witness::Vector(&[59]),
        entries: ["0002-C20"],
    },
    Expired = "expired" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#6.1", "0002#6.3", "0002#11", "0003#41", "0004#6", "0005#1"],
        witness: Witness::Vector(&[59, 61]),
        entries: ["0002-C21", "0003-C28", "0004-C04", "0005-C01"],
    },
    BelowRootFloor = "below_root_floor" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#6.6", "0002#11"],
        witness: Witness::Vector(&[59]),
        entries: ["0002-C22"],
    },
    LifetimeExceeded = "lifetime_exceeded" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#5.4", "0002#6.4", "0002#11"],
        witness: Witness::Vector(&[57, 59]),
        entries: ["0002-C23"],
    },
    Revoked = "revoked" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#5.8", "0002#6.3", "0002#11", "0003#41", "0004#6", "0004#8", "0006#7.1"],
        witness: Witness::Vector(&[59, 61]),
        entries: ["0002-C24", "0003-C29", "0004-C03", "0006-C09"],
    },
    VersionFork = "version_fork" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#11"],
        witness: Witness::Vector(&[59]),
        entries: ["0002-C25", "0006-C10"],
    },
    Rollback = "rollback" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#11", "0006#10.3"],
        witness: Witness::Vector(&[59]),
        entries: ["0002-C26", "0006-C11"],
    },
    AppliedRecordInvalid = "applied_record_invalid" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.7", "0002#11", "0003#41"],
        witness: Witness::Vector(&[61]),
        entries: ["0002-C27", "0003-C27"],
    },
    ClockRegressed = "clock_regressed" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#6.1", "0002#11", "0003#41", "0005#8"],
        witness: Witness::Vector(&[59, 61]),
        entries: ["0002-C28", "0003-C26", "0005-C02"],
    },
    ByteOrderMark = "byte_order_mark" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C02"],
    },
    EncodingInvalid = "encoding_invalid" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C03"],
    },
    JsonInvalid = "json_invalid" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C04"],
    },
    JsonTrailingBytes = "json_trailing_bytes" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C05"],
    },
    JsonDuplicateName = "json_duplicate_name" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9", "0003#11"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C06"],
    },
    ProfileInvalid = "profile_invalid" {
        class: Refusal, emitter: Core, detail: [ProfileRule],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#3.3", "0003#9", "0003#12", "0003#40"],
        witness: Witness::Vector(&[57, 58]),
        entries: ["0002-C29", "0003-C07"],
    },
    SchemaUnsupported = "schema_unsupported" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#12"],
        witness: Witness::Vector(&[57, 58]),
        entries: ["0003-C08"],
    },
    MustUnderstandUnknown = "must_understand_unknown" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#12"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C09"],
    },
    EnforcedKeyUnknown = "enforced_key_unknown" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#12"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C10"],
    },
    CapabilityUnknown = "capability_unknown" {
        class: Report, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#12"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C11"],
    },
    AuthUnknown = "auth_unknown" {
        class: Report, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#12", "0004#11"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C12", "0004-C07"],
    },
    LimitUnknown = "limit_unknown" {
        class: Report, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#12", "0003#27"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C13"],
    },
    EndpointInvalid = "endpoint_invalid" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#20"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C14", "0004-C06"],
    },
    EndpointNotCanonical = "endpoint_not_canonical" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#22"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C15"],
    },
    HostNotListed = "host_not_listed" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#22"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C16"],
    },
    RedirectRefused = "redirect_refused" {
        class: Host, emitter: Host, detail: [],
        status: Status::Confirmed,
        rules: ["0003#23"],
        witness: Witness::Waiver(&[4, 5]),
        entries: ["0003-C17"],
    },
    EffortUnsupportedByHost = "effort_unsupported_by_host" {
        class: Host, emitter: Host, detail: [],
        status: Status::Confirmed,
        rules: ["0003#28", "0003#29", "0003#40"],
        witness: Witness::HostData(&[58]),
        entries: ["0003-C18"],
    },
    RoleNotOffered = "role_not_offered" {
        class: Host, emitter: Host, detail: [],
        status: Status::Confirmed,
        rules: ["0003#37"],
        witness: Witness::Waiver(&[4, 5]),
        entries: ["0003-C19"],
    },
    ProviderIdTaken = "provider_id_taken" {
        class: Host, emitter: Host, detail: [],
        status: Status::Confirmed,
        rules: ["0003#39"],
        witness: Witness::Waiver(&[4]),
        entries: ["0003-C20"],
    },
    ResourceUnknown = "resource_unknown" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#41"],
        witness: Witness::Vector(&[61]),
        entries: ["0003-C21"],
    },
    DestinationMismatch = "destination_mismatch" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#41"],
        witness: Witness::Vector(&[61]),
        entries: ["0003-C22"],
    },
    ConsentRequired = "consent_required" {
        class: Refusal, emitter: Core, detail: [],
        status: Status::Confirmed,
        rules: ["0003#41", "0004#8"],
        witness: Witness::Vector(&[61]),
        entries: ["0003-C23", "0004-C05"],
    },
    StateDirUnavailable = "state_dir_unavailable" {
        class: Refusal, emitter: StateLayer, detail: [],
        status: Status::Confirmed,
        rules: ["0006#2.2", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0006-C01"],
    },
    StateDirUntrusted = "state_dir_untrusted" {
        class: Refusal, emitter: StateLayer, detail: [],
        status: Status::Confirmed,
        rules: ["0006#4", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0006-C02"],
    },
    StateLocked = "state_locked" {
        class: Refusal, emitter: StateLayer, detail: [],
        status: Status::Confirmed,
        rules: ["0006#5", "0006#13"],
        witness: Witness::Waiver(&[2]),
        entries: ["0006-C03"],
    },
    StateLockUnsupported = "state_lock_unsupported" {
        class: Refusal, emitter: StateLayer, detail: [],
        status: Status::Confirmed,
        rules: ["0006#5.4", "0006#13"],
        witness: Witness::Waiver(&[2]),
        entries: ["0006-C04"],
    },
    StateFormatUnsupported = "state_format_unsupported" {
        class: Refusal, emitter: StateLayer, detail: [],
        status: Status::Confirmed,
        rules: ["0006#3", "0006#9", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0006-C05"],
    },
    StateCorrupt = "state_corrupt" {
        class: Refusal, emitter: StateLayer, detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.5", "0006#3", "0006#9", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0002-C31", "0006-C06"],
    },
    StateConflict = "state_conflict" {
        class: Refusal, emitter: StateLayer, detail: [ConflictReason],
        status: Status::Confirmed,
        rules: ["0003#41", "0005#2.5", "0005#8", "0006#10", "0006#13"],
        witness: Witness::Vector(&[60, 61]),
        entries: ["0003-C25", "0005-C03", "0006-C07"],
    },
    StateIo = "state_io" {
        class: Refusal, emitter: StateLayer, detail: [PublicationStep],
        status: Status::Confirmed,
        rules: ["0006#7", "0006#13"],
        witness: Witness::Waiver(&[2]),
        entries: ["0006-C08"],
    },
}

/// A refusal a record names without a code: it waits for the owner's
/// answer B1 (record 0007, "What stays open"), which adds its row to the
/// code table of the record that owns the guard. Its vectors are blocked
/// until then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pending {
    /// The name the registry gives the open point: no code, and never
    /// written where a code is expected.
    pub name: &'static str,
    pub decision: &'static str,
    /// The refusal, in the words of record 0007, "What stays open".
    pub refusal: &'static str,
    pub rules: &'static [&'static str],
    /// The code entries of the traceability annex that wait for it.
    pub entries: &'static [&'static str],
}

/// The eight refusals of answer B1, in the order record 0007 lists them.
pub const PENDING: &[Pending] = &[
    Pending {
        name: "usage",
        decision: "B1",
        refusal: "the usage refusal",
        rules: &["0001#3.2", "0001#3.4", "0004#8", "0005#5"],
        entries: &["0001-C01", "0004-C02", "0005-C04"],
    },
    Pending {
        name: "key-binding-mismatch",
        decision: "B1",
        refusal: "the key-binding mismatch of 0004 rule 6",
        rules: &["0004#6"],
        entries: &["0004-C01"],
    },
    Pending {
        name: "state-org-id-invalid",
        decision: "B1",
        refusal: "an invalid organisation identifier at the state layer",
        rules: &["0006#2.4"],
        entries: &[],
    },
    Pending {
        name: "header-member-missing-or-not-string",
        decision: "B1",
        refusal: "a missing or non-string header member",
        rules: &["0002#1.6"],
        entries: &[],
    },
    Pending {
        name: "signature-length",
        decision: "B1",
        refusal: "a signature of another length",
        rules: &["0002#1.10"],
        entries: &[],
    },
    Pending {
        name: "bundle-root-malformed",
        decision: "B1",
        refusal: "a malformed bundle `root`",
        rules: &["0002#3.6"],
        entries: &[],
    },
    Pending {
        name: "view-major-unknown",
        decision: "B1",
        refusal: "an unknown major of the view",
        rules: &["0003#38"],
        entries: &[],
    },
    Pending {
        name: "generation-file-too-large",
        decision: "B1",
        refusal: "a generation file over its bound",
        rules: &["0006#3"],
        entries: &[],
    },
];

impl Pending {
    /// The pending refusal of a name.
    pub fn parse(name: &str) -> Option<&'static Pending> {
        PENDING.iter().find(|pending| pending.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, StrDeserializer};

    fn from_str(code: &str) -> Result<ErrorCode, Error> {
        let deserializer: StrDeserializer<'_, Error> = code.into_deserializer();
        ErrorCode::deserialize(deserializer)
    }

    #[test]
    fn the_registry_holds_the_58_codes_of_the_records() {
        assert_eq!(ErrorCode::ALL.len(), 58);
        for (position, code) in ErrorCode::ALL.iter().enumerate() {
            assert_eq!(code.entry().code, *code);
            assert!(
                ErrorCode::ALL[..position]
                    .iter()
                    .all(|other| other.as_str() != code.as_str()),
                "{} twice",
                code.as_str()
            );
        }
    }

    #[test]
    fn every_code_deserialises_and_an_unknown_string_fails() {
        for code in ErrorCode::ALL {
            assert_eq!(from_str(code.as_str()), Ok(*code));
            assert_eq!(ErrorCode::parse(code.as_str()), Some(*code));
        }
        for unknown in ["", "unknown", "Expired", "expired ", "state-io"] {
            assert!(from_str(unknown).is_err(), "`{unknown}` deserialised");
            assert_eq!(ErrorCode::parse(unknown), None);
        }
    }

    #[test]
    fn a_pending_refusal_is_no_code() {
        for pending in PENDING {
            assert!(ErrorCode::parse(pending.name).is_none(), "{}", pending.name);
            assert_eq!(pending.decision, "B1");
            assert_eq!(Pending::parse(pending.name), Some(pending));
        }
        assert_eq!(PENDING.len(), 8);
    }
}
