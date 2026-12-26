//! The wire types of the documents that cross the typed host boundary
//! (record 0007, section 1, rules 9 to 11): plain serde records, every
//! member public, carrying no guarantee once built by hand. A wire type is
//! the shape of a document and decides nothing: its schema under
//! `schemas/` is the oracle of the shape, and the tests of the conformance
//! crate tie each type to its schema in both directions.
//!
//! - [`view`]: the resolved view `equipage.resolved/1` (record 0003, rule
//!   34), open: a reader ignores a member it does not know (rule 38). A
//!   type of this module has no `deny_unknown_fields`.
//! - [`consent`]: the consent entry `equipage.consent/1` (rule 42), closed
//!   wherever it stands, the view included.
//! - [`identity`]: the identity input `equipage.identity/1` (record 0002,
//!   rule 4.1), closed, with no `schema` member.
//! - [`position`], [`verdict`]: the position (record 0002, rule 5.3) and the
//!   verdict (rule 6.2) the view carries.
//!
//! A member that is required and may be null is read by [`present`]: serde
//! fills a missing `Option` field with `None`, which would read a forgotten
//! member as the stated null.
//!
//! The wire endpoint [`view::WireEndpoint`] is three strings. The runtime
//! endpoint, with its one constructor, and the destination `admit()` yields
//! are the core's (record 0003, rules 19 and 41).

use serde::{Deserialize, Deserializer};

pub mod consent;
pub mod identity;
pub mod position;
pub mod verdict;
pub mod view;

/// Reads a required member whose value may be null: a missing member is an
/// error, never `None`. Serde skips the implicit default of an `Option`
/// field that names `deserialize_with`.
pub fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}
