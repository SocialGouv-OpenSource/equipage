# Templates, recipes and the generator

How lot 1 writes a signed container without any tool opening it:
[record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md#2-what-a-lot-1-tool-may-compute-and-what-it-establishes),
section 2, rules 1 to 5, and lint rules 4, 7 and 8 of section 6. A
container is declared by a recipe, its signatures are made by a script
that shares no code with the future signer, and the bytes are assembled
only to be measured, hashed and compared.

## What is committed

| Path, from `conformance/` | What it holds |
|---|---|
| `format/templates/<name>/<version>.json` | A template (`format/template.schema.json`): the container's schema, its accept fixture, the literals of its skeleton (`text`), and its members, each a slot of a role (`payload`, `protected`, `signature`, `root`), an array of entries, a nested template or a fixed literal. `envelope/1` and `bundle/1` |
| `recipes/<id>.json` | A recipe (`format/recipe.schema.json`): a template and the fill of each slot, by member name; or that and one structural operation (`member-added`, `member-removed`, `member-repeated`, `bytes-appended`, `slot-form`, `literal-replaced`, `value-replaced`) with the reject fixture of its class. A vector names it in `assemble` |
| `recipes/<id>-reversed.json` | The sibling of a recipe of two signature entries or more: the same fill, the entries of every envelope in the reverse order, each naming the other in `permutation_of` |
| `segments/<role>/<digest>.b64u` | Generated `protected` and `signature` segments named by the lowercase SHA-384 of the stored bytes; other directories hold manual witnesses |
| `payloads/roots/`, `payloads/org-a/`, `payloads/org-b/` | The clear twins: the root documents of `test-root-1` and `test-root-2`, the delegation, profile and snapshot of `org-a` and `org-b` under `test-root-1` |
| `build.json` | Per test root (`format/build.schema.json`): its root payload, its fingerprint, its compiled floor `snapshot_not_before` |
| `gen/plan.json`, `gen/generate.py` | The plan and the generator; no runner input |

A signature entry declares its segment, `alg`, `key` (a signer of the
manifest, or a key `file` for a `not-judged` form), `signs` (its signing
input: `protected`, `2E`, `payload`) and `expect`, the three expectations
of a triple. A protected slot holds its header literal, the exact bytes its
segment encodes; a root slot its literal and the derivation
`root-fingerprint` over its root payload.

## What the gate judges

`conformance:check`, lint rule 8 but the derivations of #46:

- each template, applied to the segments its accept fixture holds,
  reproduces the fixture byte for byte;
- each slot holds a segment of its form, unless a `slot-form` operation
  names it; a payload slot encodes its clear file, and only that operation
  at that slot adds an explicit `segment`, which still holds the value of
  the clear file; a protected segment is the base64url of its header
  literal;
- a file under `segments/protected/` or `segments/signature/` fills a slot of
  that role alone and is named by the SHA-384 of its bytes. A clear payload
  edited and reindexed is no finding here: `conformance:crypto` finds the
  signatures it breaks, unless they all expect `fails`, and then only the
  digest a vector pins does;
- each `signs` is the template's; a key of the manifest signs only under
  its own `kid` and algorithm, in a document kind of its role (a root key
  the root and the delegations, a snapshot key the snapshots, an
  organisation key its profiles), unless the manifest holds it
  (`held_for`) for one negative vector, which alone may assemble it with
  its sibling in the other order, the same fixture, as an input;
- a root literal is the fingerprint of a root of kind `test`, and so is
  each root of `build.json`; a pinned recipe gives its pinned bytes. A
  malformed root is a `form` of the root slot (`uppercase`, `one-short`,
  `non-hex`) that a `slot-form` operation at that slot requires and alone
  allows: the lint applies it to the recomputed fingerprint and compares
  the result with `literal`, so no literal written stands for a root. Its
  twin differs by the `form` and that literal alone, `parts` and
  `derivation` the twin's, the fixture `bundle/reject-root.json`;
- every file under `segments/` is a segment some recipe names; each
  `assemble` of a vector, expected trees too, has the digest and length of
  its recipe;
- rule 7: a recipe of two entries or more has its sibling, and so has a
  vector whose assembled inputs do: its sibling assembles, place by place,
  the same recipe or its sibling, one place at least in the other order.
  A recipe in an expectation asks none; the sibling vector holds
  there its sibling recipe from two entries, the same below, so their
  `expect` differ until #59;
- rule 4: a twin's recipe differs from its twin's by one segment replaced,
  one signer removed, one entry removed or repeated (`entry-removed`,
  `entry-repeated`, at the entry in the twin's recipe; the other entries,
  each with its segments and declaration, and every slot outside them, the
  payload first, are the twin's), one entry added (`entry-added`, at the
  entry in the negative's: another signature that `verifies` under a key of
  the twin, its declaration and protected segment those of an entry there)
  or one member of a clear payload, plus
  the signatures over it made again when `follows` says so; an array of a
  clear file or of a vector's input differs by one item added or removed
  (`item-added`, at the item in the vector that holds it; `item-removed`,
  at the item in the twin), the rest equal in order;
- rule 4, a changed document of a stored generation: under
  `digest-recomputed`, its own digest in `trust` and in the `input.position`
  of `state/apply` may follow it, in the generation that apply reads;
- rule 4, a signature kept over the changed input: a signature entry whose
  signing input holds the slot a change replaces and whose segment is the
  twin's is a declared dependent, and MUST be declared `fails`, its
  declaration the twin's but `expect`; `signatures-remade` is not declared
  for it, and the twin declares `verifies` (a twin that is itself a
  negative, the pair of an order vector, may hold it `fails` already). A
  signature replaced by another of its length goes from
  `verifies` to `fails`, with nothing else changed; another length is a
  `not-judged` case. The header of a kept entry is then exempt from the
  key duty for the one member the change alters
  ([test-keys.md](test-keys.md));
- rule 4, the twin of a free-shape recipe is its operation: the operations
  of every recipe each side reaches, with their places, are compared; equal,
  the change is another of the list; the negative's holding exactly one
  more, that operation is the change (`op`, the place from the top recipe,
  for a member added the member's own place, and its value: the change
  holds one if and only if the operation does), `follows`
  makes no signature again, and every slot and entry is the twin's but the
  slot a `slot-form` names, whose dependents are kept signatures and whose
  segment holds the twin's value under its form (spaces and the escapes
  `\n`, `\r`, `\t` removed, a trailing `=` removed, `+` and `/` read as `-`
  and `_`, unused bits free: the form changes, never the value; a raw
  control character is no JSON text, and red). A second
  operation, in a nested recipe too, is a second difference; a change of the
  entries of a pair whose operation names an entry of that array is
  refused; `bytes-appended` stands at the empty place, its value the text,
  on the top recipe alone and never for white space alone;
- rule 7, the sibling of a free-shape recipe holds the same operations,
  nested recipes and their places included, each place under an array of
  entries naming the same entry in its new place (entry `i` of `n` is
  `n-1-i`), and the same fixtures; a recipe whose entries are, in each
  envelope, byte-equal in segments and declarations has the same bytes in
  every order: it has no sibling, and names none;
- rule 3: a container vector names the reject fixture of its free-shape
  recipe, or the accept fixture of its template; rule 8, that fixture is
  the one of the operation: the container schema refuses it by the keyword
  the operation breaks (`additionalProperties` for a member added,
  `required` or `minItems` for one removed, `pattern` for a slot of another
  form, `const` or `enum` for a literal replaced), at one place alone, of the
  kind the operation names (the container, a nested container, the array of
  entries, an entry, the slot); the lint's reader refuses the fixture of a
  member repeated (that name, once more) and of bytes appended, whole
  containers without that fault. Bytes appended that are JSON white
  space alone name no fixture, since the container is accepted: an input,
  such as the import that answers `unchanged`, never a stored generation;
  The fixture of a member added fails for the member of the operation's
  name (a name the schema defines has no such fixture), that of a member
  removed for the member the recipe removes, and that of an entry removed
  holds as many items as the recipe's array after the removal. A member
  added that the object holds already is a member repeated, and refused.
  The entries under the place of a member removed or of a value replaced ask
  no sibling. A clear payload of a recipe
  and a clear file are judged by one comparison: the change alone differs, to the byte,
  its `value` is the one declared, an array changes by its items.
  A literal replaced (`at`: a member the template fixes as a literal, the
  `bundle` member of `bundle/1`; `value`: its JSON text) names a slot, a
  nested container or an absent member in vain; its twin change is
  `literal-replaced`, with the value the operation gives, and the fixture
  is `bundle/reject-kind.json`, which holds the operation's value at the
  member. A value replaced (`at`: a slot, an entry, a nested container or the
  array of entries) is of another type than its place holds, or `[]`, which
  empties the entries; its fixture holds the value where the schema refuses
  it by `type` or `minItems`. The `value` of an operation is exactly one JSON
  value, and a literal replaced by the template's own literal is refused.

`conformance:crypto` judges each entry of every recipe as a triple, over
the signing input it assembles from the recipe's own segments as `signs`
declares it. An entry several recipes share (a sibling, a twin) is judged
once; two expectations for it are red. A signature segment a `slot-form`
names is judged by the value it holds. A triple file judges only a
recipe entry's input or the key's control.

See [recipe storage and regeneration](recipe-storage.md) to add a recipe.

## Traps

- **Determinism.** Both algorithms sign deterministically: a run made
  again gives the same bytes. The golden segments of #53 came out
  identical, which proves the generator and the manual production agree.
- **Fixtures are in the template's form.** `format/fixtures/envelope/` and
  `bundle/` accept fixtures are compact, with no final newline: the
  template reproduces them byte for byte.
- **The generator is the issuer.** It signs a payload only under the
  `typ` of its `schema`, a check no lint may make, since that would decide
  a `typ_mismatch` (record 0007, section 2): its plan is reviewed like
  code. A signature of another length stops it too. Its mutation toward a DER signature is therefore seen
  red with that check removed as well, so that the gate is what refuses.
- **A free-shape recipe in a pair.** The operation is the change of the
  twin (it names its recipe's file, its place from the top recipe, and for
  a member added the member itself), and a sibling holds it at the same
  entry in the other order: write the operation of the sibling's recipe
  with the index `n-1-i`, and the same in each nested recipe. Two recipes
  that hold an operation at the same position in both orders are red.
- **No byte operation yet.** The byte operation of section 2, rule 8 (a
  byte written at an offset) is not in the recipe format; the first
  `bytes` vectors (#57) owe it.
