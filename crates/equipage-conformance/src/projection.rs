//! Lint rule 9: pair an indirect operation with the test projection of
//! its execution in a state vector (record 0007, section 3.2). The wire
//! answer alone does not say which tree the operation leaves.

use regex::Regex;

use crate::lint::{CLI_SURFACE, Outcome};
use crate::report::{RULE_CONSISTENCY, Violation};
use crate::value::Json;

/// The bundle operand of the importing execution, relative to this part.
/// Even an import refused before reading its operand has a writer role.
pub(crate) fn incoming(op: &Json, environment: Option<&Json>) -> Option<&'static str> {
    match op.get("operation")?.as_str()? {
        "state/import" | "verify/bundle" => Some("/input/bundle"),
        "state/tree" | "bind" if op.pointer("/input/bundle").is_some() => Some("/input/bundle"),
        CLI_SURFACE
            if op.pointer("/expect/code").and_then(Json::as_str) != Some("usage_invalid")
                && !environment
                    .and_then(Json::as_object)
                    .unwrap_or(&[])
                    .iter()
                    .any(|(key, value)| {
                        key.starts_with("EQUIPAGE_") && value.as_str() != Some("unset")
                    })
                && cli_import(op.get("input")?) =>
        {
            Some("/input/stdin")
        }
        _ => None,
    }
}

/// Only the import invocation of the test binary, not a scan for a verb
/// among arbitrary operands. The runner prepends the time option itself
/// when `time` is present; a second such option is a usage error.
fn cli_import(input: &Json) -> bool {
    let Some(mut args) = input.get("arguments").and_then(Json::as_array) else {
        return false;
    };
    if let [Json::String(option), Json::String(time), rest @ ..] = args
        && option == "--test-time"
    {
        // The scalar's shape alone, never the calendar (0007 section 2).
        let shape = Regex::new(
            r"^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]Z$",
        )
        .expect("the time pattern of the scalar schema");
        if input.get("time").is_some() || !shape.is_match(time) {
            return false;
        }
        args = rest;
    }
    let [org, verb, operand, options @ ..] = args else {
        return false;
    };
    if org.as_str() != Some("org")
        || verb.as_str() != Some("import")
        || operand.as_str() != Some("-")
    {
        return false;
    }
    match options {
        [] => true,
        [Json::String(option), Json::String(fd)] => {
            option == "--applied-record-fd"
                && !matches!(fd.as_str(), "" | "1" | "2")
                && !fd.starts_with('0')
                && fd.bytes().all(|byte| byte.is_ascii_digit())
        }
        _ => false,
    }
}

pub(crate) fn check(
    op: &Json,
    writer: bool,
    state: bool,
    prefix: &str,
    path: &str,
    out: &mut Outcome,
) {
    let Some(operation @ ("bind" | CLI_SURFACE | "verify/bundle" | "consent.cover")) =
        op.get("operation").and_then(Json::as_str)
    else {
        return;
    };
    let Some(expect) = op.get("expect") else {
        return; // The vector schema reports the missing expectation.
    };
    let mut report = |at: &str, why: &str| {
        out.violations.push(Violation::new(
            path,
            RULE_CONSISTENCY,
            format!("{prefix}/expect/{at}: `{operation}` {why}"),
        ));
    };
    let outcome = expect.get("outcome").and_then(Json::as_str);
    if operation == CLI_SURFACE
        && !writer
        && (matches!(outcome, Some("published" | "unchanged"))
            || expect.get("code").and_then(Json::as_str) == Some("state_io"))
    {
        report(
            "outcome",
            "can answer a publication only through `org import -`",
        );
    }
    for (field, required) in [("publication", state && writer), ("tree", state && !writer)] {
        match (required, expect.get(field).is_some()) {
            (true, false) => report(field, "requires this projection in a state vector"),
            (false, true) => report(field, "does not project this member for this input"),
            _ => {}
        }
    }
    let Some(publication) = expect.get("publication").filter(|_| state && writer) else {
        return;
    };
    // The command reports the import itself. A refusal of authenticity
    // or binding also refuses the import, but either success can still be
    // followed by a refusal at a later check.
    if publication.get("code").and_then(Json::as_str) == Some("usage_invalid") {
        report(
            "publication/code",
            "cannot project a usage error as an import",
        );
    }
    let result = publication.get("outcome").and_then(Json::as_str);
    if operation == "bind"
        && outcome == Some("bound")
        && publication.get("code").and_then(Json::as_str) == Some("identity_mismatch")
    {
        report(
            "publication/code",
            "cannot report identity_mismatch after binding succeeded",
        );
    }
    if operation == CLI_SURFACE || outcome == Some("refused") {
        if result != outcome {
            report("publication/outcome", "disagrees with the import outcome");
        } else if outcome == Some("refused") {
            for field in ["code", "document", "signer", "detail"] {
                if !agrees(expect.get(field), publication.get(field)) {
                    report(
                        &format!("publication/{field}"),
                        "disagrees with the import refusal",
                    );
                }
            }
        }
    } else if matches!(result, Some("published" | "unchanged")) {
        if operation == "bind" && !agrees(expect.get("binding"), publication.get("binding")) {
            report(
                "publication/binding",
                "disagrees with the binding of the import",
            );
        }
        if operation == "verify/bundle" {
            for name in ["delegation", "profile", "snapshot"] {
                let at = format!("/generation/position/{name}_version");
                if !agrees(
                    expect.pointer(&format!("/versions/{name}")),
                    publication.pointer(&at),
                ) {
                    report(
                        &format!("publication{at}"),
                        "disagrees with the authenticated version",
                    );
                }
            }
        }
    }
}

fn agrees(left: Option<&Json>, right: Option<&Json>) -> bool {
    left.zip(right).is_some_and(|(a, b)| a.same(b))
}
