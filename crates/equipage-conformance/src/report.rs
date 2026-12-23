//! A finding of the lint: the file, the rule of decision record 0007,
//! section 6, and what was found.

use std::fmt;

/// One finding, printed `<path>: <rule>: <detail>`, `<path>` from the
/// repository root.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub path: String,
    pub rule: &'static str,
    pub detail: String,
}

impl Violation {
    pub fn new(path: impl Into<String>, rule: &'static str, detail: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            rule,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let one_line = |text: &str| text.replace(['\n', '\r'], " ");
        write!(
            formatter,
            "{}: {}: {}",
            one_line(&self.path),
            self.rule,
            one_line(&self.detail)
        )
    }
}

/// Lint rule 1: format, duplicate names, the index.
pub const RULE_FORMAT: &str = "lint-1";
/// Lint rule 2: the schema profile.
pub const RULE_PROFILE: &str = "lint-2";
/// Lint rule 3: the schema as oracle, on clear files only.
pub const RULE_ORACLE: &str = "lint-3";
/// Lint rule 9: consistency of `requires`, `build`, `input`, `bound`, and of
/// each operation with `bindings.json`.
pub const RULE_CONSISTENCY: &str = "lint-9";
/// Lint rule 11 (a): a provisional vector has its contested member `unset`
/// and is blocked.
pub const RULE_PROVISIONAL: &str = "lint-11a";
