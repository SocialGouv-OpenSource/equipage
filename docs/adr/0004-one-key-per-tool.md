# 0004 — One key per tool

Status: Accepted by the owner on 2026-12-23, as written: what this record marks as proposed is accepted with it. Amended on 2026-12-23: rules 6 and 8, by the owner's answers on #42. Amended on 2026-12-24: rules 6 and 8, by the owner's answer B1 on #78, recorded in decision record 0007. Amended on 2026-12-30: rule 11 and one open question, by the owner's acceptance of decision record 0009 on #164.

## Context

The first slice configures one resource, the organisation's model gateway, in
two tools: Alpaga's digest feature and Sepia. The signed profile gives the
address, the models and the advised model and effort; its format has no
member for a secret
([decision record 0003](0003-organisation-profile-and-resolved-view.md),
rules 6 and 7).
The gateway authenticates a caller by a key the user types. This record says
where that key lives, who may read it and where it may be sent.

The key is a bearer secret: "any party in possession of the token (a
'bearer') can use the token in any way that any other party in possession of
it can" (RFC 6750, section 1.2). Two questions follow, and only two: who can
read the store, and which destination receives the key. The same RFC holds
the client to both: "Client implementations MUST ensure that bearer tokens
are not leaked to unintended parties" (section 5.3). The gateway key is not
an OAuth token; the RFC is cited for the definition and the duty, not as the
gateway's protocol. Both passages were read on 2026-12-22 in the RFC Editor's
text of RFC 6750.

What the hosts do today, read on 2026-12-22. Alpaga: its default branch, 57
commits after tag `v0.4.15`; `storage.rs` and the personal-data page do not
differ from that tag. Sepia: its default branch, 14 commits after tag
`v0.1.0-preview.2`; the files cited do not differ from that tag.

| Host | Fact | Where |
|---|---|---|
| Alpaga | The Matrix session lives in the system keychain, through `keyring` 3.6.3; on macOS an item is read without a prompt only by the application that created it | `src-tauri/src/storage.rs` lines 1-23, `src-tauri/Cargo.lock` |
| Alpaga | A Linux desktop without a Secret Service cannot keep the session at all | `src-tauri/src/storage.rs` lines 36-47 |
| Alpaga | Sign-out removes the account's local store; the personal-data page promises "à la déconnexion" for what that store holds | `teardown` in `src-tauri/src/matrix.rs`, `docs/donnees-personnelles.md` |
| Alpaga, work in flight, one commit ahead of its default branch | Its digest storage keeps the key in one record with the full base address it was typed for, path included (`StoredKey`); a changed address without a newly typed key is refused (`key_serves`, `digest_configure`); the configuration and that record are values of the account's local store | `src-tauri/src/matrix/digest.rs` on its published branch; read again when it lands |
| Sepia | One writer of a provider: the definition in `models.json`, the key in `auth.json`, written in that order | `extensions/shared/provider-store.ts` lines 1-4 and 28-32 |
| Sepia | A key is stored as `{ type: "api_key", key }` under the provider identifier | same file, lines 459-463 and 545 |
| Sepia | The writer carries secret header values and prices over to a rewritten definition only when `baseUrl` and `api` are unchanged: it already has a notion of "same destination" | same file, `saveProvider` |
| Sepia | An address typed by hand may be `http` or `https`, on any host: "loopback and private addresses are allowed" | same file, `isPlainEndpoint` (lines 180-185); header of `extensions/shared/destination.ts` |
| Sepia | Its own code sends the key when it lists a provider's models, in the header and at the path the provider's `api` calls for: one address under two APIs is two ways of presenting a key. A classifier call goes through the agent library's model client in the session's process; a delegated agent is a process Sepia's runner starts; a session start carries its reason, `resume` among them | `extensions/shared/discovery.ts` (`requestFor`), `extensions/permissions/classifier.ts`, `extensions/subagents/runner.ts`, `extensions/shared/verified-store.ts` |

Two facts come from outside the hosts:

- The Secret Service specification mandates no access control: "This
  specification does not mandate any form of access control" (Secret Service
  API Draft, version 0.2, chapter 10, as published by freedesktop.org and
  read on 2026-12-22); a service "may ... allow any client application to
  access items or collections unlocked by another client application"
  (chapter 8). What a given keychain service enforces beyond the
  specification is **not verified** here.
- The organisation's model gateway issues personal keys named per tool. Stated
  by the owner; **not verified** in this record against the gateway.

Sources: the owner's approved plan, which decides one key per tool, a key
bound to its destination and checked at use, and minted keys at a later
horizon; and the reviews of the earlier designs and of that plan, whose
reasons are restated below in their own words, since those reviews are not
published.

## Options considered

| | A. One shared keychain entry, typed once | B. Shared only in a confined build | C. One key per tool |
|---|---|---|---|
| Typing | once for the suite | once or twice, depending on the build | once per tool |
| New secret surface in Equipage | a keychain adapter, a release verb in the CLI | the same, plus a per-build switch | none |
| Agent subprocess of a suite tool | within reach of the entry, unless its host proves it has no route to the keychain service | closed where that proof exists, open elsewhere | no route added by Equipage |
| Alpaga's promise at sign-out | reversed: a secret outlives it | reversed | kept |
| Without a Secret Service | no key for either tool, or a second code path | the same | each tool works as it does today |
| The gateway's per-tool keys | one key stands for two tools | the same | one key per tool, when distinct keys are issued and entered |
| "Forget" | one entry removed; Sepia's literal copy stays | the same | per tool, and says so |

**A. One shared keychain entry, typed once.** Equipage owns one entry of the
desktop keychain; both tools read it.

- Wins: the user types the key once; a rotation is typed once; one place
  shows whether a key is present.
- Loses, each alone sufficient:
  1. It stores one key where the gateway issues one per tool: accounting and
     revocation at the issuer no longer tell the tools apart.
  2. A keychain entry is within reach of every process of the user's
     session that can talk to the keychain service: the specification
     mandates no access control (Secret Service chapters 8 and 10). An
     agent subprocess of a suite tool runs with the user's rights, so the
     agent harness would sit next to the suite's key by design, unless its
     host proved that the agent has no route to that service
     ([decision record 0005](0005-threat-model.md) names that adversary).
  3. A secret that outlives a tool's sign-out reverses a promise Alpaga makes
     in its personal-data page, on paths reserved to its core team.
  4. Nothing works without a Secret Service: Alpaga documents the desktops
     that have none, and the `keyring` crate documents that its store "doesn't
     work 'out of the box' on WSL" and has known issues headless (docs.rs,
     `keyring` 3.6.3, module `secret_service`, read on 2026-12-22). Sepia
     uses no keychain today: its carrier, extensions, server and desktop
     name none at the tag read.
  5. Sepia must still hold a literal copy in `auth.json`, the file its agent
     reads: the "single" entry is one of two copies, and the copies drift.
  6. The earlier designs gave the entry three incompatible addresses and
     three size bounds: "the same entry" is a property to prove on
     every platform, with one keychain library pinned on both sides.
- Case: a user suspects a leak and removes the shared entry
  from Alpaga; the entry is gone on screen, Sepia keeps authenticating with
  its copy, and nobody revoked the key at the gateway.

**B. Shared only in a confined build.** The shared entry exists only where the
agent harness is proven to have no route to the keychain service; every other
build keeps a key of its own.

- Wins: removes loss 2 of option A where the proof exists.
- Loses: losses 1, 3, 4, 5 and 6 stand. The proof is a guarantee the host
  would have to give and witness, for an option that needs nothing else of
  it. The same user gets two behaviours and cannot predict which one a
  given install has.
- Case: a user of the ordinary build is asked for the key twice, a user of
  the confined build once; the support answer to "where is my key" depends on
  a build property the user does not see.

**C. One key per tool.** Each tool keeps its own key in the store it already
has; Equipage holds none.

- Wins: no secret surface is added; each tool keeps its own promise about
  erasure; a key can match what the issuer names, tool by tool; a tool works
  wherever it works today; the Equipage binary carries nothing an agent
  could be made to release.
- Loses: the key is typed once per tool; a rotation is typed in each tool;
  no single gesture forgets the key everywhere.
- Case: a user with both tools imports the signed bundle once, sees the
  gateway and its models in both without typing an address, and is asked for
  a key once in Alpaga and once in Sepia.

## Decision

Option C. A key is bound to a **destination**, the whole base address, path
prefix included, never a host suffix and never an origin alone. There are
two kinds, and one predicate per kind:

| The key was typed for | Its destination is | "Same destination" means |
|---|---|---|
| A resource of a profile | The `Endpoint` of the contract, built by its one constructor (decision record 0003, rules 19 to 22) | `origin` and `root` byte-equal |
| An address entered by hand | The exact string the host stores for that provider, and in Sepia its `api` beside it. Nothing normalises it: the constructor of the contract refuses addresses a host accepts by hand (plain `http`, a single label, an address literal, a loopback name) | That string, and `api`, byte-equal |

Across kinds: a hand-entered address is the same destination as a
profile's only when the constructor of the contract accepts the string and
yields an `Endpoint` whose `origin` and `root` are byte-equal to the
profile's and, in a host that stores an API beside the address, that API is
the one its adapter writes for the resource. The API identity is part of
the binding because it decides in which header and at which path the key
travels: a key entered by hand for one API is not reused for another API at
the same address. In every other case the two differ, and a new key is
asked for.

**Where a key lives**

1. Each tool keeps its own gateway key in its own store, protected and erased
   by that tool's own rules.

   | Tool | Store | Writer | Local erasure |
   |---|---|---|---|
   | Alpaga | the digest storage of the account's local store | its digest configuration command | sign-out, with the account store |
   | Sepia | its credentials file, one entry per provider identifier | `saveProvider` | `removeProvider` with the credential, the key first (lines 658-662) |

2. There is no shared keychain entry. Equipage defines no entry, no address
   of one and no adapter to a keychain.
3. Equipage holds no secret in the first slice. An implementation MUST NOT:
   - link a keychain library into a crate of the application graph;
   - give the CLI a verb that reads, writes, releases or tests a key, or an
     option or stream that accepts one
     ([decision record 0001](0001-shape-and-scope.md): no network, no keychain);
   - write a key, a fingerprint of a key or a digest of a key into the
     profile, the resolved view, a consent record or the shared state
     ([decision record 0006](0006-shared-state-protocol.md)).
4. No tool reads another tool's key store. The record does not assume the two
   keys differ: a user may type the same key twice. Independence at the
   issuer (accounting, revoking one tool without the other) therefore holds
   only when distinct keys are issued and entered; with one key typed
   twice, a revocation cuts both tools.

**The key is bound to its destination**

5. A tool stores, with each key, a **binding**: the destination the key was
   typed for and, for a resource of a profile, the organisation and resource
   identifiers. The binding lives in the tool's own store and is written only
   by the gesture that enters the key or by the consent of rule 8.
6. The binding is checked **at use, site by site**. At every point where
   the host's own code selects the destination or releases the key, which
   are the sites of the table below, and immediately before the key is
   handed to code that sends, the tool MUST compare the destination of the
   request with the destination of the binding; when they differ the key is
   not released, nothing is sent and the refusal carries a named code. A
   check made only when the key or the address is written does not satisfy
   this rule. At each site the host calls `admit()` (decision record 0003,
   rule 41), or, for a host that starts the binary, `org admit` followed by
   its adapter's consent check and stand-in (same rule), which gives the
   verdict of decision record 0002, then compares the binding.

   *Amended on 2026-12-23 by the owner's answers to decisions 10 and 18 of
   the design page of #42.*

   *Amended on 2026-12-24 by the owner's answer B1, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The named code of a binding mismatch is
   `key_binding_mismatch`, of the class `host`: the host's own code compares
   the binding and refuses.

   **The exception is part of the guarantee.** It holds per site, not per
   request. Inside a Sepia session that is already open, the agent's model
   client reads the address and the key by itself: no request of that
   session is checked, whatever the session's age, and that includes the
   requests made after the generation expired, was revoked or was
   withdrawn. Whether such a session checks again, restarts or has a
   maximum age is not decided here: it is a question for Sepia's own
   decision record (Consequences).

   | Tool | Site | Who sends | Checked there |
   |---|---|---|---|
   | Alpaga | Model listing, preview, launch of the workflow engine | Alpaga's client, then the engine it starts | Yes: every release of the key from its digest storage |
   | Sepia | Discovery (listing a provider's models) | Sepia's own code, with the key | Yes, before the request: Sepia's code holds the key there |
   | Sepia | Opening of a session; choice of a profile; every call of the writer | The agent's model client, afterwards | Yes |
   | Sepia | A session resumed | The agent's model client | Yes: a resume is an opening |
   | Sepia | Start of a delegated agent | The delegated agent's own model client | Yes, at its start, by the runner that starts it |
   | Sepia | Each request of a conversation, of the classifier and of a delegated agent inside a session already open; a retry | The agent's model client, which reads the address and the key by itself | **No**: the exception above. The session is flagged, not cut, and nothing bounds it but its end |

   The MUST of this rule and the verdict of 0002, rule 6.3, bind the sites
   marked "Yes". Decision record 0005 carries the exception as risk R8.

7. In Sepia the binding is held by the writer, as a class. After any
   successful call of `saveProvider`, no stored key remains under a provider
   whose destination differs from the one the key was written for, unless
   that same call carries a newly entered credential. The rule holds for a
   manual edit of a provider through Sepia's own commands as well as for a
   provider Equipage configured. One predicate decides "same destination"
   for the key, the header values and the prices: the one of the table
   above, which for a hand-entered address is the comparison of `baseUrl`
   and `api` the writer already makes. A variant that removes the key
   instead of refusing the change removes it before it writes the
   definition: the writer's order is definition first.
8. Nothing is sent to a new destination before the user consents to it in
   that tool. A tool sends to the destination it **applied**
   (`admit()` builds no other, and a binary host's stand-in carries the
   destination `org admit` answers from the applied record), so a newer
   profile that gives a resource another destination changes nothing by
   being published. The timeline, for each tool on its own:

   | Moment | The previous destination receives | The new one receives |
   |---|---|---|
   | The newer profile is in the shared state, without a raised floor: the tool's position is `superseded` | Requests, as before, signalled (0002, rule 6.3) | Nothing |
   | The newer profile is there with a snapshot whose floor is its pair, the emergency move of 0002, rule 6.7: the tool's position is `revoked` | Nothing, from the tool's next point of selection (rule 6) | Nothing |
   | The user applied the newer generation in that tool and consented to the new destination | Nothing | Requests, once a key is bound to it |

   The consent names the previous and the new destination, is stored by the
   tool and is never given through an option of the CLI. The binding is
   rewritten by that gesture alone; a tool may ask for the key again
   instead, as Alpaga's in-flight storage does. The delegation's exact host
   list is the first gate
   ([decision record 0002](0002-trust-chain-and-signed-envelope.md)), this
   consent the second. So a retired host stops receiving at once only when
   the floor is raised with the move; and a newer profile published by
   whoever holds an organisation key alone stops nobody's sending.

   *Amended on 2026-12-23 by the owner's answer to decision 18 of the design
   page of #42.*

   *Amended on 2026-12-24 by the owner's answer B1, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A consent passed to the binary as an option is
   refused with `usage_invalid`.
9. A key typed for a hand-entered address is bound to that address and, in
   Sepia, to its `api`. It is never released to a profile's destination
   that differs from it by the predicate across kinds stated above: the
   same address under another API is another destination.

**Three words that are not synonyms**

| | What happens | Who does it | What it does not do |
|---|---|---|---|
| **Local erasure** | one tool removes its key and binding from its own store | the user, in that tool; Alpaga's sign-out | touch the other tool's key; make a leaked copy useless |
| **Suspension of use** | the key stays stored and the tool stops sending: binding mismatch, consent withdrawn, or a validity state that stops sending in the table of decision record 0002 | the tool, at use | erase anything; it ends by a new consent or a new import |
| **Revocation at the issuer** | the gateway stops accepting the key | the issuer's operator, outside Equipage | happen from a tool or from the CLI: the profile carries no administration endpoint |

10. A tool's text MUST NOT present one as another. "Forget" says "removed
    from this tool on this device" and nothing about the other tool or the
    gateway.

**Until when**

11. Typing a key per tool lasts until minted keys, a later horizon: a
    credential obtained by a browser sign-in at the gateway, per tool, becomes
    one more credential source behind the same reference (organisation,
    resource, tool). The profile's `auth[]` lists the kinds a resource
    accepts, in the organisation's order; the first slice knows one,
    `typed-key`, and a tool tries only kinds the signed profile names. Rules
    5 to 10 apply to a minted key unchanged.

    *Amended on 2026-12-30 by the owner's acceptance of
    [decision record 0009](0009-installing-alpaga-the-entry-point.md),
    section 4:* "By a browser sign-in at the gateway" reads "by a browser
    sign-in at the service that issues the gateway's keys, which need not be
    the gateway": a gateway may have no accounts of its own.

## Consequences

**What it costs.** What option C loses, and this: no status can say "the
suite has a key". Each tool reports its own, and `equipage org status`
reports none.

**What it forbids.** A keychain dependency or a secret verb in Equipage; a key
copied from one tool to the other by an import gesture; a fallback that
stores a key in a file of Equipage; any wording that lets erasure pass for
revocation.

**What becomes possible.** The issuer can account for and revoke one tool
without cutting the other, under the condition of rule 4: distinct keys
issued and entered. Sepia's "no egress at start-up" and its closed
list of credential files are untouched by the binary it carries. A tool works
on a desktop without a Secret Service exactly as it does today.

**What it does not claim.**

- It adds no route to a key; it does not close the existing ones. A process
  running as the user can still reach what a tool stores for itself: the
  threat model is [decision record 0005](0005-threat-model.md).
- A `models.json` edited outside Sepia's writer is not seen by the writer.
  For a provider Equipage configured, the check at session opening and at
  profile choice catches it; for a hand-made provider it stays Sepia's
  matter.
- This record chooses no cryptographic primitive. A tool that presents a
  bearer key must hold the key itself; storing only a hash of it is the
  issuer's rule.

**What stays open, and who answers.**

| Question | Answered by |
|---|---|
| Who revokes a key at the gateway, how a user asks for it, and where the leak runbook lives (the private profiles repository is the candidate) | the owner |
| Whether the gateway does issue and name keys per tool, and enforces it | the owner, with the gateway's operator |
| Alpaga's in-flight digest storage: rules 5 and 6 are requirements on it. To be re-read when it lands on Alpaga's default branch | the Alpaga slice, before its engine ticket |
| Whether a tool whose position is `superseded` by a profile that moves a destination stops sending to the previous one at once, without a raised floor (rule 8, first row) | the owner, at acceptance of the table of decision record 0002 |
| Whether a key typed by hand is adopted, without typing it again, by a profile's resource whose destination is exactly equal | Alpaga's ticket, under rule 9 |
| Refusing the change or removing the key in `saveProvider` | Sepia's own decision record |
| The open session of rule 6: whether it checks the binding and the verdict again before a request, is restarted, or has a maximum age | Sepia's own decision record |
| The sign-in protocol of minted keys and its primitives: **not verified** here; it depends on the service that issues the gateway's keys (decision record 0009, section 4), and goes through the pq-crypto skill | the record that opens that horizon |

## Verification

Every witness runs in the deterministic layer: two local fake gateways,
synthetic keys, a scratch home. A "nothing received" counts only when the
same install first sent through the normal path. The store is read back, not
the screen. The live layer is "not re-proven" until a disposable install runs
it.

| Guarantee | Positive witness | Negative witness, red on its mutation |
|---|---|---|
| Bound key, checked at use (rule 6) | gateway 1 receives a request carrying the key, through the real client: Alpaga, its pinned workflow engine, the fake gateway; Sepia, its agent's client, the fake gateway | the resource moves to gateway 2: gateway 2 receives nothing before the new consent. Mutation: the comparison removed |
| The path counts (the destination) | an identical address sends | same host, another path prefix: nothing is sent. Mutation: origins compared instead |
| Host move (rule 8) | after the consent, gateway 2 receives the request and the binding names it; between the publication of a move without a raised floor and the consent, gateway 1 still receives, on the same install | a move published with its floor raised: gateway 1 receives nothing from the next point of selection, gateway 2 nothing before the consent; a consent passed as a CLI option is refused as a usage error. Mutation: the destination taken from the published generation instead of the applied record |
| Hand-entered address (rule 9) | a key typed for address A is sent to A; a profile whose destination the constructor builds from the same string is the same destination | the key typed for A is not released to a profile's destination B: gateway B receives nothing; A with a trailing slash added by hand is another destination. Same URL, different API: a key typed in Sepia for address A under one API, then a profile whose resource is at A and which Sepia's adapter writes under another API: the key is not reused, a new one is asked for, and the fake gateway receives no request that carries the first key. Mutations: the two kinds compared by host; `api` dropped from the comparison across kinds |
| Sepia's writer (rule 7) | same address, no credential: the key stays; changed address with a credential: the new key is stored | changed address, no credential, a key stored: afterwards no key stands under the new address, by the organisation path and by the manual one, and with an interruption between the two writes. Mutation: the guard removed |
| Sepia at use (rule 6) | an untouched provider opens a session, resumes one, starts a delegated agent and lists its models: gateway 1 receives each | `models.json` changed outside the writer for a provider Equipage configured, then each of those four sites in turn: refused with its code, gateway 2 receives nothing. One mutation per site. The last row of rule 6 is a stated limit: a test opens a session, expires the generation, and **expects** the open session to keep sending, so that a later claim cannot drift past it |
| Equipage holds no secret (rule 3) | the commands of the CLI run with a marked key present in both tools' scratch stores | the marker is searched in the output, the diagnostics and every state file; `cargo metadata` of the application graph lists no keychain crate. Mutation: a keychain crate added, a marker written to the state |
| Independence of the stores (rules 1 and 4) | after Alpaga's sign-out, Sepia still sends | Alpaga's store, read back, holds no key and no binding. Independence at the issuer is not witnessed: it depends on the keys issued and entered (rule 4) |
| Suspension is not erasure | after a host move published with its floor raised, the key is still in the store and is sent again once consent is given | no request leaves in between, to either gateway |

Not witnessed by a test: the wording of rule 10, checked in review of each
tool's pull request; revocation at the issuer, which no code of the first
slice performs; a lint that refuses secret-shaped values in a profile,
which runs where profiles are signed and is tested there (decision record
0003, rule 7): the core applies no such heuristic.
