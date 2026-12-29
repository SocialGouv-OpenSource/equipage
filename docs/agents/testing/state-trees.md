# Generation files and state trees

How lot 1 writes the generation file of
[record 0006](../../adr/0006-shared-state-protocol.md#3-the-generation-file-format-1),
section 3, and the trees a state vector starts from and expects:
[record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md),
section 2, rules 1, 6 and 7, and section 3, rules 2 and 8, as amended
by the owner's answers on #142 and #144.

## The template `generation/1`

`format/templates/generation/1.json` writes a generation file compactly,
members in the order of section 3 of 0006, and reproduces
`format/fixtures/generation-file/accept.json` byte for byte. Its members:

| Member | Node | Fill in a recipe |
|---|---|---|
| `state_format` | `bare`, the number `1` | none |
| `root` | a root slot | `literal`, `derivation`, `parts`, as in `bundle/1` |
| `org`, `writer` | text slots, `writer` with `max_bytes: 64` | `{ "text": … }`, the string as the document reads it |
| `bundle` | `encoded`, a nested `bundle/1` | `{ "recipe": … }`, a standard bundle recipe |
| `bundle_sha384` | a digest slot `of: bundle` | `{ "literal": … }`, no `source` |
| `trust` | `object`: three integer slots, three digest slots | `{ "integer": … }`; `{ "literal": …, "source": … }` |

A text slot is written with the JSON escapes of `"`, `\` and U+0000 to
U+001F, as a core writes them, and nothing else. An encoded member is the
strict base64url of the bytes its nested recipe assembles.

## What the gate judges

Lint rule 8 (`recipes.rs`, `view_rules` and `digest_rules`):

- `bundle_sha384` is the SHA-384 of the bytes the nested recipe
  assembles, never of its text;
- each trust digest names its `source`, always: `own`, the clear payload
  of that envelope of the nested bundle, or `{ "payload": … }`, another
  payload file of the same `schema`, never the own one; its literal is the
  SHA-384 of that file;
- the view the recipe writes, built from its fill and never from the
  assembled bytes, validates against `generation-file.schema.json`, and a
  text slot holds at most its `max_bytes` as written: `writer` in 33 `é`
  is 66 bytes, which `maxLength` alone accepts;
- rule 7: a generation recipe that nests a bundle of two entries or more
  has its sibling, which nests the sibling bundle; its `bundle_sha384`,
  recomputed in each, is the one slot outside the entries that differs.

The tests are the `generation` miniatures of `tests/lint.rs`
(`with_generation`), and their mutations the section "(#142)" of
[MUTATIONS.md](../../../xtask/MUTATIONS.md).

## A tree entry: its root, its key, its content

Lint rule 1 (`trees.rs`) judges every tree of a vector, the starting one,
the vector's expected one and each step's:

- each entry names its `root`, `XDG_STATE_HOME` or `HOME`, a variable
  whose value in `environment` is `scratch`; its key is that root and its
  path. Two entries of one key, or an entry below a file of the same
  root, are red. One directory entry per root may be `.`, the mode the
  runner gives that scratch directory;
- the base is computed as 0006 section 2.1 does: the `XDG_STATE_HOME`
  scratch when that value is `scratch`, else `<HOME>/.local/state` when
  `HOME` is `scratch` and `XDG_STATE_HOME` is `unset`, `empty` or
  `relative`. A generation key is the base followed by
  `equipage/roots/<96 hex>/orgs/<identifier>/generation.json`, an orphan
  key the same with `.tmp`;
- the content of a file is one of three forms, whatever its path:
  `assemble` of a `generation/1` recipe, every recipe it reaches standard
  and unpinned (only `golden/envelope` pins its bytes), with
  [`padding`](state-vectors.md#two-faults-a-size-a-missing-base) or not;
  `{ "file": "payloads/state/…" }`, a seed, at a generation or orphan
  key alone, judged by the generation file's schema whatever `clear`
  names; or `{ "empty": true }`, zero bytes, a lock file among them.
  `b64u` and `repeat` never stand there: the vector schema refuses them.

## A seed and its assembled twin

A refusal of record 0006 that reads the generation file alone, before its
bundle is authenticated (section 3, point 2, first group), has a seed for
its negative: a hand-written generation file under `payloads/state/`,
named in `clear` with `urn:equipage:contract:generation-file:1` (and
`fails_at` when that schema refuses it). `seeds.rs` holds its rules.

- **Lint rule 8.** The seed is canonical: its bytes are the compact
  serialization of its value, members in the template's order and
  `x-unknown` last, text escaped as `generation/1` writes it, no byte
  around the value; at most 4 096 bytes. Every leaf comes from a closed
  source: `bundle` a placeholder (`AA`, `AAA`, `AAAA`, `fn5-`) or a K form
  (`AA==`, `AA AA`, `AA⏎AA`, `fn5+`, `AB`, `AAB`), whose lenient reading
  the lint checks against its placeholder; `bundle_sha384` the digest of a
  placeholder or a digest form of it; `root` a fingerprint of `build.json`
  or a form of it; `org` an identifier or its capitals; a trust digest the
  SHA-384 of a payload file, or a form of it; a version an integer;
  `writer` of `^[a-z0-9 .-]{0,64}$`, 65 `w` or 33 `é`; any of them a closed
  atom (`null`, `true`, `0`, `42`, `""`, `"x"`, `[]`, `{}`); `trust` or the
  whole seed, the array of its values. An unknown
  member is `x-unknown`, at the top or in `trust`, holding an atom.
- **Lint rule 4, `bundle-withheld`.** The negative's twin holds, at the
  same key of its starting tree, `assemble` of a `generation/1` recipe;
  `follows` is `["bundle-withheld"]` alone, and every other member a
  runner hands the operation, and `clear` but the seed, is the twin's. The
  seed equals the clear view of the twin's recipe (its fill and its
  recomputed digests), but at `bundle` and `bundle_sha384`, which hold the
  placeholder and its digest, and at the one change: a `member-set`,
  `member-added` or `member-removed` of the seed (`file` the seed, `at` a
  pointer of it, `""` for a seed that is an atom), whose value is an atom
  or a closed form of the member the view holds (a digest form, another
  build's fingerprint, another identifier or the capitals, a K form, the
  digest of another placeholder, `0` for a version, the two overlong
  writers, `2` or `"1"` for `state_format`). `bundle_sha384`, but where the
  change is, is the digest of what `bundle` stands for. A K form is
  itself a change at `bundle`, never a placeholder beside another fault.
- **An edit.** `{ "file": …, "edit": { "class", "member"?, "at", "remove",
  "insert" } }`: the lint recomputes the edit of its class from the
  canonical seed (`insert` in lowercase hexadecimal) and the runner
  writes it as declared. `bom` inserts `efbbbf` at 0; `invalid-utf8` `ff`,
  and `lone-surrogate` `\ud800`, just before the closing quote of
  `writer`; `trailing-null` ` null` at the seed's length; `duplicate`,
  after the member `member` names, `,` and that member's exact span;
  `fraction` `.0` and `exponent` `e0` after the digits of `state_format`. The
  twin's change is `member-added` at `/tree/<n>/content/edit`, and the seed
  is then the view itself.
- **After authentication.** A `trust` that does not describe the bundle
  keeps an assembled negative: a recipe `member-set` at
  `/fill/trust/<version>/integer` or at a trust digest's `source` of the
  negative's own `generation/1` recipe, the slot differing there alone
  (and at the literal a source computes), every other slot the twin's
  (`recipes.rs`, the recipe share of rule 4).

The miniatures are `with_seeds` of `tests/lint.rs`: `strict_file_rows`
writes one negative per row of the plan of #142 (A to L and the lone
surrogate), each beside `gen`, and `with_recipe_member_set` row M. Row N
uses `segment-replaced` at `/bundle/snapshot/signatures/<i>/signature`
in both orders. Rule 4 accepts the changed bundle digest as a declared
`digest-recomputed` dependent when the encoded bundle bytes differ;
rule 8 checks each digest against those bytes.

## The tree before and after each operation

Lint rule 9 checks declarations, not the core's decision. Start with
`/tree` or no entries. In a sequence only the steps execute. Each starts
from the preceding expected tree; `admit` and `resolve` carry it unchanged.
Readers, including `state/tree` on read input, `consent.cover` and a tool's
apply never publish shared state.

In a state vector write the publication at `/expect` for `state/import`
and the import arm of `state/tree`. Use `/expect/publication` (same shape,
including `tree`, even on refusal or the last step) for `bind` through
import, `cli.surface` invoking `org import -` and binary `verify/bundle`.
This tests the import, not a new wire member. For an indirect reader write
`/expect/tree` instead. Neither `bound` nor `authentic` implies `published`.

Use the build fingerprint and the incoming clear delegation's organisation,
not an expected path. List the base, there or created, and every creation.
New directories are 0700, files 0600. Keep all other entries unchanged by
key, even on another scratch root. Never replace the permanent lock.

| Publication | What can change |
|---|---|
| Step 1 refusal | Nothing |
| `state_io` 2 | A prefix of the missing path of the base, then of `equipage/roots/<root>/orgs/` |
| `state_io` 3 | Complete that chain; may add empty `lock` under `<root>` |
| Refusal taking or holding the lock | Require the full directory chain and lock; preserve the organisation tree |
| Refusal during directory checks | Only the reached prefix may remain |
| `unchanged` | Require chain and lock; retain stored generation and orphan |
| `state_io` 6 or 7 | Require chain and lock; keep generation or absence. A new empty organisation directory may stay. No new temporary file; an old orphan may survive intact only at 6 |
| `published` or `state_io` 8 | Require chain, lock, organisation directory and new generation, no temporary file |

With a stored generation, `authentic` and `bound` exclude an incoming
verification failure. Require the lock for a stored verification error only
when the incoming (delegation, profile) pair is known to be at or above its
snapshot floor, in lexicographic order. Below that floor, 0006 §7.1 permits
a read before locking, including `state_corrupt` and `state_format_unsupported`
refusals. A direct import can also fail on the incoming bundle itself.

Only step 8 has `uncertain: true`: no success carrier, but the next read
sees the new file. Assemble it with `generation/1`, matching root and org,
exact incoming bundle in its own order, all three digest sources `own`.
For the runner's two comparisons see clause 4 of
[the README](../../../conformance/README.md).

## Digest sources and siblings

Declare each `bundle_sha384` string in `expect.generation`,
`expect.publication.generation`, `expect.view.generation` or `expect.applied`
with `bundle-sha384`, even without siblings or with equal digests:

- `published`: `assembled` points straight to `/input/bundle` (command:
  `/input/stdin`), no `nested`;
- `unchanged`, read, resolved view or applied record: `assembled` points
  to the generation's `content` in the tree before, `nested` is `/bundle`.
  For a read, resolve or apply take `input.organisation`; for `admit`,
  the applied record's `org`. Prefix each pointer by its own step: after
  step 0 imports and step 1 resolves, step 2 still cites step 0's tree.

Rule 7 matches operations and entry metadata by key before allowing
byte-derived differences in those carriers and paired assembled generations,
both preserved or both newly written. Compare every recipe operation at
its reindexed place, every operand and fixture, with multiplicity. At least
one input must reverse: expected assemblies alone never count.

## A twin under another build

A negative whose twin runs under another entry of `build.json` declares
`{ "op": "member-set", "at": "/build", "value": <its own build> }`, no
`file`, no `follows`. Lint rule 4 (`build_twin` of `relational.rs`) holds
both entries in `build.json`, of different fingerprints and the same
`snapshot_not_before`, and every other member a runner hands the
operation, `clear` included, equal. The runner counts that twin's own
outcome across the runs of each entry (clause 7 of
[the README](../../../conformance/README.md)).
