//! The answer of a read of the shared state for a tool (record 0006,
//! sections 6 and 10; record 0002, rule 6.1).

use serde::{Deserialize, Serialize};

use crate::vocab::{ContinuityClass, ReadOutcome};
use crate::wire::applied::AppliedRecord;
use crate::wire::position::Generation;
use crate::wire::present;
use crate::wire::verdict::Verdict;

/// What a read answers: whether a generation is stored, that generation
/// and its candidate verdict, the class of continuity, and the applied
/// verdict with the refreshed applied record when the tool handed one in.
/// Open, as the view is; the applied record keeps its closedness. Every
/// member is required, and one that may be null is read present: a member
/// left out is never the null. Which members go together (the three forms
/// absent, available and applied) is the schema's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadAnswer {
    pub read: ReadOutcome,
    #[serde(deserialize_with = "present")]
    pub generation: Option<Generation>,
    /// The candidate verdict of the generation stored.
    #[serde(deserialize_with = "present")]
    pub validity: Option<Verdict>,
    pub continuity: Continuity,
    #[serde(deserialize_with = "present")]
    pub applied_verdict: Option<Verdict>,
    #[serde(deserialize_with = "present")]
    pub applied: Option<AppliedRecord>,
}

/// The class of continuity (record 0006, section 10) and, for `ahead`,
/// whether it is a renewal; `renewal` is present and null for every other
/// class. Open. A conflict is never a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Continuity {
    pub class: ContinuityClass,
    #[serde(deserialize_with = "present")]
    pub renewal: Option<bool>,
}
