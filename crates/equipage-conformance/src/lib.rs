//! The conformance tools of Equipage (decision record 0007): the
//! restricted schema validator, the lint of the vector format and its
//! index. `publish = false`, never in an application's graph; its
//! dependency set is its own `deps.allow`, which `xtask deps` holds to the
//! measure. It links no cryptographic library: every SHA-384 comes from the
//! pinned `openssl` executable ([`index`]).
//!
//! ```text
//! cargo run -q -p equipage-conformance -- check
//! cargo run -q -p equipage-conformance -- index [--write]
//! cargo run -q -p equipage-conformance -- lock
//! cargo run -q -p equipage-conformance -- crypto
//! ```
//!
//! Exit codes: 0 clean; 1 findings, one per line on standard output as
//! `<path>: <rule>: <detail>`, then a count on standard error; 2 an error
//! that left nothing judged, with a message on standard error.
//!
//! The lint follows the rule of section 2: declare, assemble, compare;
//! never parse and decide. It reads clear files only, through
//! [`reader`], the one module that calls `serde_json`. [`crypto`] is the
//! oracle of the `crypto` layer: only the `openssl` command line says
//! whether one signature verifies.

mod answers;
pub mod assembled;
pub mod coverage;
pub mod crypto;
pub mod index;
pub mod lint;
mod projection;
pub mod reader;
pub mod recipes;
pub mod registries;
pub mod relational;
pub mod report;
pub mod schema;
pub mod seeds;
mod spans;
pub mod trees;
pub mod value;
