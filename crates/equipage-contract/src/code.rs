//! The closed registry of error codes (record 0001, rule 1.3), its Rust
//! form. [`codes!`] is the one list: it defines [`ErrorCode`], whose serde
//! names are the codes, and the entry of each code, with its class, its
//! emitters, the shape of its detail, its status, the rules that name
//! it, its witness and the lines of the traceability annex of record 0007
//! that point at it. The published form is `registry/errors.json`, which
//! lint rule 6 of record 0007, section 6, compares with this one both ways.
//!
//! The 65 codes are those records 0002 (section 11), 0003 (rule 40) and
//! 0006 (section 13) name, and the five the owner's answer B1 of record
//! 0007 adds to records 0001, 0002, 0003, 0004 and 0006; their spellings
//! are accepted with those records and that answer. A refusal a record
//! leaves unnamed would have no code here: it would be a [`Pending`] entry
//! that waits for the owner's answer, and no spelling is guessed for it.
//! None waits.

use serde::{Deserialize, Serialize};

use crate::Status;
use crate::detail::DetailShape;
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Emitter {
    /// `equipage-core` (record 0001, section 2).
    Core,
    /// The state layer of record 0006, in `equipage-host-std`.
    StateLayer,
    /// A host's adapter.
    Host,
    /// The binary `equipage` itself, before the core is called: its
    /// argument handling (record 0001, section 3) and its read of the
    /// descriptor that hands it an applied record (record 0002, rule 5.7).
    Binary,
}

impl Emitter {
    pub const fn word(self) -> &'static str {
        match self {
            Emitter::Core => "core",
            Emitter::StateLayer => "state-layer",
            Emitter::Host => "host",
            Emitter::Binary => "binary",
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
    /// The code that answers with it: a set of one emitter or more, each
    /// once, in the order of [`Emitter`]. Two codes have more than one.
    /// `document_too_large` has three: the core for a signed document, the
    /// state layer for the generation file (record 0006, sections 3 and
    /// 13) and the binary for the descriptor of an applied record (record
    /// 0002, rule 5.7). `applied_record_invalid` has two: the core for a
    /// record that is not one, the binary for a descriptor named but empty,
    /// closed or not one JSON value (record 0002, rule 5.7).
    pub emitter: &'static [Emitter],
    /// The shape of the detail the code carries: a word of a vocabulary,
    /// the object of `state_io`, or the consent entry of
    /// `consent_required`; `None` when it carries none.
    pub detail: Option<DetailShape>,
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
    (Publication) => {
        Some(DetailShape::Publication)
    };
    (Consent) => {
        Some(DetailShape::Consent)
    };
    ($vocabulary:ident) => {
        Some(DetailShape::Word(Vocabulary::$vocabulary))
    };
}

macro_rules! codes {
    ($(
        $variant:ident = $code:literal {
            class: $class:ident, emitter: [$($emitter:ident),+], detail: [$($detail:ident)?],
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
                        emitter: &[$(Emitter::$emitter),+],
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
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#3.6", "0002#3.7", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C01"],
    },
    RootMismatch = "root_mismatch" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#3.6", "0002#5.7", "0002#8.5", "0002#11", "0003#41"],
        witness: Witness::Vector(&[56, 59, 61]),
        entries: ["0002-C02", "0003-C24"],
    },
    EnvelopeInvalid = "envelope_invalid" {
        class: Refusal, emitter: [Core], detail: [EnvelopeRule],
        status: Status::Confirmed,
        rules: ["0002#1.2", "0002#1.3", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C03"],
    },
    HeaderUnprotected = "header_unprotected" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.5", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C04"],
    },
    HeaderMemberForbidden = "header_member_forbidden" {
        class: Refusal, emitter: [Core], detail: [HeaderMember],
        status: Status::Confirmed,
        rules: ["0002#1.6", "0002#7.5", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C05"],
    },
    HeaderMemberInvalid = "header_member_invalid" {
        class: Refusal, emitter: [Core], detail: [HeaderRequiredMember],
        status: Status::Confirmed,
        rules: ["0002#1.6", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C32"],
    },
    DocumentTooLarge = "document_too_large" {
        class: Refusal, emitter: [Core, StateLayer, Binary], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#5.7", "0002#11", "0003#9", "0006#3", "0006#13"],
        witness: Witness::Vector(&[57, 60]),
        entries: ["0002-C06", "0003-C01", "0006-C13"],
    },
    TypMismatch = "typ_mismatch" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.7", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C07"],
    },
    AlgUnsupported = "alg_unsupported" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.8", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C08"],
    },
    KidUnknown = "kid_unknown" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.a", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C09"],
    },
    AlgKeyMismatch = "alg_key_mismatch" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.b", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C10"],
    },
    SignatureDuplicate = "signature_duplicate" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.c", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C11"],
    },
    SignerIncomplete = "signer_incomplete" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.d", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C12"],
    },
    SignatureInvalid = "signature_invalid" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.10", "0002#2.4.e", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C13"],
    },
    ThresholdNotMet = "threshold_not_met" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#2.4.f", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C14"],
    },
    SignerTableInvalid = "signer_table_invalid" {
        class: Refusal, emitter: [Core], detail: [SignerTableBound],
        status: Status::Confirmed,
        rules: ["0002#2.2", "0002#11"],
        witness: Witness::Vector(&[56]),
        entries: ["0002-C15"],
    },
    DocumentInvalid = "document_invalid" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C16"],
    },
    ChainMismatch = "chain_mismatch" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#3.3", "0002#3.9", "0002#11"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C17"],
    },
    HostNotDelegated = "host_not_delegated" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#3.3", "0002#11"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C18"],
    },
    IdentityMismatch = "identity_mismatch" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#4", "0002#5.4", "0002#11", "0003#41"],
        witness: Witness::Vector(&[57, 61]),
        entries: ["0002-C19", "0003-C30"],
    },
    NotYetValid = "not_yet_valid" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#11"],
        witness: Witness::Vector(&[59]),
        entries: ["0002-C20"],
    },
    Expired = "expired" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#6.1", "0002#6.3", "0002#11", "0003#41", "0004#6", "0005#1"],
        witness: Witness::Vector(&[59, 61]),
        entries: ["0002-C21", "0003-C28", "0004-C04", "0005-C01"],
    },
    BelowRootFloor = "below_root_floor" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#6.6", "0002#11"],
        witness: Witness::Vector(&[59]),
        entries: ["0002-C22"],
    },
    LifetimeExceeded = "lifetime_exceeded" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#5.4", "0002#6.4", "0002#11"],
        witness: Witness::Vector(&[57, 59]),
        entries: ["0002-C23"],
    },
    Revoked = "revoked" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#5.8", "0002#6.3", "0002#11", "0003#41", "0004#6", "0004#8", "0006#7.1"],
        witness: Witness::Vector(&[59, 61]),
        entries: ["0002-C24", "0003-C29", "0004-C03", "0006-C09"],
    },
    VersionFork = "version_fork" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#11"],
        witness: Witness::Vector(&[59]),
        entries: ["0002-C25", "0006-C10"],
    },
    Rollback = "rollback" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.4", "0002#11", "0006#10.3"],
        witness: Witness::Vector(&[59]),
        entries: ["0002-C26", "0006-C11"],
    },
    AppliedRecordInvalid = "applied_record_invalid" {
        class: Refusal, emitter: [Core, Binary], detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.7", "0002#11", "0003#41"],
        witness: Witness::Vector(&[61]),
        entries: ["0002-C27", "0003-C27"],
    },
    ClockRegressed = "clock_regressed" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#6.1", "0002#11", "0003#41", "0005#8"],
        witness: Witness::Vector(&[59, 61]),
        entries: ["0002-C28", "0003-C26", "0005-C02"],
    },
    ByteOrderMark = "byte_order_mark" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C02"],
    },
    EncodingInvalid = "encoding_invalid" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C03"],
    },
    JsonInvalid = "json_invalid" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C04"],
    },
    JsonTrailingBytes = "json_trailing_bytes" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C05"],
    },
    JsonDuplicateName = "json_duplicate_name" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#11", "0003#9", "0003#11"],
        witness: Witness::Vector(&[57]),
        entries: ["0002-C30", "0003-C06"],
    },
    ProfileInvalid = "profile_invalid" {
        class: Refusal, emitter: [Core], detail: [ProfileRule],
        status: Status::Confirmed,
        rules: ["0002#1.11", "0002#3.3", "0003#9", "0003#12", "0003#40"],
        witness: Witness::Vector(&[57, 58]),
        entries: ["0002-C29", "0003-C07"],
    },
    SchemaUnsupported = "schema_unsupported" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#12"],
        witness: Witness::Vector(&[57, 58]),
        entries: ["0003-C08"],
    },
    MustUnderstandUnknown = "must_understand_unknown" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#12"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C09"],
    },
    EnforcedKeyUnknown = "enforced_key_unknown" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#12"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C10"],
    },
    CapabilityUnknown = "capability_unknown" {
        class: Report, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#12"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C11"],
    },
    AuthUnknown = "auth_unknown" {
        class: Report, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#12", "0004#11"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C12", "0004-C07"],
    },
    LimitUnknown = "limit_unknown" {
        class: Report, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#12", "0003#27"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C13"],
    },
    EndpointInvalid = "endpoint_invalid" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#20"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C14", "0004-C06"],
    },
    EndpointNotCanonical = "endpoint_not_canonical" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#22"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C15"],
    },
    HostNotListed = "host_not_listed" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#22"],
        witness: Witness::Vector(&[58]),
        entries: ["0003-C16"],
    },
    RedirectRefused = "redirect_refused" {
        class: Host, emitter: [Host], detail: [],
        status: Status::Confirmed,
        rules: ["0003#23"],
        witness: Witness::Waiver(&[4, 5]),
        entries: ["0003-C17"],
    },
    EffortUnsupportedByHost = "effort_unsupported_by_host" {
        class: Host, emitter: [Host], detail: [],
        status: Status::Confirmed,
        rules: ["0003#28", "0003#29", "0003#40"],
        witness: Witness::HostData(&[58]),
        entries: ["0003-C18"],
    },
    RoleNotOffered = "role_not_offered" {
        class: Host, emitter: [Host], detail: [],
        status: Status::Confirmed,
        rules: ["0003#37"],
        witness: Witness::Waiver(&[4, 5]),
        entries: ["0003-C19"],
    },
    ProviderIdTaken = "provider_id_taken" {
        class: Host, emitter: [Host], detail: [],
        status: Status::Confirmed,
        rules: ["0003#39"],
        witness: Witness::Waiver(&[4]),
        entries: ["0003-C20"],
    },
    ViewUnsupported = "view_unsupported" {
        class: Host, emitter: [Host], detail: [],
        status: Status::Confirmed,
        rules: ["0003#38"],
        witness: Witness::Waiver(&[4, 5]),
        entries: ["0003-C31"],
    },
    ResourceUnknown = "resource_unknown" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#41"],
        witness: Witness::Vector(&[61]),
        entries: ["0003-C21"],
    },
    DestinationMismatch = "destination_mismatch" {
        class: Refusal, emitter: [Core], detail: [],
        status: Status::Confirmed,
        rules: ["0003#41"],
        witness: Witness::Vector(&[61]),
        entries: ["0003-C22"],
    },
    ConsentRequired = "consent_required" {
        class: Refusal, emitter: [Core], detail: [Consent],
        status: Status::Confirmed,
        rules: ["0003#41", "0004#8"],
        witness: Witness::Vector(&[61]),
        entries: ["0003-C23", "0004-C05"],
    },
    StateDirUnavailable = "state_dir_unavailable" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0006#2.2", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0006-C01"],
    },
    StateDirUntrusted = "state_dir_untrusted" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0006#4", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0006-C02"],
    },
    StateLocked = "state_locked" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0006#5", "0006#13"],
        witness: Witness::Waiver(&[2]),
        entries: ["0006-C03"],
    },
    StateLockUnsupported = "state_lock_unsupported" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0006#5.4", "0006#13"],
        witness: Witness::Waiver(&[2]),
        entries: ["0006-C04"],
    },
    StateFormatUnsupported = "state_format_unsupported" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0006#3", "0006#9", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0006-C05"],
    },
    StateCorrupt = "state_corrupt" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0002#5.5", "0006#3", "0006#9", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0002-C31", "0006-C06"],
    },
    StateConflict = "state_conflict" {
        class: Refusal, emitter: [StateLayer], detail: [ConflictReason],
        status: Status::Confirmed,
        rules: ["0003#41", "0005#2.5", "0005#8", "0006#10", "0006#13"],
        witness: Witness::Vector(&[60, 61]),
        entries: ["0003-C25", "0005-C03", "0006-C07"],
    },
    StateIo = "state_io" {
        class: Refusal, emitter: [StateLayer], detail: [Publication],
        status: Status::Confirmed,
        rules: ["0006#7", "0006#13"],
        witness: Witness::Waiver(&[2]),
        entries: ["0006-C08"],
    },
    StateOrgInvalid = "state_org_invalid" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0006#2.4", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0006-C12"],
    },
    StatePositionChanged = "state_position_changed" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0006#6.5", "0006#13"],
        witness: Witness::Vector(&[60]),
        entries: ["0006-C14"],
    },
    StateReadFailed = "state_read_failed" {
        class: Refusal, emitter: [StateLayer], detail: [],
        status: Status::Confirmed,
        rules: ["0006#6.8", "0006#13"],
        witness: Witness::Waiver(&[2]),
        entries: ["0006-C15"],
    },
    UsageInvalid = "usage_invalid" {
        class: Refusal, emitter: [Binary], detail: [],
        status: Status::Confirmed,
        rules: ["0001#3.2", "0001#3.4", "0004#8", "0005#5"],
        witness: Witness::Vector(&[52]),
        entries: ["0001-C01", "0004-C02", "0005-C04"],
    },
    KeyBindingMismatch = "key_binding_mismatch" {
        class: Host, emitter: [Host], detail: [],
        status: Status::Confirmed,
        rules: ["0004#6"],
        witness: Witness::Waiver(&[4, 5]),
        entries: ["0004-C01"],
    },
}

/// A refusal a record names without a code: it waits for an owner's
/// answer of record 0007, "What stays open", which adds its row to the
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

/// The refusals that wait for a name: none, since the owner's answer B1
/// named the eight that waited.
pub const PENDING: &[Pending] = &[];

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
    fn the_registry_holds_the_65_codes_of_the_records() {
        assert_eq!(ErrorCode::ALL.len(), 65);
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
    fn the_codes_of_answer_b1_are_named_and_none_waits() {
        assert!(PENDING.is_empty());
        for (code, class, emitter, rules) in [
            (
                "usage_invalid",
                Class::Refusal,
                Emitter::Binary,
                &["0001#3.2", "0001#3.4", "0004#8", "0005#5"][..],
            ),
            (
                "key_binding_mismatch",
                Class::Host,
                Emitter::Host,
                &["0004#6"][..],
            ),
            (
                "state_org_invalid",
                Class::Refusal,
                Emitter::StateLayer,
                &["0006#2.4", "0006#13"][..],
            ),
            (
                "header_member_invalid",
                Class::Refusal,
                Emitter::Core,
                &["0002#1.6", "0002#11"][..],
            ),
            (
                "view_unsupported",
                Class::Host,
                Emitter::Host,
                &["0003#38"][..],
            ),
        ] {
            let entry = ErrorCode::parse(code).expect(code).entry();
            assert_eq!(
                (entry.class, entry.emitter, entry.rules),
                (class, &[emitter][..], rules),
                "{code}"
            );
            assert_eq!(entry.status, Status::Confirmed, "{code}");
        }
        assert_eq!(
            ErrorCode::HeaderMemberInvalid.entry().detail,
            Some(DetailShape::Word(Vocabulary::HeaderRequiredMember))
        );
        // The refusal of the last check of an admission carries the entry
        // no consent covers (0003#41, as the answer on the plan of #51
        // amends it); no other code carries an entry.
        for code in ErrorCode::ALL {
            assert_eq!(
                code.entry().detail == Some(DetailShape::Consent),
                *code == ErrorCode::ConsentRequired,
                "{}",
                code.as_str()
            );
        }
        for (code, rule) in [
            (ErrorCode::SignatureInvalid, "0002#1.10"),
            (ErrorCode::BundleInvalid, "0002#3.7"),
            (ErrorCode::DocumentTooLarge, "0006#3"),
            // The descriptor of an applied record over its bound (0002#5.7,
            // as the answer on the plan of #52 amends it).
            (ErrorCode::DocumentTooLarge, "0002#5.7"),
        ] {
            assert!(
                code.entry().rules.contains(&rule),
                "{}: {rule}",
                code.as_str()
            );
        }
        assert_eq!(Emitter::Binary.word(), "binary");
    }

    #[test]
    fn each_code_names_a_set_of_emitters_and_only_the_descriptor_codes_have_more_than_one() {
        for code in ErrorCode::ALL {
            let emitters = code.entry().emitter;
            assert!(!emitters.is_empty(), "{} has no emitter", code.as_str());
            assert!(
                emitters.windows(2).all(|pair| pair[0] < pair[1]),
                "{}: each emitter once, in order",
                code.as_str()
            );
            if *code == ErrorCode::DocumentTooLarge {
                assert_eq!(
                    emitters,
                    [Emitter::Core, Emitter::StateLayer, Emitter::Binary]
                );
            } else if *code == ErrorCode::AppliedRecordInvalid {
                assert_eq!(emitters, [Emitter::Core, Emitter::Binary]);
            } else {
                assert_eq!(emitters.len(), 1, "{}", code.as_str());
            }
        }
    }
}
