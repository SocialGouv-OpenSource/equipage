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

## The stored bundle's digest in an answer

`bundle-sha384` of `format/derivations.json` takes one part, `{
"assembled": <pointer>, "nested"?: "/bundle" }`: the place of the vector
that holds `assemble`, and for a generation file the bundle it nests. The
lint builds the recipe, never reads its text, and refuses a part that does
not resolve to a `bundle/1` or a recipe that does not build. Its carriers
are `/expect/generation/bundle_sha384` of `state/import`, `state/read` and
`state/tree`, and `/expect/applied/bundle_sha384` of `state/apply`,
`state/verdict` and `admit`: a vector that holds a string there declares
it derived; a refusal holds none and declares nothing (`with_read` of
`tests/lint.rs`).

## A twin under another build

A negative whose twin runs under another entry of `build.json` declares
`{ "op": "member-set", "at": "/build", "value": <its own build> }`, no
`file`, no `follows`. Lint rule 4 (`build_twin` of `relational.rs`) holds
both entries in `build.json`, of different fingerprints and the same
`snapshot_not_before`, and every other member a runner hands the
operation, `clear` included, equal. The runner counts that twin's own
outcome across the runs of each entry (clause 7 of
[the README](../../../conformance/README.md)).
