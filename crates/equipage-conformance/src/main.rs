//! The command line of the conformance tools: `check` runs the lint over
//! the repository of the current directory, `index` writes
//! `conformance/index.json` from the index roots.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use equipage_conformance::index::OpenSsl;
use equipage_conformance::lint::{self, Repo, Summary};

const USAGE: &str = "\
usage: equipage-conformance <command>

  check    lint the vector format (rules 1, 2, 3, 6, 9, 11 (a) and 12 of
           record 0007, section 6, and the share of #46 of rules 4, 5, 7
           and 8) over conformance/, the contract schemas and the
           published registry
  index    write conformance/index.json from the files of the index roots

exit codes: 0 clean, 1 findings (standard output), 2 an error that left
nothing judged";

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
    format!(
        "{} indexed file(s), {} schema(s), {} vector(s) of which {} blocked, {} container fixture(s) whose class is unchecked until the recipe schema, {} scalar table(s): {} row(s) judged, {} with no lot 1 oracle; {} registry entries compared both ways, {} host table(s), {} bound(s) measured; {} twin pair(s) compared, {} mutation entr(y/ies), {} derived value(s) recomputed",
        summary.indexed,
        summary.schemas,
        summary.vectors,
        summary.blocked.len(),
        summary.fixtures_class_unchecked,
        summary.scalar_tables,
        summary.rows_judged,
        summary.rows_without_oracle,
        summary.registries.entries_compared,
        summary.registries.host_tables,
        summary.registries.bounds_measured,
        summary.twins_compared,
        summary.mutation_entries,
        summary.derived_recomputed
    )
}
