# The board — fields, epics, gates and the claim

The project board is the truth for ongoing work. The contract (the three
session phases, the claim rule) is in
[AGENTS.md](../../../AGENTS.md#work-tracking); this page is its mechanics. A
finding made on the way gets one of the four outcomes of
[debt balance](debt-balance.md#decide-at-discovery).

The board is project 2 of the organisation `SocialGouv-OpenSource`, named
**Equipage Board** and linked to this repository only:
<https://github.com/orgs/SocialGouv-OpenSource/projects/2>. A host's own
board is never reused for Equipage work.

## Fields

| Field | Kind | On | Meaning |
|---|---|---|---|
| `Status` | single select | every item | Is someone on it? A claim lifecycle for a ticket, not a progress scale. |
| `Epic` | single select | every item | The lot the item belongs to: a projection of its parent. |
| `State of play` | single select | epics only | How far is the lot? Grades evidence, not ambition. |
| `Area` | single select | every item | The part of the workspace or the host concerned. |
| `Priority` | single select | epics | Which lot matters first. A ticket carries one only when it is urgent by itself. |
| `Waiting on` | single select | gates, blocked items | The role whose decision or act is awaited. |
| `Latest` | text | epics only | The most recent *proven* advance, dated, with its ticket. |
| `Next` | text | epics only | The very next step, one line; a decision says whose it is. |
| `Host ref` | text | tracking tickets | The address of the ticket or pull request in the host. |

`Status` has five values:

- **Inbox**: not triaged. Every new issue arrives here, and leaves it with
  its epic, its area and `Planned`, or closed with a reason.
- **Planned**: triaged and ready to pick up.
- **In progress**: for a ticket, claimed by a live session
  ([the claim](#the-claim)); for an epic, started ([epics](#epics)).
- **Blocked**: stopped on a named decision or gate; `Waiting on` says whose.
- **Done**: closed, its evidence linked.

The options of the other single-select fields, `Epic` apart (one option per
epic):

- `State of play`: blocked, gap identified, running but to watch, humming,
  and design stage for a lot with nothing built.
- `Area`: contract, core, cli, signer, host-sepia, host-alpaga, repo-docs.
- `Priority`: P0, P1, P2.
- `Waiting on`: owner decision, Alpaga maintainers, Sepia maintainers,
  infrastructure.

## Labels

`epic`, `gate`, `design`, `debt:caused`, `debt:revealed`, `host:alpaga`,
`host:sepia`. Issue types are the organisation's: none is created for
Equipage, since a new type would appear in all its repositories.

Title prefixes say what an issue is: `epic:`, `gate:`, `design:` (a
specification an epic consumes as a sub-issue), `track(<host>):`; anything
else is titled like a conventional commit.

## Epics

An epic is an issue titled `epic: <emoji> <objective>`, labelled `epic`: one
per lot or horizon of the delivery plan. It is an objective container, not a
specification. Its body has five parts: the objective; where it stands, dated,
with its mark and the evidence linked; what is settled; what is left, which
the forge renders from the sub-issues; what blocks, named.

Membership is held twice, on purpose:

- **Sub-issues are the authority.** They are native, they survive off the
  board, and an agent that only reads issues sees them.
- **The `Epic` field is the projection**, because a view groups and filters
  on a field, not on a parent. An item's `Epic` is the value of the nearest
  epic above it; the epic issue carries its own option. When the two
  disagree, the sub-issues win and the field is corrected.

An epic is not claimed, so its `Status` is not a claim: `In progress` once
anything was done, `Planned` if nothing was, `Blocked` only when a named
decision is pending. Read `State of play`, `Latest` and `Next` to know where
a lot stands. Two habits keep them true: closing a ticket updates its epic's
`Latest`; picking up the next one updates `Next`.

## Gates

A gate is a decision or an agreement that work waits for. It is a ticket
titled `gate: <question>`, labelled `gate`, a sub-issue of its epic, in
`Blocked`, with `Waiting on` set. Tickets that depend on it carry the native
"blocked by" link (`gh issue edit <n> --add-blocked-by <gate>`).

- `Waiting on` names a **role**, never a machine, a hostname, a team or a
  person.
- The question is written so that its answer closes it. A gate closes with
  the evidence of the answer linked, like any ticket.
- A gate is not worked around: a session that needs what the gate holds
  stops there and says so.

## Work in a host

Work done in a host repository has its ticket **in that host**, under that
host's rules ([host repositories](host-repositories.md)). Here it is followed
by a tracking ticket:

- titled `track(<host>): <what is awaited>`, labelled `host:alpaga` or
  `host:sepia`, a sub-issue of the lot's epic;
- with the address of the host's ticket or pull request in `Host ref`;
- closed when the host's ticket is, with its evidence.

A host's issue is **never added to this board** and never made a sub-issue of
an Equipage epic: both are writes on the host's issue, visible there.

## Adding a ticket

1. Write the text to a file and check it
   ([the public-repository rule](public-repository.md#what-the-rule-covers)).
2. Create the issue as a sub-issue of its epic:
   `gh issue create --title '<title>' --body-file <file> --parent <epic>`.
3. See that it is on the board; if not, add it with
   `gh project item-add 2 --owner SocialGouv-OpenSource --url <issue>`.
   Then set `Epic` (its epic's), `Status` and `Area`. A follow-up also
   carries its debt label and `Refs #<anchor>`
   ([debt balance](debt-balance.md)).
4. Check that no item is left without an epic: the `Unassigned` view reads
   0 and [the projection check](#the-projection-check) passes.

`gh project item-edit` sets one field per call, the item named by the
address of its issue and the field by its name, a text field alike:

```sh
gh project item-edit 2 --owner SocialGouv-OpenSource --url <issue> \
  --field 'Status' --value 'Planned'
```

Labels, parent and "blocked by" are properties of the issue, set with
`gh issue edit`, not project fields. No draft item is kept on the board: an
item is an issue, or it is not there. `--limit` defaults to 30 on the list
commands of `gh project` and `gh issue`: without it a long list is cut
silently.

## The claim

A ticket is held by a session from the moment both are true:

1. its `Status` is `In progress`;
2. its latest state comment is a claim:
   `claimed — <UTC time, ISO 8601> — worktree .claude/worktrees/<slug>, branch <type>/<issue>-<slug>`.

The draft pull request, with `Closes #<issue>`, joins the claim at the first
push of the branch and is owed from then on: a pushed branch without its
draft pull request is a defect of the claim.

The comment names the worktree relative to the repository and the branch,
nothing else: no machine path, no session identifier, no name. Sessions act
under one account, so an assignee cannot tell two apart.

**Before claiming**, check that nobody holds the ticket: its status, its
latest comments, the open pull requests that close it.

**Never touch another session's claim without the owner's arbitration.** A
claim that looks dead (an old time, no pull request) is reported to the
owner with what was checked: whether the branch exists on the remote, and
when its last commit was pushed.

**Release** is explicit, at the end of the session or before:

- **Done**, with the evidence linked (the pull request, the commit on `main`,
  the proof), when the work landed;
- **Planned**, with a comment saying where the work stands and where the
  branch is, when it stopped.

An `In progress` ticket with no live session is a defect of the board. An
epic is not concerned: its status follows [its own rule](#epics).

## Views and built-in workflows

Eight views, made and read back on 2026-12-22, beside `View 1`:

| View | Layout | Filter | Column |
|---|---|---|---|
| 🚦 Lot state | board | `label:epic` | `State of play` |
| 📚 Epic map | table | `label:epic` | |
| 🎯 Work by epic | board | `-status:Done -label:epic` | `Epic` |
| 🗂 Kanban | board | `-label:epic` | `Status` |
| 🚀 In flight | table | `status:"In progress",Blocked -label:epic` | |
| 📥 Triage | table | `status:Inbox` | |
| 🧩 Unassigned | table | `no:epic`, must read 0 | |
| 🚧 Gates | table | `label:gate -status:Done` | |

A view is created through the forge's REST API ("Create a view for an
organization-owned project", version 2026-03-10); a field is an integer id,
in `group_by` for rows, in `vertical_group_by` for the columns of a board:

```sh
gh api orgs/SocialGouv-OpenSource/projectsV2/2/fields --jq '.[] | "\(.id) \(.name)"'
gh api --method POST orgs/SocialGouv-OpenSource/projectsV2/2/views -f name='<name>' \
  -f layout=board -f filter='<filter>' -F 'vertical_group_by[]=<field id>'
```

**The built-in workflows** (auto-add limited to this repository, "item
added" to `Inbox`, auto-add of sub-issues) are set in the web interface, by
the owner: neither API reference read that day creates, edits or enables one
(the GraphQL one only deletes). Read back that day: only
`Auto-add sub-issues to project` is enabled, the other two not yet.

Every such setting is **read back** after it is made, never trusted from
the screen or the answer of the call that made it:

```sh
gh api graphql -f query='query{organization(login:"SocialGouv-OpenSource"){projectV2(number:2){views(first:20){nodes{name layout filter groupByFields(first:3){nodes{... on ProjectV2FieldCommon{name}}} verticalGroupByFields(first:3){nodes{... on ProjectV2FieldCommon{name}}}}} workflows(first:20){nodes{name enabled}}}}}'
```

The query stays on one line: `devbox run --` does not keep a line break
inside an argument. A view grouped by another field, or a workflow in
another state, is a defect of the board: say so to the owner.

## The projection check

`devbox run -- task board:epics:sync` reads the board in two calls of `gh`
and compares each item's `Epic` with its nearest ancestor epic.

| Finding | Meaning |
|---|---|
| `DIVERGENT` | the field differs from the epic above |
| `UNSET` | no value, under an epic |
| `NO EPIC` | no value, and no mapped epic above |
| `ORPHAN` | a value no epic above backs, on an open item (a closed one keeps it) |
| `UNMAPPED` | an epic whose value is missing, names no option, or is another epic's |

`APPLY=1` writes the epic above on `DIVERGENT` and `UNSET` items, one call
an item; the other kinds need a hand, and no field definition is ever sent.
Below an `UNMAPPED` epic, a value is not judged.

Run directly, `cargo run -q -p xtask -- board-sync [--apply]` exits 0 when
consistent, 1 on a finding or a written fix (the next run is the proof), 2
when the board cannot be read or judged: usage, I/O, `gh`, or a state the
error names, such as an item that is no issue of this repository, an empty
board, a cycle, over eight ancestors. No call is retried, and the first
write `gh` does not confirm stops the others. The task is outside the gate:
it needs the network and a token.

## The one irreversible mistake

Changing the options of a single-select field (`Status`, `Epic`,
`State of play`, `Area`, `Priority`, `Waiting on`) goes through the mutation
`updateProjectV2Field`, whose options **replace** the existing ones. An
existing option sent without its `id` is a new option: the old one is gone,
and **the field is cleared on every item that held it**. Nothing restores it.

So, to add one option, an epic for instance:

1. read every option of the field **with its id**:
   `gh project field-list 2 --owner SocialGouv-OpenSource --limit 100 --format json`;
2. send them all back with their ids, plus the new one;
3. read the field again, and the values of the items, and compare.

`Status` options are set while the board is empty. A session unsure of
step 2 does not run it: the owner adds the option in the web interface.

## The board is public

Field names, options, the readme, every text field and every comment are
public and follow [the public-repository rule](public-repository.md). The
address in `Host ref` is that of a public repository.
