# The foreign corpora, their mapping and `task conformance:corpora`

The test vectors of [record 0002, rule 9.1](../../adr/0002-trust-chain-and-signed-envelope.md)
that other people wrote, under `conformance/corpora/`, and
the member of the gate that judges every case of them with the pinned
OpenSSL ([record 0007, section 4](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md#4-external-tools-exact-outcomes-and-positive-controls),
rules 3 to 5). The command lines and their outcomes are those of
[openssl-measure.md](openssl-measure.md). Running a case through a binding,
and any claim that a host passed it, are not here.

## What is committed

| Path, from `conformance/` | What it holds |
|---|---|
| `corpora/wycheproof/` | `LICENSE` (Apache-2.0) and `testvectors_v1/mldsa_87_verify_test.json`, `testvectors_v1/ecdsa_secp384r1_sha384_p1363_test.json`, at the upstream paths of C2SP/wycheproof, commit `cb2308fa…` |
| `corpora/acvp/` | an extract of `gen-val/json-files/ML-DSA-sigVer-FIPS204/prompt.json` and `expectedResults.json` of usnistgov/ACVP-Server, commit `3adf0837…`: test groups 5, 6 and 12, the 45 cases of ML-DSA-87 that give a message; and `LICENSE-NIST.md`, lines 290 to 297 of its README (the whole "License" section, verbatim: that repository has no licence file) |
| `corpora/<source>/source.json` | The source record (`format/corpus-source.schema.json`): repository, commit, and per file its upstream path, copy, length, SHA-384 and licence, and for an extract the length and SHA-384 of the upstream file, the groups kept, the date and the change; for ACVP also the digests of the README and of the section |
| `corpora/mapping.json` | The mapping (`format/corpus-mapping.schema.json`) |

The Wycheproof files are copied byte for byte. The two ACVP files keep whole
test groups and lose the others, 135 cases of 180 that this format never
runs: ML-DSA-44, ML-DSA-65, and the groups whose `externalMu` is true, which
give no message. `scripts/extract_acvp.py` makes the extract from the pinned
upstream files, and no other input. It first writes each file again whole and
wants the same bytes, so that nothing but whole groups can leave. The
upstream files are also in the history of this repository. To make the
extract again and compare it with the files of the tree:

```sh
( set -e
  from=conformance/corpora/acvp/gen-val/json-files/ML-DSA-sigVer-FIPS204
  mkdir -p target && new=$(mktemp -d target/acvp-XXXXXX)
  for name in prompt expectedResults; do git show 4dc462a:$from/$name.json > $new/$name.json; done
  devbox run -- python3 -I scripts/extract_acvp.py $new/prompt.json $new/expectedResults.json $new/extract
  diff -r $new/extract $from && echo same )
```

The gate cannot run it, since its checkout holds no history. It holds the
files to their pins, and wants the extraction to leave them as they are.

`internalProjection.json` (it holds private
keys), `registration.json` and `validation.json` of ACVP are not copied. The
hosts the copied text cites are exact entries of `xtask/public-hosts.txt`:
`eprint.iacr.org` (a note of the ML-DSA file) and `www.apache.org` (the
licence).

## The mapping

A source of the mapping is a corpus file with **ordered classes**: a case
falls in the first class that selects it, and the order is part of the
rule. Selectors are a closed list the member evaluates; `expect` is
`file-result` (the result the file states), `refused` (whatever the file
says) or `{"unjudged": <reason>}` (`key-load`, `signature-length`). Every class pins `count` and `file_accepted`,
the source pins `cases`, `file_accepted` and `file_refused`, the mapping
pins the keys (below), and the classes of each kind must be the ones record 0002 rule 9.4 gives, in that
order. No member names a case: nothing is excluded, a disagreement can only
be fixed by the mapping the record gives or by the owner.

| Source | Classes in order |
|---|---|
| `wycheproof/ml-dsa-87` | `key-length` (public key other than 2 592 bytes: OpenSSL's key load is run and its exact failure classified, `unjudged key-load`), `signature-length` (other than 4 627, `unjudged`, never handed to OpenSSL), `context-not-empty` (`ctx` present and not empty: refused, whatever the file says), `rest` |
| `wycheproof/ecdsa-secp384r1-sha384-p1363` | `signature-length` (other than 96), `rest` |
| `acvp/ml-dsa-sigver` | `outside-pure-mode` (internal, or preHash: refused), `context-not-empty` (refused), `rest` (pure, empty context: keeps `testPassed`) |

The mode of an ACVP case is read from its test group in `prompt.json`
(`signatureInterface`, `preHash`; a group of another parameter set, or whose
`externalMu` is not false, is refused: the extract holds none), `testPassed` is joined from
`expectedResults.json` by `tcId`. Every case with a context is run with the
empty one: OpenSSL's default.

## What the member does

`task conformance:corpora` (`crypto/corpora.rs`, a phase of `crypto.rs`
started by `equipage-conformance corpora`) runs, in this order:

1. **The inventory**, both ways, each identity once (a second entry of a
   source or of a file, or a count of entries other than the pin's, is a
   finding): the files under `corpora/` against the
   pinned identities of the member (repository, commit, upstream path,
   length and SHA-384 of each file), the source records and the mapping.
   A file the pins do not name, a pinned file missing, a source of the
   mapping missing or unknown: a finding.
2. **The digests**, from `openssl dgst` over the very bytes the member then
   parses, against the pin and the source record. The index is not read: a
   changed file whose index line was written again is red.
3. **The controls of its own.** One test key per algorithm, with the
   controls `conformance:crypto` judges, then the `dgst` form controlled
   with the same keys: a positive control (the exact success) and the
   control with a byte flipped (the exact failure). A form without them
   judges no case.
4. **The mapping**: schema, the class sequence, the pinned counts.
5. **The cases.** Keys are physical: a raw key met in several groups or
   files is one key. Per key, its own valid case (a case the corpus
   declares valid in this format's mode, the first by file and `tcId`) is
   verified before any other case under it, wherever it lies, through the
   same conversion and key file; it must give the exact success, or no case
   of that key is declared. A key with none is judged under the controls of
   its algorithm and form, and the mapping pins how many keys, and cases
   under them, there are (107 keys with a case of their own, 58 without,
   holding 60 judged cases). A case expected accepted needs the exact
   success, a case expected refused an exact failure of its form. A
   disagreement is a finding with its `tcId`; an outcome that is neither is
   exit 2. An outcome is exact down to its bytes: a carriage return in
   standard error, or a missing final newline, is no measured outcome.

Exit codes as `conformance:crypto`: 0 clean, 1 findings on standard output,
2 an outcome that could not be judged.

## Command forms

A case with a message is verified by `pkeyutl -verify -rawin` (ES384 with
`-digest sha384`, the signature R then S rebuilt as DER by `asn1parse
-genconf`); a case with an empty message by `dgst -verify` (ES384 with
`-sha384`), which `pkeyutl -rawin` cannot read. Each form has its own
classifier. A failed ES384 verification through `pkeyutl` has three shapes
(the generic failure, an R or S outside the range of the order, a point at
infinity), no other.

## Refreshing a pin

A new upstream commit is a new pin: fetch the files into `.repos/` (never
execute them), compare their SHA-384, copy the Wycheproof files unchanged and
extract the ACVP ones (`python3 -I scripts/extract_acvp.py <prompt.json>
<expectedResults.json> <new directory>`, its pins first), update the pins
in `crypto/corpora.rs`, the source records and the mapping counts, run
`task conformance:index`. A count that moves is a decision to read, never to
fix by editing the mapping alone.

### The outcomes #55 measured

Exit status, standard output and standard error, `<tid>` the thread prefix:

| Case | Exit | Standard output | Standard error |
|---|---|---|---|
| ES384 fails: R or S equal to 0, or R equal to the order | 1 | `Signature Verification Failure` | one line: `<tid>:error:0800009C:elliptic curve routines:ossl_ecdsa_simple_verify_sig:bad signature:crypto/ec/ecdsa_ossl.c:488:` |
| ES384 fails: a signature whose point is the point at infinity | 1 | `Signature Verification Failure` | two lines: `<tid>:error:0800006A:elliptic curve routines:EC_POINT_get_affine_coordinates:point at infinity:crypto/ec/ec_lib.c:916:`, then `<tid>:error:08080010:elliptic curve routines:ossl_ecdsa_simple_verify_sig:EC lib:crypto/ec/ecdsa_ossl.c:534:` |
| `dgst -verify` verifies, either algorithm (ES384 with `-sha384`), an empty message included | 0 | `Verified OK` | empty |
| `dgst -verify` fails, ML-DSA-87 | 1 | `Verification failure` | two lines: the `030000EA … EVP_DigestVerify … ML-DSA-87 digest_verify:` line, then `<tid>:error:0300008B:digital envelope routines:evp_md_init_internal:no digest set:crypto/evp/digest.c:189:` |
| `dgst -sha384 -verify` fails, ES384 | 1 | `Verification failure` | one line: the `030000EA … EVP_DigestVerifyFinal … ECDSA digest_verify_final:` line |
| `dgst -verify`, key or signature or message file missing or unreadable | 1 | empty | the tool's own lines, never `030000EA` |
| `pkeyutl -verify` under a key of 2 591 or 2 593 bytes (a well-formed `SubjectPublicKeyInfo` around it) | 1 | empty | three lines: `Could not find private key of public key from <file>`, `<tid>:error:1608010C:STORE routines:ossl_store_handle_load_result:unsupported:crypto/store/store_result.c:160:provider=default`, `pkeyutl: Error loading key` |
| `pkeyutl -verify -rawin` over an empty message | 1 | empty | `pkeyutl: Could not allocate 0 bytes for oneshot sign/verify buffer`: a tool error, which is why the empty message goes to `dgst -verify` (#55) |
