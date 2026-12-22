//! Repository guards of Equipage.
//!
//! ```text
//! cargo run -q -p xtask -- agents-tree [--untracked]
//! cargo run -q -p xtask -- links [--untracked]
//! cargo run -q -p xtask -- public [--untracked]
//! cargo run -q -p xtask -- publish-check [--denylist <path>] [--text <file>]...
//! ```
//!
//! Exit codes: 0 clean; 1 violations, one per line on standard output as
//! `<path>[:<line>]: <rule-id>: <detail>`, then a count on standard error;
//! 2 usage or I/O error, with a message on standard error.
//!
//! Every rule is a pure function over an in-memory [`tree::Tree`]; only
//! [`git`] talks to git and to the file system. The crate depends on the
//! standard library alone.

pub mod agents_tree;
pub mod cli;
pub mod denylist;
pub mod git;
pub mod links;
pub mod markdown;
pub mod public;
pub mod tree;
