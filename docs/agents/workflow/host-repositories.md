# Host repositories — their rules, not ours

Equipage configures three tools, the hosts. Each lives in its own public
repository with its own rules, language, gate and landing lane. Inside a
host, the host's rules apply whole and Equipage's stop: that includes this
tree, the landing lane of [review and merge](review-and-merge.md) and the
English of this repository.

What follows was read in each host's checkout on 2026-12-22. It is a pointer,
not a copy: **read the host's own files before you act there**, they change
without notice here.

## Alpaga

Tchap/Matrix client. Repository `SocialGouv-OpenSource/alpaga`.

- **Where its rules live**: `CONTRIBUTING.md` holds the rules common to
  people and agents; `CLAUDE.md` imports it and adds the agent rules;
  `AGENTS.md` sends every other harness to those two. `docs/carte-du-code.md`
  is its code map: the file to touch, the test to run, the sensitive zones,
  the traps already met.
- **Everything is written in French**: code comments, commits, pull requests
  and tickets. Its `CLAUDE.md` says so in one line ("Écrire en français").
- **A board ticket first.** All work starts from a ticket of its own board;
  a ticket without a priority is triaged by its coordination, not by the
  session that opened it. Before taking a ticket, check that nobody holds it:
  no assignee, not In progress, no open pull request that closes it.
- **A draft pull request at once**: assign the ticket to yourself, move it to
  In progress and open the draft, "Closes #N" in its description. To give a
  ticket back: unassign, return it to Ready, say in a comment where it
  stands.
- **One short branch and one pull request per ticket**, merged within hours.
  Its check is `npm run verifier`, and it merges through its own merge queue,
  by squash. Equipage's fast-forward lane does not exist there.
- **No new dependency without prior agreement**, proposed in the ticket
  first.
- **Sensitive paths are reserved to its core team**: sign-in, session,
  encryption, data kept on the device and automatic update, listed in
  `outils/chemins-sensibles.txt`; so are its pipelines, versions,
  architecture and new features. Its `CONTRIBUTING.md` says which tickets a
  second, narrower team may take: read which one yours belongs to.
- **Reserved files**: `CHANGELOG.md` and version numbers belong to releases,
  and its README has a single writer.
- **Public too**: no personal data in code, commits, tickets or screenshots.

## Sepia

AI agent harness. Repository `SocialGouv-OpenSource/sepia`.

- **Its root `CLAUDE.md` is the authority.** The root holds no `AGENTS.md`
  and no `CONTRIBUTING.md`; the `AGENTS.md` under `config/` is what the
  harness gives its own agents, not a rule for contributors.
- **Never read that file whole**: it weighs about 450 KB. List its sections
  (`grep -n '^## ' CLAUDE.md`) and read the ones the task needs: **Layout**
  (each file and its role), **Locked decisions**, **Pitfalls paid for**,
  **Working on it**, then the dated section of the area you touch.
- **English**, with one split that its locked decisions state: dialogs and
  notifications are in French; code, tool descriptions and everything a model
  reads are in English.
- **Locked decisions are not re-argued in a pull request.** Eight are
  numbered there. Two examples: extensions are written in the repository and
  no third-party package is added, because extensions run next to the
  credentials; an agent definition may tighten the caller's permission mode,
  never loosen it.
- **No egress at start-up.** Its layout names the extension that keeps the
  underlying agent from reaching out on its own when it starts, and the check
  that proves it (`task egress`). Whatever Equipage adds there reaches
  nothing at start-up, and is shown not to by that check.
- **One writer per provider file.** Its layout names a single module as the
  one writer of a provider: the models file is changed under a lock, held to
  the revision the caller read (a file changed since is a conflict, never
  written over) and replaced atomically; the key goes to the credentials
  file. Equipage's configuration reaches those files through that writer or
  not at all.
- **Commands** live in its `Taskfile.yml` (`task` lists them; `task check`,
  `task egress` and `task mutate` are among them), tools come from devbox.

## iterion

AI workflow engine. Repository `iterion-cloud/iterion`.

- **Where its rules live**: `AGENTS.md` at the root, which `CLAUDE.md`
  imports, and an on-demand tree under `docs/agents/` with one index per
  domain. The tree of this repository takes its structure from it.
- **Its own lanes.** How a change is reviewed and lands there is described in
  the workflow domain of its tree. Those lanes are not Equipage's, and
  nothing here describes them.
- **English**, tools from devbox, `task check` as the deterministic gate.

The two skills under `.agents/skills/` of this repository are copied from it;
each carries a notice with the commit it was copied at.

## What Equipage may do to a host

- **It reaches a host only through that host's adapter**: the code, on the
  host's side of the contract, that takes a verified and resolved
  configuration and applies it with the host's own writers.
- **It never writes a host's files directly.** The bytes of a host's
  configuration are written by that host's code, under that host's locks and
  checks. A shortcut that edits them from outside is refused in review
  whatever it saves.
- **It never holds a host's credentials.** Each tool keeps its own key in its
  own store; there is no shared keyring, and no test reads a real one.

Two candidate pillars say how an adapter is designed; what a candidate is
worth is in [their status](../philosophy.md#the-candidate-pillars):

- **Candidate: a new host is a new adapter**, written against the contract.
  The difference between two hosts belongs in the contract or in the
  adapter, rather than in a branch on the host's name inside the core.
- **Candidate: a host stays usable without Equipage, the others without
  Alpaga.** Nothing
  done for Equipage removes a host's manual configuration or makes the host
  fail when no profile is present; nothing done for Alpaga as the front door
  of the suite makes another host fail when Alpaga is absent
  ([decision record 0008](../../adr/0008-alpaga-the-front-door.md), rule 1.5).

## A defect found in a host

It is fixed where it lives, under the rules of that host:

1. **Ask the owner first.** A ticket, a comment or a pull request in a host
   repository is an outward act: it waits for the owner's explicit go, each
   time.
2. **File it in the host**, in the host's language and form, with what its
   rules ask for. [The public-repository rule](public-repository.md) follows
   you there: the three hosts are public too.
3. **Keep only a tracking ticket here**: `track(<host>): <what is awaited>`,
   with its host label where one exists and the address of the host's ticket
   in the `Host ref` field ([the board](board.md#work-in-a-host)). The host's ticket
   is never added to Equipage's board and never made a sub-issue of an
   Equipage epic: both would write on the host.
4. **Do not work around it silently.** A guard in Equipage that hides a
   host's defect carries a comment naming the tracking ticket, and goes when
   the host is fixed.

## Reading host source

Never assume what a host does: read it, at the version that matters. Host
source is cloned **for reading** under `.repos/<host>` of the primary
checkout, which git ignores:

```sh
primary=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
mkdir -p "$primary/.repos"
git -C "$primary/.repos" clone --depth=1 --branch <tag> https://github.com/<owner>/<host>.git <host>
```

- **Pin the tag you target**: the one the host ships, or the one another host
  pins, not the default branch. A default-branch checkout shows code no user
  runs yet. To move a clone to another tag:
  `git -C "$primary/.repos/<host>" fetch --depth=1 origin tag <tag>`, then
  `git -C "$primary/.repos/<host>" checkout <tag>`.
- **Say which tag you read** when a statement about a host goes into a
  commit, a page or a decision record. "The host does X" without a version
  is a guess with a date missing.
- **Read only.** No change is made under `.repos/`. Work *in* a host happens
  in that host's own checkout and worktree, under its rules.
- **One clone for every session.** A session moves a pinned tag only when its
  task says so ([worktrees](worktrees.md#a-fresh-worktree)).
