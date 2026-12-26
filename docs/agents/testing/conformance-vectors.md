# Conformance vectors — the format, its lint, its index

How the vectors of
[record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md#3-the-vectors)
are held in lot 1: the crate that judges them, what the gate runs, and the
traps. The runner contract and how to add a vector are in
[conformance/README.md](../../../conformance/README.md).

## What runs where

| Piece | Where | Why there |
|---|---|---|
| Restricted schema validator, lint rules 1 to 12, the index, the record lock | `crates/equipage-conformance`, its binary (rules 6 and 12 in `registries.rs`, rules 4, 5, 7 and the derivations of 8 in `relational.rs`, the rest of 8 and the recipe shares of 4 and 7 in `recipes.rs` ([recipes.md](recipes.md)), rules 10 and 11 (b) in `coverage.rs`) | Record 0007, section 2, rule 8 makes the lint's JSON reader a module of this crate, the only caller of `serde_json`; `xtask` stays on the standard library |
| Source rule of `conformance:check` (S1 to S3) | `xtask conformance-sources` | A text guard over the tree git lists, as `contract-sources` is |
| Dependency set of the crate (D1 to D6, D9, D10) | `xtask deps` | One guard for both crates of lot 1; D7 and D8 stay the contract crate's |
| The oracle of the `crypto` layer: test keys, controls, triples, the entries of the recipes | `crypto.rs`, `task conformance:crypto` ([test-keys.md](test-keys.md)) | Only the `openssl` command line says whether a signature verifies (record 0007, section 2) |
| The foreign corpora, their source records and their mapping, judged case by case | `crypto/corpora.rs`, `task conformance:corpora` ([corpora.md](corpora.md)) | The same oracle as the test keys, with its own controls; record 0002 rules 9.1 and 9.4 |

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
- **A bound in bytes or in characters.** Lint rule 12 measures, for a
  constant in bytes, a `b64u` input decoded, an `assemble` input by its
  `len`, a `repeat` input from its parts (never expanded), a string by its
  UTF-8 length; `at` names a whole byte input, never its `b64u` text. A constant in characters measures a string by its
  Unicode scalar values (record 0003, rule 10), never UTF-8 bytes or UTF-16
  units, and is red on a byte input. A `file` input carries no length the
  lint measures: a bound on it is red.
- **A refusal's detail, a byte input `file`, the wire fixtures and the
  NEVER words**: [wire documents](wire-documents.md).
- **Host tables** `conformance/hosts/<host>/efforts.json` follow
  `format/efforts.schema.json`, which names no effort: lint rule 6 holds
  each effort of the vocabulary to exactly one row.
- The test `tests/annex.rs` holds the 89 code entries of the
  traceability annex to the registry both ways.
- **Schema fixtures** under `format/fixtures/<schema>/`,
  `payloads/fixtures/<schema>/` and `wire/fixtures/<schema>/` are judged by
  `tests/schemas.rs`, not by the lint: a new fixture enters its table
  there, with each place a refused one fails at (one, or two when a
  closed word is judged where it is defined and again by the form that
  names it); a member added to a
  schema enters `tests/schema-members.txt`, the inventory a reviewer
  reads. A bound in characters counts Unicode scalar values (R3).

## Coverage, the lock, the state of a contract

- **`records/lock.json`** holds the SHA-384 and length of every record
  under `docs/adr`. A record amended turns the gate red until
  `task conformance:lock` runs; run it after reading again the coverage
  the amendment moves, in the same change.
- **Shards** `records/coverage/<record>/<ticket>.json`: every line of the
  annex once, with its cells as the annex writes them; every
  Verification row, (code, detail) pair and rule the registry cites once,
  with one disposition. A `planned` entry lives in the shard of the
  ticket it names: that ticket rewrites its own file, and no other. A
  row the annex gives to a later lot is `not-data` with that lot; a
  waived code's pairs are its waiver. A `guard` or `vectors` disposition
  claims the whole entry: what holds part of a row is its `share`, a
  list with one item per landed part, `{ guard, by }` or
  `{ vectors, by }` (the guards or the vectors, and the ticket that
  landed them), beside the `planned` ticket that owes the rest, or
  `not-data` when only a later lot does; it may stand beside any
  disposition but `guard` and `vectors`, which claim the whole. Several tickets may each hold
  a part of one row. A vector item is judged as a vector disposition
  is: the vector exists, is not blocked and names the entry. A line with
  no disposition (a deliverable, a code entry) carries no share, and nor
  does a row the annex gives to a later lot: the annex's "the others
  carry a share" names the tickets of its cell, not this member. Every `.md` under `docs/adr` but `README.md` is a record
  name, or red. The pairs and the cited rules come
  from the crate's Rust lists, the states from the published files.
- **The state of each contract** is printed, one note per row of
  `contracts.json`: `frozen`, or `open` with what it waits for. Nothing
  refuses an `open` contract before the close of the lot (#62). A
  reduction answers a point record 0007 still lists under "What stays
  open" as blocking a freeze or the close (never one that blocks
  nothing), omits rules and steps its records write, leaves out an
  operation that is itself open or a member whose own `x-provisional`
  is that gate, names only
  blocked vectors, and one lot 2 ticket at least.
- `tests/coverage.rs` pins the counts of the annex and of the shards.

## Traps

- **A vector cannot land before its operation.** `bindings.json` holds
  the matrix record 0007, section 3, rule 6 fixes, and lint rule 9
  compares every cell with the copy the lint holds (`MATRIX` in
  `lint.rs`), whatever the vectors: an amendment of that rule changes
  both in one change; lint rule 1 refuses a vector
  whose operation has no input or expect schema yet.
- **A container fixture is of its class**: the reject fixture of the
  free-shape recipe the vector assembles, or the accept fixture of its
  standard recipe's template.
- **Lint rule 9 on `cli.surface`**: `arguments` stand there alone, and a
  version expectation holds its build's fingerprint and floor.
- **`index.json` is regenerated, never merged**: after a rebase, run
  `task conformance:index` again rather than resolving a conflict by hand;
  so is `records/lock.json`, by `task conformance:lock`.
- **The miniature of `tests/lint.rs` copies the shards** of the
  repository, each vector disposition rewritten as its shard's planned
  entry and each vector item of a share as a guard item: it holds none
  of the repository's vectors.
- **The lint walks the file system**, not the files git lists: an
  untracked file left under `conformance/` turns it red locally, where CI,
  which sees only the commit, stays green. Remove the file or commit it.
- **A provisional vector writes `"unset"`** in each member whose property
  carries `x-provisional` with its decision; the validator accepts it there
  alone, and the lint reports the vector as blocked.
- **Clear files only.** `clear` names files under `payloads/`, `recipes/`,
  `hosts/`, `keys/`, `vectors/`, `scalars/` or `format/`; a file under
  `segments/` or `corpora/` is no clear file (`task conformance:corpora` reads `corpora/`), and the lint never opens the
  bytes of an assembled container (record 0007, section 2, rule 9).

- **Rules 4 and 8 skip a vector another rule turned red**, and rules 5
  and 7 one that fails the vector format: fix the first finding, then
  read the run again. A vector file that cannot be read silences "no
  vector" findings until it can.
- **The recipe share is in `recipes.rs`.** A slot or entry change
  (`segment-replaced`, `signer-removed`, `entry-*`, `slot-form`), a
  free-shape recipe's operation, a change in `recipes/` or a recipe's
  clear payload, `payload-reencoded` and `signatures-remade` are judged
  there ([recipes.md](recipes.md)); a differing `sha384` or `len`
  of an `assemble` input under any other change is a second difference.
  Item changes and table keys: `relational.rs`
  ([test-keys.md](test-keys.md)).

## Mutating the crate

The crate needs `serde_json`, `base64` and `regex`, which the sandbox's
empty cargo home cannot fetch: a mutation of the crate runs on a vendored
copy, by the recipe of
[xtask/MUTATIONS.md](../../../xtask/MUTATIONS.md#redo-a-row-by-hand).
