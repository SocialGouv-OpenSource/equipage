# Review and merge — the one lane to `main`

Every change reaches `main` the same way: a claimed ticket, a branch in a
worktree, a pull request, and a fast-forward of `main` to the very commits of
that branch. There is no second lane and no exception for small changes.
One commit is outside it: the bootstrap commit, made before the repository
existed on the forge.

## The lane

1. **The ticket is claimed**: its status and its claim comment
   ([the claim](board.md#the-claim)).
2. **A worktree and a branch** `<type>/<issue>-<slug>`
   ([worktrees](worktrees.md)).
3. **The local gate**: `devbox run -- task check`, whole, unpiped, its exit
   code read
   ([the command of the gate](../testing/testing.md#run-the-command-of-the-gate)).
   The guards read the files git tracks: while a new file is neither staged
   nor committed, add `UNTRACKED=1` after the task name or the guards do not
   see it.
4. **A local adversarial round** on the whole change, findings and fixes
   verified ([the loop](adversarial-review-loop.md)).
5. **Signed commits with their trailers** ([commits](#commits)).
6. **The checks before a push** ([below](#before-any-push)), then
   `git push -u origin <branch>`.
7. **A draft pull request at once**, `Closes #<issue>` in its description
   ([what it owes](#the-pull-request)).
8. **CI green on the head commit.** CI runs `task check`, the command of
   step 3. Green on an older commit proves nothing about the head: the
   checks are read on the commit id the forge gives for the pull request
   ([landing](#landing)).
9. **The branch sits on top of `main`.** When `main` moved, rebase and push
   again ([rebasing](#rebasing-your-own-branch)), then wait for step 8 on the
   new head.
10. **Landing** ([below](#landing)), then the close
    ([after landing](#after-landing)).

## Commits

- **Conventional**: `type(scope): description`, imperative, English, short.
- **Signed, authored AND committed by the owner.** A session commits under
  the owner's identity, which the repository-local git configuration holds.
  It never edits the global configuration, never passes `--no-gpg-sign` and
  never sets `commit.gpgsign=false` to get a commit through. Before the first
  commit of a session, `git var GIT_COMMITTER_IDENT` shows the owner; an
  environment that exports `GIT_AUTHOR_*` or `GIT_COMMITTER_*` wins over the
  configuration, so unset those variables first.
- **An honest `Co-Authored-By` per model.** One trailer per model that
  produced the work, in the order they worked, naming the model identifier
  the provider served and not the product the harness displays. A reviewer of
  another family that contributed content gets its own trailer.
- **The review cost**: `Adversarial-Rounds:` and `Adversarial-Model:`
  ([trailers](adversarial-review-loop.md#trailers)).
- **What was mutated**, in the body
  ([the mutation rule](../testing/testing.md#the-mutation-rule)).
- **Explicit paths only.** `git add <path> ...`; never `git add -A`,
  `git add .` or `git commit -a`. Files you did not touch may be modified in
  the same checkout: they are someone else's work, leave them. Read
  `git status --short` before and `git show --stat HEAD` after: the files
  listed are exactly the ones you changed for the task.
- **Every commit lands as written**, message included: there is no squash to
  hide a "fix review" commit. Fold a correction into the commit it corrects:
  `git commit --fixup <sha>`, then
  `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash origin/main`.

## Before any push

```sh
git log --format='%h %an <%ae> | %cn <%ce> | %G?' origin/main..HEAD
git log -1 --format='%an <%ae> | %cn <%ce> | %G?'
```

Every line shows the owner twice, as author and as committer, then `G`.
Anything else (another name, an address without its domain, `N`, `B`, `E`,
`U`) is fixed before the push, never after. Then:

- `git show --stat HEAD`, for each commit of the branch: no foreign file.
- `devbox run -- task publish:check`, once, on the head of the branch: it
  judges every commit the push would publish against the public rule and
  the private deny-list. From a worktree it needs `DENYLIST=`, and it never
  passes without a list
  ([the guards](public-repository.md#the-three-guards)).

## The pull request

Opened as a draft with the first push, so the ticket shows work in flight.
Its text is public: write it to a file, run
`devbox run -- task publish:check TEXT=<file>`, then create the pull request
from that file. The description owes, under the headings of
[the template](../../../.github/pull_request_template.md):

- **Gate**: the command run, on the last commit, and its exit code.
- **Mutation**: what was changed in the production code and which test went
  red on its own assertion; or "not verified by mutation" and why.
- **Review rounds**: how many, by which model, and whether another model
  family reviewed
  ([who reviews](adversarial-review-loop.md#who-reviews)).
- **Review findings**: the fate of each, fixed (which commit), dismissed
  (the reason and its proof), or deferred (the follow-up issue)
  ([debt balance](debt-balance.md)).
- **Public-repository check**: `publish:check` on the commits and on this
  text, each with its exit code.
- **Not proven**: a live target that did not run is written "not
  re-proven", never left out.

The pull request leaves draft when all of this is true on its head commit.

## Rebasing your own branch

History on `main` is linear, so a branch that is behind is rebased, never
merged with:

```sh
git fetch origin main
git rebase origin/main
git log --format='%h %an <%ae> | %cn <%ce> | %G?' origin/main..HEAD
git push --force-with-lease origin <branch>
```

- The rebase rewrites the commits, so they are signed again: git signs each
  rewritten commit while `commit.gpgsign` is set, and `git rebase -S` asks for
  it explicitly. The third command proves it before the push: a line without
  `G` stops there.
- `--force-with-lease` is for **your own task branch only**. It refuses when
  the remote branch holds a commit you have not seen: look at that commit, do
  not push harder.
- Never force-push `main`: the forge refuses it, and lifting that rule is
  the owner's act. Never force-push a branch another session works on
  without the owner's arbitration.

## Landing

Landing is the owner's act, or a session's on the owner's explicit go **for
that pull request**. A go given for another pull request, or for "the rest",
is not a go.

The commit that lands is the one the forge holds as the head of the pull
request, never whatever the local `HEAD` happens to be:

```sh
git fetch origin
head=$(gh pr view <number> --json headRefOid --jq .headRefOid)
checks=$(gh api --paginate "repos/{owner}/{repo}/commits/$head/check-runs?check_name=check&per_page=100" \
  --jq '[.check_runs[] | select(.name == "check") | .conclusion] - ["cancelled"] | unique | join(",")')
if [ -z "$head" ]; then
  echo "refused: the forge gave no head commit for the pull request"
elif [ "$(git rev-parse HEAD)" != "$head" ]; then
  echo "refused: the local HEAD is not the head of the pull request"
elif [ "$checks" != success ]; then
  echo "refused: the check of $head reads '$checks', not 'success'"
elif ! git merge-base --is-ancestor origin/main "$head"; then
  echo "refused: $head is not a fast-forward of main"
else
  git push origin "$head":main
fi
```

- The recipe refuses a local `HEAD` that is not the commit of the pull
  request (a commit made after CI went green, another checkout), and a
  commit whose `check` job, the job of the CI workflow, is absent, running
  or red. A cancelled one says nothing: the forge may start the workflow
  twice on one commit and cancel the first (#186). Every other one counts,
  so a red one is never hidden by a green one.
- `main` now points at the commits of the branch themselves: same hashes,
  same author, committer, signature and trailers.
- The push is a fast-forward or it is rejected (`non-fast-forward`). A
  rejection means `main` moved: go back to step 9. Never force it.
- The forge refuses the push as well when the commit has no successful
  `check` ([what the forge enforces](#what-the-forge-enforces)). The recipe
  reads the check all the same: it refuses first, and says why.
- The forge then shows the pull request as merged, since its head commits are
  reachable from the base branch: the merge commit it names is the head
  itself.
- Read back: `git fetch origin main`, then
  `git log -1 --format='%an <%ae> | %cn <%ce> | %G?' origin/main` shows the
  owner twice and `G`, and `gh pr view <number> --json state` says `MERGED`.

### What the forge enforces

Two rulesets of the repository back the lane. Neither lists a bypass actor,
the owner included. An administrator can still edit a ruleset or a merge
setting: that edit is the owner's act, or a session's on the owner's
explicit go for it.

| Ruleset | Covers | Refuses |
| --- | --- | --- |
| `require-signed-commits` | every branch | a push that brings a commit without a verified signature, under a signed head too |
| `default` | `main` | its deletion; an update that is not a fast-forward; a merge commit; a head commit without the `check` of the forge's own CI |

- The required check carries the name of the job of
  [the CI workflow](../../../.github/workflows/ci.yml): the job and the rule
  are renamed together.
- A commit earns its check on another ref before `main` takes it: the branch
  of its pull request. Pushed straight to `main`, it has none and is refused.
- The rule reads the head of what is pushed: a branch of several commits
  owes the check on its last one.
- The check a commit earns is the one its own copy of the workflow defines.
  The rule cannot tell a weakened job from the real one: a change under
  `.github/` is read at review.
- Read the rules back with
  `gh api "repos/{owner}/{repo}/rules/branches/main"`.

Each refusal above, and the accepted fast-forward, was read on the forge on
2026-12-22, on probe branches:
[what was tried and what the forge answered](https://github.com/SocialGouv-OpenSource/equipage/issues/24).
Not probed: a merge commit, a red or running check, a check of that name
from another source. On `main` itself the rules are read back, and the
fast-forward of the first landings was accepted; no refusal was tried there.

### Why the forge's buttons are not used

The squash, merge-commit and rebase buttons of the forge, and
`gh pr merge` with any option, all rewrite what lands:

- **Squash** replaces the commits of the branch by one new commit made on
  the forge. The forge does not hold the owner's signing key, so that commit
  cannot carry the owner's signature, and the commits the trailers described
  are gone.
- **Merge commit** keeps the commits of the branch intact and adds one
  commit made on the forge on top, which cannot carry the owner's signature
  either: the tip of `main` is then a commit of the forge, and the history
  is no longer linear.
- **Rebase** copies each commit: per the forge's documentation it "always
  updates the committer information and creates new commit SHAs", and the
  copies are added without signature verification.

Each of them breaks the check of [Before any push](#before-any-push) on
`main`. Auto-merge and a merge queue use the same buttons, so they are not
used either.

The forge refuses all three today. Squash and merge commit are refused by
a repository setting; `default` requires a linear history too, which
refuses a merge commit whatever the setting becomes. No rule names squash,
and what the signature rule answers to a commit the forge signs itself was
not probed. Rebase stays enabled, the forge keeps one method, and the
signature rule refuses it: "Rebase merges cannot be automatically signed".

## After landing

- The remote branch goes: `git push origin --delete <branch>` when the forge
  did not delete it.
- The worktree goes ([close the task](worktrees.md#close-the-task)).
- The board is brought up to date: evidence linked, status, the epic's
  `Latest` and `Next`
  ([phase C](../../../AGENTS.md#work-tracking)).
- A red `main` outranks every other task: the session that landed the commit
  reads the run of `main` on its sha and fixes forward through this same
  lane.
