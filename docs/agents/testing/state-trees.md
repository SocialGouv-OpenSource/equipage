# Generation files and state trees

How lot 1 writes the generation file of
[record 0006](../../adr/0006-shared-state-protocol.md#3-the-generation-file-format-1),
section 3, and the trees a state vector starts from and expects:
[record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md),
section 2, rules 1, 6 and 7, and section 3, rule 2, as the owner's answer
on the plan of #142 amends them. Stage 1 of #142 holds the files an
operation leaves in place; new publications are #144's.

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
  and unpinned (only `golden/envelope` pins its bytes, and no tree reaches
  it); `{ "file": "payloads/state/…" }`, a seed, at a generation or orphan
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
  atom (`null`, `true`, `0`, `42`, `""`, `"x"`, `[]`, `{}`). An unknown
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
  after the member `member` names, `,` and that member's exact span. The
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

## The stored bundle's digest in an answer

`bundle-sha384` of `format/derivations.json` takes one part, `{
"assembled": <pointer>, "nested"?: "/bundle" }`: the place of the vector
that holds `assemble`, and for a generation file the bundle it nests. The
lint builds the recipe, never reads its text, and refuses a part that does
not resolve to a `bundle/1` or a recipe that does not build. Its carriers
are `/expect/generation/bundle_sha384` of `state/import`, `state/read` and
`state/tree`, and `/expect/applied/bundle_sha384` of `state/apply`,
`state/verdict` and `admit`: a vector that holds a string there, at its
own expectation or at a step's, declares it derived at that place; a
refusal holds none and declares nothing (`with_read` of `tests/lint.rs`).

## The tree carried, left as it was

Lint rule 9 (`trees.rs`, `carry_rules`): the tree before the vector's
operation is its starting tree; before step *i*, the expected tree of
step *i−1*, or, when that step is `admit`, which projects no tree, the
tree before it; any other tree-less step before a later operation is
red. Until #144 every expected entry equals the entry of the
same key before (`generation_rewrites`), and exists if and only if it
did. A vector or step that publishes (`state/import`, or `state/tree` on
an import's input, `published` or `state_io` at step 8; `bind`,
`cli.surface` or `consent.cover` in a state sequence) is red: "a
publication's tree is judged by #144". Clause 4 of the README says what
the runner compares: the whole actual tree after every operation, with
the one before it.

## Two siblings and their stored bundles

Lint rule 7 (`relational.rs`): two siblings in the other order hold the
same `expect` but at a carrier of the stored bundle's digest and at the
content of an entry that is, in both, an assembled generation left in
place from its own tree before. Entries are matched by key, and their
type, mode and link target compared first. One input at least holds the
sibling recipe in the other order. Every carrier present, equal to the
sibling's or not, is derived from the generation of the tree before the
operation at its target. The tree before the vector's operation is its
starting tree; before a step, the tree the nearest step before it that
expects one leaves, over an `admit`, which projects no tree. The
generation is the one of the root of the build and of one organisation:
the input's `organisation`; for `state/import`, the one its incoming
bundle delegates; for `admit`, the `org` of the applied record its input
carries. A member that names it and cannot be read is red
(`carrier_target`). The operations of two sibling recipes are
compared by their complete descriptor: the place, every member but `at`,
and the fixture.

## A twin under another build

A negative whose twin runs under another entry of `build.json` declares
`{ "op": "member-set", "at": "/build", "value": <its own build> }`, no
`file`, no `follows`. Lint rule 4 (`build_twin` of `relational.rs`) holds
both entries in `build.json`, of different fingerprints and the same
`snapshot_not_before`, and every other member a runner hands the
operation, `clear` included, equal. The runner counts that twin's own
outcome across the runs of each entry (clause 7 of
[the README](../../../conformance/README.md)).
