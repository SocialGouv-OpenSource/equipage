# 0001 — Shape and scope

Status: Accepted by the owner on 2026-12-23, as written: what this record marks as proposed is accepted with it. Amended on 2026-12-23: rules 1.4, 1.5, 2.2 (the rows "HTTP to the gateway", "Consent" and "Identity") and 3.2, and the Verification rows "One verifier" and "No time from a host", by the owner's answers on #42. Amended on 2026-12-24: section 3 rule 4, by the owner's answer B1 on #78, recorded in decision record 0007. Amended on 2026-12-26: section 1 rule 2, by the owner's answer A5 on #50, recorded in decision record 0007. Amended on 2026-12-26: sections 7 and 8, by the owner's acceptance of decision record 0008 on #103. Amended on 2026-12-26: section 1 rule 5 and section 6, by the owner's answer on the identity input on #50, recorded in decision record 0007. Amended on 2026-12-26: section 3 rules 2 and 4, by the owner's answers on the plan of #52, recorded in decision record 0007. Amended on 2026-12-26: section 1 rules 1 and 2, and section 2 rule 3, by the owner's answer on #130. Amended on 2026-12-30: section 2 rule 2 (the row "Reading a profile bundle"), section 4 rule 2, section 8 and one open question, by the owner's acceptance of decision record 0009 on #164. Amended on 2026-12-30: section 3 rule 2, by the owner's answers on #173, recorded in decision record 0007.

This record fixes what Equipage is made of, what its first slice builds, and
what it refuses to build or to promise. The key words MUST and MUST NOT are
used as in BCP 14 ([RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html),
section 2, read 2026-12-22): only in capitals, only for what an
implementation is held to.

## Context

Alpaga, Sepia, iterion and an organisation's model gateway are each
configured by hand, and none knows the others exist. Three facts make a
parent component necessary now:

- Alpaga's digest feature has its user type a gateway address, a key and a
  model. Its plan postpones a preset fed by an external source and reserves
  one structure and one write path for it (as reported by the plan of
  Equipage; not re-read in Alpaga's tickets).
- A gateway address moves and model names drift: any value copied into a tool
  breaks at the next move.
- Nothing of an organisation's gateway may appear in a public repository, so
  the configuration has to come from somewhere other than the tools' code
  ([the public-repository rule](../agents/workflow/public-repository.md)).

Equipage answers with a signed organisation profile that configures the tools
without anyone typing an address or a model, then with open contracts on
which bridges between tools are built later.

### What the hosts impose

| Constraint | Where it is read | What it rules out |
| --- | --- | --- |
| Alpaga ships on phones, and a phone application starts no second program | `src-tauri/Cargo.toml` of Alpaga declares iOS and Android target sections, and `src-tauri/gen/` holds `android` and `apple`; the shell plugin of Tauri 2, the framework Alpaga builds on, is "partial" on Android and iOS: "Only allows to open URLs via `open`" | Any shape that works only by starting a helper, and any resident service |
| Sepia reaches nothing on the network when it starts, and proves it | Layout section of Sepia's `CLAUDE.md`: `extensions/offline.ts`, and the check `scripts/egress.mjs` behind `task egress` | A configuration fetched at start-up; a helper that connects |
| Sepia weighed a session-bus name and did not take it | `docs/adr/0002-desktop-application.md` of Sepia, option C1: any peer of the session bus can hand it a folder, "so C1 is not used" | A bus service, for the same reason: every process of the user is a peer |
| Sepia adds no third-party package next to its credentials | Locked decision 1 of Sepia's `CLAUDE.md` | A signature verifier pulled into Sepia as a package |
| Sepia and iterion do not link Rust | Sepia is TypeScript (`gui/`, `extensions/`) and Go (`carrier/`, `desktop/`); iterion is Go | A library as the only delivery form |
| Alpaga takes no new dependency without prior agreement, and its lock lines for TLS and cryptography packages are reserved to its core team | `CONTRIBUTING.md` and `outils/chemins-sensibles.txt` of Alpaga; `tui/moteur/Cargo.toml` compiles the same engine sources with its own manifest, so a dependency is declared twice | A core with a wide dependency set; a second cryptographic stack |
| Alpaga's lock already holds the library the verifier needs | `src-tauri/Cargo.lock` of Alpaga: `aws-lc-rs` 1.20.0, `aws-lc-sys` 0.48.0 (and `ring` 0.17.14) | Nothing; it makes one verifier affordable there. The dependency graph of every target Alpaga's workflows build holds it: [the probe of lot 0](0002-trust-chain-and-signed-envelope.md#probe-of-the-dependency-graph-of-alpaga) |
| Verification of a profile decides what a tool trusts | [decision record 0002](0002-trust-chain-and-signed-envelope.md) | Two implementations: one bundle accepted by one tool and refused by the other is a defect in the trust chain, not a cosmetic difference |

Alpaga was read on 2026-12-22 on its default branch, 57 commits after tag
`v0.4.15`. Sepia was read the same day in a checkout of its default branch,
14 commits after tag `v0.1.0-preview.2`; that commit is not confirmed
published, so every statement about Sepia is read again at the tag Sepia
ships before lot 4 starts
([hosts](../agents/workflow/host-repositories.md#reading-host-source)).
iterion was read at tag `v7.60.0`: its gateway client is Go
(`pkg/backend/compatgw/client.go`).

### Facts looked up

| Fact | Source, read 2026-12-22 |
| --- | --- |
| `signature::ML_DSA_87` and `signature::ECDSA_P384_SHA384_FIXED` are listed without a feature gate; only the context-string methods need `unstable` | [aws-lc-rs 1.20.0, module `signature`](https://docs.rs/aws-lc-rs/1.20.0/aws_lc_rs/signature/index.html) |
| `aarch64-linux-android`, `aarch64-apple-ios` and the two Linux musl targets are built and tested; outside FIPS builds "the only build requirement is a C/C++ compiler"; `wasm32-wasip2` is built and tested with a WASI SDK, and `wasm32-unknown-unknown` is not listed | [aws-lc-rs book, "Platform support"](https://raw.githubusercontent.com/aws/aws-lc-rs/main/book/src/platform_support.md) |
| `tauri-plugin-shell` 2.6.0 declares Android and iOS "partial": "Only allows to open URLs via `open`" | [its manifest, `package.metadata.platforms.support`](https://raw.githubusercontent.com/tauri-apps/plugins-workspace/v2/plugins/shell/Cargo.toml) |
| Clippy's `disallowed-methods` and `disallowed-types` each take a list of fully qualified paths, one method or one type per entry | [Clippy, "Lint configuration"](https://doc.rust-lang.org/clippy/lint_configuration.html) |
| "multiple apps can typically register the same scheme", which makes the receiver indeterminate | [RFC 8252](https://www.rfc-editor.org/rfc/rfc8252.html), section 8.1 |

Not verified: the rules of the two phone operating systems themselves about
starting a program (the framework's own statement is what is recorded above).

## Options considered

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| A. A central service first: the tools ask a configuration server | One place to change a value; revocation is immediate | A service to run, secure and keep reachable before any tool is configured; a public endpoint that knows internal hosts, or an authenticated one that needs an identity no tool has yet; every tool reaches out to be configured | Sepia starts on a workstation and its egress check counts one connection: the check is red and the change cannot land |
| B. A resident daemon or a bus service on the workstation | One process owns state, keys and consent; tools stay thin | Nothing to start on a phone; one process of the user's account concentrates every tool's credentials; a bus answers every peer | Alpaga on a phone has no daemon to talk to, so the phone needs a second design; on the desktop any process of the session asks the service what the tools ask |
| C. One library per language, written from a shared specification | No foreign binary in any host; each host stays in its own language | Two or three signature verifiers and parsers to keep identical for ever; a post-quantum verifier for a TypeScript host is either a third-party package (refused by Sepia) or written by hand | A bundle with a duplicated header is refused by the Rust verifier and accepted by the TypeScript one: Sepia applies a profile Alpaga refused |
| D. The core as a WebAssembly module for hosts that do not link Rust | One verifier, no child process | The cryptographic library is listed for WASI targets built with a WASI SDK, not for the bare `wasm32-unknown-unknown` target, so the host needs a runtime for that target (whether Sepia's has one is not verified); the verifier then runs inside the process that holds the credentials | Sepia would qualify a new runtime path to avoid starting a binary that it can already verify, pin and start itself |
| E. A binary only: every host starts it, Alpaga included | One artefact, one delivery form | The phone cannot follow; Alpaga's desktop would ship and start a helper where a function call is enough | Two code paths in Alpaga, desktop through a helper and phone through nothing |
| **F. Open contracts, a Rust core without I/O, the same code as a binary (chosen)** | One verifier and one resolver; in process where Rust links, a child process where it does not; nothing resident, nothing to reach | Two delivery forms of one code share one state at different versions; a C build in every host's graph; each host must agree to carry it | Alpaga calls the core in its engine, Sepia's launcher starts the binary on the user's click, and both read the same verified profile from the same place |

Doing nothing was also weighed: each tool keeps its manual settings, and a
shared convention is documented. It costs nothing and fixes nothing: the
values still live in three places and break together at the next move.

## Decision

### 1. Open contracts, one owner

1. Every format that crosses the boundary between Equipage and a host, or
   between two hosts, is a **contract**: a versioned identifier
   (`equipage.cli/1`, `equipage.resolved/1`, `equipage.consent/1`), a schema,
   its rules of evolution, and conformance vectors.
2. Every contract has one owner, the crate `equipage-contract`. No other
   crate and no host defines a type, an identifier or an error code of a
   contract. A host in another language takes them from the schemas and the
   vectors published from that crate.

   *Amended on 2026-12-26 by the owner's answer A5, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A type of a contract is its wire form, the record
   its schema describes. A runtime type that a function of `equipage-core`
   builds from a wire form and that carries a guarantee, such as `Endpoint`
   and `Destination` (decision record 0003, rules 19 and 41), lives with
   that function in the core; every identifier, wire member and error code
   it uses stays defined by `equipage-contract`.

   *Amended on 2026-12-26 by the owner's answer on #130:* In these records,
   *contract* alone means a contract of Equipage, and the rules of this
   section govern those. A tool of the table below owns the formats of its
   own interface, its **tool contracts**: their identifiers, schemas, error
   codes, rules of evolution and vectors. Rule 1 does not cover them, also
   when a client of the tool runs inside a host.

   | Tool | Its tool contracts | The interface |
   | --- | --- | --- |
   | Agora, the encrypted exchange component proposed for iterion ([its design](https://github.com/iterion-cloud/iterion/issues/4721)) | `agora.*` | What its clients exchange with each other, with its relay and with a harness, and the signed decisions anyone can verify |

   - A tool enters the table by an amendment of this rule. Its interface is
     one it publishes for any peer, and one that works with Equipage absent.
     An exchange the suite designs between two of its hosts stays a contract
     of Equipage, such as the handoff of decision record 0008, section 2,
     rule 1.
   - A tool contract reuses no contract, schema or `typ` identifier that
     `equipage-contract` defines, and no name that starts with `equipage`.
     Its error codes are read under its own identifier, so one may be
     spelled like a code of Equipage.
   - It signs with keys of its own: decision record 0002, section 2, rule 6,
     keeps the keys of Equipage inside Equipage.
   - A value of such a tool that enters the profile, such as the address of
     its service, takes a form that Equipage owns, with its own record.

   This repository holds no tool contract and no registry row for one, and
   Equipage is on none of their data paths (section 5).
3. The registry of error codes is closed. A host MUST NOT match it with a
   catch-all that maps an unknown code to success or to a default.
4. Every host passes the same conformance vectors, those of every
   operation the binding matrix of decision record 0007 assigns to its
   binding, through its **real binding**: the in-process call for Alpaga,
   the started binary for Sepia. The cells that matrix leaves not assigned
   are named, each with its reason, in decision record 0002, rule 9.3.
   A vector passed through a double proves nothing about the host.

   *Amended on 2026-12-23 by the owner's answer to decision 10 of the design
   page of #42.*
5. A contract is frozen before the code that implements it, and only to the
   extent the first slice consumes it, plus its rules of evolution. The
   records that freeze them:

   | Subject | Record |
   | --- | --- |
   | Trust chain, envelope, freshness, leaving the pilot | [decision record 0002](0002-trust-chain-and-signed-envelope.md) |
   | Profile and resolved view (`equipage.resolved/1`); the endpoint and `admit()`; consent (`equipage.consent/1`) | [decision record 0003](0003-organisation-profile-and-resolved-view.md) |
   | One key per tool | [decision record 0004](0004-one-key-per-tool.md) |
   | Threat model | [decision record 0005](0005-threat-model.md) |
   | Shared state | [decision record 0006](0006-shared-state-protocol.md) |
   | The command surface (`equipage.cli/1`) | Section 3 of this record for its verbs and refusals; its schema is frozen in lot 1, with the transport of the applied record, an inherited descriptor, and the identity input, which the binary always states absent (decision record 0002) |

   *Amended on 2026-12-23 by the owner's answers to decisions 10 and 13 of
   the design page of #42.*

   *Amended on 2026-12-26 by the owner's answer on the identity input,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The identity input is the contract
   `equipage.identity/1`, frozen by
   [decision record 0002](0002-trust-chain-and-signed-envelope.md),
   section 4, rule 1. Its transport to the binary stays the stated absence
   the row of the command surface names.

### 2. A Rust core without I/O

1. `equipage-core` MUST NOT open a file, open a socket, read an environment
   variable, start a process or read a clock. It takes bytes and values and
   returns values.
2. The host supplies every effect:

   | Effect | Who performs it | What the core receives or returns |
   | --- | --- | --- |
   | Reading a profile bundle | The host: a file the user imports, whoever put it on the workstation, or the bytes it fetches from an address (decision record 0009, section 2); standard input for the binary | The exact bytes |
   | Time | `equipage-host-std`, which reads the system clock at each decision. A host's own code never supplies a time (decision record 0005, rule 5) | A time value: the core holds no clock, so its functions take one |
   | Shared state | `equipage-host-std`, the same code in process and in the binary (decision record 0006) | The previous state in, the next state out |
   | HTTP to the gateway | The host's own client | Nothing is sent by the core; it builds the only destination a host that links it may call (`admit()`, decision record 0003, rule 41). A host that starts the binary calls only the stand-in its adapter builds from the answer of `org admit`, after its own consent check (same rule) |
   | The key | The host's own store (decision record 0004) | Never the key |
   | Consent | The host's own store | The core computes what must be consented to (decision record 0003, rule 42); the host records it, and a host that starts the binary compares it in its adapter (decision record 0003, rule 41). No flag of the binary grants consent |
   | Identity | The host: the account it holds, or the stated absence of one | The core calls `bind` inside an import, inside an apply and inside `admit()` (decision record 0002, section 4) |

   *Amended on 2026-12-23 by the owner's answers to decisions 10, 12 and 18
   of the design page of #42.*

   *Amended on 2026-12-30 by the owner's acceptance of
   [decision record 0009](0009-installing-alpaga-the-entry-point.md),
   section 2:* The row "Reading a profile bundle" names the address. The host
   fetches, with its own client; the core and the binary still reach nothing.

3. Signature verification has **one implementation**: a private module of
   `equipage-core`. Inside the graph of an application, `equipage-core` is
   the only crate that names a cryptographic library. A host MUST NOT verify
   an Equipage document by any other code, and MUST NOT act on a document
   the core did not verify.

   *Amended on 2026-12-26 by the owner's answer on #130:* This rule governs
   the documents of Equipage and the crates of this workspace. "What it
   forbids", the Verification row "One verifier" and the row of that name in
   decision record 0007 are read the same way. A host acts on
   a document of a tool of section 1, rule 2, once that tool's own code has
   verified it. That code brings the cryptographic library it needs, and
   never verifies an Equipage document.
4. The core holds no branch on a host's name. What differs between two hosts
   lives in the contract or in that host's adapter.

### 3. The same code as a binary

1. `equipage-cli` builds the binary `equipage`: the core, `equipage-host-std`
   and an argument parser. It adds no behaviour of its own.
2. Verbs of the first slice: `org import -`, `org list`,
   `org status <org-id>`, `resolve <org-id>`, `org admit <resource>`, `org apply <org-id>`,
   `version --json`. The operand `<org-id>` names the organisation, and the
   state layer checks it whatever the caller checked (decision record 0006,
   section 2, point 4). `org admit` reads the applied record and no
   consent, runs the first six checks of decision record 0003, rule 41, and
   answers with the destination's description and the record's entry for
   the resource; `org apply` is how a tool applies a generation (decision
   record 0002, rule 5.7). Each writes one JSON document to standard
   output; every refusal carries a code of the closed registry. `version --json` carries
   two members about the root the binary pins: `root`, the `kind` of the
   compiled root document (`test`, `pilot` or `production`, decision record
   0002, rule 3.1), and `root_fingerprint`.

   *Amended on 2026-12-23 by the owner's answers to decisions 10, 11 and 12
   of the design page of #42.*

   *Amended on 2026-12-26 by the owner's answer on the plan of #52,
   recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* `org apply` takes the position the tool previewed
   as six options after its operand, in this order and each once:
   `--delegation-version <n>`, `--profile-version <n>`,
   `--snapshot-version <n>`, `--delegation-sha384 <digest>`,
   `--profile-sha384 <digest>` and `--snapshot-sha384 <digest>`, each value
   of the grammar of its member of the position (decision record 0002,
   rule 5.3). A position missing, doubled, out of order or outside its
   grammar is `usage_invalid` before any read; a well-formed position that
   changed is `state_position_changed` (decision record 0006, section 6,
   point 5).

   *Amended on 2026-12-30 by the owner's answers on #173,
   recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* `org list` takes no operand and no option. It answers
   the organisations of the shared state (decision record 0006, section 6,
   point 7), so that a tool that applied nothing learns which `<org-id>` to
   hand to the other verbs. It enters `equipage.cli/1`: every other verb and
   its document are unchanged, and a binary released before it answers
   `usage_invalid`, as to any verb it does not know. A host pins the binary
   it carries, so it knows which verbs that binary has.
3. The binary MUST NOT connect to anything and MUST NOT read or write a
   secret store. It links no HTTP client and no secret-store client.
4. A **release build** is every build but the test binary, whichever root
   it pins: the pilot root in the first slice, the production root after
   the ceremony. It MUST NOT accept an option, a file or an environment
   variable that selects a trust root or a clock. Tests use a separately
   named binary whose `version --json` announces `root: "test"`.
   "Production" names a kind of root, never a kind of build.

   *Amended on 2026-12-24 by the owner's answer B1, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The usage refusal is `usage_invalid`, of the closed
   registry. The binary's argument handling answers it, before any read, to
   an argument the verbs of rule 2 do not take and, in a release build, to
   an option, a file or an environment variable that selects a trust root or
   a clock.

   *Amended on 2026-12-26 by the owner's answer on the plan of #52,
   recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The prefix `EQUIPAGE_` is reserved. In every build,
   the test binary included, an environment variable of that prefix that is
   set, even empty, is `usage_invalid` before any read. The state location
   stays the user's input (decision record 0005, section 5).
5. The binary never downloads or updates itself. A host that carries it
   embeds it in its own verified payload, pins it, and starts it on a user's
   action, never at start-up.

### 4. No resident daemon, no central service first

1. No Equipage process outlives the verb or the call that started it. There
   is no listening socket, no bus name, no port, no autostart entry.
2. No tool needs to reach a service to start or to be configured. A profile
   first arrives as a file the user imports, whether the user received it
   or the IT department put it on the workstation. A resolver may come later as an untrusted transport
   (horizon H3); the file import stays.

   *Amended on 2026-12-30 by the owner's acceptance of
   [decision record 0009](0009-installing-alpaga-the-entry-point.md),
   section 2:* The first untrusted transport is an address the host fetches
   from, found by a link the organisation gives. It arrives ahead of the
   resolver, which finds such an address. No tool needs it to start or to be
   configured.

### 5. A registrar, never a broker

Equipage verifies, resolves and plans. It then steps aside: each tool applies
the result with its own writer, keeps its own key, records its own consent and
sends its own requests. Equipage is never on a data path, never holds a
tool's credentials, and never writes a host's files
([what Equipage may do to a host](../agents/workflow/host-repositories.md#what-equipage-may-do-to-a-host)).

### 6. The crates

| Crate | Its single responsibility | Depends on | In an application's graph |
| --- | --- | --- | --- |
| `equipage-contract` | Owns every contract: types, identifiers, the closed registry of error codes, and every schema: `equipage.cli/1`, `equipage.resolved/1`, `equipage.consent/1`; the signed documents `equipage.bundle/1`, `equipage.root/1`, `equipage.delegation/1`, `equipage.profile/1`, `equipage.snapshot/1`, and `equipage.release/1` once a later record defines it (decision record 0002, rule 3.5); the generation file of decision record 0006 and the applied record of decision record 0002 | `serde` only | Yes |
| `equipage-core` | Decides, without I/O: verification (private module), resolution, `Endpoint`, `admit()`, `Validity`, `bind()` | `equipage-contract`, `aws-lc-rs`, `serde_json`, `base64` | Yes |
| `equipage-host-std` | The effects a desktop host needs: paths, the shared state, the system clock; the entry points a host calls, none of which takes a time | The two above, the standard library | Desktop hosts and the binary |
| `equipage-cli` | The binary `equipage` | The three above | It is the binary |
| `equipage-signer` | Produces signed bundles | Not constrained by this record | No |
| `equipage-conformance` | The vectors and their runners | Not constrained by this record | No |

*Amended on 2026-12-26 by the owner's answer on the identity input,
recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* `equipage-contract` owns `equipage.identity/1` too,
the identity input of section 1 rule 5, its type and its schema.

A crate boundary exists only where the dependency set or the platform set
differs. The dependency sets of the two pure crates are closed: every host
pays for an addition, so one is argued as a change to this record, never
slipped into a pull request.

### 7. The first slice: one gateway, two tools

One signed profile configures the organisation's model gateway (its address,
its models, the recommended model and effort) in Alpaga's digest feature
**and** in Sepia, with no address and no model typed. Each tool keeps its own
key in its own store.

- Built: the capability `llm.gateway`, the authentication kind `typed-key`,
  the import of a file, one pilot organisation under a pilot root, Linux.
- iterion gets no adapter: in this slice it is configured by Alpaga, which
  starts it.
- Alpaga's and Sepia's manual settings stay; a host with no profile behaves
  as it does today.

The slice is done when, under Linux and ten runs in a row: a bundle imported
once is announced by both tools with the same organisation, the same pair
of versions (delegation, profile) and the same digest; Alpaga through the iterion release it pins, and Sepia through its own
model client, classifier included, send to the same origin of a local fake
gateway with the expected model and effort; and a tampered bundle leaves the
shared state and Sepia's files identical to the byte.

*Amended on 2026-12-26 by the owner's acceptance of
[decision record 0008](0008-alpaga-the-front-door.md), section 3:* The
second slice brings an organisation's hosted iterion instance to Alpaga,
which is its client, behind the gates of that record's rule 3.8. This slice
stays as written.

### 8. Not built, and not promised

The first slice builds none of the following, and **promises no
compatibility with them**: a field name reserved in advance carries no
semantics, so it guarantees nothing. Each arrives as its own versioned
contract, with its own record.

| Not built | Arrives with |
| --- | --- |
| Tool manifest and local registry | H2 |
| Launch of an MCP server on behalf of another tool | H2 |
| Root rotation; production root | H3 (the exit from the pilot is already decided in decision record 0002) |
| Resolver by e-mail domain; several organisations in use | H3 |
| Cloud identity; an organisation's hosted workflow instance | The second slice (decision record 0008, section 3) |
| Keys minted instead of typed | H4 |
| An enforced tier of settings; a source tier for a bundle the IT department placed; a path on the disk a tool reads without a user's gesture | Its own record, no horizon assigned |
| macOS, Windows | Their own record, no horizon assigned |
| Phones | Their own record. The first slice only cross-compiles the two pure crates for Android and iOS, apart from any application |

What the first slice does keep because it consumes it now: `resources[]`,
`auth[]`, and the organisation identifier in the three places that name what
belongs to an organisation: the path of the shared state, the binding kept
with a tool's key, and the provider identifier in Sepia. The profile's rules
of evolution (decision record 0003) are what protect the future, not field
names.

| Horizon | Delivers | Trigger |
| --- | --- | --- |
| H2 | Tool manifest and registry; a data-driven suite menu in Alpaga; two bridges: iterion's MCP server in Sepia, read-only with an explicit scope, and "open this thread in Sepia" as a visible draft; a trial of Sepia in a tab of Alpaga's shell, beside that handoff; the signed file at an address, by link; Sepia offered by Alpaga | The first slice merged in both tools |
| H3 | Production root; a resolver that finds the address of an organisation's file, in two steps for a file that holds internal hosts (a signed pointer holding none, then the file after authentication); several organisations | The first user outside the pilot, or a second organisation |
| H4 | Minted keys, per tool; a Tchap tool server for agents | For minted keys, an issuer that issues a key to a named tool; for the tool server, the gateway's version and licence known |

*Amended on 2026-12-26 by the owner's acceptance of
[decision record 0008](0008-alpaga-the-front-door.md), sections 2 and 3:*
An organisation's hosted workflow instance and the identity it needs leave
H4 for the second slice, which arrives ahead of H4 behind the gates of that
record's rule 3.8; H2 gains the trial of Sepia in a tab of Alpaga's shell.

*Amended on 2026-12-30 by the owner's acceptance of
[decision record 0009](0009-installing-alpaga-the-entry-point.md),
section 7:* H2 gains the signed file at an address and the offer of Sepia by
Alpaga; the resolver of H3 finds an address, and its two steps are for a file
that holds internal hosts; the trigger of minted keys is an issuer that
issues a key to a named tool. Fetching again from an accepted address needs
no gesture (rule 2.5 there): what stays not built is a path on the disk read
without one.

### 9. Non-goals

Equipage will not be, and no horizon above makes it:

- a daemon or a bus;
- a URL scheme shared by the tools (several applications can register one
  scheme, and which one receives a link is then indeterminate: RFC 8252,
  section 8.1);
- a central index;
- a token-exchange server;
- a writer of another tool's files;
- an installer;
- a source of telemetry.

### 10. Delivery graph and blocking gates

```
Lot 0 repository + records ─▶ Lot 1 contracts + vectors ─▶ Lot 2 core, binary, signer ─▶ Lot 3a proof of the core
      │                                                                                        │
      ├─ gate S ─▶ Lot 4 Sepia ────────────────────────────────────────────────────────────────┤
      └─ gate A ─▶ T1 engine ─▶ T2 destination ────────────────────────────────────────────────┤
                                                                                               ▼
                                                              Lot 3b cross proof ─▶ T3 assistant
```

T1, T2 and T3 are the three steps of lot 5, in Alpaga. Lot 3a proves what
does not depend on a host (a local fake gateway, the binary, a Rust bench
that drives the core as Alpaga will); lot 3b is the definition of done of
section 7.

| Gate | Blocks | Who answers | What is awaited |
| --- | --- | --- | --- |
| Records | Lot 1 | The owner | Acceptance of decision records 0001 to 0006 |
| Profiles repository | Lot 2 | The owner | Where the private profiles repository lives |
| S | Lot 4 | Sepia's maintainers | Agreement to embed the binary in Sepia's payload |
| Classifier | Lot 4 | The owner | The classifier model of the pilot profile |
| A | T1 | Alpaga's core team | The dependency agreement: one request, with the real number of packages it adds |
| Artefact | T1 | The owner | The Equipage repository public, with an immutable artefact Alpaga's CI can fetch |
| Network | T2, and the registration in Sepia | The owner, with the gateway's administrator | The gateway's network position seen from a user's workstation (public or private), DNS, TLS, proxy; and the translation of that position by each tool, qualified on the iterion release Alpaga pins, not on a checkout |
| Alpaga's own tickets | T2, T3 | Alpaga's teams | T2 follows its tickets 1019, 1020 and 1021; T3 follows 1023. Their state was not re-read on 2026-12-22 |
| Outward act | Each one | The owner | An explicit go for any ticket, comment or pull request in a host, and for any name reserved on a registry |

A gate is a ticket on the board that names a role, never an internal
hostname or an internal team ([the board](../agents/workflow/board.md)); the
three tools and their public maintainer groups are named above as what they
are. Work behind a closed gate does not
start "to save time": an agreement refused after the work is a rewrite.

## Consequences

**What it costs.**

- One code runs in two forms at two versions: version N in process in Alpaga,
  version M as a pinned binary in Sepia, on one shared state. The protocol
  and the reader/writer matrix of decision record 0006 exist to pay for this.
- Every host carries a C build (`aws-lc-sys`), phones included once they are
  built. Alpaga's dependency graph already holds it on every target its
  workflows build, Android and iOS among them
  ([the probe](0002-trust-chain-and-signed-envelope.md#probe-of-the-dependency-graph-of-alpaga));
  nothing was compiled to prove it builds there.
- Two agreements are outside Equipage's hands, gates A and S. Without S,
  Sepia has no adapter. Without A, Alpaga has none.
- No daemon means no push. A tool learns of a new profile at the next import
  or the next read of the shared state, and a workstation with no new import
  continues only as long as decision record 0002 allows.
- The binary cannot test a gateway. Reaching the gateway is the host's act,
  with the host's client, to the destination the core admitted.
- A host that can neither link Rust nor start a program is not served.

**What it forbids.** A second verifier, in any language. I/O in the two pure
crates. A branch on a host's name in the core. A network verb in the binary.
A root or clock option in a release build. A key held, moved or read by
Equipage. A host file written by anything but that host's own writer.

**What becomes possible.** A new host is a new adapter written against the
contract, with the vectors as its acceptance test, and without a change to
the core. A phone build of Alpaga uses the same core in process. A third
party can implement a contract without asking. Leaving Equipage is deleting
an adapter: the hosts never stopped working without it.

**What stays open, and who answers.**

| Question | Who answers | Until then |
| --- | --- | --- |
| Whether Alpaga accepts a state directory outside its own data | Alpaga's core team | If refused: one import per tool, said plainly to the user |
| Whether a tool reads a bundle at a fixed path without a user's gesture, and the path of that file | The owner, with Alpaga's core team | Every import is a user's gesture, except fetching again from an accepted address (decision record 0009, rule 2.5); a placed file is imported like any other and gets no standing from its place (decision record 0005, rule 5) |
| The form of the artefact Alpaga depends on (a pinned revision, or a published crate) | The owner and Alpaga's core team, in the dependency request | Gate A stays closed |
| Whether `aws-lc-rs` builds on each of Alpaga's targets with the two features its graph enables, and what that graph becomes with the core in it | Alpaga's own build of each target, on the branch that brings the core in (T1); a target not built there stays open | The graph is resolved and nothing is compiled: [the probe](0002-trust-chain-and-signed-envelope.md#probe-of-the-dependency-graph-of-alpaga) and the "Not verified" of decision record 0002 |
| The shape of the core's API beyond pure functions (whether a helper drives multi-step imports) | Lot 2, in review | Not a contract: hosts depend on the contracts, the adapter on the API of the version it pins |
| Publication of the crates on the public registry | The owner | No registry name is reserved |
| A WebAssembly build | Reopened only by a host that can neither link Rust nor start a program | Not built; the two pure crates stay free of system calls, which keeps it possible |
| Custody of the production root; the data-protection opinion on a preset activation | The owner, with the roles concerned | The pilot root only, no distribution outside the pilot |

## Verification

Each guarantee has a positive and a negative witness. The negative witness
must turn red on its own mutation, and "nothing was observed" counts only
when the normal path was exercised on the same installation. Commands are
run unpiped and their exit code read at once
([the gate](../agents/testing/testing.md#run-the-command-of-the-gate)).

| Guarantee | Positive witness | Negative witness |
| --- | --- | --- |
| The core does no I/O | `equipage-contract` and `equipage-core` compile for `aarch64-linux-android` and `aarch64-apple-ios` in Equipage's CI, apart from any application | A call planted in `equipage-core` for each class (file, socket, environment, process, clock) turns the gate red; so does a dependency added outside the closed set. Clippy's `disallowed-methods` and `disallowed-types` take one path per entry and cannot ban a module, so the dependency check is a separate guard, each seen red alone |
| One owner per contract | The enumeration of error codes and its published registry are compared in both directions | One code removed on either side turns the comparison red, each side in turn |
| One verifier | Every vector the matrix of decision record 0007 assigns to both bindings yields the same verdict and the same code through the in-process binding and through the binary; in an application's graph only `equipage-core` depends on a cryptographic library | A mutation of the verifier turns both bindings red on the same vector; a cryptographic dependency added to another crate of the graph turns the dependency check red |
| No host branch in the core | The Sepia and Alpaga adapters consume the same resolved view | A host's name introduced in `equipage-core` is refused by a guard that reads its sources (to be written with lot 2, and seen red on a planted name) |
| The binary reaches nothing and holds no secret | Every verb runs under a trace that counts connections, after a successful import on the same installation: zero | A connection planted in one verb turns the trace red; an HTTP or secret-store crate added to the binary's graph turns the dependency check red |
| No root or clock option in a release build | `version --json` of the test binary announces `root: "test"`; the release binary of the first slice announces `root: "pilot"` and the pilot root's fingerprint | The test option given to the release binary is a usage refusal; compiling the option into a release build turns a test red |
| No time from a host | Every vector of an operation the matrix of decision record 0007 assigns to both bindings yields the same verdict through the binary and through the in-process conformance harness, a test target outside the application's graph; a vector of an operation assigned to one of them runs through that one alone, and a binary host's consent check through its adapter's own witness (decision record 0003, rule 41) | A host adapter that names a time-taking function of `equipage-core` turns the guard on its sources red, seen on a planted call (decision record 0005) |
| Nothing resident | After each verb, no process started by it remains and no socket listens | A verb made to leave a child behind turns the witness red |
| Never started at a host's start-up | Sepia's egress check starts its GUI server under a trace and counts no start of the binary | The check's own self-test plants one start and must fail on it |
| A host works without Equipage | Each host's own gate is green with no profile present, and its manual settings are still offered | A profile-only code path that removes the manual entry fails the host's own tests |
| Not built is not promised | A profile carrying an unknown capability still configures the gateway and reports the capability as ignored | Its twin, one field apart: an unknown key marked as required is refused, and configures nothing |
| The slice is done | The cross proof of section 7, ten runs | The tampered bundle: shared state and Sepia's files compared byte for byte, before and after |
| Nothing internal is public | `task check` and `task publish:check` on the exact commits | A value of the private deny-list planted in a fixture turns the publish check red |

The live layer (a real host, a real profile) runs in no CI job: a report says
which target ran, or writes "not re-proven".
