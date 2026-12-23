# Equipage — agent instructions

Equipage is the parent component of the SocialGouv collaborative suite: it
integrates and auto-configures Alpaga (Tchap/Matrix client), Sepia (AI agent
harness) and iterion (AI workflow engine) from a signed organisation profile.
Rust workspace, MIT, public. This is the one instruction file every session
loads, Claude Code through `CLAUDE.md`. Everything else is read on demand from
[the tree](docs/agents/README.md): open the page your task names before you
start. **The owner** is the person who owns this repository and arbitrates.

## Find before you read

- **Exact** (where is X, who depends on Y): `git grep` and `cargo metadata`;
  every command is written once in [Taskfile.yml](Taskfile.yml).
- **How and why**: the indexes, one "read it when" line per page
  ([the tree](docs/agents/README.md)).
- **What a host does**: read its source under `.repos/<host>`, at the tag you
  target; never assume it ([hosts](docs/agents/workflow/host-repositories.md)).

## Setup and the gate you owe

- Tooling comes from devbox, never the host: `devbox run -- task <name>`;
  `task` lists every command ([devbox.json](devbox.json)). Git alone is the
  machine's, 2.43 or later: commit signing depends on the machine's own
  signing setup.
- `task check` is the gate, and CI runs that same command: format, lints,
  tests, tree guard, links, public rule, contract crate guards and phone
  builds. Run it whole before a push, unpiped, and read its exit code:
  non-zero is a failure
  ([the gate](docs/agents/testing/testing.md#run-the-command-of-the-gate)).
- `task publish:check` is owed locally before every push and before any text
  is posted to the forge. It never passes without the private deny-list,
  which stays outside the tracked tree
  ([the guards](docs/agents/workflow/public-repository.md#the-three-guards)).
- The live layer (a real host install, a real profile) runs in no CI job: say
  which target ran, or write "not re-proven"
  ([two layers](docs/agents/testing/testing.md#two-layers)).

## Non-negotiables

- **Public repository.** Everything written here is public at the push:
  nothing internal (hostname, identity realm, team, model list, private
  repository, machine path) and no personal data of a user or a colleague, in
  code, fixtures, commits, branch names, issues, pull requests or board
  fields. Examples use reserved names
  ([the rule](docs/agents/workflow/public-repository.md)).
- **The trust chain refuses.** It never warns and continues: a profile that
  does not verify configures nothing
  ([blocking code](docs/agents/workflow/adversarial-review-loop.md#blocking-code-here)).
  Every cryptography choice goes through
  [pq-crypto](.agents/skills/pq-crypto/SKILL.md).
- **Hosts are sovereign.** Work in Alpaga follows Alpaga's rules and is
  written in French there; work in Sepia follows Sepia's rules. Equipage
  reaches a host only through its adapter and never writes into a host's files
  directly ([hosts](docs/agents/workflow/host-repositories.md)).
- **Commits.** Conventional, signed, authored AND committed by the owner, with
  an honest `Co-Authored-By` per model; explicit paths only, never
  `git add -A` ([commits](docs/agents/workflow/review-and-merge.md#commits)).
- **Landing is a signed fast-forward.** `main` advances to the very commits of
  the branch; the forge never squashes
  ([landing](docs/agents/workflow/review-and-merge.md#landing)).
- **Review loop.** A local adversarial round before every push; reviewed work
  carries `Adversarial-Rounds:` and `Adversarial-Model:`
  ([the loop](docs/agents/workflow/adversarial-review-loop.md)).
- **Tests are seen red.** Every test is seen red by mutation, and the commit
  says what was mutated
  ([mutation](docs/agents/testing/testing.md#the-mutation-rule)). Mutation
  tools, fault injection and fuzzing run in a sandbox, never with write
  access to the real home
  ([sandbox](docs/agents/testing/testing.md#mutation-tools-and-fuzzing-run-in-a-sandbox)).
- **Tests stay in their scratch.** They never touch a real host configuration
  or the home directory
  ([isolation](docs/agents/testing/testing.md#a-test-stays-in-its-scratch)).
- **Pay discoveries back.** A discovery lands in the tree: content in its
  page, one line in its index. A paragraph that would grow this file belongs
  there ([adding a page](docs/agents/README.md#adding-to-the-tree)).

## Philosophy

Five pillars, candidates awaiting the owner's arbitration
([status](docs/agents/README.md#the-pillars-are-candidates)):

1. **The signed profile is the only authority.** A host is configured from
   it, never from a value written in this code
   ([where values live](docs/agents/workflow/public-repository.md#where-these-values-live)).
2. **Refuse rather than guess.** An explicit error, never a silent fallback
   ([blocking code](docs/agents/workflow/adversarial-review-loop.md#blocking-code-here)).
3. **The contract is the seam.** A new host is a new adapter, never an
   `if host ==`
   ([the adapter](docs/agents/workflow/host-repositories.md#what-equipage-may-do-to-a-host)).
4. **Hosts stay usable without Equipage**
   ([the adapter](docs/agents/workflow/host-repositories.md#what-equipage-may-do-to-a-host)).
5. **Public by construction.** What belongs to one organisation is data, kept
   outside this repository
   ([the rule](docs/agents/workflow/public-repository.md)).

## Work tracking

The project board is the truth for ongoing work: every non-trivial task is an
issue under an `epic:`, as a sub-issue and through the `Epic` field
([board](docs/agents/workflow/board.md)).

- **A — plan.** Empty the Inbox, make statuses true, pick a ticket and claim
  it: In progress and a "claimed" comment (UTC time, worktree, branch). The
  draft pull request joins the claim at the first push. Never touch another
  session's claim without the owner's arbitration
  ([the claim](docs/agents/workflow/board.md#the-claim)).
- **B — dev.** In a dedicated worktree under `.claude/worktrees/`, never the
  primary checkout ([worktrees](docs/agents/workflow/worktrees.md)).
- **C — close.** Link the evidence, set the status, update the epic's `Latest`
  and `Next`, release the claim. An unheld In progress ticket is a board bug,
  epics apart: an epic is not claimed. An epic closes with its
  [debt balanced](docs/agents/workflow/debt-balance.md).
