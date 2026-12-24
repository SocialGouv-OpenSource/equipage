# Conformance vectors — the format, its lint, its index

How the vectors of
[record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md#3-the-vectors)
are held in lot 1: the crate that judges them, what the gate runs, and the
traps. The runner contract and how to add a vector are in
[conformance/README.md](../../../conformance/README.md).

## What runs where

| Piece | Where | Why there |
|---|---|---|
| Restricted schema validator, lint rules 1, 2, 3, 6, 9, 11 (a) and 12, the share of #46 of rules 4, 5, 7 and 8, the index | `crates/equipage-conformance`, its binary (rules 6 and 12 in `registries.rs`, the share of #46 in `relational.rs`) | Record 0007, section 2, rule 8 makes the lint's JSON reader a module of this crate, the only caller of `serde_json`; `xtask` stays on the standard library |
| Source rule of `conformance:check` (S1 to S3) | `xtask conformance-sources` | A text guard over the tree git lists, as `contract-sources` is |
| Dependency set of the crate (D1 to D6, D9, D10) | `xtask deps` | One guard for both crates of lot 1; D7 and D8 stay the contract crate's |

`task conformance:check` runs the lint, then the source rule; it is a
member of `task check`. `task conformance:index` rewrites
`conformance/index.json`; it is not a member, and the gate is red until the
index matches its roots.

## The lint in one page

- **Every SHA-384 comes from `openssl`**, the pinned 3.5, one `dgst -r`
  call per 256 files, started with fixed arguments, no shell, standard
  input closed, an emptied environment, a scratch home and an empty
  configuration (record 0007, section 4, rule 6). No hash crate is linked:
  `deps.allow` would refuse it.
- **The reader refuses** a byte-order mark, invalid UTF-8, bytes after the
  value, a name written twice in one object, and a number with a fraction
  or an exponent. `serde_json` alone keeps the last of two names: the
  reader deserialises into its own value type to see the first.
- **The schema profile is closed**: the keyword list, the one annotation
  `x-provisional` (on a property, holding a decision identifier), a
  `$comment` that starts with `<record>#<rule>` on every property,
  `additionalProperties` stated on every object, anchored patterns of
  printable ASCII with no `.`, no class escape, no negated or nested class.
  In that subset an ECMA-262 pattern and the Rust `regex` crate match the
  same strings. `$schema` is not written: its value would be a URL the
  public guard refuses.
- **A failure is located** at the instance location where its keyword
  applies: `required` at the object, `additionalProperties: false` at the
  member, `oneOf` at the value. A `schema` negative's `fails_at` must be
  that place, and the only one.
- **The relational rules** (`relational.rs`) judge twins on the members
  a runner hands the operation and the clear files of `clear`: one change,
  and every other difference a derived value both twins declare, with
  `digest-recomputed` in `follows`. A member set names the one place
  that differs, never an object above two. Mutation shards are
  `mutations/<operation>/<group>.json`, held both ways. Each derived value
  is assembled from its referenced parts in the shape of
  `format/derivations.json`, hashed by `openssl` (each preimage a scratch
  file, since standard input is closed) and compared; a payload part is
  a file the vector names in `clear`, judged by the reader and a schema
  first; two part lists of one preimage of one shape are red, which keeps the zero byte of the slug visible
  even when a shape and its literals are edited together.
  `derivations.json` is compared member by member with `SHAPES` in
  `relational.rs`, as `bindings.json` is with `MATRIX`: an amendment of
  the rule a shape cites changes both in one change.
- **Nothing judged is never "ok"**: no `conformance/`, no `openssl`, an
  `openssl` that is not 3.5 or that fails is exit 2. The last line names
  how many files, schemas, vectors, blocked vectors and scalar rows were
  judged.

## The registry: one owner, two forms

The codes, the vocabularies, the constants, the identifiers, the contracts
and their rules of evolution are written once, as Rust lists of
`crates/equipage-contract` (`code.rs`, `vocab.rs`, `limits.rs`, `id.rs`,
`evolution.rs`), and published as `registry/errors.json`,
`registry/constants.json` and `registry/contracts.json`. Lint rule 6
renders each Rust entry and compares it with the published entry of the
same key, both ways, member by member (record 0001, Verification row "One
owner per contract").

- **Change both forms in one commit.** A finding names the side that
  lacks the entry ("in the crate and not in the published registry", or
  the reverse) and the member that differs, with the crate's value.
- **No unconfirmed spelling.** A refusal the records leave unnamed is a
  `pending` entry waiting for the owner's decision, never a code; a
  vocabulary whose names wait for a decision holds no word, so a `detail` or `document` of it is red
  unless the vector is provisional and writes `unset`.
- **A bound in bytes only.** Lint rule 12 measures a `b64u` input decoded,
  an `assemble` input by its `len`, a string by its UTF-8 length; `at`
  names a whole byte input, never its `b64u` text; a constant counted in characters waits for R3 and is red as a bound.
- **Host tables** `conformance/hosts/<host>/efforts.json` follow
  `format/efforts.schema.json`, which names no effort: lint rule 6 holds
  each effort of the vocabulary to exactly one row.
- The test `tests/annex.rs` holds the 88 code entries of the
  traceability annex to the registry both ways.

## Traps

- **A vector cannot land before its operation.** `bindings.json` holds
  the matrix record 0007, section 3, rule 6 fixes, and lint rule 9
  compares every cell with the copy the lint holds (`MATRIX` in
  `lint.rs`), whatever the vectors: an amendment of that rule changes
  both in one change; lint rule 1 refuses a vector
  whose operation has no input or expect schema yet.
- **A container fixture's class is not checked** before the recipe
  schema of #54: the lint checks that the fixture exists, and its last
  line counts those fixtures apart.
- **`index.json` is regenerated, never merged**: after a rebase, run
  `task conformance:index` again rather than resolving a conflict by hand.
- **The lint walks the file system**, not the files git lists: an
  untracked file left under `conformance/` turns it red locally, where CI,
  which sees only the commit, stays green. Remove the file or commit it.
- **A provisional vector writes `"unset"`** in each member whose property
  carries `x-provisional` with its decision; the validator accepts it there
  alone, and the lint reports the vector as blocked.
- **Clear files only.** `clear` names files under `payloads/`, `recipes/`,
  `hosts/`, `keys/`, `vectors/`, `scalars/` or `format/`; a file under
  `segments/` or `corpora/` is no clear file, and the lint never opens the
  bytes of an assembled container (record 0007, section 2, rule 9).

- **Rules 4 and 8 skip a vector another rule turned red**, and rules 5
  and 7 one that fails the vector format: fix the first finding, then
  read the run again. A vector file that cannot be read silences "no
  vector" findings until it can.
- **The recipe share is not here.** A `segment-replaced` or
  `signer-removed` change, a change in `recipes/`, a differing `sha384`
  or `len` of an `assemble` input, and a part of `kid` or
  `bundle-sha384` are red until #53 and #54 bring what judges them.

## Mutating the crate

The crate needs `serde_json`, `base64` and `regex`, which the sandbox's
empty cargo home cannot fetch: a mutation of the crate runs on a vendored
copy, by the recipe of
[xtask/MUTATIONS.md](../../../xtask/MUTATIONS.md#redo-a-row-by-hand).
