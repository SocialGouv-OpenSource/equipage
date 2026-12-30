# 0007 annex — traceability of records 0001 to 0006

Status: that of [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md), of which this file is the annex.

This annex gives one line per deliverable, code entry and Verification row
of decision records 0001 to 0006, with its identifier and the ticket of lot 1
that delivers it, or the lot that owns it. Tickets are cited by their issue
number on the board. #48 enters this table as coverage data, and lint rule 10
of record 0007 (section 6) holds the data and the records to each other.

## How to read it

- One line per entry of each record, in the order of the record:
  `<record>-D<nn>` a deliverable, `<record>-C<nn>` a code entry,
  `<record>-V<nn>` a Verification row, or a witness the record implies.
- **Disposition** of a deliverable or a row: a ticket (the first one listed
  delivers it, the others carry a share), or `not lot 1: <lot>` (no share in
  lot 1: a behaviour of the core or of the state layer, a host witness, a
  later record).
- **A code entry has two answers.** Registry: #47, or `owner decision B1`
  while the refusal has no name. Witness: a ticket (an executable vector of an
  operation), `host-data: <ticket>` (data of a host table, run by no
  operation), `waiver: <lot>` (a written waiver naming the lot that witnesses
  it), or `waits for a name`.
- A ticket named here is the home of the work. Whether its contract may
  freeze is another matter: a note that cites a decision of group B or R
  marks a member that stays `provisional`, and its vectors `blocked`, until
  the owner answers (record 0007, section 6, the state of a contract). The
  decisions are those of "What stays open" in record 0007; A1 to A4, A6, A7,
  W4 and W5 are answered there, B3, C1 and C2 on the design page of #42, B1 and B2 on #78, R3 and R6 on #85, R4, R5, O2, A5 and R2 on #50, R1, R7, R8 and O3 on #60, and N1 to N4 on #173. A bare R1 to R8 names a decision of group R of
  record 0007; a residual risk of record 0005 is written "risk R*n*".
- "No lot 1 oracle" in a note: the vector is entered with `seen_red: null`;
  its mutation is a mutation of the core, owed by lot 2.
- #40 (record 0007), #41 (tools and measures), #48 (lock, coverage and the
  state of a contract), #62 (the close) and #63 (the allow-list entries) are
  the first ticket of no line: they deliver the means. #42 is a design issue
  and delivers no entry.

## Counts

| Record | Deliverables | Codes | Vectors | Lines |
|---|---|---|---|---|
| 0001 | 21 | 1 | 13 | 35 |
| 0002 | 40 | 32 | 31 | 103 |
| 0003 | 22 | 31 | 20 | 73 |
| 0004 | 9 | 7 | 9 | 25 |
| 0005 | 18 | 4 | 20 | 42 |
| 0006 | 21 | 15 | 25 | 61 |
| Total | 131 | 90 | 118 | 339 |

By disposition, per record:

| Record | Deliverables: ticket | Deliverables: not lot 1 | Vector rows: ticket | Vector rows: not lot 1 | Codes, registry: #47 | Codes, registry: owner decision | Codes, witness: vector | Codes, witness: host data | Codes, witness: waiver | Codes, witness: waits for a name |
|---|---|---|---|---|---|---|---|---|---|---|
| 0001 | 21 | 0 | 7 | 6 | 1 | 0 | 1 | 0 | 0 | 0 |
| 0002 | 40 | 0 | 30 | 1 | 32 | 0 | 32 | 0 | 0 | 0 |
| 0003 | 20 | 2 | 15 | 5 | 31 | 0 | 26 | 1 | 4 | 0 |
| 0004 | 6 | 3 | 4 | 5 | 7 | 0 | 6 | 0 | 1 | 0 |
| 0005 | 16 | 2 | 9 | 11 | 4 | 0 | 4 | 0 | 0 | 0 |
| 0006 | 16 | 5 | 15 | 10 | 15 | 0 | 11 | 0 | 4 | 0 |
| Total | 119 | 12 | 80 | 38 | 90 | 0 | 80 | 1 | 9 | 0 |

The 90 code entries hold 65 distinct named strings (1 of 0001, 29 of 0002 section 11, 23 more of 0003, 1 more of 0004, 11 more of 0006); no entry waits for a name since the owner's answer B1. Entry 0002-C30 groups five strings. By distinct string, taking the first entry that names it: 55 get an executable lot 1 vector, 1 is host data (`effort_unsupported_by_host`), 9 carry a waiver (`redirect_refused`, `role_not_offered`, `provider_id_taken`, `view_unsupported`, `key_binding_mismatch`, `state_locked`, `state_lock_unsupported`, `state_io`, `state_read_failed`).

## Load per ticket

D: deliverables whose first ticket it is. C: distinct code strings whose first executable vector it writes. V: Verification rows whose first ticket it is, with their split by record.

| Ticket | D | C | V | V by record |
|---|---|---|---|---|
| #40 |  |  |  |  |
| #41 |  |  |  |  |
| #43 | 5 |  | 2 | 0003: 1, 0004: 1 |
| #44 | 1 |  | 1 | 0001: 1 |
| #45 | 3 |  | 2 | 0001: 2 |
| #46 | 2 |  | 2 | 0002: 1, 0003: 1 |
| #47 | 26 | registry: 90 entries, 65 strings | 3 | 0001: 1, 0003: 1, 0006: 1 |
| #48 |  |  |  |  |
| #49 | 31 |  |  |  |
| #50 | 15 |  |  |  |
| #51 | 9 |  |  |  |
| #52 | 8 | 1 | 3 | 0001: 1, 0002: 1, 0005: 1 |
| #53 |  |  | 1 | 0002: 1 |
| #54 | 2 |  | 2 | 0001: 1, 0005: 1 |
| #55 | 1 |  | 1 | 0002: 1 |
| #56 | 2 | 15 | 10 | 0002: 9, 0005: 1 |
| #57 | 4 | 12 | 7 | 0002: 5, 0005: 2 |
| #58 | 2 | 9, and 1 as host data | 13 | 0001: 1, 0003: 10, 0004: 2 |
| #59 | 3 | 7 | 17 | 0002: 10, 0005: 4, 0006: 3 |
| #60 | 3 | 7 | 10 | 0006: 10 |
| #61 | 1 | 4 | 5 | 0002: 2, 0003: 2, 0004: 1 |
| #62 |  |  |  |  |
| #63 |  |  |  |  |
| #173 | 1 |  | 1 | 0006: 1 |
| Total | 119 | 55 (and 1 host data, 9 waivers) | 80 | 0001: 7, 0002: 30, 0003: 15, 0004: 4, 0005: 9, 0006: 15 |

## Record 0001 — shape and scope

### Deliverables

| ID | Rule | Item | Disposition | Note |
|---|---|---|---|---|
| 0001-D01 | section 1 rules 1, 5 | Definition of a contract: identifier, schema, rules of evolution, vectors | #47 | One row per contract in `registry/contracts.json` (its record, schemas, operations and codes) and the evolution table; its state, `frozen` or `open`, is computed by #48 and never stored, reductions apart; the vectors come from #46 on |
| 0001-D02 | section 1 rule 2; section 6 | Crate `equipage-contract`, single owner, `serde` only | #43 | The reading of "`serde` only" with the `derive` feature: A2 |
| 0001-D03 | section 1 rule 1; section 6 | Contract and schema identifiers | #47 | Identifier and `typ` constants. The two stored formats are integers by 0006 section 3 and 0002 rule 5.7 |
| 0001-D04 | section 1 rule 3; section 3 rule 2 | Closed registry of error codes, in two forms | #47 | Missing codes: B1; detail names: B2 |
| 0001-D05 | section 1 rule 5; section 3 rules 1 to 5 | `equipage.cli/1`, the command surface | #52, #173 | Designed in #42 part 2; gated by C1 and C2; the verb `org list` in #173 |
| 0001-D06 | section 3 rules 2, 4 | The `version --json` document | #52 | Only `root` and `root_fingerprint` are defined |
| 0001-D07 | section 3 rules 2, 4; 0002 rule 3.1 | Root kind: `test`, `pilot`, `production` | #47, #49, #52 | Closed vocabulary in #47; `kind` of the root schema in #49; the version document in #52 |
| 0001-D08 | section 1 rules 1, 5; section 7 | `equipage.resolved/1` | #50 | Defined in 0003 rules 34 to 38 |
| 0001-D09 | section 1 rules 1, 5; section 2 rule 2 | `equipage.consent/1` | #50 | Defined in 0003 rules 42 to 44 |
| 0001-D10 | section 6; section 1 rule 5 | Schemas of the signed documents | #49 | `equipage.release/1`: name only |
| 0001-D11 | section 6; section 2 rule 2 | The generation file of 0006 | #49 | Schema only: the state layer alone reads and writes it |
| 0001-D12 | section 1 rule 5; section 6 | The applied record of 0002 | #51, #52 | Wire type, schema and round-trip fixtures in #51: it crosses the typed host boundary. Its transport to the binary in #52 |
| 0001-D13 | section 2 rule 2; section 1 rule 5 | The identity input | #50, #52 | The contract `equipage.identity/1`, its wire type and schema in #50; "absence of an identity transport" in #42 part 2 and #52; a Matrix account passes its server name alone (O2) |
| 0001-D14 | section 2 rules 1, 2 | Effects table: what crosses the boundary of the core | #45 | Carried by the vector format: bytes, `input.time`, `build`, trees and environments as data. Operation schemas land before the vectors: #46, #50, #51, #52, #54 |
| 0001-D15 | section 6; section 2 rule 2 | Contract types behind `Endpoint`, `admit()`, `Validity`, `bind()` | #50, #51 | Wire forms only: the verdict and the wire endpoint in #50, the answers of `bind` and of an admission in #51. The runtime `Endpoint` and `Destination` are lot 2, in `equipage-core` (A5) |
| 0001-D16 | section 7; section 8 | First-slice vocabulary: `llm.gateway`, `typed-key`, `resources[]`, `auth[]`, the organisation identifier | #47, #49 | Vocabularies in #47; the members in the profile schema of #49 |
| 0001-D17 | section 8 | No name reserved in advance | #49, #50, #52 | A constraint, held by the "must not" list and the out-of-scope lines; no guard is planned for it |
| 0001-D18 | section 1 rule 5 | Table: which record freezes which contract | #47 | `registry/contracts.json` names the owning record of each contract; its state is computed (#48) |
| 0001-D19 | section 6 | Table: the crates and their closed dependency sets | #43, #45 | Contract crate, measured partition and guard in #43; conformance crate in #45; the four other crates are lot 2 |
| 0001-D20 | section 1 rule 4; section 6 | Conformance vectors and the real-binding rule | #45, #50, #51, #52, #54 | Runner contract and `bindings.json`, with no exclusion list; after C1, the cells of an operation are filled by the ticket that writes its schema (#50, #51, #52, #54); twins and mutations in #46 |
| 0001-D21 | section 8; Verification row 1 | Cross-compilation for the two phone targets | #44 | Only `equipage-contract` exists in lot 1 |

### Codes

| ID | Rule | Code | Registry | Witness | Note |
|---|---|---|---|---|---|
| 0001-C01 | section 3 rules 2, 4; Verification row 6 | `usage_invalid` | #47 | #52 | Named by B1 at rule 4, emitted by the binary; `cli.surface` vectors in #52; designed in #42 part 2 |

### Vectors

| ID | Rule | Row | Disposition | Note |
|---|---|---|---|---|
| 0001-V01 | Verification row 2 | One owner per contract: registry compared both ways | #47 | Lint rule 6 |
| 0001-V02 | Verification row 11; 0003 rule 12 | Not built is not promised: the pair one field apart | #58 | One pair per mechanism of 0003 rule 12, one field apart |
| 0001-V03 | Verification row 3 | One verifier: same verdict and code through both bindings, for the operations the matrix assigns to both | #45, #43 | Expectation format and runner contract (schema of the actual output, then the projection; same-release bytes across bindings) in #45; dependency check in #43; both bindings run from lot 2 |
| 0001-V04 | Verification row 6 | No root or clock option in a release build | #52 | Document and usage refusal; the binaries are lot 2 |
| 0001-V05 | Verification row 7 | No time from a host | #45, #52 | A vector carries its time as data (`input.time`, `requires`); the test surface that receives it is C2, in #52; the guard on adapters is lots 4 and 5 |
| 0001-V06 | Verification row 1 | The core does no I/O | #44, #43 | Cross-compilation is the platform evidence; the absence of `std` and the dependency set are witnessed by the guards of #43; the planted calls are for `equipage-core`, lot 2 |
| 0001-V07 | Verification row 4 | No host branch in the core | not lot 1: lot 2 | "To be written with lot 2"; #43 runs the same guard over the contract crate |
| 0001-V08 | Verification row 5 | The binary reaches nothing and holds no secret | not lot 1: lots 2 and 3a | Trace of the binary |
| 0001-V09 | Verification row 8 | Nothing resident | not lot 1: lots 2 and 3a | Process witness |
| 0001-V10 | Verification row 9 | Never started at a host's start-up | not lot 1: lot 4 | Sepia's egress check |
| 0001-V11 | Verification row 10 | A host works without Equipage | not lot 1: lots 4 and 5 | Each host's own gate |
| 0001-V12 | Verification row 12 | The slice is done | not lot 1: lot 3b | Cross proof |
| 0001-V13 | Verification row 13 | Nothing internal is public | #54 | Lint rule 8 (a clear twin for every payload segment) and the closing rule of every ticket. The two endpoint hosts the public guard refuses: A4 (two exact entries, #63) |

## Record 0002 — trust chain and signed envelope

### Deliverables

| ID | Rule | Item | Disposition | Note |
|---|---|---|---|---|
| 0002-D01 | Notation; 1.12; 3.1; 5.3 | Digest: SHA-384, 96 lowercase hexadecimal digits | #49 | Scalar definition with its accept and reject table (`pattern` rows), judged by lint rule 3 (#45) |
| 0002-D02 | Notation | Time: 20 characters, UTC, a date that exists | #49 | Shape by `pattern`; "a date that exists" is a `calendar` row with no lot 1 oracle |
| 0002-D03 | Notation; 0003 rule 10 | Integer: 1 to 2^53 - 1 | #49 | Range as `value` rows; spelling (an exponent, a fraction) as `lexeme` rows: byte twins in #57, no lot 1 oracle |
| 0002-D04 | Notation; 1.3 | BASE64URL without padding | #49, #56 | Grammar in #49; the byte cases (unused bits, padding) in #56; `keys` and the stored `bundle` as strict as rule 1.3, by R6 |
| 0002-D05 | 1.1 | Table of the five signed kinds: `typ`, schema, role | #47 | Identifier and `typ` constants |
| 0002-D06 | 1.2 to 1.5 | Envelope, format version 1 | #49, #54 | Schema with its accept and reject fixtures in #49; the template that assembles it in #54 |
| 0002-D07 | 1.6 to 1.8 | Protected header: `alg`, `kid`, `typ` | #49 | Schema; the header literal of a recipe is a clear file it validates |
| 0002-D08 | 1.6; 7.5 | Closed list of forbidden header member names, else `other` | #47 | Detail vocabulary; names confirmed under B2 |
| 0002-D09 | 1.8 | Algorithm set: `ML-DSA-87`, `ES384` | #47, #49 | Constant in #47; the header schema in #49 |
| 0002-D10 | 1.9 | Signing input | #54, #41, #53 | Declared per signature and checked against the template roles by lint rule 8 (#54); the two inputs of one signer first by hand in #41; the golden envelope in #53 |
| 0002-D11 | 1.10 | Signature value encodings: 4 627 and 96 bytes | #47, #41, #56 | Constants in #47; measured in #41; vectors in #56 |
| 0002-D12 | 1.11; 3.8 | Size bounds | #47, #57 | Constants in #47; one boundary fixture per bound in #57, its length judged by lint rule 12 (#47) |
| 0002-D13 | 1.11; 0003 rules 9, 11 | Reading rules for bundle, envelope, header, payload | #57 | "Rules 9 to 11 at each layer", as byte operations on a twin; the closed schemas are #49 |
| 0002-D14 | 1.11; 5.4; 6.4 | Date order and maximum lifetimes | #47, #57 | Constants in #47; vectors in #57 |
| 0002-D15 | 2.1 | Signer: one ML-DSA-87 key, one P-384 key | #49 | Inside the root and delegation schemas: `keys`, with its two public keys, is a required member |
| 0002-D16 | 2.2; 2.5 | Signer table and its bounds | #49, #56 | Schema in #49; a delegation's table through `verify/bundle`, a root's through `verify/table` (class per A6), in #56 |
| 0002-D17 | 2.3 | `kid` derivation | #46, #53 | Shape in `derivations.json` (#46); each `kid` assembled from its key segment in the manifest (#53) |
| 0002-D18 | 2.4 | Counting steps a to f | #56 | One fixture per step, and `order` vectors for the sequence a to f |
| 0002-D19 | 3.1 | Root document `equipage.root/1` and root fingerprint | #49, #54 | Schema in #49; the root documents of the two test roots and their fingerprints in #54 (`build.json`); the second root's bundles in #59 |
| 0002-D20 | 3.2 | Delegation `equipage.delegation/1` | #49 | Schema |
| 0002-D21 | 3.3; 0003 rule 2 | What 0002 requires of the profile payload | #57, #49 | Cross-member rules are vectors (#57); the members are in the profile schema |
| 0002-D22 | 3.4 | Snapshot `equipage.snapshot/1` | #49 | Schema |
| 0002-D23 | 3.5 | Release manifest: names only | #47 | Name and `typ` constants |
| 0002-D24 | 3.6 | Bundle `equipage.bundle/1` | #49, #54 | Schema with its fixtures in #49; template in #54 |
| 0002-D25 | 3.7 | Order of work of a verification | #56 | `order` vectors for rule 3.7 and for the counting steps |
| 0002-D26 | 3.9 | Definition of an authentic bundle | #57, #54 | Rule 3.9 in #57; the authentic base bundles in #54 |
| 0002-D27 | 4; 4.1 to 4.7 | Identity input and the answer of `bind` | #50, #51 | Identity input, the contract `equipage.identity/1`: #50. The answer of `bind` (`verified` with its anchor, `declared`): wire type and schema in #51, anchor shape in B3. Vectors of the three answers: #57 |
| 0002-D28 | 5.1 to 5.3 | Versions, the pair, the position, the order | #50, #59 | Position in #50; order vectors in #59 |
| 0002-D29 | 5.4; 5.6 | Import decision: inputs, checks, answers | #59 | Both groups; the answer type is 0006-D11 |
| 0002-D30 | 5.5 | Trust state | #49, #50 | Member of the generation file; the position |
| 0002-D31 | 5.7 | Applied record, `applied_format` 1 | #51 | Wire type, schema, nested entries and round-trip fixtures; a `resources` entry has the six members of 0003 rule 42; the shape of `binding.anchor`: B3 |
| 0002-D32 | 5.8 | Revocation import | #59, #51 | Vectors in #59, by the table of rule 5.8; its answer "`published`, generation `revoked`" in #51 |
| 0002-D33 | 6.1; 6.2 | Verdict object and the validity states | #50 | `cause` and `valid_until` of every state follow rules 6.1 and 6.2 |
| 0002-D34 | 6.3 | Table of state by operation: Apply, Keep, Send | #59, #61 | Apply cells and the "No verdict" row in #59; Send cells in #61 |
| 0002-D35 | 6.4 | Durations and thresholds | #47, #53 | The three maxima and the tolerance in #47; test roots shaped on the role thresholds in #53; renewal and warning periods are not contract constants |
| 0002-D36 | 6.6 | Compiled root floor `snapshot_not_before` | #54, #59 | `build.json` names the floor a run pins (how a test binary receives it: C2); vectors in #59 |
| 0002-D37 | 7.5; 11 | Content of a refusal | #47 | `Refusal` tied to its detail |
| 0002-D38 | 3.1 | Members of `version --json` about the root | #52 |  |
| 0002-D39 | 9.1; 9.3; 9.4 | Sources of independent vectors and the corpus mapping | #55, #53, #54 | Corpora and mapping in #55; test keys and the oracle in #53; generator and envelopes in #54 |
| 0002-D40 | 11 | Codes of section 11 for the closed registry | #47 | 29 names, pinned |

### Codes

| ID | Rule | Code | Registry | Witness | Note |
|---|---|---|---|---|---|
| 0002-C01 | 3.6; 11 | `bundle_invalid` | #47 | #56 | The record names no fixture; rule 3.6 gives the cases. A malformed `root`: rule 3.7, by B1 |
| 0002-C02 | 3.6; 5.7; 8.5; 11 | `root_mismatch` | #47 | #56, #59, #61 | A bundle of another root at a verification and at an import; a record of another root at an admission |
| 0002-C03 | 1.2; 1.3; 11 | `envelope_invalid` | #47 | #56 | Rule names as detail: B2 |
| 0002-C04 | 1.5; 11 | `header_unprotected` | #47 | #56 |  |
| 0002-C05 | 1.6; 7.5; 11 | `header_member_forbidden` | #47 | #56 | A missing or non-string member: 0002-C32 |
| 0002-C06 | 1.11; 11 | `document_too_large` | #47 | #57 | Owned by 0003 rule 9 |
| 0002-C07 | 1.7; 11 | `typ_mismatch` | #47 | #56 |  |
| 0002-C08 | 1.8; 11 | `alg_unsupported` | #47 | #56 |  |
| 0002-C09 | 2.4 a; 11 | `kid_unknown` | #47 | #56 |  |
| 0002-C10 | 2.4 b; 11 | `alg_key_mismatch` | #47 | #56 |  |
| 0002-C11 | 2.4 c; 11 | `signature_duplicate` | #47 | #56 |  |
| 0002-C12 | 2.4 d; 11 | `signer_incomplete` | #47 | #56 |  |
| 0002-C13 | 2.4 e; 1.10; 11 | `signature_invalid` | #47 | #56 | A signature of another length: rule 1.10, by B1 |
| 0002-C14 | 2.4 f; 11 | `threshold_not_met` | #47 | #56 |  |
| 0002-C15 | 2.2; 11 | `signer_table_invalid` | #47 | #56 | Bounds as detail: B2 |
| 0002-C16 | 1.11; 11 | `document_invalid` | #47 | #57 |  |
| 0002-C17 | 3.3; 3.9; 11 | `chain_mismatch` | #47 | #57 |  |
| 0002-C18 | 3.3; 11 | `host_not_delegated` | #47 | #57 |  |
| 0002-C19 | 4; 5.4; 11 | `identity_mismatch` | #47 | #57, #61 |  |
| 0002-C20 | 5.4; 11 | `not_yet_valid` | #47 | #59 | On the root too: rule 5.4 says "no `issued_at`", and the root has one (rule 3.1) |
| 0002-C21 | 5.4; 6.1; 6.3; 11 | `expired` | #47 | #59, #61 |  |
| 0002-C22 | 5.4; 6.6; 11 | `below_root_floor` | #47 | #59 |  |
| 0002-C23 | 1.11; 5.4; 6.4; 11 | `lifetime_exceeded` | #47 | #57, #59 |  |
| 0002-C24 | 5.4; 5.8; 6.3; 11 | `revoked` | #47 | #59, #61 |  |
| 0002-C25 | 5.4; 11 | `version_fork` | #47 | #59 |  |
| 0002-C26 | 5.4; 11 | `rollback` | #47 | #59 |  |
| 0002-C27 | 5.7; 11 | `applied_record_invalid` | #47 | #61 |  |
| 0002-C28 | 6.1; 11 | `clock_regressed` | #47 | #59, #61 |  |
| 0002-C29 | 1.11; 3.3 | `profile_invalid` (owned by 0003 rule 9) | #47 | #57 |  |
| 0002-C30 | 1.11; 11 | `byte_order_mark`, `encoding_invalid`, `json_invalid`, `json_trailing_bytes`, `json_duplicate_name` (owned by 0003 rule 9) | #47 | #57 | Five strings in one entry |
| 0002-C31 | 5.5 | `state_corrupt` (owned by 0006 section 13) | #47 | #60 |  |
| 0002-C32 | 1.6; 11 | `header_member_invalid` | #47 | #56 | Named by B1 in section 11: `alg`, `kid` or `typ` missing or not a string, with that member's name |

### Vectors

| ID | Rule | Row | Disposition | Note |
|---|---|---|---|---|
| 0002-V01 | 1.2 to 1.6 | Restricted envelope | #56 | Container negatives are free-shape recipes: layer `container`, judged in lot 1 for their class, not for their own bytes |
| 0002-V02 | 1.7 | Kind | #56, #57 | The envelope in another place in #56; a payload whose `schema` is another kind's in #57 |
| 0002-V03 | 1.8; 2.4 b | Algorithms | #56 | One fixture per check |
| 0002-V04 | 1.11; 3.9; 6.4 | Sizes, schemas and dates | #57 | A fraction and an exponent are `lexeme` twins; a 30 February is a `calendar` row: neither has a lot 1 oracle |
| 0002-V05 | 2.4 d, e | Hybrid | #56 | Each invalid half keeps its bad signature, declared `fails` |
| 0002-V06 | 2.4 a, c, d, f | Counting by distinct signer | #56 | The `threshold_not_met` fixture is the only one that reaches the last step |
| 0002-V07 | 2.2 | Table bounds | #56 | A delegation's table through `verify/bundle`; a root's through `verify/table`, class per A6 |
| 0002-V08 | 1.10; 2.1 | Encodings | #56 | The forms the record refuses before verification are declared `not-judged` |
| 0002-V09 | 9.1; 9.2; 9.4 | Independent vectors | #55 | "The signer's envelope verifies" waits for the signer, lot 2 |
| 0002-V10 | 3.2; 3.3 | Exact hosts | #57 | One fixture per case. The `name` bound of rule 3.2, counted in Unicode scalar values by R3: `verify/bounds/delegation-name-128-supplementary`, an otherwise valid delegation whose `name` holds 128 supplementary-plane characters (512 bytes of UTF-8), accepted; `verify/bounds/delegation-name-129-supplementary`, its twin with 129, refused with `document_invalid` |
| 0002-V11 | 3.3; 5.2 | Epoch | #57 | With the positive of the row: a first profile under a re-issued delegation |
| 0002-V12 | 3.9 | One organisation per bundle | #57 | One fixture |
| 0002-V13 | 4; 4.1 to 4.4 | Identity | #57 | The three answers of `bind`; the witness through Alpaga's binding and its adapter mutation are lot 5 |
| 0002-V14 | 5.4 first group | Time checks of an import | #59 | One fixture per check; the root's `issued_at` among them |
| 0002-V15 | 5.3; 5.4 second group; 5.6 | Order | #59 | With an `order` vector between the two groups of rule 5.4 |
| 0002-V16 | 3.9; 0006 section 6 point 4 | A stored generation is read whatever its dates | #59 | One group with 0006-V11, 0006-V12 and 0005-V07: expired and read, then replaced by a renewal; one signature byte changed with the file left consistent |
| 0002-V17 | 6.1 to 6.3 | Validity: one test per cell of the table | #59, #61 | Apply cells and the "No verdict" row (before `valid_until`, after it, the clock) in #59; Send cells in #61. The fake gateway is a host witness |
| 0002-V18 | 5.7 | Applied record | #61 | "An invalid applied record" |
| 0002-V19 | 5.4; 6.6 | Compiled floor | #59 | One fixture |
| 0002-V20 | 6.6 | The stated limit of the clock | #59 | A `limit` vector |
| 0002-V21 | 5.8; 6.7 | Revocation import | #59 | A lower snapshot version: `rollback`; an equal one: `unchanged` or `version_fork`, by the table of rule 5.8 (wording of the row: O4), and `rollback` when the pair alone advances (its amendment of 2026-12-29). The fake gateway part is a host witness |
| 0002-V22 | 6.8 | The stated bound | #59 | A `limit` vector |
| 0002-V23 | 7.1 | A refusal applies nothing | #59, #60 | The untouched tree is part of each import expectation (#59); "what a refusal leaves" in #60; the hosts' files are lots 4 and 5 |
| 0002-V24 | 7.2 | No way past a refusal | #52 | The twelve refused inputs of the surface |
| 0002-V25 | 8.1 to 8.5 | Exit: a bundle of another root at an import | #59, #61 | A bundle of the second test root at an import: `root_mismatch`, tree untouched (#59); the send refused after the last snapshot in #61 |
| 0002-V26 | 5.7; 8.5; 0003 rule 41 | Root equality first | #61 | With and without a generation |
| 0002-V27 | 3.5; 8.6 | Release | not lot 1: the later record that defines the release manifest |  |
| 0002-V28 | Verification header; 9.3 | Shape of every witness | #46, #54 | Twin with its declared dependents, mutation list in both directions, permutation sibling: the clear-file share in #46, the recipe share in #54; ten runs of the lint |
| 0002-V29 | 1.9; 2.1; 2.3 | Implied: `kid` derivation and signing input | #53, #46 | Each `kid` assembled from its key segment (shape in #46); the golden envelope rebuilt from two signing inputs with the committed keys (#53), written again as a recipe in #54, which enters the row; the record names no negative |
| 0002-V30 | 3.6; 11 | Implied: bundle container | #56 | The bundle container, as free-shape recipes |
| 0002-V31 | 1.6; 7.5 | Implied: a refusal quotes no unverified content | #56, #47 | Forbidden header members, with `other`, `x5t`, `x5t#S256` and `cty` named |

## Record 0003 — organisation profile and resolved view

### Deliverables

| ID | Rule | Item | Disposition | Note |
|---|---|---|---|---|
| 0003-D01 | rules 1 to 5 | Document schema `equipage.profile/1` | #49 | Open schema: an unknown member is accepted |
| 0003-D02 | rules 9 to 11 | Strict reading: bounds and refusal order | #57, #47 | Vectors in #57; the 32 768 bound among the constants |
| 0003-D03 | rules 12 to 14 | Rules of evolution of the profile | #47, #58 | Evolution table in both forms; one positive and one negative per extension point in #58 |
| 0003-D04 | rules 15, 16 | Identifier grammars | #49 | Scalar tables; a character is a Unicode scalar value, by R3 (0003 rule 10) |
| 0003-D05 | rules 17, 18 | Resource slug | #46 | Shape in `derivations.json`; the stated constant, two 63-character identifiers, the zero-byte pair; the cells of `id.slug` are filled by #50 |
| 0003-D06 | rules 19 to 23 | Type `Endpoint` and its one constructor | #50, #58 | The wire endpoint (three strings) and its schema in #50; vectors in #58. The runtime type and its one constructor are lot 2, in `equipage-core` (A5); an input ending in `/v1/v1` is refused with `endpoint_invalid` (R2) |
| 0003-D07 | rules 24, 25 | Catalogue entry | #49, #50, #58 | Profile schema, view, negatives |
| 0003-D08 | rule 26 | Effort vocabulary, closed and ordered | #47 | Closed, ordered vocabulary |
| 0003-D09 | rule 27; rule 12 | Role, and the three role names of the first slice | #47 | Constants of the first slice, an open list: an unknown role name still validates |
| 0003-D10 | rules 28 to 30 | Effort conversion table, one file per host | #58, #47 | `hosts/<host>/efforts.json`: host data, not a vector; its schema in #47 |
| 0003-D11 | rule 31 | Alias | #49, #58 |  |
| 0003-D12 | rules 32, 33 | Notice | #49, #50 | Bounds witnessed in #58, counted in Unicode scalar values by R3; the `notice` of a resource in the view is present and null when it has none (R4) |
| 0003-D13 | rules 34 to 36, 38 | `equipage.resolved/1` | #50 | An empty `models` is accepted (rules 2 and 9); `core_version` is typed as a string; an unknown `auth` kind stays in the view by its `kind` alone, in its place (R5) |
| 0003-D14 | rule 35 | Invariant of the view across releases | #50, #45 | The next major refused in #50; no vector pins the bytes of a view and the runner validates the actual view first (#45); the witness across two releases is 0003-V17 |
| 0003-D15 | rule 37 | Tool mapping of the view | not lot 1: lots 4 and 5 | Each adapter maps the view itself: `not-data: lots 4 and 5` in the coverage data |
| 0003-D16 | rule 39 | Provider identifier in Sepia: `org-` and the slug | not lot 1: lot 4 | Sepia's adapter and its own record; the slug is #46 |
| 0003-D17 | rule 40 | Entry of the codes into the closed registry | #47 | Spellings accepted with the record; rule names under `profile_invalid`: B2 |
| 0003-D18 | rule 41 | Type `Destination` and the function `admit()` | #51 | `admit()` and the runtime `Destination`, which no deserialisation yields: lot 2. The wire projection of the answer of an admission and the schema of `admit` in #51; vectors in #61; the consents handed in: B3 |
| 0003-D19 | rules 42 to 44 | `equipage.consent/1` | #50 | No `schema` member on the entry; the entry is closed, a member added or changed is a new major |
| 0003-D20 | rules 2 to 4, 27 | Closed vocabularies of the first slice | #47 | `network`, capability, authentication kind, the three empty sets |
| 0003-D21 | rules 6 to 8 | What a profile never carries | #49, #58 | No such member in the schema; the marker absent from the view in #58; the signing lint is lot 2 |
| 0003-D22 | preamble; rules 13, 16, 34, 42 | State format: none defined by this record | #51, #50 | It only constrains the applied record and the `generation` member |

### Codes

| ID | Rule | Code | Registry | Witness | Note |
|---|---|---|---|---|---|
| 0003-C01 | rule 9 | `document_too_large` | #47 | #57 |  |
| 0003-C02 | rule 9 | `byte_order_mark` | #47 | #57 |  |
| 0003-C03 | rule 9 | `encoding_invalid` | #47 | #57 | The record names no example |
| 0003-C04 | rule 9 | `json_invalid` | #47 | #57 | Its one named case is a lone surrogate escape, by R3 |
| 0003-C05 | rule 9 | `json_trailing_bytes` | #47 | #57 |  |
| 0003-C06 | rules 9, 11 | `json_duplicate_name` | #47 | #57 |  |
| 0003-C07 | rules 9, 12, 40 | `profile_invalid` | #47 | #57, #58 | Rule names as detail: B2 |
| 0003-C08 | rule 12 | `schema_unsupported` | #47 | #58, #57 | `equipage.profile/2` in #58; a `schema` of another kind in #57; a missing `schema` is `profile_invalid` by rule 9 |
| 0003-C09 | rule 12 | `must_understand_unknown` | #47 | #58 | A token of bad grammar is `profile_invalid` by rules 9 and 15 |
| 0003-C10 | rule 12 | `enforced_key_unknown` | #47 | #58 |  |
| 0003-C11 | rule 12 | `capability_unknown` (report) | #47 | #58 | Class `report` |
| 0003-C12 | rule 12 | `auth_unknown` (report) | #47 | #58 | Class `report` |
| 0003-C13 | rules 12, 27 | `limit_unknown` (report) | #47 | #58 | Class `report` |
| 0003-C14 | rule 20 | `endpoint_invalid` | #47 | #58 | Eleven constructor negatives |
| 0003-C15 | rule 22 | `endpoint_not_canonical` | #47 | #58 | Profile-level: a correctly signed `root` with a trailing slash |
| 0003-C16 | rule 22 | `host_not_listed` | #47 | #58 | With the delegation listing the host, so that `host_not_delegated` accepts |
| 0003-C17 | rule 23 | `redirect_refused` | #47 | waiver: lots 4 and 5 | Class `host` |
| 0003-C18 | rules 28, 29, 40 | `effort_unsupported_by_host` | #47 | host-data: #58 | In the effort tables; no operation runs it, the witness is each host's |
| 0003-C19 | rule 37 | `role_not_offered` | #47 | waiver: lots 4 and 5 | Class `host` |
| 0003-C20 | rule 39 | `provider_id_taken` | #47 | waiver: lot 4 | Class `host` |
| 0003-C21 | rule 41 check 5 | `resource_unknown` | #47 | #61 |  |
| 0003-C22 | rule 41 check 6 | `destination_mismatch` | #47 | #61 |  |
| 0003-C23 | rule 41 check 7 | `consent_required` | #47 | #61 |  |
| 0003-C24 | rule 41 check 1 | `root_mismatch` (owned by 0002) | #47 | #61 |  |
| 0003-C25 | rule 41 check 2 | `state_conflict` (owned by 0006) | #47 | #60, #61 |  |
| 0003-C26 | rule 41 check 2 | `clock_regressed` (owned by 0002) | #47 | #61 |  |
| 0003-C27 | rule 41 check 2 | `applied_record_invalid` (owned by 0002) | #47 | #61 |  |
| 0003-C28 | rule 41 check 3 | `expired` (owned by 0002) | #47 | #61 |  |
| 0003-C29 | rule 41 check 3 | `revoked` (owned by 0002) | #47 | #61 |  |
| 0003-C30 | rule 41 check 4 | `identity_mismatch` (owned by 0002) | #47 | #61 |  |
| 0003-C31 | rule 38 | `view_unsupported` | #47 | waiver: lots 4 and 5 | Named by B1 at rule 38, of class `host`: the host's adapter refuses a major it does not know |

### Vectors

| ID | Rule | Row | Disposition | Note |
|---|---|---|---|---|
| 0003-V01 | rules 9 to 11; Verification row 1 | Strict reading | #58, #57 | Canonical positive in #58: the bundle of `example-org` (delegation 4, profile 12, snapshot 9) and its view projection. Negatives in #57; `1e3` is a `lexeme` twin with no lot 1 oracle; the row of a lone surrogate escape (`json_invalid`, by R3) is witnessed in #57 with the others |
| 0003-V02 | rule 12; rule 13; row 2 | Evolution | #58 | The byte-identical stored bundle is 0006-V01 |
| 0003-V03 | rules 7, 36; row 3 | Opaque content reaches no host | #58 | Marker absent from the view; the hosts' files are lots 4 and 5 |
| 0003-V04 | rules 8, 33; row 4 | A display string is text | not lot 1: lots 4 and 5 | Real apply in each tool |
| 0003-V05 | rule 3; row 5 | Private network | not lot 1: lots 4 and 5 | Test installation and fake gateway |
| 0003-V06 | rules 19 to 22; row 6 | One constructor | #58 | Positives (a trailing slash and a final `/v1` among them) with their three strings; eleven constructor negatives; the twelfth of the row is the profile-level `endpoint_not_canonical`. The two hosts the public guard refuses: A4 (two exact entries, #63), written in clear after #63. The two URL parsers: E3 |
| 0003-V07 | rule 22; row 7 | Exact comparison | #58 | `endpoint.equal`; "another port" keeps its vector with an authored mutation entry |
| 0003-V08 | rule 41; row 8 | Admission | #61 | One fixture per check, one field from its twin |
| 0003-V09 | rules 42 to 44; row 9 | Consent | #61, #52 | The five rows of rule 43; the consent given as an option is the usage refusal of #52 |
| 0003-V10 | rule 23; row 10 | No redirect | not lot 1: lots 4 and 5 | Each real client |
| 0003-V11 | rules 24, 25, 27; row 11 | Mandatory metadata | #58 | Negatives are profile vectors; the positive is Sepia's, lot 4 |
| 0003-V12 | rules 26 to 30; row 12 | Efforts | #58 | The tables are host data; the witness is each host's |
| 0003-V13 | rules 27, 28; row 13 | An absent effort | #58 | The "no effort" row of each table; the witness and its mutation are the hosts' |
| 0003-V14 | rules 17, 18, 39; row 14 | Slug and provider identifier | #46 | The provider-identifier half is lot 4 |
| 0003-V15 | rule 39; row 15 | Reserved prefix | not lot 1: lot 4 | Sepia's own command |
| 0003-V16 | rules 35, 36; row 16 | Tool-neutral view | #43 | The source guard over the contract crate; byte identity across the bindings of one release is a clause of the runner contract (#45), run from lot 2 |
| 0003-V17 | rule 35; row 17 | The view across two releases | not lot 1: after a first release (lot 2 and later) | The runner validates the actual view against its schema, where `core_version` is required, before it compares the projection |
| 0003-V18 | rule 31; row 18 | Aliases | #58 | Each case is refused by a rule of rule 31; the chain has no guard of its own (O4) |
| 0003-V19 | rule 40 | Implied: every code of rule 40 in the registry | #47 |  |
| 0003-V20 | rules 2, 10, 12, 15, 22, 27, 32, 37 | Implied: rules with a code or a bound and no witness | #58 | The label bound, the notice text and language code, a repeated resource `id`, `host_not_listed`; the bounds counted in Unicode scalar values, by R3 |

## Record 0004 — one key per tool

### Deliverables

| ID | Rule | Item | Disposition | Note |
|---|---|---|---|---|
| 0004-D01 | rule 11; 0003 rules 2, 4 | Authentication kind `typed-key` | #47, #49 | Vocabulary in #47; the profile schema in #49 |
| 0004-D02 | Decision table; rule 9 | The "same destination" predicate, three cases | #58 | Cases 1 and 3 ("the cross-kind cases"); case 2 and its `api` half are host data with no tool-neutral form |
| 0004-D03 | rule 3; rule 8 | `equipage.cli/1`: what the surface must not have | #52 | No key verb, option or stream; no consent option |
| 0004-D04 | rule 3; 0003 rules 6, 7, 36, 44 | No member for a key in any document | #49, #50, #51 | No member for a secret credential, a tool's key or its digest in the profile, the view, the consent entry, the generation file or the applied record. The signing public keys of 0002 rule 2.1 are required members and are not concerned |
| 0004-D05 | rules 2, 3 | `equipage-contract` links no keychain library | #43 | The closed dependency set |
| 0004-D06 | rules 5, 7 to 9 | The binding of a key to a destination | not lot 1: lots 4 and 5 | In each host's store; the record defines no format. Not the `binding` member of the applied record |
| 0004-D07 | rule 6 | The site table | not lot 1: lots 4 and 5 | It names hosts: `not-data: lots 4 and 5` in the coverage data |
| 0004-D08 | rule 8 | The timeline table around a move | #61 | The moved destination, by the rows of rule 8 as accepted |
| 0004-D09 | table of three words; rule 10 | Local erasure, suspension of use, revocation at the issuer | not lot 1: lots 4 and 5 | A rule on each tool's texts |

### Codes

| ID | Rule | Code | Registry | Witness | Note |
|---|---|---|---|---|---|
| 0004-C01 | rule 6; Verification row "Sepia at use" | `key_binding_mismatch` | #47 | waiver: lots 4 and 5 | Named by B1 at rule 6, of class `host`: the comparison is host code |
| 0004-C02 | rule 8; Verification row "Host move" | `usage_invalid` (owned by 0001) | #47 | #52 | A consent given to the binary; named by B1 at rule 8 |
| 0004-C03 | rules 6, 8 | `revoked` (owned by 0002) | #47 | #61 |  |
| 0004-C04 | rule 6 | `expired` (owned by 0002) | #47 | #61 |  |
| 0004-C05 | rule 8 | `consent_required` (owned by 0003) | #47 | #61 |  |
| 0004-C06 | Decision table | `endpoint_invalid` (owned by 0003) | #47 | #58 |  |
| 0004-C07 | rule 11 | `auth_unknown` (owned by 0003) | #47 | #58 |  |

### Vectors

| ID | Rule | Row | Disposition | Note |
|---|---|---|---|---|
| 0004-V01 | rule 6 | Bound key, checked at use | not lot 1: lots 4 and 5 | The fixture pair (two generations one `root` apart) is the moved destination of #61 |
| 0004-V02 | Decision; 0003 rule 22 | The path counts | #58 | Same fixture as 0003-V07 |
| 0004-V03 | rule 8 | Host move | #61, #52 | The moved destination in #61; the consent option in #52 |
| 0004-V04 | rule 9 | Hand-entered address | #58 | The cross-kind cases; the `api` case is Sepia's |
| 0004-V05 | rule 7 | Sepia's writer | not lot 1: lot 4 |  |
| 0004-V06 | rule 6 and its exception | Sepia at use | not lot 1: lot 4 | Reuses the `admit` fixtures of #61 |
| 0004-V07 | rules 2, 3 | Equipage holds no secret | #43, #49, #52 | Dependency check, schemas without a member for a tool's key, a surface without a key verb; the marker run needs the binary and both stores |
| 0004-V08 | rules 1, 4 | Independence of the stores | not lot 1: lots 4 and 5 |  |
| 0004-V09 | table of three words; rules 8, 10 | Suspension is not erasure | not lot 1: lots 4 and 5 | Reuses the raised-floor fixture of #59 |

## Record 0005 — threat model

### Deliverables

| ID | Rule | Item | Disposition | Note |
|---|---|---|---|---|
| 0005-D01 | rule 5; rule 3 | `version --json`: `root` and `root_fingerprint` | #52 |  |
| 0005-D02 | rule 5; Options B | Argument grammar: inputs a release artefact must not accept | #52 | The twelve refused inputs of the surface |
| 0005-D03 | rule 5, table | Table of the eight trust-decision inputs | #52 | The "refused form" column; the "fixed by" column is lot 2 |
| 0005-D04 | rule 5, row "The root" | Root type with a single constructor | not lot 1: lot 2 | It returns the compiled constant; the record names no crate; lot 1 keeps the root kind and fingerprint scalars |
| 0005-D05 | rule 1 T1; rule 3; rule 5 | Identity input; answers `verified` and `declared` | #50, #51 | Identity input in #50; the answers in #51 (0002-D27) |
| 0005-D06 | rule 1 T1, T2 | Validity state set | #50 |  |
| 0005-D07 | rule 1 T8; rule 3 | `Destination`, built by `admit()` only | #51 | Echo of 0003-D18: the wire projection only; vectors in #61 |
| 0005-D08 | rule 3; rule 5; rule 2.4 | Key of a consent, and where a consent may never stand | #50, #52, #49 | Entry in #50; no option in #52; no member in the closed generation file |
| 0005-D09 | Assets; rule 5; rule 1 T3, T7 | State location derived from the compiled root | #60, #49 | As trees described as data and the `root` member; the derivation itself is lot 2 |
| 0005-D10 | rule 2.3; rule 2.5 | No verdict member in the stored state | #49 | The seven members of the closed generation file |
| 0005-D11 | rule 3; rule 1 T1; risks R1, R14 | Applied record kept past a sign-out; conflict reason `behind` | #51, #60 | The applied record in #51; the reason `behind` in #60. Where a tool stores it is lots 4 and 5 |
| 0005-D12 | rule 1 T1 to T3; rule 2.3 | Constants and bounds 0005 relies on | #47 | All owned by 0002 |
| 0005-D13 | Assets; rule 1 T2; rule 2.3 | Exact hosts in the delegation | #49, #57 |  |
| 0005-D14 | rule 1 T2; rule 5; rule 6.5; rule 7 | What profile v1 and the bundle have no member for | #49 |  |
| 0005-D15 | rule 2.2; rule 4.1; rule 7 | Wording constraints on every text of Equipage | #43 | `contract-sources` refuses "tamper-proof" and "secure store" in sources, schemas and registries |
| 0005-D16 | rule 5; rule 1 T4 | No Cargo feature for the root or the clock; vectors outside any application's graph | #43, #45 | "A feature table planted" is seen red |
| 0005-D17 | rule 5, last paragraph | Vectors that fix a time: where they run | #45, #52 | `input.time` in the format; the test surface that takes it: C2, #52 |
| 0005-D18 | rule 1; rule 8 | Identifiers of adversaries and of residual risks | not lot 1: no lot, labels of the record | Members of no contract |

### Codes

| ID | Rule | Code | Registry | Witness | Note |
|---|---|---|---|---|---|
| 0005-C01 | Verification row 14; rule 1 T1 | `expired` (owned by 0002) | #47 | #59 |  |
| 0005-C02 | rule 8, risk R15 | `clock_regressed` (owned by 0002) | #47 | #59 |  |
| 0005-C03 | rule 8, risk R14; rule 2.5 | `state_conflict`, reason `behind` (owned by 0006) | #47 | #60 |  |
| 0005-C04 | rule 5; Verification row 13 | `usage_invalid` (owned by 0001) | #47 | #52 | Named by B1 at rule 5 |

### Vectors

| ID | Rule | Row | Disposition | Note |
|---|---|---|---|---|
| 0005-V01 | rule 1 T1; row 1 | Hybrid signature | #56 | Rows "Hybrid" and "Counting" of 0002 |
| 0005-V02 | rule 1 T1; rule 2.5; row 2 | Anti-rollback | #59, #60 | Rows "Order" and "A disappearance is a conflict" |
| 0005-V03 | rule 1 T1; rule 3; row 3 | Identity | #57 | The `bind` answers; the witness is Alpaga's, lot 5 |
| 0005-V04 | rule 1 T1, T2; row 4 | Validity | #59, #61 | Cells: 0002-V17 |
| 0005-V05 | rule 1 T2; rule 2.3; row 5 | Exact hosts | #57 |  |
| 0005-V06 | rule 1 T2; rule 3; row 6 | Key bound to destination | not lot 1: lots 4 and 5 | Two fake gateways and a real client; the contract side is the fixtures of #61 |
| 0005-V07 | rule 2.3; row 7 | Stored bundle re-verified | #59 | Same group as 0002-V16 |
| 0005-V08 | rule 2.2; rule 2.3; risk R1; row 8 | Stated limit: an earlier authentic generation put back with the tool's record, acceptance expected | #59 | A `limit` vector: an earlier authentic generation put back with the tool's record, acceptance expected |
| 0005-V09 | rule 1 T5; rule 3; row 9 | Sepia's denies | not lot 1: lot 4 |  |
| 0005-V10 | rule 3; rule 5; row 10 | The program started | not lot 1: lot 4 |  |
| 0005-V11 | rule 3; row 11 | Strict mounts | not lot 1: lot 4 |  |
| 0005-V12 | rule 1 T7; rule 2.1; row 12 | Ownership and mode | not lot 1: lots 2 and 3a | The file-system layer; its data part (modes, links) is 0006-V15 |
| 0005-V13 | rule 5; rule 3; row 13 | Inputs not selectable | #52 | The payload gate is lot 4 |
| 0005-V14 | rule 5; row 14 | No time from a host | not lot 1: lot 2, then lots 4 and 5 | In-process binding and the guard on each adapter |
| 0005-V15 | rule 1 T8; row 15 | No redirect | not lot 1: lots 4 and 5 |  |
| 0005-V16 | rule 6.5; row 16 | Peer verification | not lot 1: lots 4 and 5 |  |
| 0005-V17 | rules 6.1 to 6.4; row 17 | Measured group | not lot 1: the network gate | A live measure |
| 0005-V18 | rule 6.6; row 18 | Transport inputs | not lot 1: the network gate | A review gate, no test |
| 0005-V19 | rule 1 T4; rule 4; row 19 | Release channel | not lot 1: the later record that defines the release manifest |  |
| 0005-V20 | rule 1 T9; row 20 | Nothing internal in public | #54 | Same as 0001-V13 |

## Record 0006 — shared state protocol

### Deliverables

| ID | Rule | Item | Disposition | Note |
|---|---|---|---|---|
| 0006-D01 | section 3 | Generation file `generation.json`, format 1 | #49 | Schema only. The base64 of `bundle` as strict as 0002 rule 1.3, by R6; the organisation of the stored bundle compared with the directory, by R1 |
| 0006-D02 | section 3 point 4; section 10 | `trust` object: the position | #49, #50 |  |
| 0006-D03 | section 10; section 7 step 9 | Answer member `generation` | #50 |  |
| 0006-D04 | section 2 points 3, 5, 6 | State directory layout | #60, #45 | Trees as data: the form in #45, the layouts in #60 |
| 0006-D05 | section 2 point 3 | `<root>` path component | #49 | The digest scalar |
| 0006-D06 | section 2 point 4 | `<org-id>` path component, checked again by the state layer | #49 | The grammar; the check is lot 2, its code is `state_org_invalid` (0006-C12), its vector is 0006-V23 |
| 0006-D07 | section 2 points 1, 2 | Base directory rule | not lot 1: lot 2 | `equipage-host-std`; its vector is 0006-V22 |
| 0006-D08 | section 3 | Size and length bounds: 262 144, `writer` 64, `state_format` 1 | #47 | 262 144, `writer` 64, `state_format` 1; the code of a file over its bound: `document_too_large`, by B1 |
| 0006-D09 | section 4 points 1 to 4 | Permission modes and trust predicates | not lot 1: lot 2 | Its data part is 0006-V15 |
| 0006-D10 | section 5 | Lock contract, 10 seconds | not lot 1: lot 2 |  |
| 0006-D11 | section 6 point 2; section 7 steps 5, 9 | Answers of a read and of a publication | #51 | `absent`, `published` (with the `revoked` statement), `unchanged`, the step and the uncertainty of `state_io`: wire types and schemas; names in B3 |
| 0006-D12 | section 7, opening | Publication inputs | #52, #50, #51 | Transport to the binary in #52; the identity input in #50; the applied record in #51 |
| 0006-D13 | section 7 steps 1 to 9; section 8 | Publication steps | not lot 1: lot 2 | The step numbers are the detail of `state_io` |
| 0006-D14 | section 7; section 5 point 4 | What a refused writer may leave | #60 | One fixture per case of section 7 |
| 0006-D15 | section 10 | Continuity classes and conflict reasons | #51, #60, #47 | The class as an answer type in #51 (`{ class, renewal }`, by the owner's answer B3 on #42; a read in conflict is a refusal with its reason); vectors of the seven rows of the table of section 10 (four classes, and the conflict with its three reasons) in #60; reasons as a detail in #47 |
| 0006-D16 | section 13 | Twelve codes: eleven state codes, and `document_too_large` reused from 0002 | #47 |  |
| 0006-D17 | section 9 | Format version rules | #47, #60 | Evolution table; "the format row". `0` is `state_format_unsupported` by section 3 point 1; `1.0` and `1e0` are `state_corrupt` by section 3 point 6, by R7 |
| 0006-D18 | section 6 point 6 | Light read answers | not lot 1: lots 4 and 5 | Read by the host's own code; the record gives the answers no identifier |
| 0006-D19 | section 10; section 11 point 3 | Applied record, as 0006 constrains it | #51 | Where a tool stores it is lots 4 and 5 |
| 0006-D20 | section 11 | What the shared state holds and never holds | #49 | The closed schema |
| 0006-D21 | section 6 point 7 | The list of the organisations of the shared state | #173 | Its answer, its schema and its document; the enumeration is lot 2 |

### Codes

| ID | Rule | Code | Registry | Witness | Note |
|---|---|---|---|---|---|
| 0006-C01 | section 2 point 2; section 13 | `state_dir_unavailable` | #47 | #60 | See 0006-V22; a publication under a `$HOME` that does not exist, by R8, is owed by lot 2 |
| 0006-C02 | section 4; section 13 | `state_dir_untrusted` | #47 | #60 | Modes and links are data, see 0006-V15; a second user is not |
| 0006-C03 | section 5; section 13 | `state_locked` | #47 | waiver: lot 2 | Needs a held lock |
| 0006-C04 | section 5 point 4; section 13 | `state_lock_unsupported` | #47 | waiver: lot 2 | The record names no witness |
| 0006-C05 | section 3; section 9; section 13 | `state_format_unsupported` | #47 | #60 | The format is judged first: section 3 point 1 |
| 0006-C06 | section 3; section 9; section 13 | `state_corrupt` | #47 | #60 |  |
| 0006-C07 | section 10; section 13 | `state_conflict` | #47 | #60 |  |
| 0006-C08 | section 7; section 13 | `state_io` | #47 | waiver: lot 2 | Fault injection |
| 0006-C09 | section 7 step 1 | `revoked` (owned by 0002) | #47 | #59 |  |
| 0006-C10 | Verification row 13 | `version_fork` (owned by 0002) | #47 | #59 |  |
| 0006-C11 | section 10 point 3 | `rollback` (owned by 0002) | #47 | #59 |  |
| 0006-C12 | section 2 point 4; section 13 | `state_org_invalid` | #47 | #60 | Named by B1 in section 13; see 0006-V23 |
| 0006-C13 | section 3; section 13 | `document_too_large` (owned by 0002) | #47 | #60 | Named by B1 in section 13: the generation file over 262 144 bytes, refused by the state layer |
| 0006-C14 | section 6 point 5; section 13 | `state_position_changed` | #47 | #60 | Named by the owner's answer on #51: an apply whose position changed since the tool's read |
| 0006-C15 | section 6 point 8; section 13 | `state_read_failed` | #47 | waiver: lot 2 | Named by the owner's answer on #173. Fault injection |

### Vectors

| ID | Rule | Row | Disposition | Note |
|---|---|---|---|---|
| 0006-V01 | sections 1, 6, 7; row 1 | A generation is whole | #60 | The positive: a stored bundle byte for byte equal to the input, with its trust state; the negative needs a seam, lot 2 |
| 0006-V02 | section 5; section 7 step 4; row 2 | Two writers, two versions | #60 | The sequences 12 then 13 and 13 then 12, as `steps`; the stopped writer is lot 2 |
| 0006-V03 | section 5 points 4, 5, 9; row 3 | The lock is released with its last descriptor | not lot 1: lots 2 and 3a | Process kill |
| 0006-V04 | section 5 points 8, 9; row 4 | The lock orders threads and is not inherited | not lot 1: lot 2 | Threads and a system-call trace |
| 0006-V05 | section 5 point 7; row 5 | Nothing is started or awaited under the lock | not lot 1: lot 2 | A source guard |
| 0006-V06 | sections 5, 6, 7, 8; row 6 | Recovery at each step | #60 | An orphan temporary file in the starting tree; the ended process is lot 2 |
| 0006-V07 | section 7 steps 6 to 8; row 7 | What is flushed, in order | not lot 1: lot 2 | A system-call trace |
| 0006-V08 | sections 3, 9; row 8 | Format refused without change | #60 | "The format row" |
| 0006-V09 | section 9 points 2, 3; row 9 | Two versions, from the second format on | not lot 1: when a second format is frozen | No fixture can exist today |
| 0006-V10 | section 3 points 2, 3, 6; row 10 | Strict file | #60 | One fixture per refusal of section 3, a lone surrogate escape (`state_corrupt`, by R3) among them; the bundle of another organisation (`state_corrupt`, by R1) |
| 0006-V11 | section 6 point 4; section 14; row 11 | Stored bytes are authenticated again | #59 | Same group as 0002-V16 |
| 0006-V12 | section 6 point 4; section 7 step 4; row 12 | An expired generation is read and replaced | #59 | Same group as 0002-V16 |
| 0006-V13 | sections 3, 7, 10; row 13 | One identity | #59, #60 | Through 0002 rules 5.4 and 5.6: re-signed variants keep their payload digests (#59); the class `in-sync` of a generation whose bytes differ from the record's hint in #60 |
| 0006-V14 | section 6 point 5; row 14 | Read again before a tool's own writes | not lot 1: lots 4 and 5 | Each adapter |
| 0006-V15 | section 4; row 15 | Permissions and handles | #60 | Modes and a link in place of a directory, as tree data; another user and the rename under an open handle are lot 2 |
| 0006-V16 | section 4 point 4; section 14; row 16 | The rename between two writers | not lot 1: lots 2 and 3a | Two processes, a second user |
| 0006-V17 | section 10; row 17 | A disappearance is a conflict | #60 | The seven rows of the table; a position that forks from the record is `diverged`, whatever its versions, by O3 |
| 0006-V18 | section 7; section 5 point 4; row 18 | What a refusal leaves | #60 | The `state_locked` case needs a held lock: lot 2 |
| 0006-V19 | section 2 point 6; section 11; row 19 | Nothing but the generation is shared | not lot 1: lot 3b |  |
| 0006-V20 | Verification row 20 | One state for two tools | not lot 1: lot 3b |  |
| 0006-V21 | section 13 | Implied: the twelve codes in the registry, with the reason of `state_conflict` and the detail of `state_io` | #47 |  |
| 0006-V22 | section 2 points 1, 2 | Implied: the base directory from the environment alone, or refused | #60 | The environment as data; `state_dir_unavailable`; a base that is determined and absent, created by a publication, by R8 |
| 0006-V23 | section 2 point 4 | Implied: the state layer checks the organisation identifier itself | #60 | Its refusal is `state_org_invalid` (0006-C12) |
| 0006-V24 | section 6 point 6 | Implied: the light read gives one of three answers | not lot 1: lots 4 and 5 | The host's own code, no binding of Equipage |
| 0006-V25 | section 6 point 7 | Implied: the list names every organisation once, whole or refused | #173 | The order, the refused entry beside a sound one, the names left alone; that no lock is taken, no other root opened and the time read once, and an enumeration that fails, are lot 2 |
