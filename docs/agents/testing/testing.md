# Testing — the proof discipline

"Verified" means demonstrated: the command, its exit code, what it printed.
This page says which proof a change owes, how a test earns trust, and what a
test may touch.

## Two layers

| Layer | Proves | Cost | Runs |
|---|---|---|---|
| **Deterministic** | the real code paths, on synthetic inputs: invented organisations and hosts, test signing keys, fake host endpoints | free | in the gate, locally and in CI |
| **Live** | what a real host install does, or what a real profile from the private repository resolves to | a real install, private data | by hand, **never in public CI** |

The deterministic layer is the reflex. Today it holds the tests of the
repository guards; contracts, core and host bindings join it as their lots
land. A behaviour that can be reached without a real host or a real profile
belongs there: moving it to the live layer because that was quicker to write
is how a suite stops being run.

The live layer cannot run in public CI: a real profile is private, and its
values would end in public logs; a real host install is somebody's machine.
So it leaves no trace unless the session writes one. In the pull request,
**say which live target ran** (which host, at which tag, on what kind of
install) **or write "not re-proven"** with what is missing. Silence reads as
"proven" to every later reader, which is the one thing it never means.

## What a session owes

By what it touched:

1. **Anything**: the gate, whole
   ([below](#run-the-command-of-the-gate)), and a test of the change, seen
   red ([the mutation rule](#the-mutation-rule)).
2. **A refusal** (verification, parsing, admission of a destination, any
   [blocking code](../workflow/adversarial-review-loop.md#blocking-code-here)):
   a negative witness for each refusal branch, and beside it a valid twin
   that differs by one field, so the test proves the refusal and not a
   malformed fixture.
3. **A guard of the repository**: the proof that it bites, on a miniature
   tree broken in exactly one way per rule.
4. **Shared state or anything concurrent**: the results built in both
   orders. A test that can go red in one order only is flaky, not a witness.
5. **What only a host can prove** (a host binding, a write into a host's
   configuration): the deterministic test against a double that carries
   every term of the real producer, no kinder and no stricter; then the live
   target on a disposable install, named in the pull request, or "not
   re-proven".
6. **A live target fails**: it is a finding, not a chore. It is never relaxed
   until it passes: file it ([debt balance](../workflow/debt-balance.md)).

More tests is not more proof. A test exercises a **site**; what it claims is a
**guarantee**. Count honestly: "N guards seen refusing N examples" is not "N
guards proven".

## The mutation rule

A test nobody has seen fail proves nothing. For every fix and every new
guarantee:

1. **Correct** the code.
2. **Write the test.**
3. **Put the exact defect back**, in the production code, not in the test and
   not in a double.
4. **The test goes red on its own assertion**: not on a compile error, not on
   a panic elsewhere, not through another test.
5. **Restore** the code identically: `git diff` on the file shows only the
   fix.
6. **Green again.**

Only then is it "fixed and tested", and **the commit says what was
mutated**, for example:

```
Mutation: the threshold comparison in the verifier turned from >= to >;
threshold_not_met_is_refused went red on its assertion; restored.
```

Without the budget to mutate, say so in the same place: **"fixed, not
verified by mutation"**. That sentence is honest and actionable; a silent
green is neither.

Three refinements, each of which changes the verdict:

- **Mutate toward the forbidden alternative**, not toward nothing. Deleting a
  check proves the check is present; turning "both signatures" into "either
  signature", with a fixture where either would be wrong, proves the choice.
- **One fixture per branch.** Each mutation reddens its own test and only its
  own; a mutation that breaks the build falsifies nothing.
- **Name a test for what its mutation reddens.** When no mutation separates
  the elaborate version of a test from the simple one, keep the simple one.

### What only mutation catches

- **The tautological test**, which computes its expected value with the
  logic under test, or with a copy of it. It stays green whatever the logic
  does. Call the production function from both sides, expect a literal.
- **The assertion on the screen, not on the effect.** "Saved" printed is not
  the state written. Read back what was written, with the reader a host
  would use.
- **The assertion that runs before the asynchronous effect.** It checks a
  state the effect has not reached yet, and passes. Wait on a condition,
  never on a delay.
- **The test that is never collected**: a module not declared, a file outside
  what cargo compiles, a test behind a feature the gate does not enable, an
  `#[ignore]` left in. `cargo test -- --list` shows what is collected; a
  deliberately false assertion must fail.
- **Two guards that cover each other.** Each looks tested, and removing
  either changes nothing because the other still refuses. One scenario per
  guard, built so that this guard alone stands between the input and
  acceptance.

## Run the command of the gate

Before announcing green, run **the gate's own command**, not a neighbour,
from the root of the worktree. The log stays under the worktree's own
`target/`, which git ignores and no other session shares:

```sh
mkdir -p target
log=target/check.log
devbox run -- task check > "$log" 2>&1; echo "exit=$?"
```

- **Never pipe a gate command** into `head`, `tail` or `grep`. The exit code
  read is then the pipe's last command, and `head` closing early kills the
  run. Redirect to a file, read the exit code at once, filter the file
  afterwards.
- **The gate says pass or fail.** Zero is green; `task` answers one non-zero
  code whenever a member fails, whatever that member returned. A guard run
  directly, `devbox run -- cargo run -q -p xtask -- <guard>`, shows its own
  code ([the guards](../workflow/public-repository.md#the-three-guards)).
- **`task check` is an aggregate**: formatting, lints, tests, the tree guard,
  links, the public-repository rule. Running four of its members proves
  nothing about the other two. [Taskfile.yml](../../../Taskfile.yml) is its
  definition; read it instead of remembering it.
- **The guards read the files git tracks.** A file not yet added is invisible
  to them: `devbox run -- task check UNTRACKED=1` includes it. The variable
  is read after the task name only: a guard task refuses to run while the
  environment exports it, so an exported variable never changes what the
  gate judges.
- **CI runs this same command.** A local run comes before CI and does not
  replace it: another machine sees what this one hides. Green is read on the
  head commit of the pull request.
- **A missing prerequisite is "not verified"**, never green: a tool that
  could not start, a network the sandbox refused.

## A test stays in its scratch

Equipage exists to write the configuration of other tools. A test that
escapes its scratch rewrites the configuration of the person running it.

- **A test never touches the home directory or a real host configuration.**
  It never resolves a real state or configuration directory, never reads a
  real key store, never starts a real host against real state.
- **Prefer in-memory inputs.** The core is designed without I/O: a profile
  is bytes, a clock is a value, a resolved configuration is a return value.
  Most tests need no file.
- **When a file is needed**, it lives in a directory the test created, under
  the temporary directory the test framework provides. For an integration
  test, cargo sets `CARGO_TARGET_TMPDIR` for that purpose.
- **A child process gets its world from the test**: its working directory,
  `HOME`, the `XDG_*` variables and its temporary directory all point into
  the scratch, set explicitly on the command. An inherited environment is a
  path to the real home.
- **A test deletes only what it created**, under that temporary directory,
  and it is better to delete nothing: the tests of this repository delete
  nothing. Cargo creates that directory and never empties it, so the scratch
  of every run stays until `cargo clean` reclaims it with the rest of
  `target/`. A test never deletes a path that came from elsewhere: the
  output or the working directory of a child, an error message, an
  environment variable, a configuration value. Such a path can be the home
  directory.
- **A guard before a destructive act is fatal.** Check the path first:
  absolute, resolved through its symbolic links, strictly under the
  directory the test owns. A failed check stops the test. A guard that
  reports and continues has protected nothing.

## Mutation tools and fuzzing run in a sandbox

Mutation testing, fault injection, fuzzing and any script that deletes run in
a sandbox, a container or a dedicated user, **never with write access to the
real home directory**. The sandbox is never switched off to get a test
through.

Read a mutant before running it. One that touches a working directory, a
path, `HOME`, a temporary-directory variable or a clean-up step is a deletion
risk: it can turn "remove the scratch" into "remove what the variable now
points at".

## A flaky test is worse than none

It makes a real regression indistinguishable from noise, and teaches every
reader to rerun instead of reading.

- **Run a suite ten times before believing it**, new or changed (`$log` as
  set above):

  ```sh
  for i in 1 2 3 4 5 6 7 8 9 10; do
    devbox run -- cargo test --workspace > "$log.$i" 2>&1 || echo "run $i: exit $?"
  done
  ```

- **A failure that depends on the machine is recorded and explained**, never
  relaxed: no lengthened delay, no retry, no assertion widened until it
  passes.
  Find the cause; the usual ones are an order nothing guarantees, a delay
  standing in for a condition, and state shared between two tests.
- **"First wins" is a fact only when the order is one.** A test does not
  rebuild a fact from the order of concurrent events or of two lines in a
  file: the fact travels with the result, written by the code that knows it.
