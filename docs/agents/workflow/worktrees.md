# Worktrees — where a session changes files

A session changes files in a worktree made for its task, never in the primary
checkout. The rule is in [AGENTS.md](../../../AGENTS.md); this page is the
mechanics and the git traps, each measured on git 2.43.0 in a scratch
repository (2026-12-22). Git is the machine's own, and 2.43 is the oldest
these recipes are known to work with
([setup](../../../AGENTS.md#setup-and-the-gate-you-owe)).

Several sessions and the owner share one machine and one primary checkout.
That checkout belongs to the owner and stays on `main`: a session never
edits, checks out, pulls, stashes or resets there unless the owner asks.
Reading there is fine, and two ignored directories there are shared on
purpose ([below](#a-fresh-worktree)).

## Start a task

The ticket is claimed first ([the claim](board.md#the-claim)): its number names
the branch.

```sh
git fetch origin main
git worktree add --no-track -b <type>/<issue>-<slug> .claude/worktrees/<slug> origin/main
```

- `<type>` is the conventional-commit type of the change (`feat`, `fix`,
  `docs`, `test`, `refactor`, `ci`, `chore`), `<issue>` the ticket number,
  `<slug>` two or three plain words: `fix/42-stale-snapshot`. A branch name is
  public: it follows [the public-repository rule](public-repository.md).
- `origin/main`, freshly fetched, is the start point. A local `main` may be
  days old, and branching from it rebases later what it could have had now.
- `--no-track` keeps the default branch from becoming the upstream of the
  task branch. Without it git records `origin/main` as upstream, because the
  start point is a remote-tracking branch, and a bare `git pull` or
  `git push` then aims at the wrong branch. The branch gets its own upstream
  at its first push: `git push -u origin <type>/<issue>-<slug>`.
- `.claude/` is git-ignored, so worktrees under `.claude/worktrees/` never
  show in the status of the primary checkout. Never put a worktree in a
  temporary directory: the directory is wiped, the work with it, and the
  registration stays behind.
- **One task, one worktree, one branch.** A second ticket gets a second
  worktree, even when it touches the same files.

### Continuing an existing branch

`git worktree add .claude/worktrees/<slug> <branch>` when the branch exists
locally; `git worktree add --no-track -b <branch> .claude/worktrees/<slug>
origin/<branch>` when it exists on the remote only.

If git answers `'<branch>' is already used by worktree at '<path>'`, that
worktree holds the branch. Work there when it is yours for this task. When it
is another session's (its ticket carries a live claim) or the primary
checkout, stop and ask the owner. Never get around the refusal with
`--force` or `--ignore-other-worktrees`: two worktrees on one branch disagree
about what is committed.

## Am I already in one?

```sh
git rev-parse --path-format=absolute --git-dir --git-common-dir
```

Two different paths: a linked worktree. The same path twice: the primary
checkout, where a session does not write. `--path-format=absolute` matters:
without it the two answers also differ from a subdirectory of the primary
checkout, and the test says "linked" where it is not.

Being in a worktree is not enough: it has to be the one made for this task.
The claim comment of the ticket names the worktree and the branch; when they
do not match where you are, you are in someone else's work.

## A fresh worktree

- **Build state is per worktree.** `.devbox/` and `target/` are git-ignored
  and belong to each checkout, so a new worktree starts with neither: the
  first `devbox run` there sets its environment up and the first build is
  cold. A sandboxed session needs the network access devbox asks for at that
  moment; a refusal there is a setup failure, not a defect of the change.
- **Host sources live in the primary checkout only.** The clones read for
  reference sit under `.repos/` of the primary checkout
  ([host repositories](host-repositories.md#reading-host-source)), never
  in a worktree. Reach them from anywhere with:

  ```sh
  primary=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
  ls "$primary/.repos"
  ```

  A session reads there. It clones or moves a pinned tag there only when its
  task says so, because every other session reads the same clone.
- **Private local material lives in the primary checkout only**, under
  `.private/`, which git ignores: the deny-list
  ([the guards](public-repository.md#the-three-guards)) and, when the
  reviewer's own review protocol keeps no journal, the journal of the
  review loop ([the journal](adversarial-review-loop.md#the-journal)).
  A session passes the path of the first to the guard and appends to the
  second, nothing else.
- **Nothing else is shared.** A file a session needs from another branch is
  read with `git show <branch>:<path>`, never by checking that branch out.

## Close the task

Once the branch has landed
([review and merge](review-and-merge.md#after-landing)):

```sh
git -C .claude/worktrees/<slug> status --porcelain --ignored
git worktree remove .claude/worktrees/<slug>
```

- `git worktree remove` refuses a worktree with a modified or untracked file.
  That refusal is the guard: look at what is there before anything else. A
  forgotten file is committed or moved out; `--force` is for debris you have
  read and recognised, never a reflex.
- It does **not** refuse for ignored content: an ignored file in the worktree
  is deleted without a word. That is why the first command asks for
  `--ignored`: build output goes, a note kept in an ignored directory is
  lost.
- Run the removal from outside the worktree. From inside, git removes the
  directory the shell stands in and every command that follows fails.
- The local branch stays after the removal. `git branch -d <branch>` deletes
  it once it is merged into its upstream or into the current `HEAD`, and
  refuses otherwise. Do not answer that refusal with `-D` before
  `git merge-base --is-ancestor <branch> origin/main` has said, after a fetch,
  that its commits are on the default branch.
- A task that stops without landing keeps its worktree only while its claim
  stands. Releasing the claim means: push the branch, say in the ticket where
  the work stands, then remove the worktree.

## What a session never does

- **Remove another session's worktree**, or tidy a worktree it did not create.
  A worktree whose ticket carries a claim belongs to that session, even when
  it looks abandoned: say so on the ticket and let the owner arbitrate.
- **Run `git worktree prune`.** It drops the registration of every worktree
  whose directory it cannot see, and a sandbox or another mount does not see
  all of them. A registration whose directory is really gone (shown as
  `prunable` by `git worktree list`) is dropped alone with
  `git worktree remove <path>`.
- **Check out `main` in a linked worktree.** Git refuses, since the primary
  checkout holds it, and the refusal is right.
- **Leave a worktree behind at the end of a task.** Every registered worktree
  costs each later session: it widens what a sandbox must describe and what
  `git worktree list` has to be read through. When a removal is impossible,
  the session says so before it ends, with the exact command left to run.
