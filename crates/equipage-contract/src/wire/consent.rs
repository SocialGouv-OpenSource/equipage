//! The consent entry `equipage.consent/1` and the consent record (record
//! 0003, rule 42).

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::vocab::Network;
use crate::wire::present;

/// The key of a consent: the entry the core computes, one per resource a
/// tool must not apply or send to before the user agreed. It stands in
/// `consents_required` of the view and in the `resources` of an applied
/// record, and a consent covers an entry when the two are equal member for
/// member. Closed wherever it stands, the nested objects included: a reader
/// refuses a member it does not know, and a member added or changed is a new
/// major of `equipage.consent/1` and of every document that carries it
/// (rule 42, as the owner's answer on the consent entry amends it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsentEntry {
    /// The root fingerprint.
    pub root: String,
    pub organisation: ConsentOrganisation,
    /// The resource identifier.
    pub resource: String,
    /// The `root` of the resource's endpoint.
    pub destination: String,
    pub network: Network,
    /// The notice of the resource, present and null when it has none.
    #[serde(deserialize_with = "present")]
    pub notice: Option<NoticeRef>,
}

/// The organisation as the delegation attests it, inside an entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsentOrganisation {
    pub id: String,
    pub name: String,
}

/// The notice an entry refers to: its `id` and its `version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeRef {
    pub id: String,
    pub version: u64,
}

/// The consent record a tool keeps in its own store: the entry as the core
/// computed it, the time of the user's gesture and the classes of data its
/// sending code declares. Closed, as the entry is (rule 42, as the owner's
/// answer on the plan of #51 amends it). That `given_at` is a time and
/// each class a unique identifier is the schema's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsentRecord {
    pub entry: ConsentEntry,
    pub given_at: String,
    pub data_classes: Vec<String>,
}
