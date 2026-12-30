//! The answer that lists the organisations of the shared state (record 0006,
//! section 6, point 7).

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::refusal::Refusal;
use crate::wire::position::Generation;
use crate::wire::present;
use crate::wire::verdict::Verdict;

/// The organisations of the shared state under the pinned root, in the byte
/// order of their identifiers, each once; empty when none is stored. A list
/// is whole or refused. Open, as every answer is. The order, the uniqueness
/// and the completeness are the state layer's: no schema states them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListAnswer {
    pub organisations: Vec<ListEntry>,
}

/// One organisation of the list, open. Every member is required, and one
/// that may be null is read present. Three forms, whose members the schema
/// ties: described, with its generation, its verdict and what the
/// delegation says of it; withdrawn, its verdict `revoked`, with nothing of
/// the delegation (record 0002, rule 5.8); refused, with the refusal alone.
///
/// An entry attests nothing of the user: it is neither an identity nor a
/// consent, and the choice a user makes from the list stays `declared`
/// (record 0002, section 4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListEntry {
    pub org: String,
    #[serde(deserialize_with = "present")]
    pub name: Option<String>,
    #[serde(deserialize_with = "present")]
    pub email_domains: Option<Vec<String>>,
    #[serde(deserialize_with = "present")]
    pub matrix_servers: Option<Vec<String>>,
    #[serde(deserialize_with = "present")]
    pub generation: Option<Generation>,
    /// The candidate verdict of the generation stored.
    #[serde(deserialize_with = "present")]
    pub validity: Option<Verdict>,
    /// Why this organisation could not be read, closed.
    #[serde(deserialize_with = "present")]
    pub refusal: Option<Refusal>,
}
