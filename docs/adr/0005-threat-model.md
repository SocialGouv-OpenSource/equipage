# 0005 — Threat model

Status: Accepted by the owner on 2026-12-23, as written: what this record marks as proposed is accepted with it. Amended on 2026-12-23: the rows of T1 ("another organisation") and T8 ("Intercept or redirect") in section 1, Alpaga's identity row in section 3, and rule 5 (its scope and the row "The identity"), by the owner's answers on #42. Amended on 2026-12-24: the bullet of "Not verified" in the sources on how each host's release is authenticated; Alpaga's consent row in section 3; rule 4 (the Alpaga row of its table, point 2 and a point 4); the risk R2 of section 8; and four rows of the open questions (consent in Alpaga, each host's delivery channel and the tools of Alpaga's summary run, amended; a private address for Alpaga's engine, added), by the owner's decision on #75, from Alpaga's public issues. Amended on 2026-12-24: rule 5, by the owner's answer B1 on #78, recorded in decision record 0007. Amended on 2026-12-25: rule 5, by the owner's answer O2 on #50, recorded in decision record 0007. Amended on 2026-12-26: rule 5, by the owner's answer on the plan of #52, recorded in decision record 0007. Amended on 2026-12-29: the row "Ownership and mode" of the Verification table, by the owner's answer R8 on the plan of #60, recorded in decision record 0007. Amended on 2026-12-30: the scope, section 5 (the row "The source of a bundle"), section 7 (the row "The confidentiality of a bundle"), section 8 (R8, R13 and R16) and one open question, by the owner's acceptance of decision record 0009 on #164.

This record says who may attack Equipage, what each attacker can do, which
guard answers, and what no guard answers. MUST and MUST NOT are used as in
[decision record 0001](0001-shape-and-scope.md): only for what an
implementation is held to. It relies on the trust chain of
[decision record 0002](0002-trust-chain-and-signed-envelope.md), the profile
of [decision record 0003](0003-organisation-profile-and-resolved-view.md), the
keys of [decision record 0004](0004-one-key-per-tool.md) and the state of
[decision record 0006](0006-shared-state-protocol.md); it restates none of
their formats. In a table, a number in parentheses names the decision record
that fixes the rule.

## Context

A signed organisation profile gives Alpaga and Sepia the address of the
organisation's model gateway. Two things then leave the workstation for that
address: content (in Alpaga, messages of end-to-end-encrypted rooms, decrypted
to be summarised; in Sepia, agent conversations) and a bearer key. **Whoever
chooses the address chooses who reads them.** That is what Equipage protects,
and the only thing it adds to what each tool already defends.

Scope: the first slice. Linux desktop, one gateway, two tools, a bundle that
arrives as a file the user imports, whoever put it on the workstation, the
pilot root.

*Amended on 2026-12-30 by the owner's acceptance of
[decision record 0009](0009-installing-alpaga-the-entry-point.md),
section 2:* A bundle also arrives from an address Alpaga fetches it from, once
that step is built. Section 5 and the risks R8, R13 and R16 cover it.

Four facts shape the model.

1. **The suite runs its own adversary.** Sepia starts agents that act on text
   nobody vouches for (a room message, a web page, a file) with the rights of
   the user. Sepia already answers that adversary for its own files: read
   in `extensions/permissions/index.ts`, it denies agent tools its
   credentials file, its models file, its stores and its profiles file,
   with the reason beside the rule: "a profile an agent wrote would point the
   next session at a provider of its choosing". Equipage's state is one
   more path for those rules to cover (rule 3).
2. **Files of a user do not isolate two processes of that user.** The shared
   state is a directory the user owns, and decision record 0001 rules out a
   daemon, so no other principal exists that could keep it.
3. **The earlier designs disagreed.** Each wrote "the same-user attacker is
   out of scope" in its own words, none defined the agent case, and the
   binaries meant for users took a root, a clock, a source tier and a state
   directory as options. Two adversarial reviews asked for one written model.
4. **The root travels in artefacts whose delivery predates Equipage.** Each
   host ships its releases through its own channel, authenticated by its
   own means, which belong to that host and stand outside this chain
   (rule 4).

Host facts were read on 2026-12-22. Alpaga: its default branch, 57 commits
after tag `v0.4.15` (`a79de7e`). Sepia: its default branch, 14 commits after tag `v0.1.0-preview.2`
(`cd25a41`); the files cited do not differ from that tag. iterion: tag
`v7.60.0`. Each is re-read at the tag that ships before code depends on it.

### Assets

| Asset | Where it lives | What its loss means |
| --- | --- | --- |
| The **destination** of decrypted messages and of a bearer key | The signed profile, bounded by the exact hosts of the root-signed delegation; then each tool's applied configuration | Content and key go to a reader nobody chose |
| The **pinned root** | A constant compiled into each artefact that verifies | Every bundle can be forged for the users of that artefact |
| The **trust state** (what was accepted, anti-rollback history) | The shared state directory of the user, one location per root | An older authentic bundle is accepted again |
| **Each tool's key** | That tool's own store (decision record 0004) | Use of the gateway in the organisation's name, until revoked at the issuer |
| The profile's **integrity and freshness** | The signatures of the chain and the short-lived signed snapshot | A forged or stale configuration is applied |
| A **consent record** | Each tool's own store | Content sent to a destination the user never agreed to |
| An organisation's **internal values** (hosts, models) | The private profiles repository and the bundles made from it | Published for good: this repository is public |

### Sources

Read on 2026-12-22.

| Fact | Source |
| --- | --- |
| Hybrid TLS 1.3 groups and code points: X25519MLKEM768 `0x11EC`, SecP256r1MLKEM768 `0x11EB`, SecP384r1MLKEM1024 `0x11ED`; Proposed Standard, August 2026 | [RFC 10024](https://www.rfc-editor.org/info/rfc10024/) |
| "All handshake messages after the ServerHello are now encrypted"; `key_share` is an extension of the ServerHello | [RFC 8446](https://www.rfc-editor.org/rfc/rfc8446.html), section 1.2 and the extension table of section 4.2 |
| `negotiated_key_exchange_group()` returns the group agreed with the peer, `None` while handshaking | [rustls 0.23.49, `ConnectionCommon`](https://docs.rs/rustls/0.23.49/rustls/struct.ConnectionCommon.html) |
| The aws-lc-rs provider of rustls defines `X25519MLKEM768`, `SECP256R1MLKEM768`, `SECP384R1MLKEM1024`, `MLKEM768`, `MLKEM1024` | [rustls 0.23.49, `kx_group`](https://docs.rs/rustls/0.23.49/rustls/crypto/aws_lc_rs/kx_group/index.html) |
| `TlsInfo` exposes `peer_certificate()` and `version()` only | [reqwest 0.13.5, `TlsInfo`](https://docs.rs/reqwest/0.13.5/reqwest/tls/struct.TlsInfo.html) |
| "By default, a `Client` will automatically handle HTTP redirects, having a maximum redirect chain of 10 hops"; `Policy::none()` follows none | [reqwest 0.13.5, `redirect`](https://docs.rs/reqwest/0.13.5/reqwest/redirect/index.html) |
| `ConnectionState.CurveID` "exposes the key exchange mechanism used to establish the connection" | [Go 1.25 release notes](https://go.dev/doc/go1.25) |
| `tlsSocket.getEphemeralKeyInfo()`: types `DH`, `ECDH`, `TLSGroup`; `null` on a server socket | Node.js 24.x API documentation, TLS |
| "When a dependency is used by multiple packages, Cargo will use the union of all features enabled on that dependency when building it" | [The Cargo Book, Features](https://doc.rust-lang.org/cargo/reference/features.html), "Feature unification" |
| Reading another process's environment passes a ptrace access-mode check; it is denied when the target's user IDs do not match the caller's and the caller lacks `CAP_SYS_PTRACE` | Linux man-pages, `proc_pid_environ(5)` and `ptrace(2)`, "Ptrace access mode checking" |
| The names "rollback attacks" and "indefinite freeze attacks"; a compromise of "less than a given threshold of keys" must not compromise clients | The Update Framework specification, section 1.5.2 |
| Rungs L1 to L3, "Measure the negotiated group; never infer it from the config", the flagged classes | [pq-crypto skill](../../.agents/skills/pq-crypto/SKILL.md), state of 2026-12-15 |

**Not verified.**

- The group any stack negotiates with the organisation's gateway: no measure
  has run.
- Which cryptographic provider Alpaga's rustls installs where it has two:
  the graph of the desktop app holds `aws-lc-rs` 1.20.0 and `ring` 0.17.14,
  the mobile targets and the terminal client hold `aws-lc-rs` alone
  ([the probe](0002-trust-chain-and-signed-envelope.md#probe-of-the-dependency-graph-of-alpaga)).
  No handshake was measured, so whether its client offers a hybrid group at
  all is unknown.
- Whether reqwest drops an `Authorization` header on a redirect to another
  host: the two pages read are silent.
- Redirect behaviour and transport inputs (rule 6.6) of Sepia's model
  client; how each build of Sepia confines what its agent runs.
- Alpaga's engine launch, its key storage and the environment it gives the
  engine: in flight, absent from the main checkout read.
- That the pinned iterion binary, `v7.60.0`, behaves as its sources at
  that tag read: only `client.go` was read.
- How each host's release is authenticated to its user at the first
  install, and, for Alpaga, what its update channel gives beyond the
  signature scheme of its updates, which rule 4 states (rule 4).
- Access-control defaults of a per-user directory on macOS and Windows.

*Amended on 2026-12-24 by the owner's decision on #75, from Alpaga's public
issues: the bullet on how each host's release is authenticated.*

## Options considered

**A. A process running as the user.**

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| Out of scope, as each design wrote | Short; true of an operating system | The suite itself starts that process | A room message handed to an agent tells it to copy last month's bundle over the state: nothing was ever promised, so nothing is owed |
| Promise a tamper-proof history: seal the state under a key in the desktop's secret service, or behind a daemon | A strong sentence in the documentation | The sealing key sits where the same user reaches it: the Secret Service specification mandates no access control (0004); a daemon is ruled out by decision record 0001; the sentence would be false | A process of the user reads the sealing key and seals the rolled-back state again: the check passes |
| **Chosen.** Name the agent as an in-scope adversary, answer it with duties of the host that confines it and with bounds that do not rest on the state; say "consent and audit" for the rest | Every claim can be tested; the agent is stopped where a host can stop it | Two hosts owe work; the rollback window stays open inside the bounds of rule 2.3 | The same agent meets a built-in deny on the state and its parents; a script outside any harness still succeeds, and the record says so |

**B. The inputs of a trust decision.**

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| Options of the release binary and API, guarded by a variable or a Cargo feature | Tests need no second binary | An injected argument downgrades verification; Cargo builds a shared dependency with the union of the features every dependant enables | A script runs the binary with a root key file, a state directory under the temporary directory and a clock: exit 0 on a forged bundle |
| **Chosen.** Nothing selects them at run time; test variants are another binary that announces a test root | The release binary has no path that accepts another root | A second binary to build and to keep out of every payload | The same command line is refused by the argument grammar before any byte is read |

**C. The transport to the gateway.**

| Option | Wins | Loses | A concrete case |
| --- | --- | --- | --- |
| Let the profile require the CNSA 2.0 group | The highest rung of the skill | Neither end is Equipage's: three client stacks, one of them a pinned third-party binary, and a server the organisation runs; no field of profile v1 carries it | A client restricted to that group fails against a server that lacks it; a client that also lists another gets the other, and nobody is told |
| Read the group from each stack's configuration | Free | "Listing L1 is not getting L1": each stack picks by its own rules | The configuration lists a hybrid; a proxy in front of the gateway offers none; recorded traffic is classical |
| **Chosen.** Measure the negotiated group per stack, record it, state the exposure | True, dated, repeatable | A live measurement no public CI can run | The measure reads a classical group on one stack: the exposure of the content is known before any is sent |

## Decision

### 1. The adversaries

"Refuses" means what the non-negotiable says: nothing is configured, the
state is left as it was, the answer carries a code of the closed registry.

| # | Adversary | What it can do | The guard that answers | What stays |
| --- | --- | --- | --- | --- |
| T1 | **A remote sender of a file.** No access to the workstation; the user imports what it sent | Send a **forged** bundle | Verification against the pinned root: both halves of the hybrid for each counted signer, the threshold read from the parent document (0002). Refuses | A defect of a young ML-DSA verifier: the P-384 half and independent vectors answer it |
| | | **Replay** or **roll back**: an authentic, older bundle (a rollback attack) | The pair (delegation version, profile version) against the trust state; the same version under another digest refuses; a floor of the root compiled in (0002). A state missing while a configuration is applied is a conflict, never a first import (0006) | A device with no state accepts any authentic bundle that has not expired on its own clock: format version 1 has no trusted time source, and 0002, rule 6.6, says what each bound is worth on a clock set back |
| | | Send an **expired** bundle, or keep serving a stale one (an indefinite freeze) | The signed snapshot is short-lived; the core computes `{valid, expired, superseded, revoked}` and the state × operation table of 0002 says what stops | The two windows of rule 2.3 |
| | | Send the authentic bundle of **another organisation** | Alpaga: the identity of the signed-in account is a required input of every import, every apply and every admission, the core calls `bind(identity, delegation)` inside the three, and a mismatch refuses (0002, section 4). Sepia has no identity: it shows the name and domains the root attests and records the choice as **unverified** | A Sepia user who imports another delegated organisation's bundle and types a key gives that organisation's gateway the key and the content |
| | | Send **malformed bytes** | Bytes not yet verified meet a size bound before any parser; no canonicalisation; a duplicate member refuses (0002) | A parser defect: fuzzing, in a sandbox |
| T2 | **A compromised organisation signing key**, at the delegation's threshold | Sign profiles for that organisation: move the gateway among the hosts its delegation lists, change the catalogue, the roles and the notices, raise the version | Hosts are **exact** in the root-signed delegation, standby hosts included, never a DNS suffix. Nothing is sent to a changed destination before the user consents to it in that tool, since a tool sends only to what it applied (0003, rule 41; 0004, rule 8). The key is bound to its destination and checked at each site of 0004, rule 6, whose stated exception is a Sepia session already open. The name and the identity anchors shown come from the delegation, not from the profile. Data classes come from the code that sends. The profile format has no member for a secret, an administration endpoint or a command, and content a reader does not interpret reaches no host (0003, rules 6, 7 and 36). A profile lives its compiled maximum at most, whatever its signer wrote (0002, rule 1.11). The answer is a delegation re-issued by the root and a snapshot floor raised to its first pair: a new epoch, in which every profile of the old delegation is revoked whatever its number (0002) | Until the import of a bundle that carries that answer, or the snapshot's expiry, traffic to a listed host under models the attacker chose, for each user who applied and consented. A profile published without a raised floor stops no tool: its position is `superseded`. Nothing detects a signature the organisation did not make |
| T3 | **A compromised root key**, or a key of a role the root names | One root key of three: nothing. Two of three: any delegation, for every organisation. The `snapshot` role, threshold 1 of 2 as proposed for the pilot: one key keeps a stale pair alive, stops a live one, or signs the highest snapshot version for an organisation, after which no later snapshot is accepted where that one was imported (R13). It never introduces a document | The 2-of-3 threshold, which the verifier holds as a constant of the format (0002, rule 2.2); replacement arrives only by a new version of each artefact (rule 4); the state is kept per root, so nothing of the old root is inherited; no cross-signature (0002) | Pilot custody is not ceremony-grade (R3) |
| T4 | **A compromised release pipeline or dependency** | Ship an artefact whose root or verifier was replaced; publish a test-root binary as a release | A published version is verified in the consumer's CI by the version already pinned and by OpenSSL 3.5, never by the binary received: a requirement of the exit from the pilot, whose manifest a later record defines before the first published release (0002, rules 3.5 and 8.6). Sepia starts only the binary of its verified store; Alpaga takes the dependency by agreement, as an immutable artefact its CI pulls. The two pure crates have closed dependency sets, the signer and the vectors stay outside any application's graph (0001). A binary that announces `root: "test"` is refused by every payload and release gate | The delivery of each host's own release (rule 4); custody of the `release` role |
| T5 | **An agent subprocess of a suite tool.** In scope. It runs with the user's rights and obeys injected text | Whatever a process of the user can do and its host does not deny it: read and write the user's files (the state, its parents, temporary files, locks, a shell profile), reach the services of the user's session, start the `equipage` binary with any arguments and standard input, send out through the tools it is allowed | The host's confinement (rule 3), which includes a deny on starting the carried binary. The binary takes no root, clock or consent (rule 5) and holds no key and no network (0001): there is nothing to steal from it. It is a write path all the same: `org import -` publishes, through every permission check and under the lock, any authentic bundle the order of 0002 accepts. What bounds that: authenticity (rule 2.3); each tool's applied record, which refuses what is before it; `bind` in Alpaga; and consent in each tool, since a publication configures nothing | Where the deny does not hold, an agent can publish a newer authentic profile prepared by T2, another delegated organisation's bundle where no tool applied one, or an older bundle after removing the state where no tool holds an applied record. In a build that does not confine it: everything of T6 |
| T6 | **Another process of the same user**: a script, another application, malware | Everything T5 can, with no host in the way: also each tool's key where its store is readable by the user, each tool's own configuration, a consent record, the environment of later sessions | **No guard isolates.** Rule 2 says what still holds | Rule 2, whole |
| T7 | **Another user of a shared workstation**, without privilege | Read what is world-readable, pre-create a path, plant a symbolic link, fill a shared temporary directory | A base directory another user can write is refused. The state directory and each directory Equipage creates above it are the owner's alone; owner, mode and the absence of a link are checked on a handle, each directory opened relative to the checked handle of its parent, and a wrong one refuses, uncorrected; the temporary file and the lock live inside that directory, never in a shared one (0006, section 4). A file gets no standing from where it lies or from who placed it: it is authenticated, bound and consented to like any other. The bundle enters by standard input; the binary never holds a secret, so none is in its arguments. The environment of another user's process is behind the kernel's ptrace access check, which denies a different user without `CAP_SYS_PTRACE` | An administrator of that workstation: out of scope |
| T8 | **A network attacker** between a tool and the gateway | **Record** traffic now to decrypt later | The key-exchange group each stack negotiates is measured and recorded (rule 6) | Rule 6.4 |
| | | **Intercept or redirect**: a forged name answer, a redirect, a proxy | HTTPS only; the server's certificate is verified by each stack and verification is never disabled; the only destination a host may call is the one `admit()` built or, for a host that starts the binary, the stand-in its adapter built from the answer of `org admit` once its own consent check passed (0003, rule 41), compared exactly; no redirect is followed | Server authentication is classical, and is what each stack's certificate store makes it. That store and the stack's proxy settings are transport inputs, apart from the inputs of bundle verification: each host qualifies them before sending (rule 6.6). Changing them in a user's session takes T5 or T6 first |
| T9 | **A session writing to this repository**, by mistake | Publish an internal value in a fixture, a vector, an error example, a ticket | Physical separation: this repository holds synthetic organisations, hosts and models only; profiles and delegations stay in the private profiles repository, the deny-list outside the tracked tree, signing material offline. The three guards of [the public-repository rule](../agents/workflow/public-repository.md) | A value with no shape that is on no list |

*Amended on 2026-12-23 by the owner's answers to decisions 10, 12 and 18 of
the design page of #42.*

### 2. Consent and audit, not isolation

1. No guard of Equipage separates two processes of one user. The owner-only
   mode of the state directory answers T7. It answers neither T5 nor T6.
2. The anti-rollback history is **not promised tamper-proof** against T5 and
   T6. Such a process can put back an earlier authentic generation of the
   state, delete it, or send a tool to another directory through the
   environment of the session. A text of Equipage or of a host (a page, a
   status, an error) MUST NOT say or imply the contrary.
3. What holds against them, because it does not rest on the state:
   - **Authenticity.** The state is never read as a verdict. An
     implementation MUST authenticate the stored bundle from its bytes
     against the compiled root at every load (0002, rule 3.9); a state
     whose bundle is not authentic refuses. Its dates are judged after that,
     as a state, never as a reason not to read it.
   - **A bounded window.** A pair the floor has passed stops being accepted
     when the last snapshot issued before the floor was raised expires (one
     snapshot lifetime, 45 days as proposed for the pilot), and no snapshot
     passes under the compiled floor. A pair that is only
     superseded stays acceptable, with a current snapshot, until its own
     profile or delegation expires (0002, rule 6.8). Both windows are read
     on the device's clock: a process that can also set the clock back
     reopens them, inside the limits of 0002, rule 6.6.
   - **The delegation's hosts.** No rewrite of the state makes a vouched
     destination of a host the root did not list.
4. What does not hold against T6, and against T5 wherever its host does not
   confine it: the secrecy of a key in a store the user can read; the
   integrity of a tool's own configuration (a tool stays configurable by
   hand, unvouched, and Equipage neither weakens nor protects that); a
   consent record, which is evidence that a tool recorded a gesture and not
   proof that a person made it.
5. A state that is missing, or older than what a tool has applied, is a
   conflict the tool reports; it is never adopted silently (0006).
6. The same sentence binds what comes later. A tool manifest in a directory
   the user can write is a claim, not an identity; presence in a registry
   proves no installation. Those contracts are not built in the first slice
   and carry their own threat section when they are.

### 3. What each host adds

Equipage cannot confine a host's subprocess; the host can. Each line is that
host's work, under its rules
([hosts](../agents/workflow/host-repositories.md)), and a condition of the
slice in that host.

These records say, of a host, the general dependency, what Equipage
requires of it, and the gate that waits for its maintainers. They do not
assess what a host does today beyond that. A fuller assessment of a host
(its confinement of an agent, its delivery channel, its transport inputs)
is given to its maintainers privately, through their own channel, on the
owner's go.

| Host | It MUST add | Why |
| --- | --- | --- |
| Sepia | Built-in denies, for its agent tools, on the Equipage state directory, **each of its parents** up to the state home, its temporary files and its locks; the same on Sepia's own record of what an organisation configured | A parent that can be renamed replaces the whole state; a lock that can be removed lets two writers in (T5) |
| Sepia | The binary started only by the carrier, from the store it has acquired and verified, never through `PATH`, a variable or a field of a page. The existing rule that denies an agent the carrier's own command (`self`, `extensions/shared/carrier.ts`) covers the new verb | T4, T5 |
| Sepia | A built-in deny on an agent tool that starts the carried binary by its path in the store. A deny judges a tool call: it is not a sandbox (R5) | T5: the binary is a write path to the shared state |
| Sepia | In the confined (strict) build: mounts under which the state directory cannot be written from inside the capsule, proven by a test that tries | Where Sepia claims isolation, the state is inside the claim |
| Sepia | A payload gate that refuses a binary whose `version --json` announces `root: "test"`, or a `root_fingerprint` other than the one that release expects: the pilot root's in the first slice, the production root's after the ceremony | T4 |
| Sepia | Validity and the key's binding checked at each site of decision record 0004, rule 6, which states the exception of a session already open | T1, T2: expiry must reach use, not only import |
| Alpaga | The identity of the signed-in account passed to every import, every apply and every admission, never its stated absence; so a changed account is bound again at its first admission | T1: another organisation's bundle |
| Alpaga | One `Destination` type built by `admit()`, the only argument of the model listing, the preview, the launch and the variable that gives the engine its address; a dedicated HTTP client that follows no redirect | T8. reqwest follows up to 10 redirects by default |
| Alpaga | The engine's permission to reach a private address set only for a resource the profile attests as private and the user consented to | A profile must not turn the engine's private-network guard off by itself |
| Alpaga | Consent written by its engine and kept in its own store. Alpaga's threat model already names the adversary of every engine command (`docs/modele-de-menaces.md`, threat A1) and its page defences answer it: the consent command comes under them. Consent to a profile's resource MUST go through the same confirmation outside the page that Alpaga's digest track sets for a change of the service address typed by hand (Alpaga issues 1018 and 1020, Alpaga pull request 1033); Alpaga has not decided it, and R9 stays open | The consent record |
| Alpaga | Its sensitive-path list and its security pages revised in the pull request that changes what is kept or sent | Host sovereignty |
| Both | Consent stored by the tool, under the key decision record 0003 fixes (rule 42: the root, what the delegation attests, the resource, the destination, the network position, the notice); never a flag of the binary, never the shared state, never a field of the profile | A process must not be able to consent for a person through Equipage |
| Both | The applied record kept where a sign-out does not erase it (0006, section 10) | A state that disappeared must stay a conflict |

*Amended on 2026-12-23 by the owner's answer to decision 12 of the design
page of #42.*

*Amended on 2026-12-24 by the owner's decision on #75, from Alpaga's public
issues: Alpaga's consent row.*

### 4. How the pinned root reaches an artefact

The root is only as strong as the weakest channel that delivers the artefact
carrying it.

| Artefact | Carries the root as | Reaches a workstation by | Authenticated by |
| --- | --- | --- | --- |
| The sources | A constant in this repository | git | Signed commits, landed by a signed fast-forward, on a repository that requires verified signatures. The signatures are classical OpenPGP: GnuPG does not sign post-quantum (pq-crypto skill, state of 2026-12-15). The object format is SHA-1 |
| The `equipage` binary | That constant, compiled | A release of this repository | The hybrid signature of the release, checked in the consumer's CI by the pinned version and by OpenSSL 3.5, once its manifest is defined (0002, rules 3.5 and 8.6) |
| Sepia's payload | The binary, embedded under the store's `libexec` | A Sepia release | Sepia's own payload list and store verification, then Sepia's own release channel |
| Alpaga, desktop | The core, compiled in from an immutable artefact of this repository | Alpaga's own release and update channel | Alpaga's own means, which belong to Alpaga and are not part of this chain. Its updates are signed with minisign, whose scheme is Ed25519: classical, with no post-quantum half. How a first install is authenticated is not stated here |

1. **A host's own update channel bounds what the chain gives.** An artefact
   that replaces the application replaces the root inside it, and the hybrid
   signature of a bundle changes nothing to that. Equipage MUST NOT claim,
   for an install of a host, more than that host's delivery channel gives.
2. What a host's channel is worth, and changing it, belong to that host:
   in Alpaga, automatic update is a path reserved to its core team.
   Equipage writes the dependency and does not work around a channel. No
   channel is assessed here beyond the signature scheme of updates its row
   states
   (rule 3); the gate that waits for each host's maintainers is open
   (Consequences).
3. The production root arrives by a new version of each artefact, never by a
   document signed under the pilot root. A tool left on the pilot root stops
   at the expiry of its snapshot (0002).
4. **A root delivered by a classical channel inherits that channel's
   signature.** A pinned root that reaches an Alpaga install through an
   update holds, for that install, only while minisign's Ed25519 signature
   of updates holds: whoever can forge it, and deliver the forged update
   through that channel, replaces the application, and
   the root inside it, whatever the hybrid signature of a bundle (point 1,
   R2).

*Amended on 2026-12-24 by the owner's decision on #75, from Alpaga's public
issues: the Alpaga row of the table, point 2 and point 4.*

### 5. Trust-decision inputs are not caller-selectable

This rule covers the inputs of bundle verification, and of the import, the
apply and the admission that rest on it: what decides which destination is vouched
for. How a client then reaches that destination reads other inputs, the
transport's, which are rule 6.6 and not this table.

A release artefact is every build but the test binary. It MUST NOT let a
caller choose any of these: not by an option, a file, an environment
variable, an argument of the API a host calls or a field of the document
being judged.

| Input | Fixed by | Refused form |
| --- | --- | --- |
| The root | The compiled constant; a type whose only constructor returns it | A root key file, a root in the bundle, a root passed by the host |
| The clock | Read from the system by `equipage-host-std` at each decision. The entry points a host calls are that crate's, and none takes a time. The functions of `equipage-core` take the time as a value, since the core has no clock, and are public because another crate calls them: a host's code MUST NOT name them, which a guard on the adapter's sources holds in each host | A time option; a time field a page or a command can set; an adapter that calls the core with a time of its own |
| The source of a bundle | Not an input: where a bundle lay, who put it there, the address it was fetched from and the lookup that found that address change no decision. There is no tier | A tier option, a tier written in the bundle, a path, an address, a server, its certificate or a lookup that grants standing |
| The identity | The account the host's engine holds, passed as a value at every import, apply and admission; `declared` only from the stated absence, which a host with an account never states (0002, section 4) | A page or a command that sets the identity or picks `declared`; an option of the binary that names one |
| The state location | Derived from the digest of the compiled root (0006) | A state-directory option. The state home of the session's environment remains an input of the user: T6, rule 2 |
| Threshold and required algorithms | The parent document and the constants of format v1 (0002) | Data of the document being verified |
| Consent, data classes | The tool, after a user's gesture; the code that sends | A flag, the shared state, a field of the profile |
| The program started | The verified store of the host that carries it | A search of `PATH` |

*Amended on 2026-12-23 by the owner's answer to decision 12 of the design
page of #42.*

*Amended on 2026-12-24 by the owner's answer B1, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* A release binary given one of these inputs by an option,
a file or an environment variable refuses it with `usage_invalid`, before
any read.

*Amended on 2026-12-25 by the owner's answer O2, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* What a host with a signed-in Matrix account passes as
the identity is the server name of the account's user identifier, not the
account: the row "The identity" reads so (0002, section 4).

*Amended on 2026-12-26 by the owner's answer on the plan of #52, recorded
in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* The environment route of these inputs is the prefix
`EQUIPAGE_`, which every build reserves, the test binary included: a
variable of that prefix that is set, even empty, is `usage_invalid` before
any read (0001, section 3, rule 4). The state location stays the user's
input.

Test variants live in a **distinct binary** whose `version --json` announces
`root: "test"`; a release binary announces the `kind` of the root it pins,
`pilot` or `production`, and its fingerprint (0001, section 3). The
mechanism that gives the test binary its root MUST NOT be a Cargo feature of
a crate in an application's graph: a dependency used by several packages is
built with the union of the features they enable, so another crate could
switch the anchor of a shipped application. The same holds for the clock.
Vectors that fix a time run in two places, neither in an application's
graph: the test binary, for the binding Sepia uses; and a conformance
harness built as a test target of the host, for the in-process binding,
which drives the same `equipage-core` and the same adapter code with the
vector's time. What that harness cannot prove, that the shipped entry
points read the system clock and nothing else, has its own witness
(Verification).

### 6. Transport

1. Three client stacks reach the gateway, and each is measured on its own:
   Alpaga's engine client (model listing, preview), the pinned iterion
   binary (the runs), Sepia's Node runtime.
2. **The negotiated key-exchange group is measured, never inferred** from a
   configuration, a version or a default. A measure is the group one real
   handshake selected, from a workstation of the pilot to the organisation's
   gateway, by the tool's own stack: its binary where that can report, else
   the same library version, provider and settings, else the wire.

   | Stack | What reports the group |
   | --- | --- |
   | rustls | `negotiated_key_exchange_group()`. reqwest's `TlsInfo` exposes the peer certificate and the protocol version only, so Alpaga's measure is a probe on rustls with the engine's provider and settings, or the wire |
   | Go | `ConnectionState.CurveID`. A pinned binary cannot be instrumented: on the wire |
   | Node.js | `tlsSocket.getEphemeralKeyInfo()`, type `TLSGroup` with the group's name, on a client socket |
   | Any | The `key_share` of the ServerHello, which TLS 1.3 sends before encryption starts |

3. The measure (group, stack, version, date) is recorded at the network gate
   that precedes the first real use in each tool. The gateway's address
   stays out of this repository.
4. **The exposure is stated, not assumed away.** What crosses is content
   that was end-to-end encrypted until Alpaga decrypted it, and agent
   conversations; at the gateway it is clear text by design.
   - A stack measured on a classical group: every recorded session is
     readable later by a quantum attacker, and for a 256-bit curve possibly
     sooner, by the classical attack the skill reports. The whole content
     sent by that stack is exposed.
   - A stack measured on X25519MLKEM768: rung L2. It holds while ML-KEM-768
     holds.
   - SecP384r1MLKEM1024, rung L1, is not expected: it has to be listed on
     both ends and neither is Equipage's.
   - A recorded bearer key is still a key later: rotation at the issuer is
     the answer, and it is not Equipage's.
5. Server authentication is what each stack verifies against its own
   certificate store: classical, rung L3 at best. A host MUST NOT disable
   peer verification for a destination of a profile. Profile v1 has no
   member for a certificate authority or a proxy, and the core hands none
   to a host (0003, rules 6 and 36), so an organisation's signature
   neither narrows nor widens who the server may be. Profile v1 states no
   minimum group either; whether a later one may is open.
6. **Transport inputs are separate inputs.** Equipage fixes the
   destination; it does not fix what a client stack reads to reach it: the
   certificate store the stack trusts, and its proxy settings, wherever the
   stack takes them from. Each host MUST qualify both, on what it ships,
   before it sends for an organisation's resource: which authorities its
   stack accepts for that destination and from which sources, whether it
   takes a proxy and from which sources. The answer is recorded at the
   network gate, with the measure of point 3 (R11). Read so far, not
   proven on what ships: iterion's gateway client refuses every redirect
   and does not take a proxy from the standard variables of the
   environment (`pkg/backend/compatgw/client.go` at tag `v7.60.0`).

### 7. Out of scope

| Out of scope | Why |
| --- | --- |
| An administrator of the workstation, its kernel, its firmware; a stolen disk | Whoever holds them holds the user. Disk encryption is the workstation's |
| An organisation acting inside its delegation; the gateway's operator and the model providers behind it | The organisation is the authority for its users and reads their content by design. That is a matter of consent and data protection, not of this chain |
| Availability | T5, T6 and T8 can each deny service. The answer is an explicit refusal, never a fallback |
| The confidentiality of a bundle | It is meant to carry no secret (0003, rule 7), but it names models and can name internal hosts. What must stay private is kept so by how the bundle is distributed, not by cryptography; one at an address anyone can read holds nothing internal (0009, rule 2.6) |
| A tool configured by hand | Hosts stay usable without Equipage; a hand-typed address is unvouched and says so |
| macOS, Windows, phones | Not built in the first slice. Their state location, access-control semantics, backup and restore are unmodelled; a record precedes them |
| Tool manifests, MCP launch, the resolver, issued keys | Later contracts, each versioned apart, each with its own threats; rule 2.6 already binds them |
| Flaws inside a vetted primitive, side channels, traffic analysis | Answered by the choice of library and by requiring both halves (0002); not modelled further |

### 8. Residual risks accepted for the pilot

| # | Risk | Bound | Owner |
| --- | --- | --- | --- |
| R1 | A process of the user rolls the state back, deletes it, or puts back the state and a tool's applied record together | The two windows of rule 2.3; the compiled floor; a conflict when a tool has applied something newer. Each is read on the device's clock, which the same process may set back (R15) | The owner |
| R2 | An artefact delivered by a host's own channel replaces the pinned root inside it (rule 4). In Alpaga, updates are signed with minisign, Ed25519, classical: a forger of that signature, a quantum one included, who delivers the forged update through that channel replaces the root inside the application (rule 4.4) | None in Equipage: what that channel gives | That host's maintainers; tracked here as a gate |
| R3 | The pilot root is not ceremony-grade | Pilot users only; state kept per root; no cross-signature; a production ceremony before any wider release | The owner |
| R4 | A stack negotiates a classical group, or L2 instead of L1; server authentication is classical | Measured before real content is sent | The gateway's operator for the server; each host for its client |
| R5 | A deny on an agent's tool calls is not isolation: where a host does not confine what its agent runs, the agent is T6 | The host's confined build, for unattended use | Sepia's maintainers; the user who chooses the build |
| R6 | A typed key is long-lived and bound to no audience; who revokes it, and how fast, is undefined | Destination binding at use (0004) | The gateway's operator; the owner for the runbook |
| R7 | Nothing detects a signature a key holder did not make: no transparency log, no append-only publication | Thresholds; short snapshots | The owner, at the production ceremony |
| R8 | A revocation reaches a device when a bundle that carries it is imported there (0002, rule 6.7, and rule 5.8, proposed), by a gesture or by fetching again from an accepted address, which promises no delay (0009, rule 2.5), or when the snapshot it holds expires; an open Sepia session is flagged, not cut | The snapshot's lifetime for a session opened, resumed or given a delegated agent afterwards. None for a session that stays open: it ends with the session. A cap on a session's age is Sepia's to decide (0004, open) | The owner, with whoever delivers the file; Sepia's maintainers for the open session |
| R9 | A consent recorded through a host's command surface is worth what that host's defence of the surface is worth | In Alpaga, the page defences its own threat model sets against that adversary | Alpaga's core team |
| R10 | Sepia's organisation choice is declared, not proven | Only organisations the root delegated; shown as unverified | The owner |
| R11 | Redirect refusal and the transport inputs of each stack (rule 6.6) are read in sources at best, not proven on what ships | Qualified at the network gate, before the engine ticket of Alpaga and before the registration in Sepia | The owner, with each host |
| R12 | A dependency or the build is subverted before signing | Closed dependency sets, lock-file checksums, independent verification of releases | The owner |
| R13 | One key of the `snapshot` role signs the highest snapshot version for an organisation. Where it was imported, no later snapshot is after it: the organisation stops there when that snapshot expires. A re-issued delegation does not recover it, the snapshot's version having no epoch. Fetching again can carry such a snapshot with no gesture, when the thief also holds the address (0009, rule 2.5) | The role's threshold; until the root changes, or the state and each tool's applied record are removed by hand | The owner (0002, open) |
| R14 | A process of the same user renames the state directory between two writers: each then locks its own lock file, and the generation published in the directory moved away is lost. Another user cannot do it: a base directory another user can write is refused (0006, section 4) | What is left current is authentic, and a tool that applied the lost generation reports the conflict `behind`; otherwise as R1 | The owner |
| R15 | Format version 1 has no trusted time source: a device whose clock is set back accepts again a snapshot whose dates the clock reads as current | The compiled floor, and `clock_regressed` where a state is held (0002, rule 6.6) | The owner |
| R16 | The server of an organisation's address sees the network address of each workstation that asks, and when. It forges nothing and can withhold: no newer snapshot, or renewed ones with an old profile (0009, Consequences) | A request that says nothing of the user (0009, rule 2.3); the lifetime of the snapshot held; a raised floor, against an old profile (0002, rule 6.8) | The organisation that serves the file |

*Amended on 2026-12-24 by the owner's decision on #75, from Alpaga's public
issues: the row R2.*

## Consequences

**What it costs.** Sepia and Alpaga each owe work that is theirs to accept
(rule 3). Every release needs a second, test-root binary kept out of every
payload. A live measurement precedes real use in each tool and is redone
when a stack or the gateway changes. Documentation loses the right to the
words "tamper-proof" and "secure store" for the state.

**What it forbids.** A run-time root, clock or state-directory option in a
release artefact, and any standing given to a bundle by where it lies. A consent flag. A state trusted as a verdict. A
claim of post-quantum strength for a chain whose delivery channel is weaker.
A group inferred from a configuration. A text that presents a deny rule as
isolation.

**What becomes possible.** A reviewer can attack one table instead of five
designs. Each guard has a named adversary, so a guard nobody needs and an
adversary nobody answers both show. A host can state its own limit by
pointing at a row. Later contracts start from rule 2.6 instead of
rediscovering it.

**What stays open, and who answers.**

| Question | Answered by |
| --- | --- |
| How each build of Sepia confines what its agent runs, with respect to the state directory and to the services of the user's session (rule 3) | Sepia's maintainers, told privately first: an outward act that waits for the owner's go |
| Whether consent in Alpaga needs a confirmation the page cannot drive. Answered by Alpaga's digest track (Alpaga issues 1018 and 1020; 1021 for the tools): a change of the service address takes effect only after a confirmation made outside the page, then a new preview; the mechanism and its test come with Alpaga pull request 1033. That answer covers the address typed by hand only: no decision of Alpaga covers an organisation's profile. Equipage requires the same confirmation for consent to a profile's resource (rule 3, Alpaga's consent row), so that a page can no more consent for a person to a profile's destination than it can change the address typed by hand; Alpaga has not decided it | Alpaga's core team, which has not closed it: the point, its mechanism and R9 are read again when Alpaga pull request 1033, open on 2026-12-24, lands |
| What each host's delivery channel gives against the adversaries of this record (rule 4): its first install, and, for Alpaga, its updates beyond the signature scheme rule 4 states | That host's maintainers, told privately first: an outward act that waits for the owner's go |
| The transport inputs of each stack: its certificate store and its proxy settings (rule 6.6) | Each host, at the network gate |
| Whether a tool reads a bundle at a fixed path without a user's gesture, and where that path is. Such a read would skip nothing of `bind`, consent or the continuity rule of 0006 | The owner, with Alpaga's core team (decision record 0001). Until then every import is a user's gesture, except fetching again from an accepted address (0009, rule 2.5), and no source tier exists |
| Whether builds are reproducible, so that the two signers of the `release` role can each build what they sign (their custody is an open question of decision record 0002) | The owner, with the release tooling |
| Whether each consumer records the digest of the root in its own repository and compares it at build time, so that a dependency bump cannot move the anchor unseen | The owner, with each host |
| Whether a later profile may state a minimum key-exchange group | The owner, as an evolution of decision record 0003 |
| Who revokes a gateway key and how users are told | The owner, with the gateway's operator |
| How an organisation proves a domain when the root issues its delegation | The owner, before a second organisation |
| An append-only publication of signed delegations and profiles | The owner, at the production ceremony |
| Look-alike and direction-changing characters in a name or a notice shown at consent, raised by decision record 0003: no row of rule 1 covers them | The owner, as an addition to this record |
| Whether the model in Alpaga's summary run is given any tool. For the digest workflow, answered by Alpaga's digest track (Alpaga issues 1018 and 1020; 1021 for the tools): it runs with `tools: []` and the `claw` backend, one call to the model and no tool. Alpaga's stated course to let users launch their own workflows through iterion (Alpaga issue 1018) reopens the question for those future workflows: how each runs, and its confinement, belong to its own review; T5 applies to a workflow that starts an agent, and Alpaga's launch then owes that agent's confinement | Alpaga's ticket for the engine, for the digest: Alpaga's core team has not closed it, and the point is read again when Alpaga pull request 1192, open on 2026-12-24, lands. Each later workflow launched from Alpaga: open, with its own ticket |
| Whether Alpaga's engine may reach a private address. The Alpaga row of rule 3 sets that permission, `ITERION_LLM_ENDPOINT_ALLOW_PRIVATE`, only for a resource the profile attests as private and the user consented to; an open pull request on Alpaga's side (Alpaga pull request 1192) writes that the engine's environment never receives it. The difference matters only for a private gateway, and the container confinement Alpaga plans for iterion changes what "private" means as seen from the engine. Until this is answered, rule 3 stands as written | The owner, at the network gate (#16): the gateway's network position, qualified through Alpaga's planned confinement |

*Amended on 2026-12-24 by the owner's decision on #75, from Alpaga's public
issues: the rows on consent in Alpaga, on each host's delivery channel and on
the tools of Alpaga's summary run, and the row on a private address, which
stays open until #16.*

## Verification

Each guard has a positive and a negative witness. "Nothing was received"
counts only when the normal path was exercised on the same installation.
Each negative witness goes red on the mutation named, and the commit says so.

| Guard | Positive witness | Negative witness, and its mutation |
| --- | --- | --- |
| Hybrid signature (T1) | A bundle signed by the threshold verifies | One half removed, then the other; AND changed to OR; threshold not met |
| Anti-rollback (T1) | A newer bundle replaces the current one | An older bundle; the same version under another digest; the state removed while a configuration is applied |
| Identity (T1) | Alpaga imports its account's organisation | A bundle of another organisation than the account's |
| Validity (T1, T2) | A valid bundle configures | An expired profile, an expired snapshot, a revoked delegation, each against the table of 0002 |
| Exact hosts (T2) | A profile on a listed host resolves | A host that only shares a suffix with a listed one; mutation: comparison by suffix |
| Key bound to destination (T2) | The first fake gateway receives the request | The host changes: the second fake gateway receives nothing before a new consent |
| Stored bundle re-verified (T5, T6) | A state written by the importer loads | One byte of the stored bundle changed, the rest of the state left consistent: the load refuses; mutation: the verification at load removed |
| Stated limit (T6) | — | A test that puts back an earlier authentic generation, state and tool record together, and **expects acceptance** inside the bounds of rule 2.3: until its snapshot expires when the floor was raised since, until its profile expires when it was not. The limit is written as a test, so a later claim cannot drift past it |
| Sepia's denies (T5) | An import by the user succeeds on that installation | An agent tool edits the state, then a parent, a temporary file, a lock; then an agent tool starts the carried binary by its path with `org import -` and an authentic bundle on its input: each denied, the state unchanged; mutation: one rule removed, its attempt passes |
| The program started (rule 3) | The carrier starts the binary of its verified store | A decoy named `equipage`, first on `PATH`, records no start. Mutation: the binary looked up by name |
| Strict mounts (T5) | The strict build reads what it needs | A write to the state from inside the capsule fails |
| Ownership and mode (T7) | A directory of the user, owner-only, opens | A foreign owner; a group-writable mode; a base directory another user can write; a symbolic link planted on the path: each refuses and modifies nothing. The rename between two writers is the witness of 0006 ("Permissions" row) |
| Inputs not selectable (T4, T5) | `version --json` of the release binary of the first slice announces `root: "pilot"` and the pilot root's fingerprint | The release binary given a root, a time, a source tier, an identity, a state directory: a usage refusal before any read. The test binary announces `root: "test"`; a payload gate fed with it, then with a release binary of another fingerprint, goes red. The resolved graph of an application holds no test-root crate or feature |
| No time from a host (rule 5) | Through the in-process binding, an import made with the machine's clock moved past a snapshot's expiry is refused as `expired`: the entry point read the system clock | A source of a host's adapter that names a time-taking function of `equipage-core`, or builds a time value for it: the guard on the adapter's sources turns red, seen on a planted call |
| No redirect (T8) | The real client reaches the fake gateway | A fake gateway answers with a redirect: the second one receives nothing; mutation: the redirect policy removed |
| Peer verification (rule 6.5) | Each real client reaches a fake gateway whose certificate chains to an authority of the test installation | A fake gateway whose certificate no authority of the installation signed: each real client refuses and nothing is sent. Mutation: verification disabled in that client |
| Measured group (T8) | One record per stack: group, version, date | The measuring probe, run against a local server that offers a classical group only, reports that group: a measure that cannot read "classical" proves nothing |
| Transport inputs (rule 6.6) | One record per stack at the network gate: the sources of its certificate store and of its proxy settings, as qualified on what ships | Not a test of this repository: a host that sends for an organisation's resource without that record fails the gate in review |
| Release channel (T4) | None today: owed by the record that defines the release manifest (0002, rule 8.6). Then: the consumer's CI verifies a release with the pinned version and with OpenSSL 3.5 | Owed by that record: a release asset altered after signing |
| Nothing internal in public (T9) | The gate passes on the tree | A value of the deny-list planted in a fixture |

*Amended on 2026-12-29 by the owner's answer R8 on the plan of #60, recorded
in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* in the row "Ownership and mode", the path a planted link
is refused on is the one 0006 section 4, point 2 opens: `equipage/` and what
is below it. What lies above the base is not judged, and a link there is
followed (0006, section 4, point 4 and section 7, step 2).

The live layer (a real install, the real gateway) runs in no public CI: the
pull request names the target that ran, or says "not re-proven".
