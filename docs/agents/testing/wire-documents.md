# Wire documents, refusal details and byte inputs

The documents that cross the typed host boundary (record 0007, section 1,
rules 9 to 11), what a refusal carries, and how a vector hands the core
the bytes a tool stored. Read it with
[the vector format](conformance-vectors.md).

- **A refusal's detail has the shape its code names**: a word of its
  vocabulary; the object `{ step, uncertain }` of `state_io`, defined once
  as `publication-answer.schema.json#/$defs/state_io_detail`, its steps
  those of `PUBLICATION_STEPS` and `uncertain` true at step 8 alone, which
  only the refusal of a publication (`state/import`, `state/tree`)
  accepts in an operation expectation; or, for `consent_required`, the
  consent entry no consent covers (record 0003, rule 41), which
  `errors.json` names `equipage.consent/1` and lint rule 6 judges against
  `consent.schema.json`. That code's one (code, detail) pair in the
  coverage carries the identifier `equipage.consent/1`, whatever entry an
  expectation holds.
- **A byte input** is exactly one of `b64u`, `assemble`, `file` or
  `repeat` (record 0007, section 3, rule 2, row "Bytes"), and is a place
  the schemas give one of the definitions `vector:1#/$defs/bytes`,
  `#/$defs/b64u` (a primitive's key), `#/$defs/assembled` (a signed
  container) or `#/$defs/repeated` (the bytes of a bound, repeated), through
  the `oneOf` branches that match; no other definition whose properties
  name `b64u`, `assemble`, `file` or `repeat` may exist but the reviewed list
  `NOT_BYTE_INPUTS`, which `tests/schemas.rs` holds: `lint::byte_inputs` finds them, for lint rules 1, 4, 7, 8,
  9 and 12 alike, so an object a schema takes whole (a signer table of
  `verify/table`) is never read as one. A `file` names an output of the
  core written by hand under `payloads/`, an applied record a tool hands
  back for instance, which the index holds, and only in a role pinned in
  `CARRIER_SCHEMAS` to the exact contract schema of its document (today
  `applied`, `urn:equipage:contract:applied-record:1`), which `clear`
  names; a `file` anywhere else is refused until the ticket that writes
  the vectors of another output pins its role, and the pinned schema
  must itself judge an object at its root (lint rule 9); lint rule 3
  then judges it whatever the layer: a positive's validates, a
  negative's fails at its `fails_at`.

  The limit of that check: the sweep recognises a byte form declared
  through `properties` (`b64u`, `assemble`, `file`, `repeat`). A schema that would
  accept such an object another way the profile allows (`propertyNames`
  with `additionalProperties`, `const`, `enum`) is not seen by it, and
  refusing such a schema is the review's; a follow-up ticket tracks a
  sweep over the graph of the forms a schema accepts.
- **Input and answer together.** Where an operation's answer depends on
  the form of its input, `format/operations/<op>/pair.schema.json`
  judges `{ input, expect }`: for `state/tree`, an import answers a
  publication or its refusal, `state_io` included, and a read answers a
  read or a reader's refusal.
- **Wire fixtures** under `wire/fixtures/<schema>/` (`resolved`,
  `consent`, `identity`, `applied-record`, `bind-answer`,
  `publication-answer`, `read-answer`, `list-answer`, `admission-answer`,
  `consent-record`, `cli`, `cli-test`) are also read by the wire types of the contract
  crate in `tests/wire.rs`: a known accept fixture round-trips to an equal
  value, a forward one adds members and loses exactly those, and a reject
  fixture says whether the type refuses it too or the schema alone does.
  Each fixture enters one of its three tables.
- **No member name holds a NEVER word** (`tests/schemas.rs`): a secret, a
  key, a tier, a tool, a consent or a verdict. The exceptions are exact:
  `keys`, the public keys of a signer, and the members that carry a
  verdict where it is the answer's point, at their exact logical
  locations in `VERDICT_MEMBERS`, a `oneOf` or `anyOf` branch index
  written `*`:

  | Schema | Member |
  | --- | --- |
  | `resolved` | `validity` |
  | `publication-answer` | `validity` |
  | `read-answer` | `validity`, `applied_verdict` |
  | `list-answer` | `validity`, in an entry and its forms |
  | `admission-answer` | `applied_verdict` |
  | `cli` | `validity`, `applied_verdict`, in a document and its forms |

  The same name anywhere else, under another object of the same schema
  included, is red, and a row no schema defines is stale and red.
- **Open answers, closed documents.** The answers of a publication, a
  read, a list and an admission are open, as the view is: their types have no
  `deny_unknown_fields`, and each has a forward fixture. The applied
  record, the answer of `bind`, the consent entry and the consent record
  are closed at every depth. A required member that may be null is read
  by `wire::present`; `applied_format` is the integer 1 alone
  (`AppliedFormat`); the record's closed position keeps the six names and
  grammars of the view's and of the generation file's, which
  `tests/wire.rs` compares.
- **The host operations** share
  `conformance/format/host-operations.schema.json`: `state/import`,
  `admit` and `state/apply` hold the stated absence, and `bind` an
  identity in one form per entry point; every state input but that of
  `state/list`, the time alone, holds `applied`, null or a byte input;
  every state expectation gives the
  tree it leaves, refusals included.
- **The command surface.** A document of `cli.schema.json` is an
  answer plus `schema` and `outcome` (and `entry` for `org admit`), its
  members restated as references; `tests/schemas.rs` holds each equal to
  its answer, and `tests/wire.rs` each type. The `applied` it carries is
  the record's exact bytes: `reader::raw_member` extracts that span,
  whatever the spelling around it, and re-serialising it is the mutation
  its test reddens. That witnesses the extraction alone: lot 1 has no
  writer, and that the binary writes those exact bytes stays owed to
  lot 2. A refusal document reads its four refusal members through the
  loop of `Refusal`; it names no `release` document and carries no
  consent entry, the binary refusing with no `consent_required`. The
  grammar is `$defs/invocation`, pinned whole by a test (verb, operand,
  each option's name, value grammar and presence, in order); the test
  binary's is `cli-test.schema.json`'s, one option more. A detail word
  matches one grammar at every site of the format and contract schemas,
  `^[A-Za-z0-9#_-]+$`, which every word of a detail vocabulary matches
  (`x5t#S256` among them): `tests/schemas.rs` walks the schemas and
  pins the sites.
