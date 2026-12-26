//! The answer of a publication (record 0006, section 7; record 0002, rule
//! 5.4).

use serde::{Deserialize, Serialize};

use crate::vocab::PublicationOutcome;
use crate::wire::binding::Binding;
use crate::wire::position::Generation;
use crate::wire::verdict::Verdict;

/// The answer of a publication that is not refused: `published` or
/// `unchanged`, the generation the shared state holds, its candidate
/// verdict, whether the import is a first import, and the answer of
/// `bind`. Open, as the view is: a reader ignores a member it does not
/// know (record 0006, section 10, as the owner's answer on the plan of #51
/// amends it); the answer of `bind` keeps its own closedness. That an
/// `unchanged` answer is no first import, and that the candidate verdict
/// is never `superseded`, is the schema's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicationAnswer {
    pub outcome: PublicationOutcome,
    pub generation: Generation,
    /// The candidate verdict of that generation.
    pub validity: Verdict,
    pub first_import: bool,
    pub binding: Binding,
}
