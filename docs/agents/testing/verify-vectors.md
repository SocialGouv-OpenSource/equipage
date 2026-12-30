# Vectors of `verify`: the envelope, its header, the counting, the tables

The vectors of `verify/bundle` and `verify/table` (#56) hold record 0002,
rules 1.2 to 1.10, 2.1 to 2.5, 3.6 and 3.7. What follows the payloads of a
bundle is #57's. The recipes are in [recipes.md](recipes.md), the storage in
[recipe-storage.md](recipe-storage.md), the keys in [test-keys.md](test-keys.md).

## Where a case stands

| Group | What it proves | Its envelope |
|---|---|---|
| `envelope/` | The members of an envelope and of an entry, a `header` member, a member written twice, bytes after the bundle | The snapshot of `org-a` |
| `base64url/` | Rule 1.3 on each slot: padding and unused bits where the length leaves any, the other forms on the ES384 signature | The same |
| `header/` | Rules 1.6 to 1.8 and step b: each forbidden name, a member missing or a number, the `typ`, the `alg` | The same; the place of the `typ` on `org-b` |
| `counting/` | Steps a to f of rule 2.4, each alone, then two by two (`order-a-b` to `order-e-f`) | The snapshot for one signer, the one-signer delegation for a threshold of two |
| `container/` | Rule 3.6, then the root the bundle names | `org-a`, `org-a/bundle-root-2` |
| `order/` | Rule 3.7, one vector between two neighbouring steps, and the single faults they need | Both |
| `table/` | A delegation's table: one fault for each bound its bundle can carry | The one-signer delegation, signed again |
| `verify.table/` | A table alone: the forms of a key on the role `snapshot`, the shape of the role `root` | None: no signature |

**One witness for each check, on the cheapest envelope that shows it.** The
delegation and the profile carry what depends on their own table, threshold
or role, and one invalid ES384 half each. The invalid ML-DSA-87 half is the one
kept over a header written with a space (`counting/header-respelled`): the
signing input holds the segments as they stand (rule 1.9). Before leaving a case out, name the
wrong core it alone would catch.

## Documents to reuse

| Name | What it is for |
|---|---|
| `org-b/delegation-one-signer`, its bundle | One organisation signer, threshold 1, signed by the root signers 1 and 3. Its `name` gives the payload a `-` and a `_`, which no other document has: a core that decodes a payload with the standard alphabet passes every vector but those of this bundle |
| the same with `-threshold-2`, `-same-id`, `-shared-key`, `-third-key` | The same delegation signed over a table with one fault. The payloads are written by hand |
| `org-a/snapshot-two-signers` | The two snapshot signers over the golden snapshot |
| `org-b/profile-no-delegation-version` | A profile whose signatures verify and whose payload is refused |
| `…-es384-flipped`, `-half-flipped`, `-signer-flipped`, `-spare-flipped`, `-context`, `-second-es384` | The variants of the generator |

Two forms of a valid ES384 signature come by chance, and a new signature may
lose them: S above half the order, in `org-a/snapshot` and most others, and a
leading zero, in `table/two-signers-of-one-id` alone, which a core that drops
it answers `signature_invalid`.

A fault of the container costs 4 000 bytes in its two orders, one of an
envelope 6 000 to 8 000, a delegation signed again 30 000.

## Traps

- **A segment written by hand** (a changed header, another form, a DER
  signature) stands at `segments/verify/<case>.b64u`. `segments/protected/`
  and `segments/signature/` are the generator's: a file it does not own
  there makes every later generation refuse.
- **A kept signature over a changed header is declared `fails`.** In
  `header/` the refusal expected comes before the verification, so a core
  that counts first answers `signature_invalid`: each of these vectors tells
  the two apart (rule 2.4, as amended). `counting/header-respelled` breaks
  no rule of the header, and `signature_invalid` is its answer.
- **A mutation entry is what lot 2 will build.** Its sentence allows one
  implementation alone: which entry comes first, what a decoder skips,
  what is judged before the step moved.
- **An envelope whose recipe has one order alone** (`signatures` missing,
  empty or no array): the bundle around it still has two. The twin of the
  second is `envelope/valid-orders-mixed-reversed`, where this one document
  stands in the first order. An entry without its `signature` leaves one
  entry to order: a recipe for each order, with no sibling named.
- **`time` in every vector.** A positive runs through the binary as an
  import, which reads the clock, and a twin differs by one field alone.
- **A document signed again names no `clear` file.** Lint rule 4 wants the
  `clear` of a negative equal to its twin's, and the payloads are two files:
  the layer is `semantic`, and nothing in lot 1 judges the faulty payload.
- **The signer of a refusal** is the first in the order of the parent's
  table. `counting/halves-of-two-signers` holds the entries of the second
  signer first in one of its orders.
- **`signer_table_invalid` names no signer**, not even the one at fault.

## Not covered, and why

- An entry that is no object, and an envelope that is none: record 0002
  gives `null` in those places two readings, `entry-members` or
  `envelope-members`, `bundle_invalid` or `envelope_invalid`.
- One key in two roles of a root: `verify/table` takes one table. The test
  of the artefact's build owes it (rule 3.1), in lot 2.
- The envelope of a root and of a release manifest: no operation reads one.
- The standard alphabet in a payload as a refusal, and white space in a key:
  the signature slot and the padding of a key already show the decoder.
- A number in the place of `signature` or of `root`: `payload`, `protected`
  and a malformed `root` show the same reader.
