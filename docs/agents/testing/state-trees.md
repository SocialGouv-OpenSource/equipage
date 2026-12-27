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
