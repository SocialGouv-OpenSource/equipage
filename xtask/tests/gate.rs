//! The gate itself: what `task check` runs, and what CI runs.
//!
//! The guards are only worth what the gate calls. These tests read
//! `Taskfile.yml` and the CI workflow of the repository as text, with a
//! small line-oriented reader: no YAML parser, the two files keep a plain
//! shape and a shape the reader does not know is an error, never a pass.

use std::fs;
use std::path::Path;

/// The members of the gate, in the order they run.
const MEMBERS: [&str; 6] = [
    "fmt:check",
    "lint",
    "test",
    "agents:tree",
    "docs:links",
    "public:check",
];

fn repository_file(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path);
    fs::read_to_string(&full).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// A line that carries something: its indentation and its text. Blank lines
/// and comment lines carry nothing.
fn meaningful(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().filter_map(|line| {
        let body = line.trim();
        let indent = line.len() - line.trim_start().len();
        (!body.is_empty() && !body.starts_with('#')).then_some((indent, body))
    })
}

/// The lines nested under the first line that is exactly `key` at the
/// indentation `indent`: every following line indented deeper.
fn nested<'a>(
    lines: &[(usize, &'a str)],
    indent: usize,
    key: &str,
) -> Result<Vec<(usize, &'a str)>, String> {
    let at = lines
        .iter()
        .position(|&(found, body)| found == indent && body == key)
        .ok_or_else(|| format!("no `{key}` at indentation {indent}"))?;
    Ok(lines[at + 1..]
        .iter()
        .take_while(|&&(found, _)| found > indent)
        .copied()
        .collect())
}

/// The tasks that `check` calls, in order. A command of `check` that is not
/// a plain `- task: <name>` is an error: the reader does not guess what it
/// runs.
fn check_members(taskfile: &str) -> Result<Vec<String>, String> {
    let lines: Vec<(usize, &str)> = meaningful(taskfile).collect();
    let tasks = nested(&lines, 0, "tasks:")?;
    let check = nested(&tasks, 2, "check:")?;
    let commands = nested(&check, 4, "cmds:")?;
    if commands.is_empty() {
        return Err("`check` has no command".to_string());
    }
    commands
        .into_iter()
        .map(|(indent, body)| match body.strip_prefix("- task: ") {
            Some(name) if indent == 6 && !name.contains([' ', '#', '{']) => Ok(name.to_string()),
            _ => Err(format!("unexpected command in `check`: `{body}`")),
        })
        .collect()
}

/// Every command a step of the workflow runs: the value of each `run:` key,
/// or the lines of its block when the value is `|` or `>`.
fn run_commands(workflow: &str) -> Vec<String> {
    let lines: Vec<(usize, &str)> = meaningful(workflow).collect();
    let mut commands = Vec::new();
    for (at, &(indent, body)) in lines.iter().enumerate() {
        let Some(value) = body.strip_prefix("- ").unwrap_or(body).strip_prefix("run:") else {
            continue;
        };
        let value = value.trim();
        if value.starts_with(['|', '>']) {
            commands.extend(
                lines[at + 1..]
                    .iter()
                    .take_while(|&&(found, _)| found > indent)
                    .map(|&(_, line)| line.to_string()),
            );
        } else {
            commands.push(value.to_string());
        }
    }
    commands
}

/// True for `devbox run -- task [flags] check`: the gate, with the tools
/// devbox pins.
fn runs_the_gate_through_devbox(command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    match words.as_slice() {
        ["devbox", "run", "--", "task", flags @ .., "check"] => {
            flags.iter().all(|flag| flag.starts_with('-'))
        }
        _ => false,
    }
}

/// Checks that the workflow runs the gate exactly once, through devbox, and
/// runs no build tool outside devbox.
fn ci_runs_the_gate(workflow: &str) -> Result<(), String> {
    let commands = run_commands(workflow);
    let gates = commands
        .iter()
        .filter(|command| runs_the_gate_through_devbox(command))
        .count();
    if gates != 1 {
        return Err(format!(
            "{gates} step(s) run `devbox run -- task check`, expected 1: {commands:?}"
        ));
    }
    for command in &commands {
        let builds = command
            .split_whitespace()
            .any(|word| matches!(word, "task" | "cargo" | "xtask"));
        if builds && !command.starts_with("devbox run -- ") {
            return Err(format!("`{command}` runs outside devbox"));
        }
    }
    Ok(())
}

fn members() -> Vec<String> {
    MEMBERS.iter().map(|member| member.to_string()).collect()
}

fn member_line(member: &str) -> String {
    format!("      - task: {member}\n")
}

#[test]
fn check_runs_its_six_members_in_order() {
    assert_eq!(
        check_members(&repository_file("Taskfile.yml")),
        Ok(members())
    );
}

#[test]
fn the_reader_sees_a_member_removed_from_check() {
    let taskfile = repository_file("Taskfile.yml");
    for removed in MEMBERS {
        let line = member_line(removed);
        assert!(taskfile.contains(&line), "{removed}");
        let without = taskfile.replacen(&line, "", 1);
        let left: Vec<String> = members()
            .into_iter()
            .filter(|member| member != removed)
            .collect();
        assert_eq!(check_members(&without), Ok(left), "{removed}");
        let commented = taskfile.replacen(&line, &format!("      # - task: {removed}\n"), 1);
        assert_ne!(check_members(&commented), Ok(members()), "{removed}");
    }
}

#[test]
fn the_reader_sees_members_reordered_added_or_replaced() {
    let taskfile = repository_file("Taskfile.yml");
    for pair in MEMBERS.windows(2) {
        let in_order = format!("{}{}", member_line(pair[0]), member_line(pair[1]));
        let swapped = format!("{}{}", member_line(pair[1]), member_line(pair[0]));
        assert!(taskfile.contains(&in_order), "{pair:?}");
        let reordered = taskfile.replacen(&in_order, &swapped, 1);
        let read = check_members(&reordered).expect("six plain members");
        assert_ne!(read, members(), "{pair:?}");
        assert_eq!(read.len(), 6, "{pair:?}");
    }
    let last = member_line("public:check");
    let added = taskfile.replacen(&last, &format!("{last}{}", member_line("extra")), 1);
    assert_eq!(check_members(&added).map(|read| read.len()), Ok(7));
    for replacement in [
        "      - echo skipped\n",
        "      - task: {{.MEMBER}}\n",
        "      - cmd: true\n",
        "        - task: lint\n",
    ] {
        let replaced = taskfile.replacen(&member_line("lint"), replacement, 1);
        let error = check_members(&replaced).expect_err(replacement);
        assert!(
            error.starts_with("unexpected command in `check`"),
            "{error}"
        );
    }
    let renamed = taskfile.replacen("\n  check:\n", "\n  verify:\n", 1);
    assert_eq!(
        check_members(&renamed),
        Err("no `check:` at indentation 2".to_string())
    );
    let first = member_line("fmt:check");
    let emptied = taskfile.replacen(
        &format!("    cmds:\n{first}"),
        &format!("    steps:\n{first}"),
        1,
    );
    assert_eq!(
        check_members(&emptied),
        Err("no `cmds:` at indentation 4".to_string())
    );
}

#[test]
fn ci_runs_the_gate_through_devbox() {
    let workflow = repository_file(".github/workflows/ci.yml");
    assert_eq!(ci_runs_the_gate(&workflow), Ok(()));
}

#[test]
fn the_reader_sees_a_ci_command_that_is_not_the_gate_through_devbox() {
    let workflow = repository_file(".github/workflows/ci.yml");
    let gate = run_commands(&workflow)
        .into_iter()
        .find(|command| runs_the_gate_through_devbox(command))
        .expect("the gate step");
    assert!(workflow.contains(&gate));
    for other in [
        "task check",
        "devbox run -- task test",
        "devbox run -- task check lint",
        "devbox run -- cargo test --workspace",
        "devbox run task check",
        "echo devbox run -- task check",
        "devbox run -- task check || true",
        "",
    ] {
        let changed = workflow.replacen(&gate, other, 1);
        assert!(ci_runs_the_gate(&changed).is_err(), "{other:?}");
    }
    let twice = format!("{workflow}\n      - run: {gate}\n");
    assert!(ci_runs_the_gate(&twice).is_err());
    let outside = format!("{workflow}\n      - name: More\n        run: cargo test\n");
    assert_eq!(
        ci_runs_the_gate(&outside),
        Err("`cargo test` runs outside devbox".to_string())
    );
    let block = format!("{workflow}\n      - run: |\n          echo one\n          task lint\n");
    assert_eq!(
        ci_runs_the_gate(&block),
        Err("`task lint` runs outside devbox".to_string())
    );
    let flagged = workflow.replacen(&gate, "devbox run -- task --exit-code check", 1);
    assert_eq!(ci_runs_the_gate(&flagged), Ok(()));
}
