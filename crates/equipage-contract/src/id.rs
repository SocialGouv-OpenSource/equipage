//! Identifiers: the versioned identifier of each contract, the stored
//! formats that a record names by an integer member instead, the `typ` of
//! each signed kind, and one row per contract (record 0007, section 6,
//! rule 3): the record that freezes it, its schemas, its operations and
//! its codes. The published forms are the members `identifiers` and
//! `signed_kinds` of `registry/constants.json`, and `registry/contracts.json`,
//! which lint rule 6 compares with these lists both ways. The state of a
//! contract, `frozen` or `open`, is computed by lint rule 11 (b), never
//! stored.

use crate::code::ErrorCode;
use crate::code::ErrorCode as C;

/// What names a contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentifierKind {
    /// A versioned identifier, `equipage.<name>/<major>` (record 0001, rule
    /// 1.1).
    Contract,
    /// A format a record names by a member and its value: the two stored
    /// formats, integers by record 0006, section 3 and record 0002, rule
    /// 5.7, and the envelope, whose format is the `v1` of every `typ`
    /// (record 0002, rule 1.1). Written `<member> <value>`.
    Format,
}

impl IdentifierKind {
    pub const fn word(self) -> &'static str {
        match self {
            IdentifierKind::Contract => "contract",
            IdentifierKind::Format => "format",
        }
    }
}

/// One identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identifier {
    pub identifier: &'static str,
    pub kind: IdentifierKind,
    pub rules: &'static [&'static str],
}

const fn contract(identifier: &'static str, rules: &'static [&'static str]) -> Identifier {
    Identifier {
        identifier,
        kind: IdentifierKind::Contract,
        rules,
    }
}

const fn format(identifier: &'static str, rules: &'static [&'static str]) -> Identifier {
    Identifier {
        identifier,
        kind: IdentifierKind::Format,
        rules,
    }
}

pub const CLI: &str = "equipage.cli/1";
pub const CLI_TEST: &str = "equipage.cli-test/1";
pub const RESOLVED: &str = "equipage.resolved/1";
pub const CONSENT: &str = "equipage.consent/1";
pub const IDENTITY: &str = "equipage.identity/1";
pub const BUNDLE: &str = "equipage.bundle/1";
pub const ROOT: &str = "equipage.root/1";
pub const DELEGATION: &str = "equipage.delegation/1";
pub const PROFILE: &str = "equipage.profile/1";
pub const SNAPSHOT: &str = "equipage.snapshot/1";
pub const RELEASE: &str = "equipage.release/1";
pub const ENVELOPE_FORMAT: &str = "typ v1";
pub const STATE_FORMAT: &str = "state_format 1";
pub const APPLIED_FORMAT: &str = "applied_format 1";

/// Every identifier, in the order of the published registry.
pub const IDENTIFIERS: &[Identifier] = &[
    contract(CLI, &["0001#1.1", "0001#3.2"]),
    contract(CLI_TEST, &["0007#3.5"]),
    contract(RESOLVED, &["0001#1.1", "0003#34"]),
    contract(CONSENT, &["0001#1.1", "0003#42"]),
    contract(IDENTITY, &["0001#1.5", "0002#4.1"]),
    contract(BUNDLE, &["0001#6", "0002#3.6"]),
    contract(ROOT, &["0001#6", "0002#1.1", "0002#3.1"]),
    contract(DELEGATION, &["0001#6", "0002#1.1", "0002#3.2"]),
    contract(PROFILE, &["0001#6", "0002#1.1", "0003#1"]),
    contract(SNAPSHOT, &["0001#6", "0002#1.1", "0002#3.4"]),
    contract(RELEASE, &["0001#6", "0002#1.1", "0002#3.5"]),
    format(ENVELOPE_FORMAT, &["0002#1.1"]),
    format(STATE_FORMAT, &["0006#3"]),
    format(APPLIED_FORMAT, &["0002#5.7"]),
];

/// The table a signed kind's signers and threshold come from (record
/// 0002, rule 1.1): a role of the pinned root, or the delegation of the
/// same bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignerTable {
    RootRole,
    SnapshotRole,
    ReleaseRole,
    Delegation,
}

impl SignerTable {
    /// The role's name in the root (record 0002, rule 3.1), or
    /// `delegation`.
    pub const fn word(self) -> &'static str {
        match self {
            SignerTable::RootRole => "root",
            SignerTable::SnapshotRole => "snapshot",
            SignerTable::ReleaseRole => "release",
            SignerTable::Delegation => "delegation",
        }
    }
}

/// One signed kind of record 0002, rule 1.1, keyed by its `typ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedKind {
    pub typ: &'static str,
    /// The `schema` of its payload, an identifier of [`IDENTIFIERS`].
    pub schema: &'static str,
    pub signer_table: SignerTable,
    pub rules: &'static [&'static str],
}

pub const TYP_ROOT: &str = "equipage-root-v1+json";
pub const TYP_DELEGATION: &str = "equipage-delegation-v1+json";
pub const TYP_PROFILE: &str = "equipage-profile-v1+json";
pub const TYP_SNAPSHOT: &str = "equipage-snapshot-v1+json";
pub const TYP_RELEASE: &str = "equipage-release-v1+json";

/// The five signed kinds, in the order of record 0002, rule 1.1.
pub const SIGNED_KINDS: &[SignedKind] = &[
    SignedKind {
        typ: TYP_ROOT,
        schema: ROOT,
        signer_table: SignerTable::RootRole,
        rules: &["0002#1.1", "0002#1.7"],
    },
    SignedKind {
        typ: TYP_DELEGATION,
        schema: DELEGATION,
        signer_table: SignerTable::RootRole,
        rules: &["0002#1.1", "0002#1.7"],
    },
    SignedKind {
        typ: TYP_PROFILE,
        schema: PROFILE,
        signer_table: SignerTable::Delegation,
        rules: &["0002#1.1", "0002#1.7"],
    },
    SignedKind {
        typ: TYP_SNAPSHOT,
        schema: SNAPSHOT,
        signer_table: SignerTable::SnapshotRole,
        rules: &["0002#1.1", "0002#1.7"],
    },
    SignedKind {
        typ: TYP_RELEASE,
        schema: RELEASE,
        signer_table: SignerTable::ReleaseRole,
        rules: &["0002#1.1", "0002#1.7", "0002#3.5"],
    },
];

/// One contract: an identifier of [`IDENTIFIERS`], the record that freezes
/// it, its schemas (file names under the crate's `schemas/`, written by
/// the ticket that writes each), its operations (record 0007, section 3,
/// rule 3), its codes, and the refusals it waits for, which wait for an
/// owner's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contract {
    pub contract: &'static str,
    pub record: &'static str,
    pub schemas: &'static [&'static str],
    pub operations: &'static [&'static str],
    pub codes: &'static [ErrorCode],
    /// Names of [`crate::code::PENDING`].
    pub pending: &'static [&'static str],
}

/// One row per contract. `equipage.release/1` has none: record 0002, rule
/// 3.5 fixes its name, `typ`, role and envelope and nothing else, and a
/// later record defines it.
pub const CONTRACTS: &[Contract] = &[
    Contract {
        contract: ENVELOPE_FORMAT,
        record: "0002",
        schemas: &["envelope.schema.json", "protected-header.schema.json"],
        operations: &["verify/bundle", "verify/primitive"],
        codes: &[
            C::ByteOrderMark,
            C::EncodingInvalid,
            C::JsonInvalid,
            C::JsonTrailingBytes,
            C::JsonDuplicateName,
            C::EnvelopeInvalid,
            C::HeaderUnprotected,
            C::HeaderMemberForbidden,
            C::HeaderMemberInvalid,
            C::TypMismatch,
            C::AlgUnsupported,
            C::KidUnknown,
            C::AlgKeyMismatch,
            C::SignatureDuplicate,
            C::SignerIncomplete,
            C::SignatureInvalid,
            C::ThresholdNotMet,
        ],
        pending: &[],
    },
    Contract {
        contract: BUNDLE,
        record: "0002",
        schemas: &["bundle.schema.json"],
        operations: &["verify/bundle", "state/import"],
        codes: &[
            C::DocumentTooLarge,
            C::ByteOrderMark,
            C::EncodingInvalid,
            C::JsonInvalid,
            C::JsonTrailingBytes,
            C::JsonDuplicateName,
            C::BundleInvalid,
            C::RootMismatch,
            C::ChainMismatch,
            C::Rollback,
        ],
        pending: &[],
    },
    Contract {
        contract: ROOT,
        record: "0002",
        schemas: &["root.schema.json"],
        operations: &["verify/table"],
        codes: &[
            C::DocumentTooLarge,
            C::ByteOrderMark,
            C::EncodingInvalid,
            C::JsonInvalid,
            C::JsonTrailingBytes,
            C::JsonDuplicateName,
            C::DocumentInvalid,
            C::SignerTableInvalid,
            C::NotYetValid,
            C::Expired,
        ],
        pending: &[],
    },
    Contract {
        contract: DELEGATION,
        record: "0002",
        schemas: &["delegation.schema.json"],
        operations: &["verify/bundle"],
        codes: &[
            C::DocumentTooLarge,
            C::ByteOrderMark,
            C::EncodingInvalid,
            C::JsonInvalid,
            C::JsonTrailingBytes,
            C::JsonDuplicateName,
            C::DocumentInvalid,
            C::SignerTableInvalid,
            C::LifetimeExceeded,
            C::ChainMismatch,
            C::IdentityMismatch,
            C::NotYetValid,
            C::Expired,
            C::VersionFork,
            C::Revoked,
        ],
        pending: &[],
    },
    Contract {
        contract: PROFILE,
        record: "0003",
        schemas: &["profile.schema.json"],
        operations: &["verify/bundle", "resolve"],
        codes: &[
            C::DocumentTooLarge,
            C::ByteOrderMark,
            C::EncodingInvalid,
            C::JsonInvalid,
            C::JsonTrailingBytes,
            C::JsonDuplicateName,
            C::ProfileInvalid,
            C::SchemaUnsupported,
            C::MustUnderstandUnknown,
            C::EnforcedKeyUnknown,
            C::CapabilityUnknown,
            C::AuthUnknown,
            C::LimitUnknown,
            C::EndpointInvalid,
            C::EndpointNotCanonical,
            C::HostNotListed,
            C::HostNotDelegated,
            C::ChainMismatch,
            C::LifetimeExceeded,
            C::EffortUnsupportedByHost,
            C::NotYetValid,
            C::Expired,
            C::VersionFork,
            C::Revoked,
        ],
        pending: &[],
    },
    Contract {
        contract: SNAPSHOT,
        record: "0002",
        schemas: &["snapshot.schema.json"],
        operations: &["verify/bundle", "state/import"],
        codes: &[
            C::DocumentTooLarge,
            C::ByteOrderMark,
            C::EncodingInvalid,
            C::JsonInvalid,
            C::JsonTrailingBytes,
            C::JsonDuplicateName,
            C::DocumentInvalid,
            C::NotYetValid,
            C::Expired,
            C::BelowRootFloor,
            C::LifetimeExceeded,
            C::Revoked,
            C::VersionFork,
            C::Rollback,
            C::ChainMismatch,
        ],
        pending: &[],
    },
    Contract {
        contract: RESOLVED,
        record: "0003",
        schemas: &["resolved.schema.json"],
        operations: &["resolve", "id.slug", "endpoint.canonical", "endpoint.equal"],
        codes: &[
            C::CapabilityUnknown,
            C::AuthUnknown,
            C::LimitUnknown,
            C::EndpointInvalid,
            C::RedirectRefused,
            C::RoleNotOffered,
            C::ProviderIdTaken,
            C::ClockRegressed,
            C::ViewUnsupported,
        ],
        pending: &[],
    },
    Contract {
        contract: CONSENT,
        record: "0003",
        schemas: &["consent.schema.json", "consent-record.schema.json"],
        operations: &["consent.cover", "admit"],
        codes: &[C::ConsentRequired],
        pending: &[],
    },
    Contract {
        contract: IDENTITY,
        record: "0002",
        schemas: &["identity.schema.json"],
        operations: &["bind", "admit", "state/apply", "state/import"],
        codes: &[C::IdentityMismatch],
        pending: &[],
    },
    Contract {
        contract: APPLIED_FORMAT,
        record: "0002",
        schemas: &[
            "applied-record.schema.json",
            "bind-answer.schema.json",
            "admission-answer.schema.json",
        ],
        operations: &["admit", "state/apply", "bind"],
        codes: &[
            C::AppliedRecordInvalid,
            C::RootMismatch,
            C::IdentityMismatch,
            C::Expired,
            C::Revoked,
            C::ClockRegressed,
            C::ResourceUnknown,
            C::DestinationMismatch,
            C::StateConflict,
            C::KeyBindingMismatch,
        ],
        pending: &[],
    },
    Contract {
        contract: STATE_FORMAT,
        record: "0006",
        schemas: &[
            "generation-file.schema.json",
            "publication-answer.schema.json",
            "read-answer.schema.json",
            "list-answer.schema.json",
        ],
        operations: &[
            "state/import",
            "state/read",
            "state/list",
            "state/verdict",
            "state/continuity",
            "state/tree",
            "state/apply",
        ],
        codes: &[
            C::StateDirUnavailable,
            C::StateDirUntrusted,
            C::StateLocked,
            C::StateLockUnsupported,
            C::StateFormatUnsupported,
            C::StateCorrupt,
            C::StateConflict,
            C::StateIo,
            C::StateOrgInvalid,
            C::StatePositionChanged,
            C::StateReadFailed,
            C::DocumentTooLarge,
            C::Revoked,
            C::ClockRegressed,
            C::VersionFork,
            C::Rollback,
        ],
        pending: &[],
    },
    Contract {
        contract: CLI,
        record: "0001",
        schemas: &["cli.schema.json"],
        operations: &[],
        codes: &[
            C::UsageInvalid,
            C::DocumentTooLarge,
            C::AppliedRecordInvalid,
        ],
        pending: &[],
    },
    Contract {
        contract: CLI_TEST,
        record: "0007",
        schemas: &["cli-test.schema.json"],
        operations: &["cli.surface"],
        codes: &[C::UsageInvalid],
        pending: &[],
    },
];

/// The identifier of a published string.
pub fn identifier(text: &str) -> Option<&'static Identifier> {
    IDENTIFIERS.iter().find(|entry| entry.identifier == text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::Pending;

    #[test]
    fn every_contract_and_signed_kind_names_a_known_identifier() {
        for row in CONTRACTS {
            assert!(identifier(row.contract).is_some(), "{}", row.contract);
            for name in row.pending {
                assert!(Pending::parse(name).is_some(), "{name}");
            }
        }
        for kind in SIGNED_KINDS {
            assert_eq!(
                identifier(kind.schema).map(|entry| entry.kind),
                Some(IdentifierKind::Contract)
            );
        }
    }

    /// The codes record 0002 gives every signed kind, each by the rule
    /// that says so: rule 1.11 reads each payload within its bound and
    /// under the JSON rows of record 0003, rule 9; rule 5.4 judges the
    /// dates of the root, the delegation, the profile and the snapshot.
    /// The envelope's own codes (rules 1.2 to 1.10, 2.4) belong to the row
    /// of the envelope format, which every signed kind travels in.
    const EVERY_SIGNED_KIND: [(ErrorCode, &str); 8] = [
        (C::DocumentTooLarge, "0002#1.11"),
        (C::ByteOrderMark, "0002#1.11"),
        (C::EncodingInvalid, "0002#1.11"),
        (C::JsonInvalid, "0002#1.11"),
        (C::JsonTrailingBytes, "0002#1.11"),
        (C::JsonDuplicateName, "0002#1.11"),
        (C::NotYetValid, "0002#5.4"),
        (C::Expired, "0002#5.4"),
    ];

    #[test]
    fn every_signed_kind_with_a_row_names_the_codes_of_every_signed_kind() {
        let mut rows = 0;
        for kind in SIGNED_KINDS {
            let Some(row) = CONTRACTS.iter().find(|row| row.contract == kind.schema) else {
                assert_eq!(kind.schema, RELEASE, "only the release manifest has no row");
                continue;
            };
            rows += 1;
            for (code, rule) in EVERY_SIGNED_KIND {
                assert!(
                    row.codes.contains(&code),
                    "{} does not name `{}`, which {rule} gives every signed kind",
                    row.contract,
                    code.as_str()
                );
            }
        }
        assert_eq!(rows, 4, "root, delegation, profile and snapshot");
        let envelope = CONTRACTS
            .iter()
            .find(|row| row.contract == ENVELOPE_FORMAT)
            .expect("the row of the envelope format");
        for code in [
            C::EnvelopeInvalid,
            C::HeaderUnprotected,
            C::HeaderMemberForbidden,
            C::HeaderMemberInvalid,
            C::TypMismatch,
            C::AlgUnsupported,
            C::KidUnknown,
            C::AlgKeyMismatch,
            C::SignatureDuplicate,
            C::SignerIncomplete,
            C::SignatureInvalid,
            C::ThresholdNotMet,
        ] {
            assert!(envelope.codes.contains(&code), "{}", code.as_str());
        }
    }

    /// The codes of the command surface are exactly the codes the binary
    /// emits: the usage refusal, and the two refusals of the descriptor
    /// that hands the binary an applied record (record 0002, rule 5.7). A
    /// code of the core reaches a host through the binary without being
    /// the surface's own.
    #[test]
    fn the_codes_of_the_command_surface_are_the_codes_the_binary_emits() {
        use crate::code::Emitter;
        use alloc::vec::Vec;
        let cli = CONTRACTS
            .iter()
            .find(|row| row.contract == CLI)
            .expect("the row of the command surface");
        let emitted: Vec<ErrorCode> = ErrorCode::ALL
            .iter()
            .copied()
            .filter(|code| code.entry().emitter.contains(&Emitter::Binary))
            .collect();
        let mut row: Vec<ErrorCode> = cli.codes.to_vec();
        row.sort_by_key(|code| code.as_str());
        let mut expected = emitted.clone();
        expected.sort_by_key(|code| code.as_str());
        assert_eq!(
            row, expected,
            "the row of {CLI} and the codes whose emitter is the binary"
        );
        assert_eq!(
            emitted.len(),
            3,
            "usage_invalid and the two of the descriptor"
        );
    }

    #[test]
    fn every_code_belongs_to_a_contract() {
        for code in ErrorCode::ALL {
            assert!(
                CONTRACTS.iter().any(|row| row.codes.contains(code)),
                "{} belongs to no contract",
                code.as_str()
            );
        }
    }
}
