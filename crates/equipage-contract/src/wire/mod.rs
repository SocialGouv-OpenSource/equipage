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
//!   verdict (rule 6.2) the view carries; the closed position of an applied
//!   record.
//! - [`applied`]: the applied record of `applied_format 1` (record 0002,
//!   rule 5.7), closed at every depth, with its format read as the integer
//!   1 alone.
//! - [`binding`]: the answer of `bind` (record 0002, rule 4.5), closed.
//! - [`publication`], [`read`], [`list`], [`admission`]: the answers of a
//!   publication, of a read, of the list of the organisations and of an
//!   admission (record 0006, sections 6, 7 and 10; record 0003, rule 41),
//!   open as the view is; the documents they carry keep their own
//!   closedness.
//! - [`consent`] also holds the consent record (rule 42), closed.
//! - [`cli`]: the documents of the command surface `equipage.cli/1`
//!   (record 0001, section 3, rule 2), each an answer plus `schema` and
//!   `outcome`, open, and the refusal, closed; the version document of the
//!   test surface `equipage.cli-test/1` (record 0007, section 3, rule 5).
//!
//! A member that is required and may be null is read by [`present`]: serde
//! fills a missing `Option` field with `None`, which would read a forgotten
//! member as the stated null.
//!
//! The wire endpoint [`view::WireEndpoint`] is three strings, and the wire
//! destination [`admission::WireDestination`] a plain record. The runtime
//! endpoint, with its one constructor, and the destination `admit()` yields
//! are the core's (record 0003, rules 19 and 41).

use serde::{Deserialize, Deserializer};

pub mod admission;
pub mod applied;
pub mod binding;
pub mod cli;
pub mod consent;
pub mod identity;
pub mod list;
pub mod position;
pub mod publication;
pub mod read;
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
