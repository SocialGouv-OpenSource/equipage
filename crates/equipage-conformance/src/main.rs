//! The command line of the conformance tools: `check` runs the lint over
//! the repository of the current directory, `index` writes
//! `conformance/index.json` from the index roots, `crypto` runs the oracle
//! of the `crypto` layer over the test keys, their controls, the triples
//! and the golden envelope.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use equipage_conformance::coverage;
use equipage_conformance::crypto;
use equipage_conformance::index::OpenSsl;
use equipage_conformance::lint::{self, Repo, Summary};

/// The published contracts, whose states the lint computes.
const CONTRACTS: &str = "crates/equipage-contract/registry/contracts.json";

const USAGE: &str = "\
usage: equipage-conformance <command>

  check    lint the vector format (rules 1, 2, 3, 6, 9, 10, 11 and 12 of
           record 0007, section 6, and the share of #46 of rules 4, 5, 7
           and 8) over conformance/, the contract schemas, the published
           registry and the decision records
  index    write conformance/index.json from the files of the index roots
  lock     write conformance/records/lock.json from the decision records
  corpora  judge, with the pinned openssl, every case of the foreign test
           vectors copied under conformance/corpora against the expectation
           its mapping gives it (record 0002, rules 9.1 and 9.4)
  crypto   judge, with the pinned openssl, the test keys of conformance/keys/test
           (encodings, kid, import), each key's positive control, a negative
           control per algorithm, every declared triple and the golden
           envelope (record 0007, section 4)

exit codes: 0 clean, 1 findings (standard output), 2 an error that left
nothing judged, or, for crypto, an outcome that could not be judged";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    let code = match run(&args, &mut stdout, &mut stderr) {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(stderr, "equipage-conformance: error: {error}");
            2
        }
    };
    ExitCode::from(code)
}

fn run(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> Result<u8, String> {
    let root: PathBuf = std::env::current_dir()
        .map_err(|error| format!("cannot read the current directory: {error}"))?;
    let repo = Repo { root };
    let write_error = |error: std::io::Error| format!("cannot write the report: {error}");
    match args {
        [command] if command == "check" => {
            let mut openssl = OpenSsl::start()?;
            let outcome = lint::check(&repo, &mut openssl)?;
            for violation in &outcome.violations {
                writeln!(stdout, "{violation}").map_err(write_error)?;
            }
            for (path, id, decision) in &outcome.summary.blocked {
                writeln!(
                    stderr,
                    "note: {path}: `{id}` is blocked: it waits for {decision}"
                )
                .map_err(write_error)?;
            }
            if let Some(reason) = &outcome.summary.coverage.unjudged {
                writeln!(
                    stderr,
                    "note: the state of each contract is not computed: {reason}"
                )
                .map_err(write_error)?;
            }
            for (contract, reasons) in &outcome.summary.coverage.states {
                if reasons.is_empty() {
                    writeln!(stderr, "note: {CONTRACTS}: `{contract}` is frozen")
                } else {
                    writeln!(
                        stderr,
                        "note: {CONTRACTS}: `{contract}` is open: {}",
                        reasons.join("; ")
                    )
                }
                .map_err(write_error)?;
            }
            let scope = scope(&outcome.summary);
            if outcome.violations.is_empty() {
                writeln!(stderr, "conformance: ok ({scope})").map_err(write_error)?;
                Ok(0)
            } else {
                writeln!(
                    stderr,
                    "conformance: {} finding(s) ({scope})",
                    outcome.violations.len()
                )
                .map_err(write_error)?;
                Ok(1)
            }
        }
        [command] if command == "index" => {
            let mut openssl = OpenSsl::start()?;
            let (text, violations) = lint::index_text(&repo, &mut openssl)?;
            let path = repo
                .root
                .join(lint::CONFORMANCE)
                .join(equipage_conformance::index::INDEX);
            std::fs::write(&path, &text)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
            let files = text.matches("\"path\"").count();
            writeln!(
                stderr,
                "note: wrote {}/index.json ({files} file(s))",
                lint::CONFORMANCE
            )
            .map_err(write_error)?;
            for violation in &violations {
                writeln!(stdout, "{violation}").map_err(write_error)?;
            }
            if violations.is_empty() {
                Ok(0)
            } else {
                writeln!(
                    stderr,
                    "conformance: {} file(s) the index cannot hold",
                    violations.len()
                )
                .map_err(write_error)?;
                Ok(1)
            }
        }
        [command] if command == "lock" => {
            let mut openssl = OpenSsl::start()?;
            let text = coverage::lock_text(&repo.root, &mut openssl)?;
            let path = repo.root.join(lint::CONFORMANCE).join(coverage::LOCK);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
            }
            std::fs::write(&path, &text)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
            let records = text.matches("\"path\"").count();
            writeln!(
                stderr,
                "note: wrote {}/{} ({records} record(s))",
                lint::CONFORMANCE,
                coverage::LOCK
            )
            .map_err(write_error)?;
            Ok(0)
        }
        [command] if command == "crypto" => {
            let mut openssl = OpenSsl::start()?;
            let outcome = crypto::check(&repo.root, &mut openssl)?;
            for violation in &outcome.violations {
                writeln!(stdout, "{violation}").map_err(write_error)?;
            }
            for what in &outcome.unjudged {
                writeln!(stderr, "could not judge: {what}").map_err(write_error)?;
            }
            let scope = crypto_scope(&outcome.judged);
            if !outcome.unjudged.is_empty() {
                writeln!(
                    stderr,
                    "conformance:crypto: {} outcome(s) could not be judged, {} finding(s) ({scope})",
                    outcome.unjudged.len(),
                    outcome.violations.len()
                )
                .map_err(write_error)?;
                Ok(2)
            } else if outcome.violations.is_empty() {
                writeln!(stderr, "conformance:crypto: ok ({scope})").map_err(write_error)?;
                Ok(0)
            } else {
                writeln!(
                    stderr,
                    "conformance:crypto: {} finding(s) ({scope})",
                    outcome.violations.len()
                )
                .map_err(write_error)?;
                Ok(1)
            }
        }
        [command] if command == "corpora" => {
            let mut openssl = OpenSsl::start()?;
            let outcome = crypto::check_corpora(&repo.root, &mut openssl)?;
            for violation in &outcome.violations {
                writeln!(stdout, "{violation}").map_err(write_error)?;
            }
            for what in &outcome.unjudged {
                writeln!(stderr, "could not judge: {what}").map_err(write_error)?;
            }
            let scope = corpora_scope(&outcome.judged);
            if !outcome.unjudged.is_empty() {
                writeln!(
                    stderr,
                    "conformance:corpora: {} outcome(s) could not be judged, {} finding(s) ({scope})",
                    outcome.unjudged.len(),
                    outcome.violations.len()
                )
                .map_err(write_error)?;
                Ok(2)
            } else if outcome.violations.is_empty() {
                writeln!(stderr, "conformance:corpora: ok ({scope})").map_err(write_error)?;
                Ok(0)
            } else {
                writeln!(
                    stderr,
                    "conformance:corpora: {} finding(s) ({scope})",
                    outcome.violations.len()
                )
                .map_err(write_error)?;
                Ok(1)
            }
        }
        [flag] if flag == "-h" || flag == "--help" || flag == "help" => {
            writeln!(stdout, "{USAGE}").map_err(write_error)?;
            Ok(0)
        }
        _ => {
            writeln!(stderr, "{USAGE}").map_err(write_error)?;
            Err(format!("unknown arguments `{}`", args.join(" ")))
        }
    }
}

/// What the lint judged, in words.
fn scope(summary: &Summary) -> String {
    let coverage = &summary.coverage;
    let frozen = coverage
        .states
        .iter()
        .filter(|(_, reasons)| reasons.is_empty())
        .count();
    format!(
        "{} indexed file(s), {} schema(s), {} vector(s) of which {} blocked, {} container fixture(s) of their class, {} scalar table(s): {} row(s) judged, {} with no lot 1 oracle; {} registry entries compared both ways, {} host table(s), {} bound(s) measured; {} twin pair(s) compared, {} mutation entr(y/ies), {} derived value(s) recomputed; {} value(s) of an answer compared with what it read; {} template(s), {} recipe(s), {} signature entr(y/ies), {} sibling(s) in the other order, {} assembled place(s), {}; {} record(s) locked, {} annex line(s) in {} shard(s), {} row(s), {} (code, detail) pair(s) and {} cited rule(s) with one disposition each, {} of them by vectors; {} contract(s) of which {} frozen, {} reduction(s)",
        summary.indexed,
        summary.schemas,
        summary.vectors,
        summary.blocked.len(),
        summary.fixtures_classed,
        summary.scalar_tables,
        summary.rows_judged,
        summary.rows_without_oracle,
        summary.registries.entries_compared,
        summary.registries.host_tables,
        summary.registries.bounds_measured,
        summary.twins_compared,
        summary.mutation_entries,
        summary.derived_recomputed,
        summary.answer_values,
        summary.recipes.templates,
        summary.recipes.recipes,
        summary.recipes.entries,
        summary.recipes.siblings,
        summary.assemblies,
        match &summary.recipes.largest_bundle {
            Some((len, name)) =>
                format!("the largest bundle `{name}` of {len} bytes against the bound of 131 072"),
            None => "no bundle".to_string(),
        },
        coverage.records_locked,
        coverage.lines,
        coverage.shards,
        coverage.rows,
        coverage.pairs,
        coverage.rules,
        coverage.by_vectors,
        coverage.states.len(),
        frozen,
        coverage.reductions
    )
}

/// What the oracle judged, in words.
fn crypto_scope(judged: &crypto::Judged) -> String {
    let recipes = format!(
        "{} recipe entr(y/ies), {} of them shared with another recipe and judged once",
        judged.recipe_entries, judged.recipe_shared
    );
    format!(
        "{} signer(s), {} key(s) compared, {} imported in a fresh scratch, {} kid(s) recomputed; {} positive control(s) verified, {} negative control(s) failed exactly; triples: {} verified, {} failed, {} not judged by their form; {recipes}; {} openssl call(s)",
        judged.signers,
        judged.keys_compared,
        judged.keys_imported,
        judged.kids_recomputed,
        judged.controls_verified,
        judged.negative_controls,
        judged.verified,
        judged.failed,
        judged.not_judged,
        judged.openssl_calls
    )
}

fn corpora_scope(judged: &crypto::Judged) -> String {
    format!(
        "{} case(s) read, {} agreed with their expectation, {} disagreement(s), {} set aside by a class, {} of those by a key that does not load; {} key(s) under a valid case of their own, {} key(s) holding {} judged case(s) under the controls of their algorithm; {} positive control(s) and {} negative control(s) of the pkeyutl form, {} of the dgst form; {} openssl call(s)",
        judged.corpus_cases,
        judged.corpus_agreed,
        judged.corpus_disagreements,
        judged.corpus_unjudged,
        judged.corpus_key_load_failures,
        judged.corpus_keys_own,
        judged.corpus_keys_algorithm,
        judged.corpus_cases_algorithm,
        judged.controls_verified,
        judged.negative_controls,
        judged.corpus_form_controls,
        judged.openssl_calls
    )
}
