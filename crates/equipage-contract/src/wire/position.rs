//! The position, open in the view and closed in an applied record, and the
//! `generation` member (record 0002, rules 5.3 and 5.7; record 0006,
//! section 10).

use alloc::string::String;

use serde::{Deserialize, Serialize};

/// The identity of a bundle: its three versions and the digests of the three
/// payloads (record 0002, rule 5.3). Open inside the view (record 0003, rule
/// 38); a closed document that carries a position (the generation file,
/// record 0006, section 3) is judged by its own schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub delegation_version: u64,
    pub profile_version: u64,
    pub snapshot_version: u64,
    pub delegation_sha384: String,
    pub profile_sha384: String,
    pub snapshot_sha384: String,
}

/// The position of an applied record (record 0002, rules 5.3 and 5.7):
/// the six members of [`Position`], closed, as the record is. A member
/// added or changed is a new `applied_format`; the names and grammars stay
/// those of the view's position and of the generation file's (the
/// Verification row "Applied record" of record 0002).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClosedPosition {
    pub delegation_version: u64,
    pub profile_version: u64,
    pub snapshot_version: u64,
    pub delegation_sha384: String,
    pub profile_sha384: String,
    pub snapshot_sha384: String,
}

/// The `generation` member of an answer that reads or publishes a
/// generation, the view included (record 0006, section 10): the hint of the
/// light read and the identity of the generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Generation {
    pub bundle_sha384: String,
    pub position: Position,
}
