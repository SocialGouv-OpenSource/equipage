//! Repository guards of Equipage.
//!
//! ```text
//! cargo run -q -p xtask -- agents-tree [--untracked]
//! cargo run -q -p xtask -- links [--untracked]
//! cargo run -q -p xtask -- public [--untracked]
//! cargo run -q -p xtask -- contract-sources [--untracked]
//! cargo run -q -p xtask -- conformance-sources [--untracked]
//! cargo run -q -p xtask -- deps [--write-listings]
//! cargo run -q -p xtask -- publish-check [--denylist <path>] [--text <file>]...
//! cargo run -q -p xtask -- board-sync [--apply]
//! cargo run -q -p xtask -- sandbox --root <dir> -- <command> [<argument>]...
//! ```
//!
//! Exit codes: 0 clean; 1 violations, one per line on standard output as
//! `<path>[:<line>]: <rule-id>: <detail>`, then a count on standard error;
//! 2 usage or I/O error, with a message on standard error.
//!
//! Every rule is a pure function over an in-memory [`tree::Tree`]; only
//! [`git`] talks to git and to the file system. The crate depends on the
//! standard library alone.
//!
//! `deps` is the one guard that does not read the tree git lists: it asks
//! `cargo` for the dependency listings of the contract and conformance crates, and only
//! [`deps::RealCargo`] starts `cargo`; its rules are pure functions over
//! what `cargo` printed ([`deps`]).
//!
//! `board-sync` is no guard of the tree: it compares the project board with
//! the sub-issue hierarchy over an in-memory [`board::Board`], and only
//! [`board::RealGh`] starts `gh`. It exits 0 when the board is consistent,
//! 1 on a finding or after a fix was written, 2 on an error.
//!
//! `sandbox` is no guard either: it starts a command confined by bubblewrap
//! to one writable directory of the host ([`sandbox`]), after a self-check
//! inside the sandbox ([`sandbox_probe`]), and exits with the command's
//! code, or 125 when the sandbox refuses or fails.

pub mod agents_tree;
pub mod board;
pub mod cli;
pub mod conformance_sources;
pub mod contract_sources;
pub mod denylist;
pub mod deps;
pub mod git;
pub mod json;
pub mod links;
pub mod markdown;
pub mod public;
pub mod sandbox;
pub mod sandbox_probe;
pub mod tree;
