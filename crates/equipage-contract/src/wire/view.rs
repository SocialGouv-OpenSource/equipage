//! The resolved view `equipage.resolved/1` (record 0003, rule 34). Open at
//! every depth: a reader ignores a member it does not know, and a member a
//! reader must honour is a new major (rule 38). The one exception is the
//! consent entry of `consents_required`, closed wherever it stands (rule 42).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::vocab::{Effort, Network, ReportKind};
use crate::wire::consent::ConsentEntry;
use crate::wire::position::Generation;
use crate::wire::present;
use crate::wire::verdict::Verdict;

/// The `schema` member: exactly `equipage.resolved/1`. A reader accepts its
/// own major only; another value fails to deserialise (the host reports it
/// as `view_unsupported`, rule 38).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolvedSchema {
    #[serde(rename = "equipage.resolved/1")]
    V1,
}

/// The view a tool configures itself from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolved {
    pub schema: ResolvedSchema,
    /// The version of the core that built the view (rule 35).
    pub core_version: String,
    pub organisation: Organisation,
    pub profile: ProfileRef,
    /// The candidate verdict (record 0002, rule 6.1).
    pub validity: Verdict,
    pub generation: Generation,
    pub resources: Vec<Resource>,
    /// The catalogue of the payload, member for member, less what rule 12
    /// skipped.
    pub models: Vec<Model>,
    /// From role name to role; a name the reader does not know is carried.
    pub roles: BTreeMap<String, Role>,
    pub aliases: Vec<Alias>,
    pub notices: Vec<Notice>,
    pub consents_required: Vec<ConsentEntry>,
    pub reports: Vec<Report>,
}

/// The organisation, as the delegation attests it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organisation {
    pub id: String,
    pub name: String,
}

/// The pair of versions and the digest of the payload's exact bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileRef {
    pub delegation_version: u64,
    pub version: u64,
    pub sha384: String,
}

/// A resource of the view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    pub slug: String,
    pub capability: CapabilityRef,
    pub label: String,
    pub endpoint: WireEndpoint,
    pub network: Network,
    /// The kinds the profile lists, in the organisation's order, an unknown
    /// kind kept by its `kind` alone (rule 34, as the owner's answer R5
    /// amends it).
    pub auth: Vec<AuthEntry>,
    /// The id of the resource's notice, present and null when it has none
    /// (rule 34, as the owner's answer R4 amends it).
    #[serde(deserialize_with = "present")]
    pub notice: Option<String>,
}

/// The capability a resource offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRef {
    pub id: String,
    pub v: u64,
}

/// One way to obtain a credential. The kind stays a string: a kind a later
/// release knows is carried by its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthEntry {
    pub kind: String,
}

/// The wire form of an endpoint: three strings, no guarantee (record 0003,
/// rule 19, as the owner's answer A5 amends it). Whether they are canonical,
/// and equal to one another's derivations, is the constructor's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireEndpoint {
    pub origin: String,
    pub root: String,
    pub openai_v1: String,
}

/// An entry of the catalogue (rule 24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    pub resource: String,
    pub id: String,
    pub context_window: u64,
    pub reasoning: bool,
    pub images: bool,
    pub efforts: Vec<Effort>,
}

/// A role (rule 27): `effort` and `limits` are optional and, when absent,
/// stay absent. A member written null is refused by the schema but read here
/// as absent: serde tells a present null from a missing member only through
/// a default, which the contract crate does not use (record 0007, section 1,
/// rule 9). The schema is the oracle of the shape; the core never writes
/// null there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    pub resource: String,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
}

/// The limits of a role. The first slice defines no key (rule 27), and a role
/// that carries one is dropped: the object a view holds has no member this
/// release knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {}

/// An alias (rule 31).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alias {
    pub resource: String,
    pub from: String,
    pub to: String,
}

/// A notice (rule 32).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub id: String,
    pub version: u64,
    /// From a language code to the text.
    pub text: BTreeMap<String, String>,
    pub default: String,
}

/// What rule 12 skipped or dropped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub kind: ReportKind,
    pub id: String,
    /// A code of the registry. A string, not the registry's type: a later
    /// release of the same major may report a code this release does not
    /// know, and a reader keeps it (rule 38).
    pub code: String,
}
