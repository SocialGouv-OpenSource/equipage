# OpenSSL 3.5 — the measured command lines of the conformance tools

What the OpenSSL command line does with the two halves of a signer
([record 0002](../../adr/0002-trust-chain-and-signed-envelope.md#1-the-envelope-format-version-1),
rules 1.9 and 1.10), measured for
[record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md#4-external-tools-exact-outcomes-and-positive-controls),
section 4. Measured on 2026-12-23 on a Linux machine, in the sandbox.

## Reproduce it

`devbox run -- task -x envelope:measure` runs
[the script](../../../scripts/measure-envelope.sh) in the sandbox of
`sandbox:run` ([the sandbox](testing.md#mutation-tools-and-fuzzing-run-in-a-sandbox)).
It generates one ML-DSA-87 and one P-384 key in a fresh directory of the
scratch at each run, with an empty `OPENSSL_CONF` (0007 rule 4.6), and
prints every command with its exit status and output; scratch paths read
`<scratch>` and `<fresh>`, the thread prefix of an error `<tid>`. Each step
states the status it expects, and each oracle step its class (below). The
outcomes of the oracle steps are compared byte for byte with
[the committed outcomes](../../../conformance/gen/openssl-outcomes.txt).
The task exits 1 on a mismatch, 2 when the committed file is missing or
`openssl version` is not 3.5. `WRITE=1` leaves a fresh outcomes file in the
scratch, prints its path and exits 2: a write run compares nothing. Nothing
is written outside the scratch, and no key leaves it.

devbox pins `openssl` 3.5.9 (`OpenSSL 3.5.9 29 Sep 2026`) and `python`
3.15.2 with its plugin disabled, so that no `.venv` lands in the tree;
`python3 -I` runs isolated inside the sandbox.

## Keys and sizes

| Command | Gives | Bytes |
|---|---|---|
| `openssl genpkey -algorithm ML-DSA-87 -provparam ml-dsa.output_formats=seed-only -outform DER -out k` | PKCS#8, the seed alone (`[0]` 32 bytes) | 54 |
| `openssl pkey -inform DER -in k -outform DER` | Default PKCS#8: seed and expanded key | 4 962 |
| the same with `-provparam ml-dsa.output_formats=priv-only` | PKCS#8, expanded key alone | 4 924 |
| `openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -pkeyopt ec_param_enc:named_curve -outform DER` | SEC 1 `ECPrivateKey`, **not** PKCS#8 | 167 |
| `openssl pkcs8 -topk8 -nocrypt -inform DER -in k -outform DER` | PKCS#8 of the P-384 key, public point inside | 185 |
| `openssl pkey -inform DER -in k -pubout -outform DER` | `SubjectPublicKeyInfo`: ML-DSA-87, P-384 | 2 614, 120 |
| its last 2 592, or 97, bytes | The raw key of 0002 rule 2.1; the P-384 point starts with `0x04` | **2 592**, **97** |
| the same with `-ec_conv_form compressed` | P-384 `SubjectPublicKeyInfo`, compressed point | 72 |
| `openssl pkeyutl -sign -rawin -inkey k -keyform DER -in input -out sig` | ML-DSA-87 signature, empty context | **4 627** |
| `openssl pkeyutl -sign -rawin -digest sha384 -inkey k -keyform DER -in input -out sig` | ES384 signature as a DER `Ecdsa-Sig-Value` | 102 or 103 measured: it varies with the leading zeros of R and S |
| R and S from `openssl asn1parse -inform DER -in sig`, each left-padded to 48 | The ES384 signature of rule 1.10 | **96** |

The encodings convert both ways through `asn1parse`, each checked byte-equal
with what OpenSSL wrote:

- raw key to `SubjectPublicKeyInfo`: `openssl asn1parse -genconf spki.cnf -noout -out spki.der`
  with `asn1=SEQUENCE:spki`, `[spki]` `alg=SEQUENCE:alg` and
  `key=FORMAT:HEX,BITSTRING:<hex>`, `[alg]` `oid=OID:2.16.840.1.101.3.4.3.19`
  for ML-DSA-87, or `oid=OID:id-ecPublicKey` then `curve=OID:secp384r1`;
- R ‖ S to DER: `asn1=SEQUENCE:sig`, `[sig]` `r=INTEGER:0x<R>`,
  `s=INTEGER:0x<S>`, through the same command.

`asn1parse` prints an INTEGER without its leading zeros: the padding to 48
bytes is the converter's, and a value longer than 48 bytes is refused.

## The two signing inputs of one signer

Two protected headers, `{"alg":"ML-DSA-87","kid":…,"typ":"equipage-profile-v1+json"}`
and the same with `"alg":"ES384"`, each `kid` derived by rule 2.3 with
`openssl dgst -sha384 -binary` over `alg ‖ 0x00 ‖ raw key` (64 characters
once in base64url). The inputs `BASE64URL(protected) . BASE64URL(payload)`
(239 and 234 bytes) differ and share the payload segment. Each verifies
under its own half, the ML-DSA-87 key read from the fresh import, the
P-384 key and the signature rebuilt from their raw forms.

## Outcomes

[The committed outcomes](../../../conformance/gen/openssl-outcomes.txt)
are the authority (0007 section 4, rule 2): the exact status, standard
output and standard error of every success of a command used, every
verification, every failed verification and every tool error, normalised.
The table below is a summary. The error lines hold source line numbers, so
the file is bound to the 3.5.9 patch release: a new pin means measuring
again and committing the new file. The one case whose error lines depend on
its bytes, a key file of 2 592 raw bytes, uses fixed bytes, so that every
line of the file is the same at each run.

Every outcome that is not a success exits **1**: the status alone never
tells a failed verification from a tool error. The output does. The script
also asserts each step's class: a success has exactly the success line and
an empty error; a failure exactly the failure line and one error line with
`030000EA` and the algorithm's `digest_verify` name; a tool error an empty
output and an error without `030000EA`.

| Case | Exit | Standard output | Standard error |
|---|---|---|---|
| Verifies, either algorithm | 0 | `Signature Verified Successfully` | empty |
| ML-DSA-87 fails: input byte, signature byte, or another context | 1 | `Signature Verification Failure` | one line: `<tid>:error:030000EA:digital envelope routines:EVP_DigestVerify:provider signature failure:crypto/evp/m_sigver.c:781:ML-DSA-87 digest_verify:` |
| ES384 fails: input byte, byte of R in a rebuilt DER | 1 | `Signature Verification Failure` | one line: `<tid>:error:030000EA:digital envelope routines:EVP_DigestVerifyFinal:provider signature failure:crypto/evp/m_sigver.c:703:ECDSA digest_verify_final:` |
| ML-DSA-87 signature one byte short | 1 | the failure line | **the ML-DSA-87 failure line itself** |
| R ‖ S, or an ML-DSA-87 signature, handed to a P-384 key | 1 | the failure line | empty |
| ES384 fails by range or at infinity; `dgst -verify`; a key of 2 591 or 2 593 bytes; an empty message | | | measured by #55, in [corpora.md](corpora.md#command-forms) and `openssl-outcomes.txt` |
| Key file missing | 1 | empty | `Could not open file or uri for loading private key of public key from <file>: No such file or directory`, `pkeyutl: Error loading key` |
| Key file not DER, or 2 592 raw bytes | 1 | empty | `Could not find private key of public key from <file>`, decoder and store lines whose number and order depend on the bytes, `pkeyutl: Error loading key` |
| Signature file missing | 1 | empty | `Can't open signature file <file>` and two `BIO` lines |
| Unknown option | 1 | empty | `pkeyutl: Unknown option: -no-such-option`, `pkeyutl: Use -help for summary.` |
| Unknown `-pkeyopt` name | 1 | empty | `pkeyutl: Can't set parameter "no-such-name:1":` and a `command not supported` line |
| ML-DSA-87 with `-digest` | 1 | empty | `pkeyutl: -digest (prehash) is not supported with ML-DSA-87` |

A failed verification is therefore exactly: exit 1, the failure line on
standard output, and on standard error one line with code `030000EA` and the
algorithm's `digest_verify` name. Anything else is a tool error. Two
outcomes are **not** told apart by OpenSSL: an ML-DSA-87 signature of
another length prints exactly the failure; and an ES384 signature that is
not DER prints the failure line, with an empty standard error. The second
is told by that empty error; the first only by its length.

`openssl dgst -sha384 -r a b c` prints one `<hex> *<name>` line per file. A
missing file exits 1 **and still prints the lines of the others**, with
`<name>: No such file or directory` on standard error.

## Deterministic signing and the context

- ML-DSA-87 with `-pkeyopt deterministic:1`: two signatures are equal, and
  equal again from the key imported in the fresh scratch; without it two
  signatures differ. Both verify without the option.
- ES384 with `-pkeyopt nonce-type:1` (RFC 6979): the same three facts. No
  RFC 6979 test vector was checked: equality is measured, conformance to the
  RFC is not.
- `-pkeyopt context-string:equipage` signs 4 627 bytes that fail under the
  default empty context, with the failure outcome above, and verify only with
  the same option; a signature with the empty context fails under the
  option. The default verification is the empty context of rule 1.10.

## Wall time

Five calls each, process start included; the median of each of three runs
of the script, on one developer machine under varying load:

| Call | Medians, ms |
|---|---|
| One `dgst` over four files | 3.1, 4.6, 25.2 |
| One ML-DSA-87 verification | 4.2, 6.4, 12.7 |
| One ES384 verification | 5.7, 8.1, 16.9 |

The load moves a call more than the algorithm does: a budget counts calls,
not milliseconds. The CI runner is not re-proven.

## Open points

| Point | Answer, or gate |
|---|---|
| The pin | Obtained: 3.5.9 and Python 3.15.2 from devbox; `openssl version` prints 3.5.9 in the sandbox. |
| The sandbox | Obtained: every command runs in the sandbox of `sandbox:run`, the scratch its only writable directory. |
| A private form that imports again | PKCS#8 DER, seed only for ML-DSA-87 (54 bytes), named curve for P-384 (185 bytes): each imports in a fresh scratch under the empty configuration, gives the same public key and signs a control the original key verifies. The expanded-key form and the SEC 1 form import too. |
| A private form that does not import | `-provparam ml-dsa.input_formats=priv-only` refuses the seed-only key (exit 1, `Could not find private key of key from <file>`): a configuration can drop a form, one more reason for the empty one of 0007 rule 4.6. |
| Two outcomes that cannot be told apart | An ML-DSA-87 signature of another length. Answered by 0007 rule 4.3: its length is checked before OpenSSL sees it (`not-judged`), never handed over. A non-DER ES384 signature is told by its empty error, and the tool builds every DER itself. |
| Exact text across patch releases | The error lines hold source lines (`m_sigver.c:781`), which a later 3.5.x may move: the committed file is bound to 3.5.9, and the measure goes red on another patch. The oracle of #53 compares the failure line whole with the thread prefix and the source line number masked, and a unit test holds it to this file. |
| The container of a committed key | #53: each private half is a DER file of its own, the public key is base64url in the manifest, in both encodings ([test-keys.md](test-keys.md)). |
| Deterministic signing | Yes for both algorithms, with the two options above. |
