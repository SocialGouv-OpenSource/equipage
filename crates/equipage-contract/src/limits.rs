//! The constants of format version 1: bounds, lifetimes, the tolerance on
//! the clock, the algorithm set, signature and key lengths, the bounds of
//! record 0006, and the role names of the first slice as an open list.
//! [`CONSTANTS`] is the one list; the published form is the member
//! `constants` of `registry/constants.json`, which lint rule 6 compares
//! with it both ways. A boundary vector names one of them (record 0007,
//! section 3, rule 2, row `bound`), and lint rule 12 measures its length.
//!
//! The values are those the records state; the records that call them
//! proposals are accepted with what they propose. A bound counted in
//! characters counts Unicode scalar values (record 0003, rule 10), and
//! lint rule 12 measures it on a string by that count.

use crate::Status;

/// A day, in seconds (record 0002, rule 1.11).
pub const DAY_SECONDS: u64 = 86_400;

/// The unit a constant counts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Bytes,
    /// Characters: Unicode scalar values, that is, code points other than
    /// a surrogate; neither bytes of UTF-8 nor UTF-16 units (record 0003,
    /// rule 10).
    Characters,
    Seconds,
    /// A count of signers.
    Signers,
    /// A version number of a format or of a capability.
    Version,
    /// An integer value of a JSON number.
    Integer,
}

impl Unit {
    pub const fn word(self) -> &'static str {
        match self {
            Unit::Bytes => "bytes",
            Unit::Characters => "characters",
            Unit::Seconds => "seconds",
            Unit::Signers => "signers",
            Unit::Version => "version",
            Unit::Integer => "integer",
        }
    }
}

/// The value of a constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    /// One integer, in its unit.
    Integer(u64, Unit),
    /// A closed list of words: nothing outside it is accepted.
    Closed(&'static [&'static str]),
    /// An open list of words: a word outside it still validates (record
    /// 0003, rule 12, row "A role name it does not know").
    Open(&'static [&'static str]),
}

/// One constant of format version 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Constant {
    /// Its name in the published registry, which a vector's `bound` names.
    pub name: &'static str,
    pub value: Value,
    pub rules: &'static [&'static str],
    pub status: Status,
}

pub const BUNDLE_MAX_BYTES: u64 = 131_072;
pub const PROFILE_PAYLOAD_MAX_BYTES: u64 = 32_768;
pub const DELEGATION_PAYLOAD_MAX_BYTES: u64 = 32_768;
pub const SNAPSHOT_PAYLOAD_MAX_BYTES: u64 = 4_096;
pub const ROOT_PAYLOAD_MAX_BYTES: u64 = 65_536;
/// The bound of the inherited descriptor that hands an applied record to
/// the binary, checked before parsing: over it, `document_too_large`
/// (record 0002, rule 5.7).
pub const APPLIED_RECORD_DESCRIPTOR_MAX_BYTES: u64 = 262_144;
pub const GENERATION_FILE_MAX_BYTES: u64 = 262_144;
pub const GENERATION_WRITER_MAX_BYTES: u64 = 64;
pub const STATE_LOCK_WAIT_SECONDS: u64 = 10;
pub const ENDPOINT_INPUT_MAX_BYTES: u64 = 1_024;
pub const ENDPOINT_HOST_MAX_BYTES: u64 = 253;
pub const ENDPOINT_LABEL_MAX_BYTES: u64 = 63;
pub const IDENTIFIER_MAX_BYTES: u64 = 63;
pub const MODEL_ID_MAX_BYTES: u64 = 200;
pub const DOTTED_NAME_MAX_BYTES: u64 = 64;
pub const EXTENSION_KEY_MAX_BYTES: u64 = 128;
pub const RESOURCE_LABEL_MAX_CHARACTERS: u64 = 64;
pub const ORGANISATION_NAME_MAX_CHARACTERS: u64 = 128;
pub const NOTICE_TEXT_MAX_CHARACTERS: u64 = 2_000;
pub const INTEGER_MAX: u64 = (1 << 53) - 1;
pub const SNAPSHOT_LIFETIME_MAX_SECONDS: u64 = 45 * DAY_SECONDS;
pub const PROFILE_LIFETIME_MAX_SECONDS: u64 = 180 * DAY_SECONDS;
pub const DELEGATION_LIFETIME_MAX_SECONDS: u64 = 397 * DAY_SECONDS;
pub const CLOCK_TOLERANCE_SECONDS: u64 = 5 * 60;
pub const SIGNATURE_BYTES_ML_DSA_87: u64 = 4_627;
pub const SIGNATURE_BYTES_ES384: u64 = 96;
pub const PUBLIC_KEY_BYTES_ML_DSA_87: u64 = 2_592;
pub const PUBLIC_KEY_BYTES_ES384: u64 = 97;
pub const ROOT_ROLE_SIGNERS: u64 = 3;
pub const ROOT_ROLE_THRESHOLD: u64 = 2;
pub const STATE_FORMAT: u64 = 1;
pub const APPLIED_FORMAT: u64 = 1;
pub const LLM_GATEWAY_VERSION: u64 = 1;
/// The algorithm set, never read from a document, a parent or a caller
/// (record 0002, rule 1.8).
pub const ALGORITHMS: &[&str] = &["ML-DSA-87", "ES384"];
/// The role names of the first slice, an open list (record 0003, rule 27).
pub const ROLE_NAMES: &[&str] = &["digest.fast", "agent.reasoning", "agent.classifier"];

const fn bytes(name: &'static str, value: u64, rules: &'static [&'static str]) -> Constant {
    integer(name, value, Unit::Bytes, rules)
}

const fn integer(
    name: &'static str,
    value: u64,
    unit: Unit,
    rules: &'static [&'static str],
) -> Constant {
    Constant {
        name,
        value: Value::Integer(value, unit),
        rules,
        status: Status::Confirmed,
    }
}

const fn characters(name: &'static str, value: u64, rules: &'static [&'static str]) -> Constant {
    integer(name, value, Unit::Characters, rules)
}

/// Every constant of format version 1, in the order of the published
/// registry.
pub const CONSTANTS: &[Constant] = &[
    bytes(
        "bundle_max_bytes",
        BUNDLE_MAX_BYTES,
        &["0002#1.11", "0002#3.8"],
    ),
    bytes(
        "profile_payload_max_bytes",
        PROFILE_PAYLOAD_MAX_BYTES,
        &["0002#1.11", "0003#9"],
    ),
    bytes(
        "delegation_payload_max_bytes",
        DELEGATION_PAYLOAD_MAX_BYTES,
        &["0002#1.11"],
    ),
    bytes(
        "snapshot_payload_max_bytes",
        SNAPSHOT_PAYLOAD_MAX_BYTES,
        &["0002#1.11"],
    ),
    bytes(
        "root_payload_max_bytes",
        ROOT_PAYLOAD_MAX_BYTES,
        &["0002#1.11"],
    ),
    bytes(
        "applied_record_descriptor_max_bytes",
        APPLIED_RECORD_DESCRIPTOR_MAX_BYTES,
        &["0002#5.7"],
    ),
    bytes(
        "generation_file_max_bytes",
        GENERATION_FILE_MAX_BYTES,
        &["0006#3"],
    ),
    bytes(
        "generation_writer_max_bytes",
        GENERATION_WRITER_MAX_BYTES,
        &["0006#3"],
    ),
    integer(
        "state_lock_wait_seconds",
        STATE_LOCK_WAIT_SECONDS,
        Unit::Seconds,
        &["0006#5.4"],
    ),
    bytes(
        "endpoint_input_max_bytes",
        ENDPOINT_INPUT_MAX_BYTES,
        &["0003#20"],
    ),
    bytes(
        "endpoint_host_max_bytes",
        ENDPOINT_HOST_MAX_BYTES,
        &["0003#20"],
    ),
    bytes(
        "endpoint_label_max_bytes",
        ENDPOINT_LABEL_MAX_BYTES,
        &["0003#20"],
    ),
    bytes("identifier_max_bytes", IDENTIFIER_MAX_BYTES, &["0003#15"]),
    bytes("model_id_max_bytes", MODEL_ID_MAX_BYTES, &["0003#15"]),
    bytes("dotted_name_max_bytes", DOTTED_NAME_MAX_BYTES, &["0003#15"]),
    bytes(
        "extension_key_max_bytes",
        EXTENSION_KEY_MAX_BYTES,
        &["0003#15"],
    ),
    characters(
        "resource_label_max_characters",
        RESOURCE_LABEL_MAX_CHARACTERS,
        &["0003#2", "0003#10"],
    ),
    characters(
        "organisation_name_max_characters",
        ORGANISATION_NAME_MAX_CHARACTERS,
        &["0002#3.2", "0003#10"],
    ),
    characters(
        "notice_text_max_characters",
        NOTICE_TEXT_MAX_CHARACTERS,
        &["0003#10", "0003#32"],
    ),
    integer("integer_max", INTEGER_MAX, Unit::Integer, &["0003#10"]),
    integer(
        "snapshot_lifetime_max_seconds",
        SNAPSHOT_LIFETIME_MAX_SECONDS,
        Unit::Seconds,
        &["0002#6.4"],
    ),
    integer(
        "profile_lifetime_max_seconds",
        PROFILE_LIFETIME_MAX_SECONDS,
        Unit::Seconds,
        &["0002#1.11", "0002#6.4"],
    ),
    integer(
        "delegation_lifetime_max_seconds",
        DELEGATION_LIFETIME_MAX_SECONDS,
        Unit::Seconds,
        &["0002#1.11", "0002#6.4"],
    ),
    integer(
        "clock_tolerance_seconds",
        CLOCK_TOLERANCE_SECONDS,
        Unit::Seconds,
        &["0002#6.4"],
    ),
    Constant {
        name: "algorithms",
        value: Value::Closed(ALGORITHMS),
        rules: &["0002#1.8"],
        status: Status::Confirmed,
    },
    bytes(
        "signature_bytes_ml_dsa_87",
        SIGNATURE_BYTES_ML_DSA_87,
        &["0002#1.10"],
    ),
    bytes(
        "signature_bytes_es384",
        SIGNATURE_BYTES_ES384,
        &["0002#1.10"],
    ),
    bytes(
        "public_key_bytes_ml_dsa_87",
        PUBLIC_KEY_BYTES_ML_DSA_87,
        &["0002#2.1"],
    ),
    bytes(
        "public_key_bytes_es384",
        PUBLIC_KEY_BYTES_ES384,
        &["0002#2.1"],
    ),
    integer(
        "root_role_signers",
        ROOT_ROLE_SIGNERS,
        Unit::Signers,
        &["0002#2.2"],
    ),
    integer(
        "root_role_threshold",
        ROOT_ROLE_THRESHOLD,
        Unit::Signers,
        &["0002#2.2"],
    ),
    integer("state_format", STATE_FORMAT, Unit::Version, &["0006#3"]),
    integer(
        "applied_format",
        APPLIED_FORMAT,
        Unit::Version,
        &["0002#5.7"],
    ),
    integer(
        "llm_gateway_version",
        LLM_GATEWAY_VERSION,
        Unit::Version,
        &["0003#2"],
    ),
    Constant {
        name: "role_names",
        value: Value::Open(ROLE_NAMES),
        rules: &["0003#12", "0003#27"],
        status: Status::Confirmed,
    },
];

/// The constant of a published name.
pub fn constant(name: &str) -> Option<&'static Constant> {
    CONSTANTS.iter().find(|constant| constant.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_constant_is_named_once_and_found_by_its_name() {
        for (position, entry) in CONSTANTS.iter().enumerate() {
            assert_eq!(constant(entry.name), Some(entry));
            assert!(
                CONSTANTS[..position]
                    .iter()
                    .all(|other| other.name != entry.name),
                "{}",
                entry.name
            );
        }
    }

    #[test]
    fn the_lifetimes_are_counted_in_seconds_of_a_day_of_86_400() {
        assert_eq!(SNAPSHOT_LIFETIME_MAX_SECONDS, 3_888_000);
        assert_eq!(PROFILE_LIFETIME_MAX_SECONDS, 15_552_000);
        assert_eq!(DELEGATION_LIFETIME_MAX_SECONDS, 34_300_800);
        assert_eq!(CLOCK_TOLERANCE_SECONDS, 300);
        assert_eq!(INTEGER_MAX, 9_007_199_254_740_991);
    }

    /// The descriptor of the applied record is bounded where record 0002,
    /// rule 5.7, bounds it, above the record's worst case of about
    /// 173 000 bytes.
    #[test]
    fn the_descriptor_of_the_applied_record_is_bounded_at_262_144_bytes() {
        assert_eq!(APPLIED_RECORD_DESCRIPTOR_MAX_BYTES, 262_144);
        assert_eq!(
            constant("applied_record_descriptor_max_bytes").map(|entry| entry.value),
            Some(Value::Integer(262_144, Unit::Bytes))
        );
    }

    #[test]
    fn every_constant_is_confirmed_the_three_bounds_in_characters_included() {
        for entry in CONSTANTS {
            assert_eq!(entry.status, Status::Confirmed, "{}", entry.name);
        }
        let mut in_characters = CONSTANTS
            .iter()
            .filter(|entry| matches!(entry.value, Value::Integer(_, Unit::Characters)))
            .map(|entry| entry.name);
        for name in [
            "resource_label_max_characters",
            "organisation_name_max_characters",
            "notice_text_max_characters",
        ] {
            assert_eq!(in_characters.next(), Some(name));
        }
        assert_eq!(in_characters.next(), None);
    }
}
