# 0008 — Alpaga, the front door of the suite

Status: Accepted by the owner on 2026-12-26, as written, on #103. Proposed on
2026-12-25, issue #93; the owner's three answers of 2026-12-25, quoted in
the context, are its premises. Amended on 2026-12-30: rules 1.4 and 2.3 and
the Verification row on a handoff, by the owner's acceptance of decision
record 0009 on #164.

This record fixes how a user reaches the tools of the suite: through Alpaga,
which becomes the front door, while Equipage stays the registrar of
[decision record 0001](0001-shape-and-scope.md). The key words MUST and
MUST NOT are used as in BCP 14
([RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html), section 2): only
in capitals, only for what an implementation is held to.

## Context

Decision record 0001 makes Equipage a registrar between peer tools: each
tool applies a verified profile with its own writer, keeps its own key and
sends its own requests. No tool is the entry of the suite. Each is opened on
its own, and nothing shows a user where the others are.

On 2026-12-25 the owner asked to consider Alpaga as the entry client of the
suite's interface: Alpaga loading Equipage, Equipage wiring the other
tools, Alpaga using the workflow engine on the workstation, an
organisation's hosted iterion instance as the server side, Sepia, and the
organisation's model gateway. The owner answered three questions that day,
and the answers are the premises of this record:

1. **A front door, not a hub**: option A below.
2. **Sepia linked first, then a tab**: Alpaga links to Sepia first; a trial
   of Sepia in a tab of Alpaga's shell follows. Both modes stay available
   as an interface preference, and the tab becomes the default once its
   integration is ready.
3. **The first slice unchanged, the hosted instance second**: the hosted
   iterion instance is the second slice, ahead of the rest of horizon H4.

### What the hosts bring

| Fact | Where it is read | What it makes possible, or rules out |
| --- | --- | --- |
| Alpaga is the one tool of the suite with a verified identity | [Decision record 0002](0002-trust-chain-and-signed-envelope.md), section 4: Alpaga passes the server name of its signed-in Matrix account to `bind`; Sepia states the absence of an identity | A front door that knows the user's organisation without asking the user. `bind` attests an organisation for a Matrix server: it is no sign-in to another service, and proves no membership when two delegations share an anchor (rule 7 of that section) |
| Alpaga ships on Mac, Windows and Linux, and in a test version on iPhone and Android, where an application starts no second program | Alpaga's `README.md`; decision record 0001, "What the hosts impose" | On a phone, a workflow runs only on a hosted instance reached over HTTP |
| Alpaga starts iterion on the desktop, pinned by digest, with its own gateway key in the engine's environment. Nothing confines iterion today; Alpaga's decision record `0003-iterion-dans-le-bac-du-systeme.md` decides the system's process sandbox, pending its prototypes | Alpaga's `src-tauri/src/iterion.rs` and `iterion/desktop/workflow.rs`; that record | The local engine stays an integration of Alpaga's own, as decision record 0001, section 7, says. Its confinement is not an established property |
| Alpaga has a tab shell: a registry of integrations, each off until the workstation turns it on, each granted only what it declares (origin, files, network, permissions, messages) | Alpaga's decision record `0002-integrations-eteintes-par-defaut.md`; `src-tauri/src/coque.rs`, `coque/declaration.rs`, `coque/registre.rs` | A place in Alpaga's window for another tool's interface |
| That shell opens tabs on Mac and Windows only. Each tab is a web view of its own, not a frame, and Alpaga's engine can run a script in it (`coque::eval`). Its page comes from Alpaga's own scheme on Mac, from an `https` address under `localhost` that the web view intercepts on Windows, and from files the app ships or embeds. Its network is none, or `https` and `wss` servers the engine reads before opening; a page granted a server keeps WebRTC, which can reach other addresses. A page whose code another publisher writes opens no tab without the right to the microphone (`Integration::own_code`) | `src-tauri/src/coque.rs`, `coque/declaration.rs` | No form today for the page of a program running on the workstation; whoever hosts a tab can read it |
| Sepia is a Linux desktop application. Its page is served by its own server on the loopback, which checks the exact Host and Origin and trades a one-time code for its key; its content policy carries `frame-ancestors 'none'` | Sepia's `README.md`, its decision record `0002-desktop-application.md`, `gui/security.ts`, `gui/server.ts` | Linux is the one platform where both Alpaga and Sepia run, and Alpaga's shell opens nothing there. The content policy governs a frame, not a separate web view |
| iterion Cloud is a multi-tenant deployment of iterion (organisations, teams, a REST API). Users sign in with a password or a single sign-on provider, an organisation's own identity provider among them, and land in a team. Its CLI signs in through an approval in the browser that mints a personal access token; a token's team is fixed when it is minted | iterion's `docs/cloud-overview.md`, `docs/cloud-user.md`, `docs/cloud-cli.md` | A client for Alpaga over HTTP, phones included. Whether the identity provider behind a user's Tchap account can also sign the user in to the instance is not verified |
| A hosted run resolves its model credential on the instance, through tiers: the team's own, the organisation's, then shared tiers. A run that resolves none is queued by default; its runner then falls back to the ambient environment of its pod, or fails at its first model call, unless the instance is set to refuse such a run at launch. That refusal is read per route: one funded provider is enough, and a route the instance cannot attribute to a provider is never refused | iterion's `docs/cloud-llm-credentials.md` | The gateway key of a hosted run never has to pass through a workstation, provided the instance holds the intended source |

Alpaga was read on 2026-12-25 on its default branch, 51 commits after tag
`v0.4.26`; Sepia the same day on its default branch, 25 commits after tag
`v0.1.0-preview.2`; iterion at tag `v7.63.0`. Every statement about a host
is read again at the tag it ships before the work that relies on it starts
([hosts](../agents/workflow/host-repositories.md#reading-host-source)).

## Options considered

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| **A. A front door; Equipage stays a registrar (chosen)**: Alpaga presents the suite and configures its own integrations; each tool keeps its credential, its writer and its consent | No rule of decision records 0001, 0004 or 0005 moves; the identity and the phones Alpaga brings serve the suite; each tool still works alone | No single sign-in for the suite: each tool obtains and keeps its own credential, and the gateway key of the first slice is typed once per tool (decision record 0004, option C); two ways of reaching Sepia to maintain | A user signs in to Tchap in Alpaga, sees the gateway's models in the digest with no address typed, and opens Sepia from Alpaga's suite menu; Sepia asks once for its own key |
| B. A hub inside Alpaga: Equipage, in Alpaga's process, starts the other tools and holds and hands out their credentials (the gateway key, the instance's token, Sepia's key) | One sign-in, one place to revoke | Reverses decision record 0001, section 5 (a registrar, never a broker) and section 9 (no token-exchange server), and decision record 0004 (option C; rule 4, no tool reads another tool's key store). One process, whose page renders text from strangers, holds every credential of the user: the adversaries T5 and T6 of [decision record 0005](0005-threat-model.md) reach all of them at once. Sepia adds no third-party package next to its credentials and reaches nothing at start-up (decision record 0001, "What the hosts impose"), so it does not apply what another tool decides for it. A phone has nothing to start | A script injected through a rendered message reaches an engine command of Alpaga (the adversary A1 of Alpaga's threat model, `docs/modele-de-menaces.md`) and leaves with Sepia's key and the instance's token along with Alpaga's own |
| C. No front door: the tools stay peers, as decision record 0001 has them | Nothing changes | The suite has no entry; a phone has no workflow before horizon H4; the identity Alpaga holds serves Alpaga alone | A user on a phone asks for a digest: there is none, because the engine cannot start there |

## Decision

### 1. The front door

1. Alpaga is the front door of the suite. It presents the suite's tools,
   in its suite menu and in the tabs of its shell, and configures its own
   integrations from the resolved view (`equipage.resolved/1`), through its
   adapter and with its own writers.
2. Equipage stays what decision record 0001 makes it: nothing resident
   (section 4), a registrar and never a broker (section 5), and the
   non-goals of section 9. Decision record 0004 stands: one key per tool.
3. A credential belongs to the tool that obtained it and keeps it. Sepia's
   key, the one-time code and the key of Sepia's interface, and what the
   hosted instance holds for its runs are not Alpaga's. Alpaga's own key,
   handed to the workflow engine Alpaga pins and starts, stays Alpaga's: it
   is the release site decision record 0004, rule 6, lists for Alpaga. The
   front door MUST NOT store, read, copy, log or relay a credential or a
   consent of another tool, and MUST NOT write another tool's files
   (decision record 0004, rule 4, for the key store). In a Sepia tab
   (section 2), Sepia's own page, in its own web view and origin, holds what
   Sepia gives it; what Alpaga controls MUST NOT obtain it: its chat page,
   its engine and the commands and scripts the engine runs, its storage,
   its logs.
4. A handoff to another tool carries draft data the user gave or chose:
   never a credential, never a configuration, never a claim of trust. The
   receiving tool shows its own trust state and what it applied, and asks
   for its own import, consent and credential before it acts.

   *Amended on 2026-12-30 by the owner's acceptance of
   [decision record 0009](0009-installing-alpaga-the-entry-point.md),
   rule 1.2:* "Its own import" reads "its own application of a verified
   generation, imported there or already in the shared state".
5. Every tool stays usable without Alpaga, as it stays usable without
   Equipage. Sepia is configured from the profile by its own path (lot 4 of
   decision record 0001). Nothing done for the front door makes Sepia or
   iterion fail when Alpaga is absent.
6. These rules bind Equipage, and are the conditions on which Equipage
   supports Alpaga as the front door. Alpaga's role, its screens and what
   it keeps are Alpaga's decisions, recorded under its rules and in its
   language, after the owner's go
   ([hosts](../agents/workflow/host-repositories.md)). Alpaga's record
   adopts each condition before the work it governs starts; a condition it
   rejects comes back to this record, and no work built on Equipage starts
   around it.

### 2. Sepia: linked, then a tab

1. **Linked first.** Alpaga opens Sepia through a visible handoff, "open in
   Sepia", the bridge horizon H2 already names (decision record 0001,
   section 8), on a device where Sepia is installed: Linux, at the commits
   read. The handoff follows rule 1.4 and gets its own contract and record:
   what it carries, how Sepia receives it, and how Sepia shows it as a
   draft before it acts. That record cannot use a session-bus name, which
   Sepia weighed and refused, nor a URL scheme shared by the tools
   (decision record 0001, section 9).
2. **Then a tab trial.** A trial puts Sepia's interface in a tab of Alpaga's
   shell. It starts once each of its conditions is answered by the host
   that owns it:

   | Condition | Owned by |
   | --- | --- |
   | A platform where the shell opens tabs and Sepia runs: the shell on Linux, or Sepia on Mac or Windows | Alpaga's teams, or Sepia's maintainers |
   | A form of tab for the page of a program running on the workstation, served over plain `http` on the loopback | Alpaga's teams |
   | The rule that keeps another publisher's page out of a tab, and the WebRTC route a granted server opens, answered without granting Sepia the microphone | Alpaga's teams |
   | Sepia accepts Alpaga as the user agent of its page, and the trial specifies and tests how that page authenticates in the tab without a code, a key or a token passing through what Alpaga controls: the address the engine opens, its commands, the scripts it injects or runs. Neither path of Sepia qualifies as it stands. The browser's puts a one-time code in the page's address, which Alpaga's engine receives before it loads the tab; the desktop window's rests on Sepia's own window and proxy, where the page receives a token of the proxy and never the server's key. An adapted path is a new path, decided by Sepia, which keeps its checks of the exact Host and Origin | Sepia's maintainers, with Alpaga's teams |
   | The boundary of rule 1.3 held in the tab: every script Alpaga's engine injects or runs there, its initialization scripts included, is on a closed list fixed in Alpaga's record with its inputs and its effects, and no message the tab's channel brings to the engine, accepted or refused, carries anything read from the state of Sepia's page: the engine reads the body of every message before it judges it | Alpaga's teams |

3. **Both modes stay.** Linked or tab is an interface preference of the
   user. Once the tab is qualified on a platform, it becomes the default
   there. Where Sepia runs, the linked mode stays, and it is the only mode
   where the tab is not qualified. Where Sepia does not run, a phone or a
   desktop without it, the front door says that Sepia is not available
   there and offers nothing that would act.

   *Amended on 2026-12-30 by the owner's acceptance of
   [decision record 0009](0009-installing-alpaga-the-entry-point.md),
   section 3:* "A desktop without it" is a desktop where Sepia does not run.
   Where Sepia can run and is not installed, the front door may offer to
   install it, as that section says.
4. The outcome of the trial, qualified or not, is recorded. A trial that
   fails leaves the linked mode as it was.

### 3. The hosted workflow instance: the second slice

1. The second slice brings an organisation's hosted iterion instance to
   Alpaga, ahead of the rest of horizon H4. Minted keys and the Tchap tool
   server for agents stay in H4.
2. The instance is a new capability of the profile, with its own contract
   and its own record: its name, its members and its evolution are fixed
   there, not here. No member name is reserved in advance
   ([decision record 0003](0003-organisation-profile-and-resolved-view.md),
   rule 14). Its hosts are listed in the root-signed delegation, in `hosts`
   or `standby_hosts`, or the profile is refused with `host_not_delegated`
   (decision record 0002, section 3): the slice needs a delegation
   re-issued by the root, and each tool that applies or uses the
   instance's resource records its own consent to it (decision record 0003,
   rule 42). The capability's record also fixes how a request target
   derives from the admitted destination: the `Endpoint` of decision record
   0003 has the two forms of a model gateway, which a host takes whole
   (rule 23), so the instance's routes need a rule of their own, or an
   amendment of decision record 0003, before the client is written.
3. Alpaga is the instance's client. Its own HTTP client sends only to the
   destination `admit()` builds (decision record 0003, rule 41), with the
   identity of the signed-in account passed as in every admission (decision
   record 0002, section 4). That identity decides admission alone: it does
   not sign the user in to the instance, and it proves no membership of a
   team there.
4. Alpaga's access to the instance is a credential of Alpaga's own, kept in
   Alpaga's store and bound to its destination (decision record 0004). The
   record of the slice fixes how it is obtained, by the instance's approval
   in a browser or by a sign-in the instance shares with Tchap, through
   [the pq-crypto skill](../../.agents/skills/pq-crypto/SKILL.md); which
   team of the instance it acts for, and how that team is matched to the
   account; and what happens to it and to a run in flight at sign-out, at a
   change of account and at a change of organisation. At the least, it is
   erased with the account's store, as Alpaga's gateway key is (decision
   record 0004, rule 1). At each release, the token is sent only when the
   signed-in account, the admitted organisation and resource, and the team
   and scope the token was obtained for all match what its binding recorded
   (decision record 0004, rule 5); a mismatch refuses before anything is
   sent.
5. Before any message Alpaga decrypted leaves the device for the instance,
   Alpaga records a consent that names the classes of data its sending code
   transmits, through the confirmation outside the page that decision
   record 0005, section 3, requires of Alpaga's consent, once Alpaga has
   decided and built it (gate "Alpaga's records" below). Without it,
   nothing is sent; a new class asks again (decision record 0003, rule 43).
6. The model credential of a hosted run stays on the instance. Alpaga MUST
   NOT send the gateway key, or any key of another tool, to the instance.
7. The local engine stays Alpaga's own integration. The instance adds a
   path and removes none. Which one runs a given workflow is Alpaga's
   choice, shown to the user.
8. The slice waits on these gates, each a `gate:` ticket of its epic before
   any of its work starts. The amendments of section 5 to decision record
   0001 are on `main` before any contract or client of the slice freezes
   (decision record 0007, "How an answer that amends a record lands"):

   | Gate | Who answers | What is awaited |
   | --- | --- | --- |
   | Instance | The owner, with the instance's operator | An instance deployed and reachable from a user's workstation: its network position, DNS, TLS; its hosts in a delegation re-issued by the root; the certificate authorities and the proxy sources of Alpaga's client for it qualified on what ships (decision record 0005, section 6, point 6) |
   | Model credential | The owner, with the instance's operator | The credential source the instance resolves for the organisation's runs; every route of the workflows Alpaga sends funded by that source, or refused before launch, since the instance's refusal is per route and spares a route it cannot attribute; the ambient fallback of its runners disabled, or qualified as that source |
   | Identity | The owner, with the instance's operator | How an Alpaga user is known to the instance and matched to a team, the scope of Alpaga's token, and whether the instance's sign-in can rest on the identity provider behind the user's Tchap account |
   | Personal data | The owner, with the data protection officer | An opinion on sending messages Alpaga decrypted on the device to a hosted instance for a workflow, then the owner's recorded decision on the classes of data named; a decision against keeps the gate closed |
   | Alpaga's records | Alpaga's teams | Alpaga's threat model and personal-data page revised for data leaving the device toward the instance; its confirmation of a consent outside the page decided and built (decision record 0005, section 3, where it stays open); Alpaga's own record for the client |
   | Phones | The owner, with Alpaga's core team | Before the slice reaches a phone: the record of the phone platforms (decision record 0001, section 8), the state of decision record 0006, section 12, built there, and iPhone and Android builds of the client qualified, the instance reached from those devices. The desktop may come first |

### 4. The first slice is unchanged

Decision record 0001, section 7, stands as written: one gateway, two tools,
and the cross proof of lot 3b as its definition of done.

### 5. What changes on acceptance

Each change below is a pull request that follows acceptance, and each
amendment is written at the rule it amends, with a dated line, as the
earlier amendments of decision record 0001 are.

| Where | Change |
| --- | --- |
| Decision record 0001, section 7 | The client of the hosted instance in Alpaga named as the second slice |
| Decision record 0001, section 8 | The hosted instance leaves H4 for the second slice; the tab trial joins H2 beside the handoff |
| [AGENTS.md](../../AGENTS.md), candidate pillar 5, and its long form in [the philosophy](../agents/philosophy.md) | "Hosts stay usable without Equipage" extended to Alpaga. AGENTS.md held 6099 bytes of its 6400 on 2026-12-26 |
| The board | An epic for the second slice; H4 keeps minted keys and the Tchap tool server; H2 gains the tab trial |
| The hosts | Alpaga's own record for the front door; Sepia's decisions on the handoff and on the tab. Each on the owner's go |

## Consequences

**What it costs.**

- Alpaga carries the suite's experience. Its roadmap, its teams'
  agreements (gate A of decision record 0001) and its rules shape what a
  user sees of every tool.
- Each integration added to the front door widens what Alpaga's window
  holds beside encrypted messages. Alpaga's decision record 0002 names that
  risk: a page less tried than the chat, in the same window.
- Two ways of reaching Sepia are maintained, and the linked mode is never
  dropped where Sepia runs.
- Each tool still obtains and keeps its own credential: the front door is
  not a single sign-in for the suite.

**What it forbids.** A credential of another tool stored, read, copied or
relayed by Alpaga; Alpaga configuring Sepia or iterion by writing their
files; a handoff that carries trust; a tool that fails without Alpaga; a
hosted run that receives the gateway key from a workstation; a decrypted
message sent to the instance before its consent.

**What becomes possible.** Workflows on a phone, through the instance, once
the record of the phone platforms lands; one place where a user finds the
suite; the identity Alpaga holds serving the instance's admission.

**What it locks, beyond today.** The direction of the suite's interface:
later bridges are designed from Alpaga outward. Another entry, Sepia's own
interface for instance, stays possible, and is no longer the default
design.

**What stays open, and who answers.**

| Question | Answered by |
| --- | --- |
| The handoff's transport: what it carries, how Sepia receives it | Its record, with Sepia's maintainers |
| The page form and the authentication of a Sepia tab | Alpaga's teams and Sepia's maintainers, at the trial |
| The instance's capability, its contract, its request targets, its client, its sign-in and its team scope | The record of the second slice |
| Whether the instance appears as screens of Alpaga or as a tab | The record of the second slice, with Alpaga's teams |
| Which workflow runs on the workstation and which on the instance | Alpaga |

## Verification

Every witness runs in the deterministic layer: a local fake gateway, a local
fake instance, synthetic keys, scratch homes. A fake serves under reserved
names resolved locally, over TLS with a test authority, as the fake gateway
of the first slice does, since the constructor of an endpoint accepts
`https` and a DNS host only (decision record 0003, rule 20). A "nothing
received" counts only when the same install first sent through the normal
path. The live layer is "not re-proven" until a disposable install runs it.

| Guarantee | Positive witness | Negative witness, red on its mutation |
| --- | --- | --- |
| No credential of another tool in Alpaga (rule 1.3) | Alpaga's handoff and, at the trial, its tab run; Sepia sends from its own store | Alpaga's processes run under a trace of the files they open, or with Sepia's store under a deny that records an attempt: any open of Sepia's store is red. Mutation: an adapter of Alpaga that reads Sepia's store and discards the value |
| A handoff carries no credential and no trust (rules 1.3, 1.4 and 2.1) | "Open in Sepia" opens the expected draft | The captured handoff holds no marked key, token or one-time code; a Sepia with nothing applied that receives it shows its own state and sends nothing before it applied a generation itself, with its own consent and key. Mutations: the key added to the handoff; Sepia acting on the handoff alone |
| A tool without Alpaga (rule 1.5) | On a scratch home with no Alpaga, Sepia imports a bundle and sends to the fake gateway | After an import, what Alpaga writes is removed: Sepia still sends. Mutation: Sepia's adapter reads a path only Alpaga writes |
| The instance's destination (rules 3.2 and 3.3) | Alpaga reaches the fake instance at the admitted destination, through its real `admit()` and HTTP client: on the desktop, and on each phone build before the slice reaches a phone | A profile whose instance host the delegation does not list is refused; a profile that moves the instance to the second delegated host: nothing sent before consent; a redirect is not followed. Mutation: the destination taken from the published generation instead of the applied record |
| Consent before decrypted messages leave (rule 3.5) | After the consent, a run's request reaches the fake instance with the messages | Before it, or with the consent command driven from the page instead of the confirmation outside it, the fake instance receives nothing; the consent record is read back from Alpaga's store. Mutations: the consent check removed; the confirmation outside the page bypassed |
| The instance's credential at sign-out (rule 3.4) | Before sign-out, Alpaga's request carries its marked token | After sign-out, the token is gone from Alpaga's store, read back, and no request carries it. Mutation: the erasure removed |
| The token released for its account and team only (rule 3.4) | The token is sent for the account, organisation and team it was obtained for | After a change of account, under a profile of another organisation, for another resource of the same organisation, or with a token obtained for another team or another scope, the fake instance receives nothing and the refusal is reported. Mutation: each member of the match dropped in turn |
| The gateway key never reaches the instance (rule 3.6) | A hosted run reaches the fake instance | The fake instance receives no request, header or body that carries the marked gateway key. Mutation: the key added to the run's request. How the instance resolves its own credential is proven by iterion's tests, not by a fake |
| The local engine or the instance, as chosen (rule 3.7) | Each path, chosen through Alpaga's real control, is shown to the user and sends: the local engine to the fake gateway, the instance path to the fake instance | With the local engine chosen, the fake instance receives nothing, and the reverse. Mutations: every run routed to the instance; the path shown not the one used |
| A Sepia tab holds no Sepia secret (rule 2.2) | At the trial, Sepia's page works in the tab | After each script of the closed list has run in the tab, every message body the tab's channel brought to the engine, accepted or refused, read at the channel's entry, and Alpaga's chat page, engine events, store and logs hold no marked Sepia code, key or token, and the address the engine opened holds none. Mutations: a listed script changed to send the marked secret through one of its effects (an accepted message, a message of a kind the channel refuses, an event, a log); the code placed in the tab's address; the code passed through an engine command |

Not witnessed by a test: rule 1.6 and the hosts' own decisions, checked by
reading the hosts' records; the wording each host shows of the front door,
checked in review of that host's pull request.
