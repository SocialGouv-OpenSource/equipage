//! The answer of `bind` (record 0002, section 4, rule 5).

use alloc::string::String;

use serde::{Deserialize, Serialize};

/// The answer of `bind`: `verified` with the anchor the identity matched,
/// or `declared`. It travels in the applied record and beside it, and
/// names no account. Closed, in the record and beside it (rule 4.5, as the
/// owner's answer on the plan of #51 amends it): a member added or changed
/// is a new `applied_format`. The `answer` words are those of
/// [`crate::vocab::BindAnswer`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "answer", deny_unknown_fields)]
pub enum Binding {
    /// The identity given matched an entry of the delegation.
    #[serde(rename = "verified")]
    Verified { anchor: Anchor },
    /// The organisation is declared only.
    #[serde(rename = "declared")]
    Declared {},
}

/// The anchor of a verified answer: the entry of the delegation the
/// identity matched, byte for byte, never the identifier of an account.
/// Closed. The `kind` words are those of [`crate::vocab::IdentityKind`]
/// less `absent` (rule 4.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum Anchor {
    /// An entry of `matrix_servers`.
    #[serde(rename = "matrix_server")]
    MatrixServer { value: String },
    /// An entry of `email_domains`.
    #[serde(rename = "email_domain")]
    EmailDomain { value: String },
}
