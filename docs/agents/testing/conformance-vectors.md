# Conformance vectors — the format, its lint, its index

How the vectors of
[record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md#3-the-vectors)
are held in lot 1: the crate that judges them, what the gate runs, and the
traps. The runner contract and how to add a vector are in
[conformance/README.md](../../../conformance/README.md).

## What runs where

| Piece | Where | Why there |
|---|---|---|
| Restricted schema validator, lint rules 1, 2, 3, 9 and 11 (a), the index | `crates/equipage-conformance`, its binary | Record 0007, section 2, rule 8 makes the lint's JSON reader a module of this crate, the only caller of `serde_json`; `xtask` stays on the standard library |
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
- **Nothing judged is never "ok"**: no `conformance/`, no `openssl`, an
  `openssl` that is not 3.5 or that fails is exit 2. The last line names
  how many files, schemas, vectors, blocked vectors and scalar rows were
  judged.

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

## Mutating the crate

The crate needs `serde_json`, `base64` and `regex`, which the sandbox's
empty cargo home cannot fetch: a mutation of the crate runs on a vendored
copy, by the recipe of
[xtask/MUTATIONS.md](../../../xtask/MUTATIONS.md#redo-a-row-by-hand).
