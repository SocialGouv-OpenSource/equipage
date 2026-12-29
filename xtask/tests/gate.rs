//! The gate itself: what `task check` runs, and what CI runs.
//!
//! The guards are only worth what the gate calls. These tests read
//! `Taskfile.yml` and the CI workflow of the repository as text, with a
//! small line-oriented reader: no YAML parser, the two files keep a plain
//! shape and a shape the reader does not know is an error, never a pass.

use std::fs;
use std::path::Path;

/// The members of the gate, in the order they run.
const MEMBERS: [&str; 13] = [
    "fmt:check",
    "lint",
    "test",
    "agents:tree",
    "docs:links",
    "public:check",
    "deps:check",
    "contract:sources",
    "contract:cross",
    "conformance:ownership",
    "conformance:check",
    "conformance:crypto",
    "conformance:corpora",
];

/// What each member of the gate, and the internal task the guards share,
/// holds besides its description: every line, indentation relative to the
/// task. A member that runs something else, a `status:` that skips it, a
/// precondition that stops it, all change these lines.
const BODIES: [(&str, &[&str]); 15] = [
    (
        "check",
        &[
            "cmds:",
            "  - task: fmt:check",
            "  - task: lint",
            "  - task: test",
            "  - task: agents:tree",
            "  - task: docs:links",
            "  - task: public:check",
            "  - task: deps:check",
            "  - task: contract:sources",
            "  - task: contract:cross",
            "  - task: conformance:ownership",
            "  - task: conformance:check",
            "  - task: conformance:crypto",
            "  - task: conformance:corpora",
        ],
    ),
    ("fmt:check", &["cmds:", "  - cargo fmt --all -- --check"]),
    (
        "lint",
        &[
            "cmds:",
            "  - cargo clippy --workspace --all-targets -- -D warnings",
        ],
    ),
    ("test", &["cmds:", "  - cargo test --workspace"]),
    (
        "agents:tree",
        &[
            "cmds:",
            "  - task: guard",
            "    vars: { GUARD: agents-tree }",
        ],
    ),
    (
        "docs:links",
        &["cmds:", "  - task: guard", "    vars: { GUARD: links }"],
    ),
    (
        "public:check",
        &["cmds:", "  - task: guard", "    vars: { GUARD: public }"],
    ),
    ("deps:check", &["cmds:", "  - '{{.XTASK}} deps'"]),
    (
        "contract:sources",
        &[
            "cmds:",
            "  - task: guard",
            "    vars: { GUARD: contract-sources }",
        ],
    ),
    (
        "contract:cross",
        &[
            "cmds:",
            "  - for: [aarch64-linux-android, aarch64-apple-ios]",
            "    cmd: cargo build --locked --target {{.ITEM}} -p equipage-contract",
        ],
    ),
    (
        "conformance:ownership",
        &[
            "cmds:",
            "  - python3 -I scripts/corpus.py check",
            r#"  - '{{.XTASK}} sandbox --root target/corpus-tests -- python3 -I {{shellQuote (print .ROOT_DIR "/scripts/test_corpus.py")}}'"#,
            r#"  - '{{.XTASK}} sandbox --root target/corpus-tests -- python3 -I {{shellQuote (print .ROOT_DIR "/scripts/test_segments.py")}}'"#,
        ],
    ),
    (
        "conformance:check",
        &[
            "cmds:",
            "  - cargo run -q -p equipage-conformance -- check",
            "  - task: guard",
            "    vars: { GUARD: conformance-sources }",
        ],
    ),
    (
        "conformance:crypto",
        &[
            "cmds:",
            "  - cargo run -q -p equipage-conformance -- crypto",
        ],
    ),
    (
        "conformance:corpora",
        &[
            "cmds:",
            r#"  - '{{.XTASK}} sandbox --root target/corpus-tests -- python3 -I {{shellQuote (print .ROOT_DIR "/scripts/test_extract_acvp.py")}}'"#,
            "  - cargo run -q -p equipage-conformance -- corpora",
        ],
    ),
    (
        "guard",
        &[
            "internal: true",
            "requires:",
            "  vars: [GUARD]",
            "preconditions:",
            "  - sh: '[ -z \"${UNTRACKED:-}\" ]'",
            "    msg: 'UNTRACKED is exported in the environment; it is read from the command line only: unset it, then pass UNTRACKED=1 after the task name'",
            "  - sh: '[ -z {{shellQuote (.UNTRACKED | default \"\")}} ] || [ {{shellQuote (.UNTRACKED | default \"\")}} = 1 ]'",
            "    msg: 'UNTRACKED accepts only 1 (or unset); refusing to guess what another value means'",
            "cmds:",
            "  - '{{.XTASK}} {{.GUARD}}{{if .UNTRACKED}} --untracked{{end}}'",
        ],
    ),
];

/// The command the guards are run with.
const XTASK: &str = "XTASK: cargo run -q -p xtask --";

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

/// The lines of the task `name` but its description, indentation relative
/// to the task's keys.
fn task_body(taskfile: &str, name: &str) -> Result<Vec<String>, String> {
    let lines: Vec<(usize, &str)> = meaningful(taskfile).collect();
    let tasks = nested(&lines, 0, "tasks:")?;
    let task = nested(&tasks, 2, &format!("{name}:"))?;
    Ok(task
        .into_iter()
        .filter(|&(indent, body)| !(indent == 4 && body.starts_with("desc:")))
        .map(|(indent, body)| format!("{}{body}", " ".repeat(indent.saturating_sub(4))))
        .collect())
}

/// Checks every task of [`BODIES`] and the variable the guards run with.
fn gate_tasks_run_their_guards(taskfile: &str) -> Result<(), String> {
    for (name, expected) in BODIES {
        let body = task_body(taskfile, name)?;
        if body != expected {
            return Err(format!("`{name}` holds {body:?}, expected {expected:?}"));
        }
    }
    let lines: Vec<(usize, &str)> = meaningful(taskfile).collect();
    let vars = nested(&lines, 0, "vars:")?;
    if vars != [(2, XTASK)] {
        return Err(format!("`vars` holds {vars:?}, expected `{XTASK}`"));
    }
    Ok(())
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

/// The keys that can keep a job or a step green without running it.
/// `needs:` too: a prerequisite skipped on a pull request skips the job
/// that needs it, and a skipped job may not block the merge.
const SKIPPING_KEYS: [&str; 3] = ["if:", "continue-on-error:", "needs:"];

/// Checks that the job `check`, the one the repository's ruleset requires,
/// runs the gate in exactly one of its steps, and that neither the job nor
/// that step carries a key that skips them or ignores their failure.
fn the_gate_job_runs_unconditionally(workflow: &str) -> Result<(), String> {
    let lines: Vec<(usize, &str)> = meaningful(workflow).collect();
    let jobs = nested(&lines, 0, "jobs:")?;
    let job = nested(&jobs, 2, "check:")?;
    let skips = |body: &str| SKIPPING_KEYS.iter().any(|key| body.starts_with(key));
    if let Some((_, body)) = job
        .iter()
        .find(|&&(indent, body)| indent == 4 && skips(body))
    {
        return Err(format!("the job `check` holds `{body}`"));
    }
    let steps = nested(&job, 4, "steps:")?;
    let mut starts: Vec<usize> = steps
        .iter()
        .enumerate()
        .filter(|(_, (indent, body))| *indent == 6 && body.starts_with("- "))
        .map(|(at, _)| at)
        .collect();
    starts.push(steps.len());
    let mut gate_steps = 0;
    for pair in starts.windows(2) {
        let step = &steps[pair[0]..pair[1]];
        let text: String = step.iter().map(|(_, body)| format!("{body}\n")).collect();
        if !run_commands(&text)
            .iter()
            .any(|command| runs_the_gate_through_devbox(command))
        {
            continue;
        }
        gate_steps += 1;
        for (at, &(indent, body)) in step.iter().enumerate() {
            let key = if at == 0 { &body[2..] } else { body };
            if (at == 0 || indent == 8) && skips(key) {
                return Err(format!("the step that runs the gate holds `{key}`"));
            }
        }
    }
    if gate_steps != 1 {
        return Err(format!(
            "the job `check` has {gate_steps} step(s) that run the gate, expected 1"
        ));
    }
    Ok(())
}

/// Checks that the workflow runs the gate exactly once, through devbox,
/// unconditionally, and runs no build tool outside devbox.
fn ci_runs_the_gate(workflow: &str) -> Result<(), String> {
    the_gate_job_runs_unconditionally(workflow)?;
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
fn check_runs_its_members_in_order() {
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
        let read = check_members(&reordered).expect("plain members");
        assert_ne!(read, members(), "{pair:?}");
        assert_eq!(read.len(), MEMBERS.len(), "{pair:?}");
    }
    let last = member_line(MEMBERS[MEMBERS.len() - 1]);
    let added = taskfile.replacen(&last, &format!("{last}{}", member_line("extra")), 1);
    assert_eq!(
        check_members(&added).map(|read| read.len()),
        Ok(MEMBERS.len() + 1)
    );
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
fn the_gate_tasks_run_their_guards() {
    assert_eq!(
        gate_tasks_run_their_guards(&repository_file("Taskfile.yml")),
        Ok(())
    );
}

#[test]
fn the_reader_sees_a_gate_task_that_runs_something_else() {
    let taskfile = repository_file("Taskfile.yml");
    for (from, to) in [
        ("      - '{{.XTASK}} deps'\n", "      - 'true'\n"),
        (
            "      - '{{.XTASK}} deps'\n",
            "      - '{{.XTASK}} deps || true'\n",
        ),
        (
            "        vars: { GUARD: contract-sources }\n",
            "        vars: { GUARD: links }\n",
        ),
        ("  deps:check:\n", "  deps:check:\n    status: [true]\n"),
        (
            "      - for: [aarch64-linux-android, aarch64-apple-ios]\n",
            "      - for: [aarch64-linux-android]\n",
        ),
        (
            "      - for: [aarch64-linux-android, aarch64-apple-ios]\n",
            "      - for: [aarch64-apple-ios]\n",
        ),
        (
            "        cmd: cargo build --locked --target {{.ITEM}} -p equipage-contract\n",
            "        cmd: cargo build --locked --target {{.ITEM}} -p equipage-contract || true\n",
        ),
        (
            "        cmd: cargo build --locked --target {{.ITEM}} -p equipage-contract\n",
            "        cmd: cargo build --locked --target {{.ITEM}} -p equipage-contract\n        ignore_error: true\n",
        ),
        (
            "      - python3 -I scripts/corpus.py check\n",
            "      - true\n",
        ),
        (
            "      - cargo run -q -p equipage-conformance -- check\n",
            "      - cargo run -q -p equipage-conformance -- index\n",
        ),
        (
            "        vars: { GUARD: conformance-sources }\n",
            "        vars: { GUARD: contract-sources }\n",
        ),
        (
            "      - '{{.XTASK}} {{.GUARD}}{{if .UNTRACKED}} --untracked{{end}}'\n",
            "      - 'true'\n",
        ),
        ("  XTASK: cargo run -q -p xtask --\n", "  XTASK: true\n"),
        ("  check:\n", "  check:\n    status: [true]\n"),
        ("  check:\n", "  check:\n    preconditions: [false]\n"),
    ] {
        assert_eq!(taskfile.matches(from).count(), 1, "{from}");
        let changed = taskfile.replacen(from, to, 1);
        assert!(gate_tasks_run_their_guards(&changed).is_err(), "{to}");
    }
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
    for (from, to) in [
        (
            "      - name: Run the gate\n",
            "      - name: Run the gate\n        if: ${{ false }}\n",
        ),
        (
            "      - name: Run the gate\n",
            "      - name: Run the gate\n        continue-on-error: true\n",
        ),
        (
            "      - name: Run the gate\n",
            "      - if: ${{ false }}\n        name: Run the gate\n",
        ),
        (
            "    runs-on: ubuntu-24.04\n",
            "    runs-on: ubuntu-24.04\n    if: ${{ false }}\n",
        ),
        (
            "    runs-on: ubuntu-24.04\n",
            "    runs-on: ubuntu-24.04\n    continue-on-error: true\n",
        ),
        (
            "    runs-on: ubuntu-24.04\n",
            "    runs-on: ubuntu-24.04\n    needs: prerequisite\n",
        ),
    ] {
        assert_eq!(workflow.matches(from).count(), 1, "{from}");
        let changed = workflow.replacen(from, to, 1);
        assert!(ci_runs_the_gate(&changed).is_err(), "{to}");
    }
    // The gate moved out of `check` into a job of its own.
    let step = "\n      - name: Run the gate\n        run: devbox run -- task check\n";
    assert_eq!(workflow.matches(step).count(), 1);
    let moved = format!(
        "{}\n  other:\n    runs-on: ubuntu-24.04\n    steps:{step}",
        workflow.replacen(step, "\n", 1)
    );
    assert_eq!(
        ci_runs_the_gate(&moved),
        Err("the job `check` has 0 step(s) that run the gate, expected 1".to_string())
    );
    // A second job beside `check` that runs the gate too.
    let beside = format!("{workflow}\n  other:\n    runs-on: ubuntu-24.04\n    steps:{step}");
    assert!(ci_runs_the_gate(&beside).is_err());
    let flagged = workflow.replacen(&gate, "devbox run -- task --exit-code check", 1);
    assert_eq!(ci_runs_the_gate(&flagged), Ok(()));
}
