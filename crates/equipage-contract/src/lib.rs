//! The contracts of Equipage: wire types, identifiers, the closed registry
//! of error codes and the schemas. `no_std` with `alloc`, so that every host
//! links it on its own target; its dependency set is `deps.allow`, which
//! `xtask deps` holds to the measure.
//!
//! The registry has one owner and two forms (record 0001, rule 1.2 and its
//! Verification row "One owner per contract"): the Rust form here, whose
//! lists are each written once, and the published form under `registry/`,
//! which lint rule 6 of record 0007, section 6, compares with it both ways.
//!
//! - [`code`]: the closed registry of error codes, `ErrorCode`, and the
//!   refusals that wait for a name (none since answer B1).
//! - [`vocab`]: the closed vocabularies, each from one list.
//! - [`detail`]: the detail a refusal carries, in the vocabulary its code
//!   names.
//! - [`refusal`]: the wire refusal, its detail tied to its code.
//! - [`id`]: contract identifiers, the `typ` of each signed kind, and one
//!   row per contract.
//! - [`limits`]: the constants of format version 1.
//! - [`evolution`]: the rules of evolution of each contract.
//! - [`wire`]: the wire types of the documents that cross the typed host
//!   boundary.

#![no_std]

extern crate alloc;

pub mod code;
pub mod detail;
pub mod evolution;
pub mod id;
pub mod limits;
pub mod refusal;
pub mod vocab;
pub mod wire;

/// Whether a name of the registry is confirmed, or waits for an owner's
/// decision of record 0007, "What stays open", which it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Spelled by an accepted record, or confirmed by the owner.
    Confirmed,
    /// Not confirmed: the decision identifier it waits for (`E3`, for
    /// one). A contract that names it cannot freeze (record 0007, section 6,
    /// rule 3).
    Provisional(&'static str),
}

impl Status {
    /// `confirmed` or `provisional`, as the published registry writes it.
    pub const fn word(self) -> &'static str {
        match self {
            Status::Confirmed => "confirmed",
            Status::Provisional(_) => "provisional",
        }
    }

    /// The decision a provisional name waits for.
    pub const fn decision(self) -> Option<&'static str> {
        match self {
            Status::Confirmed => None,
            Status::Provisional(decision) => Some(decision),
        }
    }
}
