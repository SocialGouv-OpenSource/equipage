//! The contracts of Equipage: wire types, identifiers, the closed registry
//! of error codes and the schemas. `no_std` with `alloc`, so that every host
//! links it on its own target; its dependency set is `deps.allow`, which
//! `xtask deps` holds to the measure.

#![no_std]

extern crate alloc;
