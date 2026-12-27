# The adversarial round — what Equipage requires

**The protocol is the skill**:
[SKILL.md](../../../.agents/skills/adversarial-review-loop/SKILL.md) says how
to scope a round, the seven things a reviewer prompt carries, how a finding
and its fix are verified, the two blocking conditions (class, mutation) and
the three exits from a loop that stopped converging. It is portable and says
nothing of this repository.

This page carries what is true **here**: that the round is required, who
reviews, which code counts as blocking, the budget, the trailers and the
address of the journal. The lane it serves is in
[review and merge](review-and-merge.md).

## A round before every push

No push goes out without a local adversarial round on what it carries, and
the last round before a pull request leaves draft covers the whole change.

The reason is specific to this repository: nothing else reads a change before
it lands. CI runs the gate, which proves what tests and guards can prove; no
review bot follows it. In the skill's terms, no external reviewer exists, so
"a local round over the whole change stands in for the gate, and the recap
says so": the pull request states the rounds run and the fate of each finding
([what it owes](review-and-merge.md#the-pull-request)).

A feature is delivered *through* the loop, not reviewed at the end:

1. **Upstream, on a substantial plan** (a contract, a migration, a new
   surface): a plan review, its feedback written into the plan as adopted,
   adjusted or dismissed, each with its reason.
2. **While the change grows**: a round per coherent slice, while its context
   is still loaded.
3. **Before the push**: a round on the whole change, then a re-attack of the
   diff of the fixes. The fixes are new surface.

A change nobody attacked says so in its trailer, with the reason: a typo, a
rewording. Nothing in [blocking code](#blocking-code-here) is ever trivial.

## Who reviews

- **A reviewer that did not write the change.** A subagent started for the
  round, with a fresh context and the posture to break the change, not to
  bless it. The session that wrote the code is the reviewer of the reviewer:
  it verifies, it does not review itself.
- **Another model family for contract and trust-chain changes.** A change to
  a contract (a format, an error code, a rule of evolution) or to the trust
  chain gets its plan reviewed by a model of another family than the
  author's, and at least one round on the result by that other family. A
  model agrees with a plan of its own family.
- **When no second family can be had**, the change proceeds loudly: the pull
  request says "reviewed by one family only", and the owner decides whether
  that is enough for a trust-chain change. Never silently.
- **Several reviewers for a wide scope**, one per surface, started together:
  one agent over a large scope skims.

Whatever the reviewer returns is checked against
[the public-repository rule](public-repository.md) before it is quoted in a
commit, an issue or a pull request: a reviewer that read a private file may
repeat it.

## Blocking code here

Code that decides, alone, whether something is accepted. In it a false
positive breaks as much as a hole and is harder to see, and a hole is a
security defect of the whole suite. In Equipage that is:

- **Signature verification**: the envelope, the chain from the pinned root
  to the profile, thresholds, freshness and revocation.
- **Profile parsing**: every reader of bytes that are not yet verified, and
  the rules that say what an unknown field or capability does.
- **Anything that decides a destination**: where a request, a key or a
  configuration value is sent, and the comparison that admits a host.
- **Adapters that write a host's configuration**: what is written, where,
  and what is left untouched when the write is refused or interrupted.
- **The guards themselves**: the `xtask` checks of the gate, the CI workflow
  and any test helper that isolates a test from the machine.

Three consequences:

- **These surfaces refuse.** A path that logs a warning and continues with an
  unverified, expired or mismatched input is a finding of the highest
  severity, whatever the convenience. So is a fallback to a default when a
  value is missing, and a development flag that reaches a release build.
- **The budget is raised** for a small change (see below).
- **Each refusal has its negative witness**: a test that goes red when the
  refusal is mutated toward *acceptance*, with a fixture for which accepting
  would be wrong ([the mutation rule](../testing/testing.md#the-mutation-rule)).

## The budget

Announce it at round 1, from the count of changed files, committed or not.
The skill gives the command (§ 1): `origin/main` is the base here, fetched
first. Read the list, not only the count: a lock file a tool rewrote counts
as a file and is not part of the change.

| Changed files at round 1 | Opening estimate | Ceiling of local rounds |
|---|---|---|
| 8 or fewer | about 3 | **5**, or **10** when the change touches blocking code |
| 9 to 25 | about 6 | **20** |
| more than 25 | about 8 | **50** |

- The estimate is a prediction; being wrong about it is normal.
- **What decides the next round is the findings, not the counter.** While a
  round returns a high or critical finding that survives verification,
  another round is worth its cost.
- The ceiling is a cost bound, not a target and not a licence: two rounds in
  a row whose high findings land on the previous round's fixes mean the loop
  audits its own output. Take one of the skill's three exits (requalify the
  scope, change the approach, test the guarantee instead of enumerating
  spellings). "One more round" is not one of them.
- **The loop stops** when no unassumed high or critical finding is left after
  a round on the whole change and a bounded round on the fixes. A round that
  says it found nothing is a reason to push, never the proof that nothing is
  left.
- When the budget is spent, say where things stand and what is left, and ask
  the owner. Do not conclude.

## A finding is a hypothesis, and so is its fix

- **Reproduce before touching code.** A finding counts once its command, its
  input and its observed output have been run again by the session. A
  theoretical finding is a question, to be executed like one.
- **Verify the proposed fix harder than the finding.** Across the rounds the
  skill was built from, a proposed fix was refuted about 2.5 times more often
  than a finding: hardening that starts refusing legitimate input, a
  predicate widened past its subject. A true finding with a wrong fix,
  shipped, is a defect signed by the owner.
- **Every sentence a fix writes is an assertion to execute**: a comment
  stating an invariant, a line of this tree, a commit message.
- **A dismissed finding carries its proof.** "Out of scope" or "cannot happen"
  rests on an executed fact, written in the pull request, or it is a debt
  ([debt balance](debt-balance.md)).

## Fix the class, at one choke point

A finding is handled when its class is, not its site. The class is an
inventory taken from the type or from the value's round trip, never a
substring search:

- who else **builds** this value, who else **reads** this field, who else
  **chooses** one of these entities;
- the sibling outputs and the failure branches of the fixed path;
- every other host: a defect found in the code that serves one host is
  looked for in the code that serves each of the others.

The best fix is usually **one place every path crosses**, in the contract or
the core, rather than a guard copied into each adapter: the third copy
drifts. A choke point is then proved on the complete list of what it claims
to cover, each case run, never on the reported site alone.

The count and the verdict of that inventory go in the round's recap and in
the pull request.

## Trailers

Every commit that ships reviewed work says what the review cost:

```
Adversarial-Rounds: 3 local (announced 3, ceiling 5)
Adversarial-Model: <identifier of the model that ran the rounds>
```

- `Adversarial-Rounds` counts the local rounds run on this change, with the
  announcement and the ceiling. A change nobody attacked writes it
  explicitly: `Adversarial-Rounds: 0 (trivial: typo)`. An absent trailer
  reads as an oversight.
- `Adversarial-Model` names the model or models that reviewed,
  comma-separated when another family took part. `Co-Authored-By` names who
  *wrote*, which is a different fact; a commit carries both.
- A model is named by the identifier its provider serves publicly. A name
  that exists only in an organisation's own configuration never appears
  ([the public-repository rule](public-repository.md)).
- The commits land as written
  ([landing](review-and-merge.md#landing)), so the trailers stay parseable
  on `main`:

  ```sh
  git log --format='%h %(trailers:key=Adversarial-Rounds,valueonly)' origin/main..HEAD
  ```

The trailers are a claim, greppable and falsifiable: a `3` that no round
backs is the next round's finding.

## The journal

The journal the skill asks for, one line per round, is the one the
reviewer's own review protocol keeps: one file per operator across every
repository, with `repo` telling the lines apart, so that a retrospective
reads every round in one place. A reviewer whose protocol keeps none writes
to `.private/rva/journal.jsonl` of the primary checkout. Git ignores
`.private/`, so that journal is never committed, and one file serves every
worktree:

```sh
primary=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
mkdir -p "$primary/.private/rva"
```

Appending a line there is a write in an ignored directory of the primary
checkout, which a session may make ([worktrees](worktrees.md)). The journal
is what the round count of a trailer is checked against; it is private, and
a line of it is never quoted in a public text without
[the public-repository rule](public-repository.md) being applied to it.
