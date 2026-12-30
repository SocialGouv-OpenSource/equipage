# Recipe storage and regeneration

See [recipes](recipes.md) for the lint rules.

## What is stored

A payload uses `{"clear":"payloads/org-a/profile.json"}`. Encode the file as
unpadded base64url, including its final newline if present. Never reserialize
JSON. Only a `slot-form` witness at this slot supplies a `segment` too.
Normal two-field fills are rejected. The recipe ID, entry order and signing
input stay independent of storage paths.

`gen/ownership.json` records the paths the generator owns and their SHA-384
digests, never a key or a hand-written file. Do not repair it by guessing
from directory contents: restore it from the revision of its outputs. A
planned payload sits at `payloads/<directory>/<file>.json`, one directory
deep; `golden`, `fixtures`, `controls` and `applied` are hand-written.

`segments/protected/` and `segments/signature/` are the generator's alone: a
file it does not own there makes every later generation refuse. A segment
written by hand stands in another directory, under the name of its case
(`segments/verify/<group>/<case>.b64u`).

Measure all regular files under `conformance/`, including the inventory and
the index, against 12 000 000 bytes: `delta.json` gives that total. Keep
candidates and backups outside the tree.

## Changing the generated files

1. Edit `gen/plan.json` and the hand-written files, then run
   `devbox run -- task conformance:index`.
2. `devbox run -- task conformance:generate` generates in the sandbox and
   writes nothing under `conformance/`. Review `target/<run>/delta.json` and
   `after/`.
3. `devbox run -- task conformance:apply RUN=<run>` generates again, refuses
   another result than the reviewed one, moves the replaced files to the
   `backup/` of the run it prints, then runs the lint and the signature
   oracle. If either refuses, it puts every file back.
4. Commit the generated files, the inventory and the index in a commit of
   their own, after the plan and the hand-written files, and the index in no
   other commit. The next change needs that inventory committed.

A hand-written file may pin a value of the outputs: a fingerprint, or the
digest and the length of a bundle. The application is then refused, and its
lint lines give the new values. Write them into the hand-written files,
index, generate and apply again. The tree the outputs replace is not linted,
so that order works. The lint does not judge every copy of a value: search
the old one with `git grep` and decide for each file that still holds it.

**Two tickets at once.** The inventory and the index conflict on every
rebase. Leave the outputs out of it.

1. `git rebase --onto <outputs>^ <outputs>` drops a commit of outputs. Drop
   every one the branch holds, the latest first.
2. Rebase, and merge `gen/plan.json` by hand.
3. Index, generate, apply and commit the outputs again.

**Undoing a change.** When it is the latest, revert the commit of its
outputs, then the commit of its plan. An older one shares the inventory and
the index with those after it: take it out of `gen/plan.json` and of the
hand-written files, then index, generate, apply and commit as for any change.

## Recovering an interrupted application

`target/corpus-active` marks an unfinished application and names its run.
While it exists, do not read, edit or reindex the tree, and keep `target/`.
`devbox run -- task conformance:recover` puts back every changed file from
the verified copy of the run, wherever the application stopped. It can be
interrupted and run again, and it accepts files that `git checkout` already
put back.

It never takes a file it does not recognise. It names that file and stops:
move the file outside the tree and recover again. What recovery takes out of
the tree stays in the `recover-*/rejected/` of the run. Without a marker
there is nothing to recover.

This protects against an interrupted process, not media failure or a power
cut. The tasks use Linux `renameat2` without replacement: keep the worktree
and its `target/` on one filesystem.

## Adding a recipe

1. Write the documents and the envelopes in `gen/plan.json`: a payload
   with `{"$signer": "<id>"}` where a signer table lists one, an envelope
   with its payload, `typ` and signers, a bundle with its root and its
   three envelopes, planned or hand-written.
2. [Generate and apply](#changing-the-generated-files).
3. `devbox run -- task conformance:check` and `task conformance:crypto`,
   unpiped.
4. A negative is a recipe beside its twin's: copy the twin's, change one
   thing, re-sign by hand what `follows` says is made again, and declare
   the expectation of each entry.
5. An invalid half is `variants` in `gen/plan.json` (an empty list ships): each
   names a `name`, an `envelope`, a `signer`, an `alg` and one `kind`.
   `signature-byte-flipped` flips the byte at `offset` of a valid signature;
   `input-byte-flipped` signs the signing input with the byte at `offset` of
   its `target`, `payload` or `protected`, flipped; `context-string` signs
   ML-DSA-87 under a non-empty `context`. The generator writes the signature
   segment under `segments/signature/` and a copy of the
   envelope's recipe, with its sibling, that declares the entry `fails`, and
   refuses a signature of another length (a `not-judged` case). The twin of
   that recipe is `segment-replaced` at the signature slot, `follows: []`,
   the declaration the twin's but `expect`, which goes from `verifies` to
   `fails`; the oracle proves `fails`.
6. `second-signature` is a variant of another nature: an entry more, right
   after the ES384 entry it names, holding the other valid signature over the
   same input (R, then n - S). It declares `verifies`, and the twin of that
   recipe is `entry-added` at the entry.
