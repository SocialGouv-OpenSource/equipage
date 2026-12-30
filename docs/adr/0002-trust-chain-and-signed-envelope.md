# 0002 — Trust chain, signed envelope, freshness and exit from the pilot

Status: Accepted by the owner on 2026-12-23, as written: what this record marks as proposed is accepted with it. Amended on 2026-12-23: rule 9.3, by decision record 0007; rules 4.1, 5.7, 6.3 and 9.3, the row `identity_mismatch` of section 11, the Verification row "Identity" and one open question, by the owner's answers on #42; rules 9.1 and 9.4 and the Verification row "Independent vectors", by the owner's answers E1 and E2 on the report of step 1 of #55, recorded in decision record 0007. Amended on 2026-12-24: rules 1.10, 3.7 and 7.5 and section 11, by the owner's answers B1 and B2 on #78, recorded in decision record 0007; rules 2.1 and 3.2, by the owner's answers R6 and R3 on #85, recorded in decision record 0007. Amended on 2026-12-25: section 4, by the owner's answer O2 on #50, recorded in decision record 0007. Amended on 2026-12-26: rule 4.1, by the owner's answer on the identity input on #50, recorded in decision record 0007. Amended on 2026-12-26: rule 4.5, rule 5.7, the open item on the bound of the applied record's transport and the Verification row "Applied record", by the owner's answers on the plan of #51, recorded in decision record 0007. Amended on 2026-12-26: rule 5.7, section 11 and the Verification row "Applied record", by the owner's answer on the plan of #52, recorded in decision record 0007. Amended on 2026-12-27: rule 5.7 and the Verification row "Applied record", by the owner's answers on #136, recorded in decision record 0007. Amended on 2026-12-27: rules 6.2 and 7.5, by the owner's answers on the plan review of #59 and on the plan of #142, recorded in decision record 0007. Amended on 2026-12-29: rules 9.1 and 9.4 and the Verification row "Independent vectors", by the owner's answer on #152, recorded in decision record 0007. Amended on 2026-12-29: rules 5.8 and 6.3, by the owner's answers on the second plan review of #59, recorded in decision record 0007. Amended on 2026-12-29: rule 5.7, by the owner's answers on the plan of #61, recorded in decision record 0007. Answered on 2026-12-30: the plan of #56, by the owner on #56, which amends rules 2.4, 3.7 and 7.5, recorded in decision record 0007. Amended on 2026-12-30: rule 6.5, by the owner's acceptance of decision record 0009 on #164. Amended on 2026-12-30: section 4, the row "No identity", by the owner's answers on #173, recorded in decision record 0007.

This record is what an implementer of the verifier works from. It fixes the
single envelope of every signed document, the hybrid signature rule, the
chain from the pinned root to a profile, identity binding, freshness and
validity, what a refusal does, and how the pilot ends. MUST and MUST NOT are
written in capitals only, and only for what an implementation is held to.

It restates none of its neighbours: what Equipage is made of is
[decision record 0001](0001-shape-and-scope.md); the profile's content and
the resolved view are
[decision record 0003](0003-organisation-profile-and-resolved-view.md); each
tool's key is [decision record 0004](0004-one-key-per-tool.md); the
adversaries are [decision record 0005](0005-threat-model.md); where a
verified bundle is kept is
[decision record 0006](0006-shared-state-protocol.md).

Notation. `‖` joins octet strings. BASE64URL is base64 with the URL-safe
alphabet and no padding. A digest is SHA-384, written as 96 lowercase
hexadecimal digits. A time is a string of exactly 20 characters,
`YYYY-MM-DDThh:mm:ssZ`: UTC, no fraction, no offset, no second 60, and a
date that exists: month 01 to 12, a day of that month in that year, hour 00
to 23, minute and second 00 to 59. An integer is written in decimal digits,
from 1 to 2^53 − 1, without leading zero, fraction or exponent; decision
record 0003 (rule 10) states the same range, and there is no second one.

## Context

A profile gives a tool the address that receives a bearer key and content.
Whoever can make a tool accept a profile chooses who reads them. Five
constraints, each fixed elsewhere, shape the answer:

| Constraint | Fixed by | What it forces here |
| --- | --- | --- |
| The binary opens no socket; there is no daemon and no central service | Decision record 0001 | No online status check. Freshness and revocation travel in signed files, or not at all |
| Verification has one implementation, called in process by Alpaga and started as a binary by Sepia | Decision record 0001 | The format is exact enough that vectors decide, not prose, and nothing in it depends on the host |
| A caller selects neither the root, nor the clock, nor a threshold | Decision record 0005, rule 5 | Root, required algorithms and thresholds are constants or data of a parent document |
| Every cryptography choice goes through the [pq-crypto skill](../../.agents/skills/pq-crypto/SKILL.md) | The repository's agent rules | Rung L1: ML-DSA-87, "Composite with P-384, with fresh keys, when a classical hedge is wanted", SHA-384. No EdDSA, no curve other than P-384 |
| The repository is public | The public-repository rule | A compiled constant cannot name an organisation; every fixture is synthetic |

Why a hedge at all: ML-DSA verifiers are young. The notes of Wycheproof's
ML-DSA-87 verification vectors name defect classes a verifier can carry, among
them `InvalidHintsEncoding` and `MissingReduction` ("wrongly accepts/rejects
this vector"). A second, independent scheme turns such a defect from a
forgery into nothing.

**What the owner has decided** (plan approved on 2026-12-22), which this
record writes down and does not reopen:

| Subject | Decision |
| --- | --- |
| Envelope | One for every signed document: JWS General over the exact bytes, no canonicalisation; protected header `alg`, `kid`, `typ` |
| Signature | Hybrid ML-DSA-87 and ECDSA P-384, both required: a constant of format version 1 |
| Chain | Root pinned in each application, 2 of 3; one delegation per organisation, with exact hosts, never a DNS suffix; profile signed by the organisation |
| Identity | `bind(identity, delegation)` mandatory where a host has an identity; a declared, unverified choice elsewhere |
| Freshness | A short-lived signed snapshot; a root floor compiled into each release; versions compared as the pair (delegation, profile); a normative table of state by operation |
| Root | A pilot root for the first slice; a production ceremony before any wider distribution |
| Exit | State kept per root; no cross-signing; the production root arrives with a release of each artefact; a tool left on the pilot root stops when its snapshot expires |
| Library, vectors | `aws-lc-rs` 1.20 or later, stable API; vectors from a tool independent of Equipage's signer |

**What this record adds** so that those decisions can be implemented, each
open to amendment at acceptance: the strings (`typ`, schemas), the signer
table and the derivation of a `kid`, the content and the authority of the
snapshot, the content of the compiled floor, the members of the trust state
and of the applied record, the two verdicts and the cells of their table,
the bounds of rule 1.11, the revocation import of rule 5.8, and the pilot's
durations. Rule 5.8 and every duration are marked as proposals.

Read in the hosts on 2026-12-22. Alpaga: its default branch, 57 commits
after tag `v0.4.15`. Sepia: its default branch, 14 commits after tag
`v0.1.0-preview.2`; the file cited does not differ from that tag.

| Fact | Where |
| --- | --- |
| Alpaga locks `aws-lc-rs` 1.20.0, and `ring` 0.17.14 beside it | `src-tauri/Cargo.lock` of Alpaga |
| The dependency graph of every target Alpaga's workflows build holds `aws-lc-rs` 1.20.0, with the features `aws-lc-sys` and `prebuilt-nasm` and no other; `ring` is in the graph of the desktop app alone | [The probe](#probe-of-the-dependency-graph-of-alpaga) |
| Alpaga's engine holds the signed-in account's Matrix user identifier and reads its server name; the homeserver address is stored with the session | `src-tauri/src/matrix.rs` (`user_id()`, `server_name()`), `src-tauri/src/storage.rs` (`StoredSession`) of Alpaga |
| Alpaga's e-mail address for an account is a guess: one local part yields several candidate addresses | `email_candidates` in `src-tauri/src/matrix.rs` of Alpaga |
| A Sepia profile holds an identifier, a name, a provider, a model, a thinking level and a classifier: nothing names a person or an organisation | `extensions/shared/profiles.ts` of Sepia (`Profile`) |

### Sources

Read on 2026-12-22.

| Fact | Source |
| --- | --- |
| ML-DSA for JOSE and COSE: Standards Track, May 2026; `alg` values `ML-DSA-44`, `ML-DSA-65`, `ML-DSA-87` (COSE -48, -49, -50); key type `AKP` with `pub` and a required `alg`; "The ctx parameter MUST be the empty string"; the private key is a 32-byte seed; HashML-DSA is not specified; sizes for ML-DSA-87: public key 2 592, signature 4 627 | [RFC 9964](https://www.rfc-editor.org/rfc/rfc9964.html), sections 3, 4, 5 (Table 1), 7.2, 8.1 |
| The JWS Signing Input is "ASCII(BASE64URL(UTF8(JWS Protected Header)) \|\| '.' \|\| BASE64URL(JWS Payload))"; the General JSON Serialization has `payload` and `signatures`, each entry `protected`, `header`, `signature`; unknown members "MUST be ignored" by a general implementation; with several signatures, which must validate "is an application decision"; `crit` "MUST be integrity protected"; the structure of `kid` "is unspecified"; `typ` "is ignored by JWS implementations"; base64url omits padding; duplicate names and trailing characters | [RFC 7515](https://www.rfc-editor.org/rfc/rfc7515.html), sections 2, 4, 4.1.2 to 4.1.11, 5.1, 5.2, 7.2.1, 10.12 |
| `ES384` is "ECDSA using P-384 and SHA-384"; the signature is R then S as big-endian octets, never shortened; "resulting in a 96-octet sequence" | [RFC 7518](https://www.rfc-editor.org/rfc/rfc7518.html), sections 3.1 and 3.4 |
| "The uncompressed form is indicated by 0x04 and the compressed form is indicated by either 0x02 or 0x03" | [RFC 5480](https://www.rfc-editor.org/rfc/rfc5480.html), section 2.2 |
| A verifier uses only the algorithms the caller permits; explicit typing through `typ` | [RFC 8725](https://www.rfc-editor.org/rfc/rfc8725.html) (BCP 225), sections 3.1 and 3.11 |
| The composite draft for JOSE is revision 07, dated 2026-11-23, a working-group document of JOSE, "I-D Exists", not an RFC; it names `ML-DSA-87-ES384`; its history records no early allocation | [draft-ietf-jose-pq-composite-sigs](https://datatracker.ietf.org/doc/draft-ietf-jose-pq-composite-sigs/) and its history page |
| Composite ML-DSA exists for X.509 only: Standards Track, November 2026; "Component keys of a composite MUST NOT be used in any other type of key or as a standalone key" | [RFC 10073](https://www.rfc-editor.org/rfc/rfc10073.html), section 5.3 |
| ML-DSA.Sign is Algorithm 2 and ML-DSA.Verify Algorithm 3; the context is "a byte string of 255 or fewer bytes", empty by default; signing is hedged by default, with a deterministic variant; `pkEncode` is Algorithm 22; Table 2 gives 2 592 and 4 627 bytes for ML-DSA-87 | [FIPS 204](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.204.pdf), published 2024-08-13, sections 3.4, 5.2 and 5.3, Table 2 |
| `signature::ML_DSA_87` is a stable constant of type `PqdsaVerificationAlgorithm`; "pure" mode with an empty context; a context needs the `unstable` feature; the public key is accepted "either as the raw public key bytes or as a DER-encoded X.509 `SubjectPublicKeyInfo`"; `ECDSA_P384_SHA384_FIXED` verifies the fixed-length R ‖ S form, 96 bytes, with the key as an uncompressed point; `UnparsedPublicKey::new(algorithm, bytes)` and `verify(message, signature)` | [aws-lc-rs 1.20.0, `signature`](https://docs.rs/aws-lc-rs/1.20.0/aws_lc_rs/signature/index.html) and [`UnparsedPublicKey`](https://docs.rs/aws-lc-rs/1.20.0/aws_lc_rs/signature/struct.UnparsedPublicKey.html) |
| The stable ML-DSA constants appear in version 1.18.0 and are absent from 1.17.0; the former `unstable` aliases are marked deprecated since 1.18.0. The owner's floor is 1.20, the version Alpaga locks | [aws-lc-rs 1.18.0](https://docs.rs/aws-lc-rs/1.18.0/aws_lc_rs/signature/index.html), [1.17.0](https://docs.rs/aws-lc-rs/1.17.0/aws_lc_rs/signature/index.html), source of `unstable/signature.rs` |
| OpenSSL added ML-DSA-44, -65 and -87 in 3.5; the context string is empty by default; the default message encoding is pure ML-DSA; HashML-DSA is not supported | OpenSSL 3.5 manual, `EVP_SIGNATURE-ML-DSA` |
| The two Wycheproof files and the ACVP directory exist under these names; the ML-DSA-87 file holds 241 tests and the notes quoted in the context; the ECDSA file is for "IEEE P1363 encoded ECDSA signatures" | [C2SP/wycheproof](https://github.com/C2SP/wycheproof), `testvectors_v1`; [usnistgov/ACVP-Server](https://github.com/usnistgov/ACVP-Server), `gen-val/json-files` |
| A timestamp role signs a short-lived statement "to limit the amount of time a client can be kept unaware of interference"; a client must not replace metadata with a lower version | The Update Framework specification 1.0.37, sections 2.1.4, 4.3, 4.6 and 5.4: prior art for the snapshot, not a format followed |
| "The domain of a user ID is the server name of the homeserver which allocated the account"; a server name is a host name with an optional port | Matrix specification v1.20, appendices, "Identifier Grammar" |
| A minisign public key starts with its algorithm: `Ed` for Ed25519, `SL` for SLH-DSA | minisign documentation, "Public key format" |
| Rung L1 and its hedge, the flagged classes, "No public CA issues ML-DSA certificates", SLH-DSA outside CNSA 2.0 and its signature sizes, vetted implementations | [pq-crypto skill](../../.agents/skills/pq-crypto/SKILL.md), state of 2026-12-15 |

**Not verified.**

- No code was built for this record, and the only commands run are those of
  [the probe](#probe-of-the-dependency-graph-of-alpaga): the sizes of rule
  3.8 are arithmetic, and no envelope was signed or verified.
- Which form of an ES384 signature and of each public key the OpenSSL 3.5
  command line takes, hence the conversions the cross-check needs.
- Whether `aws-lc-rs` also accepts a P-384 key wrapped as a
  `SubjectPublicKeyInfo`: its page is silent. Rule 2.1 does not depend on
  the answer.
- That `aws-lc-rs` builds for each of Alpaga's targets:
  [the probe](#probe-of-the-dependency-graph-of-alpaga) resolves the graph
  cargo would build for a target and compiles nothing. A target Alpaga's
  workflows do not name (a 32-bit phone, Windows or Linux on arm64) was not
  resolved.
- That the two features Alpaga's graph enables on `aws-lc-rs` are enough for
  the verifier: in the source of 1.20.0, `ML_DSA_87`,
  `ECDSA_P384_SHA384_FIXED`, `UnparsedPublicKey` and its `verify` carry no
  feature condition; nothing was compiled without the default features.
- Alpaga's graph with the core in it: the version and the features of
  `aws-lc-rs` that cargo resolves then.
- Whether an early allocation of code points for the composite draft was
  asked outside the history page read.
- The FIPS 140-3 scope of the library as built by a host: nothing here
  claims a validated module.
- The state of the in-flight work of each host: only their main branches
  were read.

### Probe of the dependency graph of Alpaga

Run on 2026-12-22 with cargo 1.99.0, against the state of Alpaga read above:
commit `a79de7e52475` of its default branch. For each target, and for each
of the packages `aws-lc-rs`, `aws-lc-sys`, `ring` and `rustls`:

```sh
cargo tree --manifest-path <manifest> --locked --target <target> \
  -e normal -i <package> --prefix none -f '{p} [{f}]' --depth 0
```

`<manifest>` is `src-tauri/Cargo.toml` for the app and `tui/Cargo.toml` for
the terminal client. `--locked` reads the lock file as it is and fails
rather than change it. `-e normal` follows normal dependency edges only,
leaving build and development dependencies out; `-e no-dev` gave the same
lines. Normal edges also reach what a procedural macro uses on the build
machine: without `--depth 0`, no dependent of any of the four packages is
one, on any target. `-i` prints the package with its features when the
graph resolved for that target holds it, and "nothing to print" when it
does not. `CARGO_HOME` pointed at a directory that started empty, so
nothing came from a cache. Every command exited 0.

| Artefact | Targets | `aws-lc-rs` 1.20.0 and `aws-lc-sys` 0.48.0 | `ring` 0.17.14 | Features of `rustls` 0.23.49 |
| --- | --- | --- | --- | --- |
| The app, desktop | `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-pc-windows-msvc` | In the graph | In the graph | `aws-lc-rs`, `aws_lc_rs`, `ring`, `std`, `tls12` |
| The app, mobile | `aarch64-linux-android`, `aarch64-apple-ios`, `aarch64-apple-ios-sim` | In the graph | Absent | `aws-lc-rs`, `aws_lc_rs`, `std`, `tls12` |
| The terminal client | `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin` | In the graph | Absent | `aws-lc-rs`, `aws_lc_rs`, `std`, `tls12` |

- The targets are those Alpaga's workflows name. Its Linux and Windows jobs
  of the desktop app name none and build for the machine they run on, taken
  here as `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`.
- On every target `aws-lc-rs` has two features, `aws-lc-sys` and
  `prebuilt-nasm`: neither `fips` nor `unstable`. Without `--depth 0`, the
  same command prints who depends on it: `rustls` and `rustls-webpki`, and
  no other package.
- `ring` has one way in. With `-e normal,features -i rustls` and neither
  `--depth` nor `-f`, on each of the four desktop targets, the `ring`
  feature of `rustls` has a single dependent, `tauri-plugin-updater` 2.14.1,
  which Alpaga's manifest declares for the desktop systems only.
- What follows for this record: Alpaga already resolves the library of the
  verifier on each of those targets, at the version this record takes as
  its floor. What its graph becomes with the core in it is not verified
  before the core is integrated.
- On the desktop the graph holds two libraries that `rustls` can take as
  its provider, `aws-lc-rs` and `ring`; which of them Alpaga's TLS client
  installs there is not read
  ([decision record 0005](0005-threat-model.md), "Not verified").
- The probe asked about these four packages only. The graph also holds the
  cryptography crates of Alpaga's Matrix stack, `vodozemac` among them,
  which the verifier does not use.

## Options considered

### The envelope

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| **A. JWS General JSON Serialization over the exact payload bytes (chosen)** | A standard signing input; several signatures over one payload; both algorithms registered for JOSE; a third-party tool checks one half from three strings | Base64 twice (keys in a payload, the payload in the envelope); JWS leaves the multi-signature policy to the application, so this record must write it | OpenSSL verifies one half of a delegation knowing nothing of Equipage |
| B. A canonical JSON form, signed | The signed object reads as JSON | Two serialisers must agree for ever | A number or an escape canonicalised differently by a TypeScript signer lint and the Rust core: a signature that verifies in one program only |
| C. A domain tag, then the payload bytes, with detached signatures | The smallest | A home-made container: nothing registered, every cross-check tool written by us | The independent vectors of section 9 would be produced by our own code |
| D. COSE | Compact; ML-DSA-87 is registered there too | Binary: a change to a profile cannot be reviewed in a diff | A reviewer approves a destination change he cannot read |
| E. minisign | One tool exists | One key and one signature per file, no threshold; its usual key type is Ed25519, a class the skill flags | A single stolen key signs for every organisation |

### The hybrid rule

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| **A. Two parallel signatures per signer, both required, fixed by the format version (chosen)** | Each half is a registered algorithm, verifiable today with a stable API; a forgery needs both to break | Our own pairing: each half alone is a valid JWS for a foreign verifier, hence dedicated keys and a dedicated `typ` | A verifier defect of the `MissingReduction` class accepts a crafted ML-DSA signature: without a P-384 forgery by the same signer, nothing is accepted |
| B. ML-DSA-87 alone (also rung L1) | Half the entries, the simplest counting | One young verifier between a forged file and every user | The same defect is a forged delegation |
| C. The P-384 half required "when the parent demands it" | Flexibility per organisation | The requirement becomes data: a stripping lever, two code paths, vectors with two meanings | An organisation issued without the demand is forgeable by the lattice defect alone |
| D. The composite algorithm `ML-DSA-87-ES384` | One key, one signature, halves that cannot be separated | An Internet-Draft, revision 07 of 2026-11-23: names and encodings can still change; no library API verified | Adopted before publication, a renamed identifier invalidates every signed document |
| E. SLH-DSA | Hash-based, conservative | Not approved by CNSA 2.0 (skill); signatures of 7.8 KB to 49.9 KB | A bundle of four documents no longer fits the transport bound |

Option D is the trigger to climb: once the draft is an RFC and a vetted
library exposes it in a stable API, it becomes a format version 2. It is
never accepted "as well" inside version 1.

### Who vouches for an organisation

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| **A. Pinned root, one delegation per organisation, profile signed by the organisation (chosen)** | A new organisation is a delegation, not a release; a stolen organisation key is bounded to the hosts its delegation lists | The root's custodians act for every organisation and every new host | A second organisation joins without any tool being rebuilt |
| B. Organisation keys pinned in each application | No root | Every onboarding and every key change is a release of every tool | A lost organisation key waits for three releases |
| C. Trust on first use | No ceremony | The first file wins, and the attacker may send it | A forged "organisation" file mailed before the real one |
| D. X.509 with name constraints | A known model | "No public CA issues ML-DSA certificates" (skill); a certificate parser in the core | A defect in parsing a certificate becomes a defect of the trust chain |

### The scope of a delegation

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| **A. Exact hosts, with standby hosts registered in advance (chosen)** | A stolen organisation key reaches only hosts the root approved one by one; an emergency move needs no ceremony when the target is a standby host | A move to an unlisted host needs the root | The gateway moves at short notice to its standby name: one profile, signed by the organisation |
| B. A DNS suffix | Any move under the suffix is free | Every name under the suffix is in scope, for ever | A forgotten sub-domain taken over by a third party, or an internal service that logs request bodies, receives keys and content under a valid signature |

### Freshness without a network

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| **A. A short-lived signed snapshot that carries a floor, renewed by a new import (chosen)** | A revoked pair stops at a date the snapshot bounds, with or without a new import (rules 6.7 and 6.8) | Somebody renews and delivers every period; a late renewal stops the tools; every bound is read on the device's clock (rule 6.6) | A gateway host retired by a profile **and** a raised floor stops receiving traffic within one snapshot lifetime, on every device whose clock is right |
| B. Long validity and version numbers only | Nothing to renew | A device with no state accepts any authentic bundle for months; a revocation reaches only who imports the next bundle | An authentic bundle from before a host was retired, mailed to a new install, is accepted |
| C. An online status check | Immediate | A service, and egress from a binary that has none (0001) | The binary cannot ask: the check would move into each host, once per host |
| D. Warn at expiry and continue | No interruption | A freeze has no end | A workstation that never imports again sends to a retired host for ever, with a banner |

### Who signs the snapshot

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| **A. A `snapshot` role named in the root document (chosen)** | An organisation key cannot renew itself; the root's custodians are not needed every period | A third set of keys to hold | A stolen organisation key is cut off by a floor it cannot sign |
| B. The root's signers, at the root's threshold | No new key | A 2-of-3 ceremony every period; root keys in routine use | The root keys leave their custody twelve times a year |
| C. The organisation's signers | No authority above the organisation | A stolen organisation key signs fresh snapshots for its own forgeries | Revoking that key changes nothing for a device that sees only the thief's bundles |

### Leaving the pilot

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| **A. A new root, delivered by a release of each artefact; state per root; no cross-signing (chosen)** | Pilot keys, which are not ceremony-grade, can never speak for production | Every pilot user updates and imports again | Two pilot keys leak after the ceremony: no production install is concerned |
| B. The pilot root signs the production root | No new import | Production inherits the pilot's custody: whoever holds two pilot keys mints a "production" root | The same leak forges for everyone |
| C. The pilot root becomes the production root | Nothing to do | Keys made without a ceremony for good | Every later organisation rests on keys kept as files since the first day of the pilot |

## Decision

### 1. The envelope, format version 1

1. Five kinds of document are signed, and each travels in the same envelope:

   | Kind | `typ` | `schema` of the payload | Signer table and threshold come from |
   | --- | --- | --- | --- |
   | Root | `equipage-root-v1+json` | `equipage.root/1` | Role `root` of the root pinned in the verifying artefact |
   | Delegation | `equipage-delegation-v1+json` | `equipage.delegation/1` | Role `root` of the pinned root |
   | Profile | `equipage-profile-v1+json` | `equipage.profile/1` (0003) | The delegation of the same bundle |
   | Snapshot | `equipage-snapshot-v1+json` | `equipage.snapshot/1` | Role `snapshot` of the pinned root |
   | Release manifest | `equipage-release-v1+json` | `equipage.release/1` | Role `release` of the pinned root |

   `v1` in a `typ` is the version of this record's format: envelope, hybrid
   rule, counting. A payload has its own schema and its own major.
2. An envelope is one JSON object with exactly two members: `payload`, a
   string, and `signatures`, an array of one or more objects. Each of those
   objects has exactly two members, both strings: `protected` and
   `signature`. This is the General JWS JSON Serialization, restricted: every
   envelope is a valid JWS, and most valid JWS are refused.
3. `payload`, `protected` and `signature` are BASE64URL. A padding character,
   white space, a line break, a character outside the alphabet, or a last
   character whose unused bits are not zero refuses the envelope.
4. The payload is the exact bytes of the document as it was written and
   reviewed. Nobody canonicalises: the verifier parses the very bytes whose
   signatures it verified, once, and never serialises them again.
5. A `header` member (the unprotected header) refuses the envelope, whatever
   it holds. Any other member this rule does not name refuses it too. RFC
   7515 tells a general implementation to ignore members it does not
   understand; this format is narrower on purpose.
6. `protected` decodes to one JSON object with exactly three members, all
   strings: `alg`, `kid`, `typ`. A fourth member refuses the envelope. The
   refusal names it when it is `crit`, `jwk`, `jku`, `x5c`, `x5u`, `x5t`,
   `x5t#S256` or `cty`, and says `other` for any other: a name outside that
   list is text chosen by whoever wrote the file (rule 7.5). A missing member
   refuses the envelope as well.
7. The verifier is called for one kind at one place of the chain. `typ` MUST
   equal the string of that kind, compared byte for byte: no media-type
   parsing, no case folding. After the signatures are verified, the payload's
   `schema` MUST be the one of that kind.
8. `alg` MUST be `ML-DSA-87` or `ES384`. The set is a constant of format
   version 1, never read from a document, a parent or a caller.
9. The signing input of one entry is

   ```text
   ASCII(protected) ‖ 0x2E ‖ ASCII(payload)
   ```

   with both strings exactly as they stand in the envelope. Each entry has
   its own protected header, so the two halves of a signer sign two inputs
   that differ by `alg` and `kid` and share the same `typ` and the same
   `payload` string.
10. Signature values:

    | `alg` | Verification | `signature` decodes to |
    | --- | --- | --- |
    | `ML-DSA-87` | ML-DSA.Verify of FIPS 204 (Algorithm 3), pure mode, with the **empty context**, over the signing input | Exactly 4 627 bytes |
    | `ES384` | ECDSA on P-384 with SHA-384, over the signing input | Exactly 96 bytes: R then S, each 48 bytes, big-endian, leading zeros kept |

    Another length refuses the envelope before any verification: a DER
    `Ecdsa-Sig-Value` is not an ES384 signature here.

    *Amended on 2026-12-24 by the owner's answer B1, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* A signature of another length is refused with
    `signature_invalid`.
11. Reading. A size is checked before the bytes it bounds are parsed, and a
    longer text is refused with `document_too_large`:

    | Bytes | Bound |
    | --- | --- |
    | The bundle of section 3, as received | 131 072 |
    | A profile payload, decoded | 32 768 (0003, rule 9) |
    | A delegation payload, decoded | 32 768 (proposed) |
    | A snapshot payload, decoded | 4 096 (proposed) |
    | The root payload | 65 536, checked by the build that compiles it (proposed) |
    | A release manifest payload | Fixed by the later record of rule 3.5 |

    An envelope and a protected header have no bound of their own: the
    bundle's covers them. The bundle bound is a rule of the core, hence the
    same through the in-process binding and through the binary; decision
    records 0003 and 0006 cite it and fix none.

    The bundle, each envelope, each protected header and each payload are
    then read under the rows of decision record 0003, rule 9, that concern a
    JSON text, with their codes, and under its rule 11: no byte-order mark,
    valid UTF-8, one JSON object, nothing but JSON white space after it, no
    two members of the same name at any depth, parsed once. The size row of
    that rule is the profile payload's alone. The payloads of the root, the
    delegation, the snapshot and the release manifest have closed schemas: an
    unknown member refuses the document. The profile's rules of evolution
    are 0003's. In every document that carries both, `issued_at` MUST be
    earlier than `expires_at` (`document_invalid`; `profile_invalid` for a
    profile). In a delegation and in a profile, `expires_at` minus
    `issued_at` MUST NOT exceed the maximum lifetime of its kind
    (`lifetime_exceeded`, naming the document). The two maxima are constants
    of format version 1, counted in seconds, a day being 86 400 of them;
    their values are proposals (rule 6.4). The verifier holds them, so a
    signer that skips its lint gains nothing.
12. A document's identity is the digest of its payload bytes. Nothing is keyed
    on the bytes of an envelope or of a signature: entries may be reordered
    and re-made without changing what was signed.

### 2. Signers, keys and counting

1. A **signer** is exactly one ML-DSA-87 key and one ECDSA P-384 key:

   ```json
   { "id": "root-a",
     "keys": { "ML-DSA-87": "<BASE64URL of 2 592 bytes>",
               "ES384": "<BASE64URL of 97 bytes>" } }
   ```

   | Member of `keys` | Bytes | Checked before the library sees them |
   | --- | --- | --- |
   | `ML-DSA-87` | The public key encoding of FIPS 204 (`pkEncode`, Algorithm 22) | Length 2 592 exactly |
   | `ES384` | The uncompressed point: `0x04` ‖ X ‖ Y, each coordinate 48 bytes | Length 97 exactly, first byte `0x04` |

   `keys` has these two members and no other. `id` follows the identifier
   grammar of decision record 0003, rule 15. The length checks are not
   redundant: the library also accepts an ML-DSA key wrapped as a
   `SubjectPublicKeyInfo`, and a key with two encodings would have two
   `kid`.

   *Amended on 2026-12-24 by the owner's answer R6, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The two BASE64URL strings of `keys` are as strict as
   rule 1.3: a padding character, white space, a line break, a character
   outside the alphabet, or a last character whose unused bits are not zero
   is refused: such a `keys` is not exactly as in this rule, and the table
   that holds it is refused with `signer_table_invalid`, its bound
   `keys-shape` (rule 2.2).
2. A **signer table** is `{ "threshold": <integer>, "signers": [ ... ] }`.
   One function checks every table when its document is parsed, for the root,
   for a delegation, and in the lint that runs where documents are signed:

   | Bound | Refused example |
   | --- | --- |
   | 1 ≤ `threshold` ≤ number of signers | `threshold` 0; `threshold` 3 with two signers |
   | Role `root`: exactly three signers and `threshold` 2, a constant of format version 1 like the algorithm set | A root of 2 of 2; a root of 3 of 3; a root of one signer; a root of 2 of 4 |
   | Signer `id` unique in the document | Two signers named alike |
   | Every `kid` of the document unique, all tables together | One key under two signers, or in two roles |
   | `keys` exactly as in rule 1 | No key; one algorithm twice; one algorithm missing |

3. A `kid` is derived, never stored:

   ```text
   kid = BASE64URL( SHA-384( ASCII(alg) ‖ 0x00 ‖ key bytes ) )     64 characters
   ```

   A parent document lists keys, not `kid`. The verifier computes the `kid`
   of every key of the table and matches the `kid` of an entry by byte
   equality.
4. Counting, for one envelope against one table:

   | Step | Rule | Refusal |
   | --- | --- | --- |
   | a | Every entry's `kid` matches one key of the table | `kid_unknown` |
   | b | The entry's `alg` is that key's algorithm | `alg_key_mismatch` |
   | c | No two entries share a `kid` | `signature_duplicate` |
   | d | A signer with one entry has both | `signer_incomplete` |
   | e | Every entry verifies, rule 1.10 | `signature_invalid` |
   | f | The number of **distinct signers** left is at least the table's `threshold` | `threshold_not_met` |

   A signer counts only when **both** of its signatures verify. One entry
   that fails refuses the document even when other signers meet the
   threshold: a document is whole or refused. The result MUST NOT depend on
   the order of the entries.

   *Amended on 2026-12-30 by the owner's answers on the plan of #56,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":*

   - Rules 1.2 to 1.8 are judged for every entry of the envelope before
     step a: an envelope that breaks one of them and step e too earns the
     refusal of section 1. No order is set among rules 1.2 to 1.8.
   - When a step refuses the entries of several signers, the refusal names
     the first of them in the order of the table, never in that of the
     entries: the signer named is part of the result.
5. The threshold and the table are never taken from the document being
   verified, from the bundle's container or from the caller.
6. Keys are generated for this use and for nothing else. A component key
   MUST NOT sign alone, under another signer, in another role or outside
   Equipage: the rule RFC 10073 states for composite keys is applied to the
   pair. The verifier holds this within one document (bound on `kid`); across
   documents it is the duty of whoever issues them.

### 3. The chain

1. **Root document.** Each artefact compiles the payload bytes of one root
   document. Its digest is the **root fingerprint**, the `<root>` of decision
   record 0006.

   ```text
   { "schema": "equipage.root/1",
     "kind": "pilot",
     "issued_at": "2026-12-22T00:00:00Z",
     "expires_at": "2027-12-22T00:00:00Z",
     "roles": {
       "root":     { "threshold": 2, "signers": [ <signer>, <signer>, <signer> ] },
       "snapshot": { "threshold": 1, "signers": [ <signer>, ... ] },
       "release":  { "threshold": 2, "signers": [ <signer>, ... ] } } }
   ```

   `kind` is `test`, `pilot` or `production`. `version --json` announces it
   in its member `root`, beside the fingerprint in `root_fingerprint`
   (decision record 0001, section 3). The three roles are required. The root's envelope, signed
   under its own role `root`, is verified by a test of the artefact's build;
   at run time the compiled bytes are the authority and nothing replaces
   them. A verifier of format version 1 knows exactly one root.
2. **Delegation**, one per organisation, signed under role `root`:

   ```text
   { "schema": "equipage.delegation/1",
     "org": "org-a",
     "version": 4,
     "issued_at": "2026-12-22T00:00:00Z",
     "expires_at": "2028-01-22T00:00:00Z",
     "name": "Example Organisation",
     "email_domains": ["org-a.example"],
     "matrix_servers": ["matrix.org-a.example"],
     "hosts": ["gateway.org-a.example"],
     "standby_hosts": ["gateway-standby.org-a.example"],
     "threshold": 1,
     "signers": [ <signer>, ... ] }
   ```

   | Member | Rule |
   | --- | --- |
   | `org` | Organisation identifier (0003, rule 15) |
   | `name` | The only organisation name a tool displays. 1 to 128 characters, no control character |
   | `version`, `issued_at`, `expires_at` | Section 5 and rule 1.11 |
   | `email_domains` | Each in the `host` grammar of 0003, rule 20: lower case, two labels or more. Compared byte for byte: no wildcard, no parent, no child |
   | `matrix_servers` | Each a server name as it stands in a user identifier: the same `host` grammar, then, when the identifier has one, `:` and a port from 1 to 65535 in decimal without leading zero. Compared byte for byte. A server named by an address literal cannot be delegated: a written limit |
   | Both lists | Either may be empty; at least one entry in the two together |
   | `hosts` | At least one. Each in the `host` grammar of 0003, rule 20; a port is not part of an entry |
   | `standby_hosts` | Hosts approved in advance as the target of a move; may be empty; none also in `hosts` |
   | `threshold`, `signers` | The organisation's signer table (section 2) |

   No syntax of format version 1 means "every host under a name". An entry
   outside the grammar (a capital, a final dot, a `*`, a leading dot) refuses
   the delegation: the verifier compares bytes and normalises nothing.

   *Amended on 2026-12-24 by the owner's answer R3, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The 128 characters of `name` are counted as decision
   record 0003, rule 10 counts a character: Unicode scalar values.
3. **Profile**, signed under the delegation's table. Its content is 0003's.
   This record requires four things of its payload:

   | Member | Rule | Refusal |
   | --- | --- | --- |
   | `org.id` | Equal to the delegation's `org` | `chain_mismatch` |
   | `delegation_version` | Required: a profile without it is `profile_invalid` (0003, rules 2 and 9). Equal to the delegation's `version`: a profile is signed for one delegation version | `chain_mismatch` |
   | `version`, `issued_at`, `expires_at` | Section 5 | — |
   | Every entry of every `resources[].hosts` | Byte-equal to an entry of `hosts` or `standby_hosts` | `host_not_delegated` |

   The verifier draws no difference between the two lists; the difference is
   for those who issue and review a delegation. Any change of destination
   falls under decision record 0004 in each tool, whichever list it comes
   from.
4. **Snapshot**, one per organisation, signed under role `snapshot`:

   ```json
   { "schema": "equipage.snapshot/1",
     "org": "org-a",
     "version": 9,
     "issued_at": "2026-12-22T00:00:00Z",
     "expires_at": "2027-02-05T00:00:00Z",
     "floor": { "delegation": 4, "profile": 12 } }
   ```

   It says: no pair under `floor` is acceptable any more, and this statement
   holds until `expires_at`. It names one organisation, so a bundle reveals
   no other. It signs no host and no key: its holders can stop a
   configuration or keep an old authentic one alive, never introduce one.
   It names a floor, not the current pair: what that bounds, and what it
   does not, is rule 6.8.
5. **Release manifest**, signed under role `release`: it states the
   artefacts of one published version and the root they pin. This record
   fixes its `typ`, its `schema` name, its role and its envelope, and
   nothing else. Its members, the encoding of its digests, its bounds and
   the entry point by which a consumer verifies it are defined by a later
   decision record, which MUST be accepted before the first published
   release: from this record alone, two implementers cannot agree on which
   manifest is valid.
6. **Bundle.** What is imported is one JSON object with exactly five members:

   ```text
   { "bundle": "equipage.bundle/1",
     "root": "<root fingerprint>",
     "delegation": <envelope>,
     "profile": <envelope>,
     "snapshot": <envelope> }
   ```

   The container is not signed and grants nothing. `root` only lets a
   verifier say "this bundle is for another root" (`root_mismatch`) before
   any signature is examined; a root document inside a bundle is an unknown
   member, hence a refusal. The three envelopes are required: without a
   snapshot nothing is imported.
7. Order of work, cheapest first: size; container; `root`; the delegation's
   envelope, then its payload; the profile's and the snapshot's envelopes,
   then their payloads; the checks of rule 3; then rule 5.4. No payload is
   parsed before its signatures are verified.

   *Amended on 2026-12-24 by the owner's answer B1, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A malformed `root` is refused with `bundle_invalid`,
   at the step `root` of this order.

   *Amended on 2026-12-30 by the owner's answers on the plan of #56,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* the profile's envelope is judged before
   the snapshot's, in the order of the chain: a bundle with a fault in each
   names `profile`.
8. Size. A signer costs about 6.7 KB for each document it signs and about
   4.9 KB in each envelope whose payload lists it. A profile at the bound of
   0003 (32 768 bytes) gives a bundle of about 77 KB with two root signers,
   one organisation signer and one snapshot signer, and about 114 KB with
   three, three and two. Both fit the bound of 131 072 bytes. Computed, not
   measured on a built bundle.
9. A bundle is **authentic** when it passes sections 1 and 2 and this
   section: the sizes, the container, `root`, the three envelopes and their
   counting, the schemas and the document rules of rule 1.11 (the maximum
   lifetime of a delegation and of a profile among them), rule 3.3, and one
   organisation named by the three documents (`chain_mismatch` otherwise). Authenticity reads no clock and no
   state. It is all that a load of the stored generation requires (decision
   record 0006, section 6). The time and order checks of rule 5.4 judge a
   **candidate** at an import; for a generation already stored, time makes a
   state (section 6), never a refusal to read it.

### 4. Identity binding

`bind(identity, delegation)` answers one question: does the root attest this
organisation for this identity.

| The host has | It passes | Answer |
| --- | --- | --- |
| A signed-in Matrix account (Alpaga) | The server name of the account's user identifier, and that identifier | `verified` when the server name is byte-equal to an entry of `matrix_servers`; otherwise the refusal `identity_mismatch` |
| An authenticated e-mail address (no host of the first slice) | Its domain | `verified` when byte-equal to an entry of `email_domains`; otherwise `identity_mismatch` |
| No identity (Sepia, the binary on its own) | Nothing | `declared`: the tool shows the delegation's `name`, `email_domains` and `matrix_servers`, the user chooses, and the choice is recorded and displayed as **not verified** |

*Amended on 2026-12-25 by the owner's answer O2, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* A host with a signed-in Matrix account passes the server
name of the account's user identifier alone: the identifier itself does not
cross to the core, which compares the server name and nothing else, and no
rule needs the account (rule 5). A changed account is bound again at its
first admission (rule 3), and two accounts of one server are one identity
for `bind`: the Verification row "Identity" reads "the account changes to
one on another server: the next admission is refused".

*Amended on 2026-12-30 by the owner's answers on #173, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* A host without an identity takes the delegation's `name`,
`email_domains` and `matrix_servers` from the answer that lists the
organisations of the shared state (decision record 0006, section 6, point 7).
That answer attests nothing of the user: the choice stays `declared`.

1. The identity is a **required input** of an import (rule 5.4), of an
   apply, when a tool applies a generation (rule 5.7), and of every
   admission (`admit()`, decision record 0003, rule 41). It has two forms,
   an identity or its stated absence, and no default: a host does not
   sequence a call to `bind`, the core makes it inside these three
   operations. `declared` is the answer to the stated absence alone. The
   binary has no identity and always states the absence.

   *Amended on 2026-12-23 by the owner's answer to decision 12 of the design
   page of #42.*

   *Amended on 2026-12-26 by the owner's answer on the identity input,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The identity input is a contract of its own,
   `equipage.identity/1`, closed and without a `schema` member. Its three
   forms: `{ "kind": "matrix_server", "value": <server name> }`, `{ "kind":
   "email_domain", "value": <domain> }`, the two kinds of the table above,
   whose names are those of the anchor of the answer of `bind`; and
   `{ "kind": "absent" }`, the stated absence. No member is optional and
   none has a default: an input left out, or a member left out of it, is
   never read as the absence. A kind added or a member changed is a new
   major.
2. A host that has an identity MUST pass it, and MUST NOT offer a way past
   `identity_mismatch`. An adapter of such a host that states the absence
   is a defect, and that adapter's own witness is what catches it
   (Verification): no type can tell the core which host is calling.
3. Because every admission takes the identity of the account signed in at
   that moment, a changed account is bound again at its first admission. On
   a mismatch, what was applied on the device is kept and not used: the
   send is refused with `identity_mismatch`.
4. Only a fact is an identity. Alpaga MUST NOT pass an e-mail domain it
   derived from a local part: a guess is not an anchor.
5. The answer travels in the tool's applied record (rule 5.7), with its
   anchor and without the identifier of an account, and is shown with the
   organisation: `verified` with its anchor, or `declared`. The answer is
   closed, in the record and beside it: a member added or changed is a new
   `applied_format`.

   *Amended on 2026-12-26 by the owner's answer on the plan of #51,
   recorded in decision record 0007:* the answer is closed.
6. Every text that names the organisation comes from the delegation, never
   from the profile.
7. `bind` does not prove that a person belongs to an organisation when two
   delegations share an anchor. Whether two may share one is decided when
   the root issues them; the pilot has one organisation.

### 5. Order, import and trust state

1. `version` is an integer: of a delegation, per organisation; of a profile,
   per organisation and delegation version; of a snapshot, per organisation.
2. The **pair** is (delegation version, profile version), compared
   lexicographically. A re-issued delegation opens a new epoch: profile
   versions start again, and a number poisoned under the old delegation dies
   with it.
3. The **position** of a bundle is its three versions and the digests of its
   three payloads:

   | Member | Type | Value |
   | --- | --- | --- |
   | `delegation_version`, `profile_version`, `snapshot_version` | integer | The pair, and the snapshot's version |
   | `delegation_sha384`, `profile_sha384`, `snapshot_sha384` | string | The digest of each payload |

   Order reads the versions only. B is **after** A when B's pair and B's
   snapshot version are both greater than or equal to A's and one of them is
   greater; **before** is the converse; otherwise, versions differing, the
   two are **unordered**. This is the order decision record 0006 uses, and
   there is no second one.
4. The import decision takes an authentic bundle (rule 3.9), the identity
   input of section 4, the time, read once for the import, the trust state
   (or none) and the caller's applied record (or none). The checks run in
   this order, in two groups.

   **Without the state**, before the lock of decision record 0006 is taken
   and before anything is created:

   | Check | Refusal |
   | --- | --- |
   | `bind` answers for the identity given (section 4) | `identity_mismatch` |
   | No `issued_at` is later than the time plus the tolerance | `not_yet_valid` |
   | The time is before the `expires_at` of the root, the delegation, the profile and the snapshot | `expired`, naming the document |
   | The snapshot's `issued_at` is not before the compiled floor (section 6.6) | `below_root_floor` |
   | The snapshot's `expires_at` minus its `issued_at` is within the compiled maximum | `lifetime_exceeded` |
   | The pair is not under the snapshot's `floor` | `revoked`, unless rule 8 takes the import |

   **Against the state**, under that lock, on the trust state read under it:

   | Check | Refusal |
   | --- | --- |
   | Against the trust state, and against the applied record when given: a document of the same version (for a profile, of the same pair) has the same digest | `version_fork` |
   | Against each: the position is not before, and not unordered | `rollback` |

   Then:

   - `unchanged` is judged against the stored trust state: a position equal
     to it, member for member, answers `unchanged` and nothing is written,
     even when the envelopes' bytes differ;
   - a position after the trust state is accepted and becomes the trust
     state, whether what it replaces had expired or not;
   - with neither trust state nor applied record it is a first import and is
     shown as one;
   - with no trust state and an applied record, which is the conflict
     `missing` of 0006, section 10: a position equal to the record's, or
     after it, is published; one before it is `rollback`.
5. The **trust state**, the `trust` object of a generation (0006, section 3),
   is the position of the stored bundle: the six members of rule 3 and no
   other. Each is a function of the stored bundle, and a `trust` that differs
   from what the core computes from that bundle is the `state_corrupt` of
   0006. It holds no time read from a machine and no floor of its own.
6. An import that changes only the snapshot changes no value and asks for no
   consent: it is a **renewal**.
7. The **applied record** is what a tool keeps of the generation it applied
   (0006, section 10). The core produces it whole. A tool stores it as it
   is, hands it back as it is, and never computes or edits one:

   | Member | Type | Value |
   | --- | --- | --- |
   | `applied_format` | integer | `1` |
   | `root`, `org` | string | The root fingerprint and the organisation identifier |
   | `position` | object | The six members of rule 3, for the generation applied |
   | `delegation_expires_at`, `profile_expires_at` | string | The `expires_at` of the delegation and of the profile at that position |
   | `resources` | array | For each resource of that generation's view, the entry of decision record 0003, rule 42: its identifier, its destination, its network position and its notice, as they were when the tool applied them |
   | `binding` | object | The answer of section 4: `{ "answer": "verified", "anchor": … }` or `{ "answer": "declared" }` |
   | `valid_until` | string | The `valid_until` of the last applied verdict (rule 6.1) |
   | `bundle_sha384` | string | The digest of the bundle bytes last seen at that position: the hint of the light read of 0006, never an identity |

   The core returns it when a tool applies a generation, and again with
   every applied verdict: same position, `binding`, `valid_until` and
   `bundle_sha384` refreshed. The tool replaces what it stored. No member
   names an account or a person. A core reads every `applied_format` up to
   its own; a record of a later format, or one that is not this object, is
   refused with `applied_record_invalid` and is never treated as no record.
   Any change to its members is a new `applied_format`. A tool hands the
   record back byte for byte as the core wrote it, compact UTF-8 with no
   escaping beyond JSON's own; through the binary, the descriptor that
   carries it is bounded at 262 144 bytes, above its worst case of about
   173 000.

   *Amended on 2026-12-26 by the owner's answer on the plan of #51,
   recorded in decision record 0007:* the bytes a tool hands back and the
   bound of their descriptor.

   *Amended on 2026-12-26 by the owner's answer on the plan of #52,
   recorded in decision record 0007:* A descriptor over its bound is
   refused with `document_too_large`; a descriptor that is named but empty,
   closed, or not one JSON value is refused with `applied_record_invalid`.

   *Amended on 2026-12-27 by the owner's answers on #136, recorded in
   decision record 0007:* The binary reads what the descriptor holds as one
   JSON text, as RFC 8259 defines it: JSON whitespace around the record is
   insignificant, and the bound counts every byte the descriptor holds. The
   compact form binds the core that writes the record and the tool that
   hands it back, never the reader, which refuses no record for its
   whitespace. The record is read under the rows of decision record 0003,
   rule 9, that judge a JSON text: a byte order mark, bytes that are not
   UTF-8, an escape that decodes to a lone surrogate, or two members of one
   object whose names are equal once escapes are decoded, is refused with
   `applied_record_invalid`.

   **Root equality comes first.** Wherever a record is handed in (an
   import, an apply, an applied verdict, an admission), its `root` is
   compared with the fingerprint of the compiled root before any other
   member is used, and a difference is `root_mismatch`. The check needs no
   generation, so it holds on the path that has none (rule 6.3, last row).

   *Amended on 2026-12-23 by the owner's answer to decision 12 of the design
   page of #42.*

   *Amended on 2026-12-29 by the owner's answers on the plan of #61,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":*

   - The paths that are handed a record include a read of the state and its
     class (0006, section 10): `org status` with a record made under another
     root is `root_mismatch`, whether or not the answer would use the record.
   - A record that holds a `destination` the endpoint constructor refuses
     (decision record 0003, rule 20) is not this object, even when its
     schema takes it: `applied_record_invalid`.
8. **The revocation import.** *Proposed for the owner's acceptance: the
   approved plan does not fix it.* The last row of rule 4's first group
   refuses a bundle whose own pair is under its snapshot's floor, and a
   withdrawal (rule 6.7) leaves no pair at or above the floor: without this
   rule no import could carry one. A bundle whose pair is under its own
   floor is therefore judged as follows, in place of that row:

   | Step | Rule | Otherwise |
   | --- | --- | --- |
   | Before the lock | The first group of rule 4, less its last row and less the expiry of the delegation and of the profile: nothing of them is applied | Its own refusal |
   | Before the lock | A generation is stored for the organisation | `revoked`, and nothing is created: there is nothing to revoke |
   | Under the lock | A generation is still stored; the bundle's position is after it and its snapshot version is greater | `revoked` when none is left; `unchanged` for the same position; else `version_fork` or `rollback`, as in rule 4 |
   | Under the lock | The second group of rule 4, the applied record included | Its own refusal |

   *Amended on 2026-12-29 by the owner's answers on the second plan review
   of #59, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A bundle whose pair is after the stored one
   and whose snapshot is the stored one, same version and same digest, is
   refused with `rollback`, naming `bundle`: rule 4 finds no fork and no
   earlier position there, and a withdrawal still wants a newer snapshot.

   The bundle is then published whole, as any generation is: the stored
   snapshot, hence the floor, is the newer one. The answer is `published`
   and says that the generation is `revoked`. Nothing else is applied: the
   candidate verdict of that generation is `revoked` (rule 6.1), so no tool
   takes a value of its delegation or of its profile, and every applied
   verdict judged against it is `revoked`, which refuses a send (rule 6.3).

   What it does not reach: a device with no stored generation, a tool in
   the conflict `missing` of decision record 0006, and a device that never
   imports again, which rule 6.7 bounds.

### 6. Validity

1. The core computes one state for a **judged position**, by one rule, and
   gives two verdicts with it:

   - the **candidate verdict** judges the current generation itself. It is
     the `validity` of the resolved view (0003, rule 34), the same for every
     caller, and a tool MUST obtain it before it applies that generation:
     the class `ahead` of 0006 is an offer, not a verdict;
   - the **applied verdict** judges the position of the applied record a
     tool hands in. It travels beside the view, never in it, with the
     refreshed record (rule 5.7). A tool that applied nothing has none.

   Inputs: the current generation, authentic at this load (rule 3.9; 0005,
   rule 2.3); for the applied verdict, the tool's applied record, which
   carries its position and the `expires_at` of the delegation and of the
   profile at that position; the time. First match wins:

   | Order | State | When |
   | --- | --- | --- |
   | 1 | `revoked` | The judged pair is under the `floor` of the current generation's snapshot |
   | 2 | `expired` | The time has reached `valid_until`: the earliest `expires_at` among the root, the current generation's snapshot, and the delegation and profile of the judged position. Or that snapshot was issued before the compiled floor (rule 6), or lives longer than the compiled maximum, whatever the time |
   | 3 | `superseded` | The current generation's pair is greater than the judged pair. Never the candidate verdict |
   | 4 | `valid` | Otherwise |

   There is **no verdict** when the current generation cannot be read or is
   in conflict (0006), or when the time, plus the tolerance, is before an
   `issued_at` of the current generation (`clock_regressed`).
2. A verdict is this object: `state`; `cause`, the document kind that made
   it `expired` or `revoked`, else null; `valid_until`. The core is the only
   code that computes it. With no verdict there is no view: the answer is
   the code of the cause.

   *Amended on 2026-12-27 by the owner's answers on the plan review of #59
   and on the plan of #142, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A `revoked` verdict has `cause` `snapshot`. An
   `expired` verdict names in `cause` the first document, in the order
   root, delegation, profile, snapshot, that makes it expired: `snapshot`
   when the compiled floor or the compiled maximum does.
3. **The table.** Apply: taking the values of the current generation into a
   tool, judged by the candidate verdict. Keep: leaving in place what a tool
   already applied. Send: choosing the organisation's destination for a new
   session, run or call. Keep and Send are judged by the applied verdict.

   | State | Apply | Keep | Send |
   | --- | --- | --- | --- |
   | `valid` | Allowed, after `bind` and the tool's consents | Kept | Allowed |
   | `superseded` | Does not occur: the candidate is the current generation | Kept and signalled; the tool offers the current generation | Allowed and signalled, to the destination the tool applied |
   | `expired` | Refused (`expired`) | Kept, not erased, signalled. A session already open is signalled, not cut | Refused (`expired`) |
   | `revoked` | Refused (`revoked`) | Kept on disk, not erased, signalled. A session already open is signalled, not cut | Refused (`revoked`) |
   | No verdict | Refused, with the code of the cause. Out of a conflict: only an import made by the user in that tool (0006, section 10) | Kept and signalled, with the cause | Allowed until the `valid_until` of the tool's applied record, refused after it. Refused at once when the cause is the clock, or when the record's root is not the compiled one (rule 5.7) |

   Importing a bundle is not a cell of this table: rule 5.4 judges it, and
   refuses the bundle of a superseded position as `rollback`, of an expired
   one as `expired`, of a revoked one as `revoked` unless rule 5.8
   publishes it.

   A tool MUST obtain the applied verdict at every point where its own code
   selects the destination; calling `admit()` (0003, rule 41), or
   `org admit` for a host that starts the binary, is how. Those points are
   listed per host in decision record 0004, rule 6. "Signalled" means
   visible wherever the tool shows the organisation, with the state, its
   cause and `valid_until`. Between two verdicts the last `valid_until` is
   the one of the applied record, and a tool MUST refuse a send after it at
   each such point. A tool with no applied record has no organisation
   destination to send to. "Not cut" is the exception that decision record
   0004, rule 6, states for a Sepia session already open, which has no
   such point until it is resumed, starts a delegated agent or ends. It is
   not a permission to skip a later point of selection.

   *Amended on 2026-12-29 by the owner's answers on the second plan review
   of #59, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* `valid_until` is an excluded bound, with a
   verdict or without one. A send is allowed strictly before it and refused
   from that second on, as rule 6.1 expires a position the time has reached.
   "Until" and "after it", in the row "No verdict" and in the paragraph
   above, read that way.

   *Amended on 2026-12-23 by the owner's answer to decision 10 of the design
   page of #42.*
4. **Durations and thresholds.** The first row is the answer to "how long
   does a workstation with no new import continue". Every value is a
   **proposal for the pilot**, for the owner to set at acceptance:

   | Parameter | Proposed | What it trades |
   | --- | --- | --- |
   | Snapshot lifetime, the maximum compiled into the verifier | 45 days | The longest a tool sends with no new import; also the longest a revoked pair or an undelivered revocation survives. It does not bound a pair that is only superseded (rule 8) |
   | Renewal | A new snapshot every 30 days | A bundle just delivered has at least 15 days left |
   | Warning | From 14 days before `valid_until` | Time to deliver the renewal |
   | Profile lifetime, the maximum compiled into the verifier (rule 1.11) | 180 days | How often an organisation signs with nothing to change; also the longest a superseded pair survives |
   | Delegation lifetime, the maximum compiled into the verifier (rule 1.11) | 397 days: 13 months at their longest | How often the root acts per organisation |
   | Pilot root `expires_at` | 12 months after its creation | The hard end of the pilot |
   | Tolerance on the clock | 5 minutes | A wrong clock refuses instead of guessing |
   | Role `snapshot` | 1 of 2 signers | Renewal by one person; the role can freeze or stop, never introduce (rule 3.4) |
   | Role `release` | 2 of 2 signers | No release by one person |
   | Pilot organisation | 1 of 2 signers | One lost key needs no re-issue |

   The verifier enforces the three maxima (`lifetime_exceeded`): the
   snapshot's at an import (rule 5.4), the delegation's and the profile's
   wherever a bundle is authenticated (rule 1.11). That it enforces them is
   decided; their values are the proposals above. The signing lint repeats
   the checks so that a signer learns early, and no bound rests on it.

5. **Who renews.** The holders of the `snapshot` role's keys, named by the
   owner for the pilot. A renewal is a snapshot of the next version, with the
   same floor unless something is revoked, assembled with the current
   delegation and profile by the signer in the private profiles repository.
   It reaches a workstation as any bundle does: a file the user imports,
   whoever put it on the workstation. When it does not arrive, the tools
   stop at `valid_until`: that is the design, not a failure of it.

   *Amended on 2026-12-30 by the owner's acceptance of
   [decision record 0009](0009-installing-alpaga-the-entry-point.md),
   section 2:* A bundle, a renewal included, also reaches a workstation from
   an address a host fetches it from. It is judged as an imported file is.
6. **The compiled root floor** is one value, and names no organisation:

   | Member | Value | Effect |
   | --- | --- | --- |
   | `snapshot_not_before` | The release date, written in the source at release, minus the maximum snapshot lifetime | A snapshot issued earlier is refused whatever the clock says: it had expired before the release was made |

   A floor of versions per organisation cannot be compiled into a public
   artefact.

   **Format version 1 has no trusted time source.** Every time is the
   device's clock, which its user, and any process allowed to set it, can
   move back. This is stated once, for every bound of these records that is
   written in days:

   | | Bounds | Does not bound |
   | --- | --- | --- |
   | The compiled floor | Which snapshots a build accepts at all: none issued before `snapshot_not_before`, whatever the clock reads | A snapshot issued after it. A build released long ago accepts, on a clock set back, every snapshot issued since its floor |
   | A snapshot's dates | The clock readings at which it is accepted: from its `issued_at`, less the tolerance, to its `expires_at` | Real time. On a device with no state, or with a state put back, whose clock is set back inside those dates, an expired snapshot is accepted again, for as long as the clock stays there |
   | The stored generation (`clock_regressed`, rule 1) | A clock moved before an `issued_at` of that generation: no verdict, nothing sent | A clock moved back by less; a device whose state was removed |

   "One snapshot lifetime" is therefore a bound in real time only on a
   device whose clock is right. A real-time bound on a device whose clock
   an adversary sets needs a time source this format does not have.
7. **What produces `revoked`.** Only a floor above the pair:

   | Act | Signed by | Effect where the snapshot is imported |
   | --- | --- | --- |
   | Raise `floor` to a later pair | Role `snapshot` | Every earlier pair is revoked |
   | Re-issue the delegation (new signers after a stolen key, a host removed), then raise `floor` to its first pair | Role `root`, then role `snapshot` | Every profile of the old delegation is revoked, whatever its number |
   | Withdraw an organisation: `floor.delegation` above every delegation issued | Role `snapshot` | Every pair is revoked |

   A newer profile alone produces `superseded`; an elapsed date, or renewals
   that stop, produce `expired`. An emergency move of the gateway is a
   profile that points at a delegated or standby host **and** a snapshot
   whose floor is that profile's pair.

   A revocation reaches a workstation when a bundle that carries it is
   imported there: a later pair at or above the raised floor (rule 5.4) or,
   when no such pair is left, the revocation import of rule 5.8 (proposed).
   No other import carries it. A device that imports nothing is bounded by the snapshot it holds: its
   tools stop at that snapshot's `expires_at`, read on the device's clock
   (rule 6). Without a network there is no faster path.
8. **What the snapshot bounds, and what it does not.** A snapshot signs a
   floor, not the current pair, and the container of a bundle is not signed.
   Any pair at or above the floor can therefore be assembled with the newest
   snapshot into an authentic bundle:

   | Pair | The longest a device with no state, or with a state put back (0005, T6), accepts it, on a clock that is right (rule 6) |
   | --- | --- |
   | Under a raised floor | Until the last snapshot issued before the floor was raised expires: one snapshot lifetime at most |
   | Only superseded: a newer profile exists and the floor was not raised | Until the `expires_at` of its own profile or delegation, whichever comes first, for as long as snapshots are renewed: one profile lifetime at most, which the verifier holds (rule 1.11) |

   A device that holds the trust state is not concerned: it refuses the
   older pair as `rollback`. Whoever needs an older profile to stop within
   one snapshot lifetime raises the floor to the new pair, as the emergency
   move of rule 7 does. Whether the signer does so at every profile change
   is open (Consequences).

### 7. A refusal applies nothing

1. Any refusal of this record leaves every generation of the shared state
   and every file of every tool byte-identical. A refusal decided before the
   lock (rule 5.4, first group) creates nothing. A refusal decided under it
   may leave the empty artefacts that decision record 0006, section 7,
   enumerates, and nothing else.
2. A release artefact, which is every build but the test binary of decision
   record 0001, MUST NOT hold a way to accept what verification
   refused: no option, environment variable, setting, build feature or
   gesture of the user; no "accept anyway", no "trust once", no refusal
   turned into a warning.
3. A refusal is not a fallback. The generation accepted before stays what it
   was, judged by section 6, and is never presented as the result of the
   refused import.
4. Typing values by hand remains each host's own path, labelled as not
   coming from the organisation. A refused bundle never fills it in.
5. A refusal reports its code, the kind of the document and, when one is
   concerned, the signer's `id`, read from the verified parent. It quotes no
   content of a document that did not verify: a forbidden header member is
   named only from the closed list of rule 1.6.

   *Amended on 2026-12-24 by the owner's answer B2, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The kind of the document is one of `root`,
   `delegation`, `profile`, `snapshot`, `release` and `bundle`.

   *Amended on 2026-12-27 by the owner's answer on the plan review of #59,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A refusal of a date check of rule 5.4 or of rule
   6.1, `not_yet_valid`, `expired` or `clock_regressed`, names the first
   document that fails it in the order of the chain: `root`, `delegation`,
   `profile`, `snapshot`. The checks of rule 5.4 on the snapshot,
   `below_root_floor` and `lifetime_exceeded`, name `snapshot`; the
   lifetime of a delegation or a profile stays named by rule 1.11.
   `version_fork` names the first document, in that order, whose digest
   differs from that of the document of the same version it is compared
   with. `rollback` names `bundle`. `revoked` names `snapshot`, whose floor
   refuses the pair.

   *Amended on 2026-12-30 by the owner's answers on the plan of #56,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* `signer_table_invalid` names no signer. The
   identifiers of a refused table stand in the refused document, not in its
   verified parent: the refusal gives the document and the bound.

### 8. Leaving the pilot

1. State is kept per root fingerprint (0006, section 2). A build reads the
   state of its own root and no other.
2. No cross-signing. No document is valid under two roots; the pilot root
   signs nothing about the production root, and conversely.
3. The production root arrives only as a new version of each artefact:
   Alpaga, Sepia's payload, the `equipage` binary. Each pins it.
4. After the production ceremony the pilot's snapshots are no longer
   renewed. A tool left on a pilot build becomes `expired` at its
   `valid_until`, at most one snapshot lifetime after the last renewal, and
   stops sending. The pilot root's own `expires_at` is the backstop.
5. Under the production root, the first import is a first import, with its
   own `bind` and its own consents. Nothing of the pilot's state is migrated
   or read. A tool MUST NOT send with a configuration it applied under a
   root other than the one it pins: it keeps it, erases nothing and asks for
   an import (`root_mismatch`). Root equality is the first check of every
   admission, with or without a generation (rule 5.7; decision record 0003,
   rule 41): an unexpired record made under the pilot root sends nothing
   from a build that pins another.
6. **Release verification is a requirement of the exit from the pilot. It
   is not a gate that can be run today**: the manifest it reads is defined
   by the later record of rule 3.5, and until that record is accepted no
   release is published and this rule has no witness. The requirement: a
   published version carries a release manifest, and a consumer verifies it
   **in its own CI, before it pins the version**, by two means that share
   no code: the Equipage verifier of the version it already pins, and an
   independent tool, OpenSSL 3.5, working from the signing input, the
   signature bytes and the keys of role `release` in the root it already
   trusts. It is never verified by the binary or the crate being received.
   A first adoption has no pinned version, and a release that changes the
   root is one: nothing signed under the old root vouches for it (rule 2).
   Then the independent tool alone, against the root fingerprint the
   consumer's maintainers hold from the owner.
7. The chain is no stronger than the channel that delivers each artefact:
   that table is decision record 0005, rule 4.

### 9. Vectors

1. Conformance vectors for verification MUST come from a tool that shares no
   code with Equipage's signer. Signing and verifying with the same code
   proves that the code agrees with itself.

   | Source | Covers |
   | --- | --- |
   | OpenSSL 3.5 | Whole envelopes: ML-DSA-87 in pure mode with its default empty context, ECDSA P-384, over signing inputs built by a script that shares no code with the signer |
   | Wycheproof, `mldsa_87_verify_test.json` and `ecdsa_secp384r1_sha384_p1363_test.json` | Edge cases of each primitive, in the encodings of rule 1.10 |
   | NIST ACVP, `ML-DSA-sigVer-FIPS204` | ML-DSA verification |

   *Amended on 2026-12-23 by the owner's answers E1 and E2, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The files are copied unchanged at a pinned upstream
   commit, each with its source record: upstream repository, commit, path,
   SHA-384 and licence. Of the ACVP directory, `prompt.json` and
   `expectedResults.json` are copied. For this format the ACVP row covers
   one case of ML-DSA-87 in pure mode with the empty context, a negative,
   and the refusal of signatures made outside pure mode or with a context,
   under the mapping of rule 9.4: it gives no positive case.

   *Amended on 2026-12-29 by the owner's answer on #152, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The two ACVP files are an extract that keeps whole
   test groups, those of ML-DSA-87 whose cases give a message. Their source
   record also gives the length and SHA-384 of each upstream file, the groups
   kept, and the date and nature of the change. The Wycheproof files stay
   copied unchanged.

2. The converse is a witness too: an envelope made by Equipage's signer
   verifies with OpenSSL 3.5.
3. Each negative vector has a valid twin that differs by one field, and an
   entry in the mutation list. Each runs through every host's real binding
   (0001). Test keys are generated for the tests; a test root says
   `"kind": "test"`.

   *Amended on 2026-12-23 by the owner's answers A6 and A7, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   section 3, rule 4:* "Each" covers the vectors of a host operation; a case
   of a foreign corpus and a fixture of a root's signer table are of the
   class `primitive`, run by the core's own test target only. Removing every
   signature entry of one signer counts as one field, since a signer signs
   with a pair (rule 2.1). A vector with two faults, legal only where a
   record orders the checks, has two twins in place of one: each differs
   from it by one field and is a negative vector of one fault, with its own
   valid twin.

   *Amended on 2026-12-23 by the owner's answer to decision 10 of the design
   page of #42, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   section 3, rule 6:* The owner's answer C1 empties these cells of the
   matrix of decision record 0007: `endpoint.canonical`, `endpoint.equal`,
   `bind` and `consent.cover` through the binary, `cli.surface` through a
   host's harness; each names its reason there.
4. A case of a foreign corpus keeps the result its file states, with one
   mapping. The Wycheproof ML-DSA file carries a `ctx` member on some cases,
   and holds valid signatures made with a non-empty context. This format
   calls ML-DSA.Verify with the empty context alone, so a case whose `ctx`
   is not empty is run without it and MUST be refused, whatever its file
   says; a case with no `ctx`, or an empty one, keeps its `result`. The
   mapping is data of the corpus, reviewed like a vector.

   *Amended on 2026-12-23 by the owner's answer E2, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The mapping extends to the ACVP file. It reads the
   mode of a case from its test group in `prompt.json`: `signatureInterface`,
   `preHash` on an external group and `externalMu` on an internal group,
   each absent where it does not apply. It takes the case's `pk` as the raw
   key of rule 2.1 and its `message` as given, both decoded from hex, and
   joins `testPassed` from `expectedResults.json` by `tcId`. First, a case
   of another parameter set is `unjudged`: this format verifies ML-DSA-87
   alone. Then an ML-DSA-87 case whose `externalMu` is true gives `mu` and
   no message: it is not run, and is `unjudged` with that reason. Every
   other ML-DSA-87 case outside pure mode (`signatureInterface` `internal`,
   or `preHash` `preHash`) or whose `context` is not empty is run as this
   format verifies, through ML-DSA.Verify in pure mode with the empty
   context over its `message`, and MUST be refused, whatever its
   `testPassed` says; a case in pure mode with an empty context keeps its
   `testPassed`. Both `unjudged` classes are set aside before any signature
   is declared, each with its count pinned in the mapping (decision record
   0007, section 4, rule 5).

   *Amended on 2026-12-29 by the owner's answer on #152, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The extract of rule 9.1 holds no case of the two
   `unjudged` classes, and the mapping no longer has them. A group of another
   parameter set, or whose `externalMu` is true, is refused. The rules of the
   other ML-DSA-87 cases stand.

### 10. Not built in the first slice

Nothing below is promised, and no name is reserved for it (decision record
0001, section 8). The middle column says what later work will find in the
format the first slice consumes, not what it may rely on.

| Not built | What later work finds | What building it takes |
| --- | --- | --- |
| Root rotation | State keyed by fingerprint | A record that defines the chain from one root to the next. Until then a new root is a new fingerprint, a release, and a fresh state |
| Hardware signers (a token, an HSM, a key service) | Nothing in the format depends on where a private key lives: ES384 in the fixed R ‖ S form, ML-DSA-87 pure with the empty context | Signer back ends; custody decided at the production ceremony. Pilot keys are software keys, which is why the root is a pilot root |
| The composite algorithm | `alg` in every entry; the format version in every `typ` | Its publication as an RFC and a stable library API: format version 2 |
| A resolver by e-mail domain | `email_domains` in the delegation, which the first slice displays and `bind` compares | Its own record (horizon H3) |
| Detection of a signature its key holder did not make | Nothing | A transparency log or an append-only publication; a residual risk of 0005 |

### 11. Codes

These enter the closed registry owned by `equipage-contract`, where their
final spelling is fixed. Reading errors reuse the codes of 0003, rule 9.

| Code | When |
| --- | --- |
| `bundle_invalid` | The container breaks rule 3.6 |
| `root_mismatch` | The bundle, or an applied record handed in (rule 5.7), belongs to a root other than the pinned one |
| `envelope_invalid` | Rules 1.2 and 1.3, with the name of the rule broken |
| `header_unprotected` | A `header` member |
| `header_member_forbidden` | Rule 1.6, with the member's name when it is on that rule's list, else `other` |
| `header_member_invalid` | Rule 1.6: `alg`, `kid` or `typ` is missing or is not a string, with that member's name |
| `document_too_large` | Rule 1.11: the code of 0003, rule 9, for every bound of that table; rule 5.7: the descriptor of an applied record over its bound |
| `typ_mismatch`, `alg_unsupported` | Rules 1.7 and 1.8 |
| `kid_unknown`, `alg_key_mismatch`, `signature_duplicate`, `signer_incomplete`, `signature_invalid`, `threshold_not_met` | Rule 2.4 |
| `signer_table_invalid` | Rule 2.2, with the bound broken |
| `document_invalid` | A root, delegation, snapshot or release payload outside its closed schema, a `schema` that is not its kind's, a time that is not a date, or an `issued_at` that is not earlier than `expires_at` |
| `chain_mismatch`, `host_not_delegated` | Rules 3.3 and 3.9 |
| `identity_mismatch` | Section 4: at an import, at an apply and at an admission |
| `not_yet_valid`, `expired`, `below_root_floor`, `lifetime_exceeded`, `revoked`, `version_fork`, `rollback` | Rule 5.4; `lifetime_exceeded` also rule 1.11; `expired` and `revoked` also refuse a send (rule 6.3) |
| `applied_record_invalid` | Rule 5.7, a descriptor named but empty, closed, or not one JSON value included |
| `clock_regressed` | Rule 6.1 |

*Amended on 2026-12-23 by the owner's answer to decision 12 of the design
page of #42.*

*Amended on 2026-12-24 by the owner's answers B1 and B2, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* The row `header_member_invalid` is added. The name of
the rule broken that `envelope_invalid` carries is `envelope-members` (the
envelope's members, rule 1.2), `signatures-empty` (no signature entry, rule
1.2), `entry-members` (the members of an entry, rule 1.2) or `base64url`
(rule 1.3). The bound broken that `signer_table_invalid` carries is, in the
order of the table of rule 2.2, `threshold-range`, `root-role-shape`,
`signer-id-duplicate`, `kid-duplicate` or `keys-shape`. The member names of
the details of `header_member_forbidden` and `header_member_invalid` are
spelled as rule 1.6 spells them.

*Amended on 2026-12-26 by the owner's answer on the plan of #52, recorded
in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* the rows `document_too_large` and
`applied_record_invalid` name the descriptor of rule 5.7.

## Consequences

**What it costs.**

- Size: about 33 KB of a bundle is signatures and keys before the profile's
  first byte; ML-DSA-87 signs in 4 627 bytes.
- A renewal every period, delivered by hand or by the IT department for as
  long as there is no network path. A late one stops the tools.
- The root's custodians act for each organisation and for each host that is
  neither listed nor on standby.
- Three sets of keys under the root, each signer a pair generated for this.
- Strictness: one failed entry, one unknown member, one padding character
  refuses a document that a tolerant reader would have accepted.
- The profile payload of 0003 carries one member for this record,
  `delegation_version` (0003, rule 2).
- No bound of this record is a bound in real time on a device whose clock
  is wrong (rule 6.6).

**What it forbids.** An unprotected header; an algorithm chosen by data; a
threshold read from the document it protects; counting entries instead of
signers; a DNS suffix; a root in a bundle; a canonical form; an identity
built on the bytes of an envelope; a floor or a trust state private to a
tool; "accept anyway"; a signature across two roots; a release that vouches
for itself.

**What becomes possible.** One corpus of vectors for every host. A check of
any signed document with OpenSSL alone. An emergency move without a ceremony,
towards a standby host. Recovery from a stolen organisation key, and from a
poisoned profile version number, by one re-issued delegation; a poisoned
snapshot version has no such recovery (open, below). The composite
algorithm, later, as a clean second version.

**What stays open, and who answers.**

| Open | Who answers |
| --- | --- |
| Every value of rule 6.4, the two maxima the verifier holds for a profile and a delegation included | The owner, at acceptance |
| Who holds the pilot root's three signers and the keys of the `snapshot` and `release` roles, and how they are stored | The owner, before lot 2 |
| Who delivers a renewal to pilot workstations, and by which channel | The owner, with the IT department |
| The release manifest: its members, the encoding of its digests, its bounds, and the entry of the pinned version by which a consumer's CI verifies it (the command surface frozen for the first slice has no such verb) | A later decision record, accepted by the owner before the first published release (rules 3.5 and 8.6) |
| Rule 5.8, the revocation import: proposed, not decided | The owner, at acceptance; witnessed before the first revocation drill |
| Whether each consumer records the root fingerprint in its own repository and compares it at build time | The owner, with each host (0005) |
| How an organisation proves a domain or a Matrix server before the root issues its delegation; whether two delegations may share an anchor | The owner, before a second organisation |
| Whether the signer raises `floor` to the new pair at every profile change, so that every superseded pair is revoked within one snapshot lifetime (rule 6.8). It trades the state `superseded` for a shorter bound | The owner, at acceptance |
| Whether the snapshot's version gets an epoch, as the profile's has. Today one key of role `snapshot` can sign the highest version for an organisation; where that snapshot was imported no later one is accepted, and the organisation stops there at its expiry until the root changes (0005, R13) | The owner, at acceptance |
| The bounds of rule 1.11 marked as proposed | The owner, at acceptance |
| Whether the guidance of the national cybersecurity agency that applies to an organisation accepts this pairing for a hybrid signature: its text was not read | The owner |
| Custody, hardware and the list of custodians of the production root | The owner, at the production ceremony |

*Amended on 2026-12-26 by the owner's answer on the plan of #51, recorded
in decision record 0007:* the bound of the applied record's transport to
the binary is 262 144 bytes, and that question leaves the table. The
record crosses byte for byte as the core wrote it, compact UTF-8 with no
escaping beyond JSON's own; its worst case is about 173 000 bytes (decision
record 0006, its open items).

## Verification

Every guarantee has a positive and a negative witness. Each negative is seen
red on the mutation named, with a valid twin that differs by one field; each
fixture with several signature entries exists in both orders; the suite runs
ten times before it is believed.

| Guarantee | Positive witness | Negative witness, and the mutation that must turn it red |
| --- | --- | --- |
| Restricted envelope (1.2 to 1.6) | A valid envelope of each kind verifies | One fixture each: a `header` member; `crit`; `jwk`; `jku`; `x5c`; `x5u`; a fourth top-level member; a padding character; a duplicated member; bytes after the object. Mutation: the member allow-list removed |
| Kind (1.7) | Each kind at its place | A delegation's envelope in the profile's place; a payload whose `schema` is another kind's. Mutation: the `typ` comparison removed |
| Algorithms (1.8, 2.4 b) | `ML-DSA-87` and `ES384` entries verify | An entry whose `alg` is another registered name: `alg_unsupported`; an `ES384` entry under the `kid` of an ML-DSA key: `alg_key_mismatch`. One mutation per check |
| Sizes, schemas and dates (1.11) | A document at each bound is read; a profile and a delegation that live exactly their maximum are read | One byte above each bound: `document_too_large`; an unknown member in a delegation, then in a snapshot: `document_invalid`; a 30 February; an `issued_at` equal to `expires_at`; a profile, then a delegation, one second above its maximum lifetime and correctly signed by its real signers: `lifetime_exceeded`, at an import and at a load of a stored bundle. One mutation per check, each on its own fixture |
| Hybrid (2.4) | A signer with both halves counts | The ML-DSA-87 half removed; the ES384 half removed; each half invalid in turn. Mutation: AND turned into OR, on fixtures where either half alone would pass |
| Counting by distinct signer (2.4) | Two distinct signers meet 2 of 3 | One complete, valid signer alone against a table of 2 of 3: `threshold_not_met`, the only fixture that reaches step f and the one the mutation must turn red; its twin is the positive witness. Also, each refused at an earlier step: one signer's two entries repeated; one signer and another signer's single half; a signer of role `snapshot` on a delegation. Mutation: entries counted instead of signers |
| Table bounds (2.2) | A valid table; a root of three signers and threshold 2 | `threshold` 0; `threshold` above the number of signers; a root of threshold 1; a root of 2 of 2, then of 3 of 3, each a vector whose twin is the valid root; one key under two signers; two keys of one algorithm; no key. One mutation per bound; for the root, "exactly" turned into "at least" |
| Encodings (1.10, 2.1) | Signatures made by OpenSSL 3.5 verify | An ES384 signature in DER; an ML-DSA key as `SubjectPublicKeyInfo`; an ML-DSA signature made with a non-empty context; a compressed point |
| Independent vectors (9) | The corpus of rule 9.1 gives, case by case, the result its file states under the mapping of rule 9.4, the two `unjudged` classes of that mapping apart, each counted; the signer's envelope verifies with OpenSSL 3.5 | A Wycheproof invalid case accepted is a red gate, never an exclusion; a valid case with a non-empty `ctx` is refused. Mutation: the mapping of rule 9.4 removed, that case then disagrees with its file |
| Exact hosts (3.2, 3.3) | A listed host and a standby host pass | A sub-domain of a listed host; its parent; a delegation entry with `*` or a leading dot. Mutation: equality turned into a suffix test |
| Epoch (3.3, 5.2) | A first profile under a re-issued delegation is after the last one of the old | A profile signed for delegation 3 bundled with delegation 4: `chain_mismatch`; a profile without `delegation_version`: `profile_invalid`. Mutation: the comparison removed |
| One organisation per bundle (3.9) | The three documents of one organisation | The fresh snapshot of a second organisation, with a lower floor, bundled with the first one's revoked pair: `chain_mismatch`. Mutation: the organisation of the snapshot not compared |
| Identity (4) | Alpaga imports the bundle of its account's organisation; Sepia records `declared` | Another organisation's bundle through Alpaga's real binding: `identity_mismatch`, nothing created, files unchanged; the account changes: the next admission is refused; another organisation's identity handed to the apply entry point through Alpaga's real binding: `identity_mismatch`, no applied record returned and the tool's files unchanged. Mutation, in Alpaga's adapter: the identity replaced by its stated absence, and the first witness turns red. Mutation of the core: the call to `bind` removed from the apply, and the apply witness turns red. Rule 4.4 is not witnessed by a test: it is checked in review of Alpaga's adapter |
| Time checks of an import (5.4) | A current bundle is imported | An `issued_at` one hour ahead of the time: `not_yet_valid`; a snapshot of ten years: `lifetime_exceeded`; each document expired in turn: `expired`. One mutation per check, each on its own fixture |
| Order (5.4) | A later bundle replaces the current one; a renewal changes no value and asks no consent; the same documents with re-made signatures and added white space answer `unchanged` | An older pair; a later pair with an older snapshot; the same version under another digest; the state removed while a tool holds an applied record (0006): an older bundle is `rollback`, the applied one, re-signed, is published. Mutation: `unchanged` judged on the bundle's bytes |
| A stored generation is read whatever its dates (3.9) | The stored snapshot has expired; a renewal is imported and published, on the same installation | The stored bundle with one signature byte changed: the load refuses. Mutation: the time checks of rule 5.4 run on the stored generation, and the renewal can no longer be published |
| Validity (6.1 to 6.3) | A valid bundle configures and sends | An expired profile; an expired snapshot; an expired delegation; a raised floor; a clock set back; a tool that applied an earlier generation and is offered a current one that has expired: the apply is refused. One test per cell of the table, the fake gateway receiving nothing where "Refused" is written, and something on the same install where "Allowed" is |
| Applied record (5.7) | The record a tool stored is handed back and gives the applied verdict; its closed position holds the six members of rule 5.3, with the same names and grammars as the position of the view and of the generation file; through the binary, the record with JSON whitespace before and after it, then followed by JSON whitespace up to the bound of its descriptor, is read | A record of a later `applied_format`, then a truncated one: `applied_record_invalid`, never a first import. Through the binary, a descriptor one byte over its bound: `document_too_large`; one named but empty, then closed, then holding two JSON values, then a record after a byte order mark, then one holding a byte that is not UTF-8, then one with two members named `root` once escapes are decoded, then one with an escape to a lone surrogate: `applied_record_invalid`. Mutation: an unreadable record treated as none; a member of the record's position renamed, red on the comparison with the two other positions |
| Compiled floor (6.6) | A current snapshot passes | A snapshot issued before the floor, with the clock set back inside its dates: `below_root_floor`. Mutation: the floor compared with the clock instead of the constant |
| The stated limit of the clock (6.6) | — | A snapshot issued after the floor and expired since, imported on a device with no state whose clock is set back inside its dates: **accepted**. The limit is written as a test, so that a later claim of a real-time bound cannot drift past it |
| Revocation import (5.8, proposed) | A device holds a generation that a tool applied and sends from. A bundle of the same pair, with a newer snapshot whose floor is above every pair issued, is imported: `published`, the stored snapshot is the newer one, the candidate and the applied verdicts are `revoked`, the tool's own files hold no new value and the fake gateway, which received before on that installation, receives nothing more | The same bundle on a device with no stored generation: `revoked`, the whole tree unchanged; the same bundle with a snapshot version that is not greater: `rollback`. A device that imports nothing keeps sending until its snapshot's `expires_at` and is refused after it: the bound, written as a test. Mutations: the path removed, so that the pair under its floor is refused before the lock; the path taken with no stored generation |
| The stated bound (6.8) | The floor raised to the newer pair: the older pair, with any snapshot that carries that floor, is `revoked` | An older profile at or above the floor, assembled with the newest snapshot and imported on a device with no state: **accepted**, until its own `expires_at`. The limit is written as a test, so that a later claim cannot drift past it |
| A refusal applies nothing (7) | — | For each refusal above: every generation and the host's files compared byte for byte, before and after; for a refusal of the first group of rule 5.4, the whole tree: nothing was created |
| No way past a refusal (7.2) | — | The release binary's surface lists no root, clock, threshold or acceptance option (0005, rule 5) |
| Exit (8) | A build that pins the production root imports a production bundle as a first import | The same build given a pilot bundle: `root_mismatch`, the pilot's directory untouched; a pilot build after its last snapshot expires: sends refused |
| Root equality first (5.7, 8.5) | A record made under the compiled root gives its applied verdict and sends | An applied record made under the pilot root and not expired, handed to a build that carries another root, with no generation under that root, then with one: `root_mismatch` each time, and the fake gateway, which received from the pilot build on that installation, receives nothing. Mutation: the root comparison removed from the path with no generation |
| Release (8.6) | None today: the manifest is not defined (rule 3.5). The record that defines it owes, at least: a manifest verified by the pinned version and by OpenSSL 3.5 | Owed by that record, at least: a manifest with one `release` signer; a changed artefact digest; a job that verifies with the binary it received |

*Amended on 2026-12-23 by the owner's answer to decision 12 of the design
page of #42.*

*Amended on 2026-12-23 by the owner's answers E1 and E2, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md):
the row "Independent vectors".*

*Amended on 2026-12-29 by the owner's answer on #152: in the row "Independent
vectors", the mapping no longer has the two `unjudged` classes; the extract
of rule 9.1 holds no case of either, and a group of either kind is refused.*

*Amended on 2026-12-26 by the owner's answers on the plan of #51, recorded
in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open": the row "Applied record".*

*Amended on 2026-12-26 by the owner's answer on the plan of #52, recorded
in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open": the row "Applied record".*

*Amended on 2026-12-27 by the owner's answers on #136, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open": the row "Applied record".*
