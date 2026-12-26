//! The identity input `equipage.identity/1` (record 0002, section 4, rule
//! 1).

use alloc::string::String;

use serde::{Deserialize, Serialize};

/// What a host hands the core as the identity of the account it has, or the
/// stated absence. Closed, with no `schema` member: it crosses in process
/// only. No member is optional and none has a default: an input left out, or
/// a member left out of it, is never read as the absence. The `kind` words
/// are those of [`crate::vocab::IdentityKind`]; a kind added or a member
/// changed is a new major.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum Identity {
    /// The server name of the Matrix account's user identifier.
    #[serde(rename = "matrix_server")]
    MatrixServer { value: String },
    /// The domain of an authenticated e-mail address.
    #[serde(rename = "email_domain")]
    EmailDomain { value: String },
    /// The stated absence of an identity.
    #[serde(rename = "absent")]
    Absent {},
}
