# Agent instructions — the tree

What to know before touching Equipage, and the traps each page exists to spare
you. [AGENTS.md](../../AGENTS.md) is the root every session loads (Claude Code
through [CLAUDE.md](../../CLAUDE.md)); the pages below are read **on demand**.
Current state lives on the board, decisions in the decision records, traps in
the page of the area concerned.

| Domain | Read it when |
|---|---|
| [workflow/](workflow/README.md) | Starting, reviewing or landing a change: worktrees, the review loop, the landing lane, the public-repository rule, the hosts' own rules, debt, the board. |
| [testing/](testing/README.md) | Adding a test, choosing the proof layer, mutating, isolating a test from the machine. |

Four domains arrive with the lot that gives them a first real page, and have
no directory until then: **architecture** (crate by crate: role, seams, the
test to run), **trust** (what is signed, what is verified where, every
refusal), **hosts** (per host: what the adapter uses and writes) and **ops**
(runbooks).

## The pillars are candidates

The five philosophy pillars of AGENTS.md await the owner's arbitration. Until
then they guide a choice and settle no dispute: when one of them decides a
design, say so in the pull request. Their long form is written once they are
arbitrated.

## Adding to the tree

A discovery that cost real time lands here: the content in its page, one line
in the index of that page's directory, phrased as "read it when", and at most
one line in AGENTS.md. A page is created with its content, never as a
placeholder.

The guard is `cargo run -q -p xtask -- agents-tree`, run by `task check`
(`task agents:tree` alone). Over the files git tracks, its rules A1 to A6
require:

- the byte budgets (6400 for AGENTS.md, 1536 for CLAUDE.md, 2560 per index,
  12288 per page) and nothing but markdown in this tree;
- a bare `@AGENTS.md` line in CLAUDE.md, outside code, comments, raw HTML
  and link definitions;
- a link to every page from the index of its own directory, one a reader
  sees: outside code and raw HTML, its text holding a letter or a digit;
- no symbolic link;
- the three roots present;
- no other `@path` import in AGENTS.md or CLAUDE.md outside fenced code,
  code spans and HTML comments: an import loads a whole file past the
  budgets. A fence or a comment left open in a list item or a block quote
  ends with it: an import after it is seen. After such a fence, nothing a
  rule requires counts.

Raising a budget is a reviewed edit of the guard, never a way around it.
