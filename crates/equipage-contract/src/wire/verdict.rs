//! The verdict (record 0002, rules 6.1 and 6.2).

use alloc::string::String;

use serde::{Deserialize, Serialize};

use crate::vocab::{ValidityState, VerdictCause};
use crate::wire::present;

/// A verdict: `state`; `cause`, the kind of the document that made it
/// `expired` or `revoked`, else null; `valid_until`. The candidate verdict is
/// the `validity` of the view, the applied verdict travels beside it (rule
/// 6.1). Open inside the view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub state: ValidityState,
    /// Present and null when no document made the state.
    #[serde(deserialize_with = "present")]
    pub cause: Option<VerdictCause>,
    pub valid_until: String,
}
