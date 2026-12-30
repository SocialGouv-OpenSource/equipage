# Test keys, controls, triples and recipe entries

The `crypto` layer of
[record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md#4-external-tools-exact-outcomes-and-positive-controls)
in lot 1: the committed test keys, how `task conformance:crypto` judges
them, and how a key, a control or a triple is added. The command lines
and outcomes it relies on are those of [openssl-measure.md](openssl-measure.md).

## What is committed

| Path, from `conformance/` | What it holds |
|---|---|
| `keys/test/manifest.json` | The closed manifest, `test_only: true` (`format/key-manifest.schema.json`): per signer its `id`, its `issuer` (a role of a test root, or an organisation), `held_for` (`null`, or the one negative vector a key is held for, section 4 rule 9), its `control_payload`, and for each of `ML-DSA-87` and `ES384` the `private` path, the `kid`, the `control` triple, the `raw` key and the `spki`, both base64url |
| `keys/test/private/<signer>.<alg>.pkcs8.der` | The private halves, in the forms #41 saw import again: PKCS#8 DER, the seed alone for ML-DSA-87 (54 bytes), the named curve for P-384 (185 bytes) |
| `keys/test/controls/<signer>.<alg>.{json,input,sig}` | Each key's positive control: its triple, its signing input, its signature |
| `payloads/controls/<signer>.json` | The payload both controls of a signer share |
| `keys/test/triples/*.json` | Declared triples (`format/triple.schema.json`): `alg`, `key` (a signer of the manifest, or a key `file` for a `not-judged` wrapped key or compressed point), `input`, `signature`, `expect` |
| `keys/test/golden/envelope.bytes`, `recipes/golden/`, `segments/protected/`, `segments/signature/`, `payloads/golden/envelope.json` | The golden envelope: its bytes, committed whole, and the recipe that assembles them, with four stored segments and the payload segment derived from its clear file; its two entries are judged as every recipe entry is ([recipes.md](recipes.md)) |

Two test roots, `test-root-1` and `test-root-2`, have three `root`, two
`snapshot` and two `release` signers each; the organisations `example-org`,
`org-a` and `org-b` have three signers each: 23 signers, 46 keys. The
member holds the manifest to that inventory (`TEST_ROOTS`, `ROOT_ROLES`,
`TEST_ORGS` and `SIGNERS_PER_ORG` in `crypto.rs`). A signer whose
`held_for` names a vector is held for that negative alone: it is outside
the counts of its issuer, its keys are its own, and lint rule 8 holds them
to that vector (section 4, rule 9). A signature kept over an input its
twin changes, declared `fails`, is the other way a header may break that
rule: lint rule 8 exempts it for the one header member (`alg`, `kid` or
`typ`) the twin's change alters, and only for that negative and its sibling
in the other order; any other vector that assembles the recipe, a header
that differs in two members, an entry not declared `fails` and a twin pair
rule 4 finds red exempt nothing. A key string of a signer table, in a
vector's input or in a clear root or delegation payload it names, is the
raw key of the manifest of the table's own signer, but at the place the
twin's change names (lint rule 4). A key written twice in a table signs
nothing and is not held for its vector; where the change is `/input/role` of
`verify/table`, the signers are those of the twin's role. The signers of one
delegation table
belong to one organisation, and a manifest that cannot be read is a
finding of the lint, not a table left unjudged. Record 0007 fixes the roots,
the roles and their counts, and the organisations; three signers per
organisation is #53's choice. These keys
are public for good: no release build trusts a root of kind `test`
(section 4, rule 10).

## What the member judges

`cargo run -q -p equipage-conformance -- crypto`, a member of `task check`,
in this order:

1. `openssl version` is 3.5, or exit 2.
2. The manifest and every triple against their schemas.
3. Each key: its raw length (2 592, or 97 from `0x04`); the raw key equals
   the BIT STRING `openssl asn1parse` locates in its `spki`, whose lines,
   algorithm and lengths are exact; its `kid` is
   `BASE64URL(SHA-384(alg ‖ 0x00 ‖ raw))`; its private half, copied alone
   into a fresh scratch directory, imports with `openssl pkey` and gives
   that `spki`. Signer identifiers and `kid` are unique, and every issuer
   of the inventory has its count of signers.
4. Each key's control: its triple names its own key and `verifies`; its
   input is `BASE64URL({"alg","kid","typ"})`, `0x2E`,
   `BASE64URL(control payload)`, the `typ` of its signer's own document
   kind (root, snapshot, release, profile); OpenSSL gives the exact
   success. Nothing is judged under a key before its control verifies.
5. Per algorithm, the first verified control with one byte flipped (2 000
   for ML-DSA-87, 40, inside R, for ES384) gives the exact failure, or
   exit 2.
6. Each triple: `verifies` and `fails` only on a signature of the length of
   rule 1.10, and only over a signing input the member assembles itself
   for that key: its control, or an entry of a recipe, which lint rule 8
   holds to its signer and role (record 0007, section 4, rule 9). A triple
   declared twice (same key, input and
   signature), whatever its expectation, is red and counted once; so is a
   triple that declares a control again, which ran once in step 4.
   `not-judged` by its declared length and form
   alone, never handed to OpenSSL: `der-signature` is a DER
   `SEQUENCE { INTEGER, INTEGER }` walked whole (positive, minimal, 48
   bytes of value at most, nothing after), at any length: an ES384
   signature that walks as DER, even of 96 bytes, is never read as R and
   S, and `verifies` or `fails` on it is red; `wrapped-key` a key file that
   `asn1parse` reads as a `SubjectPublicKeyInfo` of the algorithm
   wrapping a raw key of the form of rule 2.1 (2 592 bytes, or `0x04`
   and 96); `compressed-point` 49
   bytes from `0x02` or `0x03`. A reason is red on anything else.
7. The entries of the recipes: each a triple over the signing input the
   member assembles from the recipe's own segments, as the entry's
   `signs` declares it, judged as step 6 judges a triple; an entry several
   recipes share (a sibling, a twin) is judged once, under one
   expectation, and a triple file that declares one again is red.
8. Every file under `keys/` is one that steps 2 to 7 named or a recipe
   pins, and every
   file the walk of `conformance/` refuses (a symbolic link, a name outside
   the alphabet, a file outside the roots), and every finding of the
   schema profile (lint rule 2) on the schemas it loads, is a finding of
   this member too: a member that skipped a file or loaded a schema it
   cannot trust never says ok.

A success is exit 0, `Signature Verified Successfully` and an empty
standard error; a failure is exit 1, `Signature Verification Failure` and
one `030000EA` line of the algorithm's `digest_verify` name, compared with
the thread prefix and the source line number masked: the rest is the
committed measure, which a unit test reads. Anything else is exit 2, never
a pass and never a refused signature. `asn1parse` and `pkey` are read as
strictly: a parse or an import counts as refused only on the exact
refusal measured (`Error in encoding`, after listing lines only, with one
`ASN1_get_object` line of `0680007B header too long` or `0680009B too
long`, or `Error: offset out of range`; `Could not find private key of key
from key.der` followed by at least one, and only, of the `unsupported`
lines of the store and of the decoder, the latter of the
`EncryptedPrivateKeyInfo` structure); a parse that succeeds prints listing
lines only; a signal,
another exit code or another output is exit 2, never a form finding. A
failing `dgst` or `asn1parse -genconf` is exit 2 too, and so is a `version`
or `dgst` that exits 0 with anything on standard error, or a `version` of
more than one line. A private half that does not import
is a finding, never a failed verification.

## Adding a key, a control or a triple

Generate inside the sandbox, from devbox, with the empty configuration of
rule 4.6, never on the host:

```sh
openssl genpkey -algorithm ML-DSA-87 -provparam ml-dsa.output_formats=seed-only -outform DER -out <signer>.ml-dsa-87.pkcs8.der
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -pkeyopt ec_param_enc:named_curve -outform DER -out sec1.der
openssl pkcs8 -topk8 -nocrypt -inform DER -in sec1.der -outform DER -out <signer>.es384.pkcs8.der
openssl pkey -inform DER -in <key> -pubout -outform DER -out <key>.spki
```

Sign each control and triple deterministically, so that a run made again
gives the same bytes: `-pkeyopt deterministic:1` for ML-DSA-87,
`-pkeyopt nonce-type:1` (RFC 6979) for ES384, whose DER is then written as
R ‖ S, 96 bytes. A key signs only signing inputs of its own signer's
entries, in its role (record 0002, rule 2.6). Then
`task conformance:index`.

## Traps

- **File names.** No committed name matches `*.key`, `*.pem`, `*secret*`,
  `*token*` or `*credential*`: local tooling refuses to read such files.
  Keys are DER with an explicit suffix, passed to `openssl` by path; no
  tool prints their bytes.
- **The golden envelope is never opened** (section 2, rule 3): lint rule
  8 compares its bytes with what its recipe assembles.
- **A control is an envelope entry.** Both keys of a signer sign the same
  payload, each over its own entry's input: no key signs alone.
- **The negative controls are made in the run**, not committed: they flip
  a byte of a control that verified in that same run.
- **Cost.** About 210 `openssl` calls per run (one `asn1parse`, one import
  and one control per key, one `dgst` for every `kid`, one DER conversion
  per ES384 signature, one verification per distinct recipe entry): 1.2
  to 2.3 seconds warm on a developer machine after #54 (1.5 to 5 before,
  over ten runs under load); the CI runner is not re-proven.
