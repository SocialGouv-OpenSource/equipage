//! The answer of an admission, written as data (record 0003, rule 41;
//! record 0002, rules 5.7 and 6.3).

use alloc::string::String;

use serde::{Deserialize, Serialize};

use crate::vocab::Network;
use crate::wire::applied::AppliedRecord;
use crate::wire::present;
use crate::wire::verdict::Verdict;
use crate::wire::view::{Organisation, WireEndpoint};

/// The answer of an admission: the description of the destination, and
/// the applied verdict with the refreshed applied record, or both null
/// when the send is allowed from the record alone. Open, as the view is;
/// the applied record keeps its closedness. It describes a destination
/// and yields none: the runtime destination is the core's alone (rule 41).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmissionAnswer {
    pub destination: WireDestination,
    #[serde(deserialize_with = "present")]
    pub applied_verdict: Option<Verdict>,
    #[serde(deserialize_with = "present")]
    pub applied: Option<AppliedRecord>,
}

/// The wire description of a destination: `{ organisation, resource,
/// endpoint, network, valid_until }`, plain strings and no guarantee.
/// Open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireDestination {
    pub organisation: Organisation,
    pub resource: String,
    pub endpoint: WireEndpoint,
    pub network: Network,
    pub valid_until: String,
}
