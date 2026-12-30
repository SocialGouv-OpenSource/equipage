# 0009 — Installing Alpaga, the entry point of the suite

Status: Proposed on 2026-12-30, issue #164. The target the owner stated that
day, reported in the context, is its premise. Nothing here is in force before
the owner accepts it.

This record fixes how a user goes from installing Alpaga to a configured
suite: what that installation brings, how the organisation's signed file
arrives from an address, who installs Sepia, and how a key is issued to a
tool instead of typed. The key words MUST and MUST NOT are used as in BCP 14
([RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html), section 2): only
in capitals, only for what an implementation is held to.

## Context

[Decision record 0008](0008-alpaga-the-front-door.md) makes Alpaga the front
door of the suite and does not say how a user gets there. As the records
stand, a user installs each tool apart, receives the signed file by hand,
imports it, and types one key per tool.

On 2026-12-30 the owner stated the target:

1. **Installing Alpaga is the entry point.** Alpaga carries Equipage, and
   the rest of the suite is configured from there.
2. **The signed file ends up at an address**, and is no longer only handed
   over.

"Configured from there" is read with
[decision record 0001](0001-shape-and-scope.md), section 5, and decision
record 0008, option A: Equipage verifies and publishes, and each tool then
applies the result itself. This record does not reopen that choice.

### What exists today

| Fact | Where it is read | What it makes possible, or rules out |
| --- | --- | --- |
| Alpaga is to link Equipage in its own process (decision record 0001, option F). At the commit read, its repository names neither Equipage nor Sepia | That record; a search of Alpaga's tree | Installing Alpaga installs Equipage, once gate A is open |
| Alpaga downloads iterion when a function needs it, from iterion's published releases, and keeps it only when its size and SHA-384 are those Alpaga's own release pins | Alpaga's `src-tauri/src/iterion.rs`, `iterion/pin.rs` | A second program that arrives through Alpaga, verified, is a pattern Alpaga already has |
| Alpaga ships on Mac, Windows and Linux, and in a test version on phones. The shared state is built on Linux alone | Alpaga's `README.md`; [decision record 0006](0006-shared-state-protocol.md), section 2 | The entry point is whole on Linux only, until the other platforms have their record |
| A user picks the server of their account in a list Alpaga ships, taken from the public configuration of the messaging service. A server belongs to the operator of that service, and nothing ties it to one organisation | Alpaga's `src/lib/servers.ts`; [decision record 0002](0002-trust-chain-and-signed-envelope.md), section 4, rule 7 | The account's server is no place an organisation can publish in by itself |
| A Matrix server's `/.well-known/matrix/client` may hold additional keys. A home server lists the third-party identifiers it associated with an account, e-mail addresses among them (`GET /account/3pid`) | The Matrix client-server specification, read 2026-12-30 | The e-mail address can come from the home server as a fact. Alpaga does not ask for it today, and whether the service's servers answer it is not verified |
| Sepia is a `.deb` package for Debian and Ubuntu on x86-64. Its release carries a signed list of SHA-384 digests. Installing it takes an administrator's right | Sepia's `README.md`; its release `v0.1.0-preview.2` | Another program cannot install it silently, and should not |
| iterion builds a model gateway that issues keys. "The gateway knows only keys: nobody signs in to it". The iterion server issues a key, from a signed-in session: a personal access token issues none, and a member issues their own only where their team allows it. The service exists; its administration routes are under review; it is not deployed | [ADR-196 of iterion](https://github.com/iterion-cloud/iterion/blob/main/docs/adr/196-the-llm-gateway-reserves-the-most-a-call-can-cost-before-it-leaves.md), decision 2; [its pull request 4857](https://github.com/iterion-cloud/iterion/pull/4857) | A key per tool, revoked alone. A sign-in "at the gateway", as [decision record 0004](0004-one-key-per-tool.md), rule 11, words it, does not fit such a gateway |
| iterion's command line obtains a token through an approval in the browser, which returns it to a listener on the loopback, inside the address. No such approval issues a gateway key | iterion's `docs/cloud-cli.md`, `cmd/iterion/remote.go` | The gesture is known. The exchange is still to be designed |

Read on 2026-12-30: Alpaga on its default branch, 26 commits after tag
`v0.4.30`; Sepia on its default branch, 37 commits after tag
`v0.1.0-preview.2`; iterion on its default branch, 7 commits after tag
`v7.67.0`. Every statement about a host is read again at the tag it ships
before the work that relies on it starts
([hosts](../agents/workflow/host-repositories.md#reading-host-source)).

iterion's gateway is cited as a published component that issues keys. This
record says nothing of which gateway an organisation runs: a profile names an
address, never a product.

## Options considered

### How Alpaga finds the address

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| **A. A link the organisation gives, opened once (chosen first)** | Works as soon as a file is published; asks nothing of anyone else | One gesture, and an organisation has to pass the link around | A newcomer opens the link of the welcome page, Alpaga names the organisation, they accept |
| **B. A lookup from the e-mail domain of the account (chosen next)** | No gesture. The organisation controls its domain, and the delegation already lists it (`email_domains`) | Needs the e-mail address from the home server, and something published at each domain | A user signs in and Alpaga offers the organisation's configuration by itself |
| C. A lookup from the account's Matrix server | No gesture, and Alpaga knows the server already | The operator of the service publishes for every organisation, and one server can hold several | An organisation moves its file and waits for the operator to change the pointer |
| D. A list compiled into Alpaga | No gesture, nothing to look up | An organisation's value in a tool's code (pillar 2), corrected only by a release | A file moves, and every Alpaga not yet updated asks the old address |
| E. One directory for all organisations | One place to look | A central index, which decision record 0001, section 9, refuses; it shows who uses the suite, and its failure is everyone's | The directory is down and no newcomer is configured, in any organisation |

### Who installs Sepia

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| **A. Alpaga opens the page of Sepia's release (chosen first)** | Nothing to build or to keep up to date | The user finds the right file and opens it | A user follows the menu, downloads the package and opens it |
| **B. Alpaga downloads the package its release pins and hands it to the system's installer (chosen next)** | One gesture and the system's own question; the package is verified before it is opened | The version offered is as old as Alpaga's release | A user accepts in Alpaga, gives the administrator's password to the system, and Sepia is there |
| C. Equipage installs it | One installer for every tool | Decision record 0001, section 9: Equipage is not an installer | Equipage would need an administrator's right that nothing else in it needs |
| D. Alpaga runs the installation itself with that right | One gesture less | The process that renders text from strangers holds an administrator's right | An injected script reaches a command that installs packages |

### How a key reaches a tool

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| A. Typed, for ever | Nothing to build; works with any gateway | A secret copied by hand, once per tool, and kept long because replacing it is a chore | A user pastes the same key in both tools, and revoking it cuts both |
| **B. Issued to each tool after an approval in the browser (chosen; typing stays)** | No secret passes through the user's hands; each tool has its own key, revoked alone | One approval per tool; an issuer able to do it; a new authentication kind | A laptop is lost, and Sepia's key is revoked while Alpaga elsewhere keeps working |
| C. Alpaga obtains the keys and hands them out | One approval for the suite | Refused by decision record 0004, rule 4, and by decision record 0008, option B | A script injected in Alpaga's page leaves with every tool's key |

## Decision

### 1. What installing Alpaga brings

1. Equipage arrives inside Alpaga: its crates, called in Alpaga's process.
   Nothing else is installed, started or kept running for it.
2. One import is enough for the workstation. Once Alpaga has imported a
   bundle, the verified generation is in the shared state. Alpaga applies it,
   and any other tool of the suite finds it there, on the user's action, and
   applies it itself, with its own preview, its own consent and its own
   credential. How a tool that applied nothing yet learns which organisation
   to read is not settled by the accepted records ("What stays open").
3. Equipage stays what decision record 0001 makes it. It MUST NOT write a
   tool's files, install a tool, or obtain, hold or pass on a key.
4. This holds where the shared state is built: Linux. On Mac, Windows and
   phones, installing Alpaga brings no profile before the record of those
   platforms (decision record 0001, section 8). Alpaga says so, and its
   manual settings stay.

### 2. The file at an address

1. **The address is a transport and gives no standing.** What is fetched goes
   through the import a file goes through, with every check of it (decision
   record 0002, section 5). The address, the server that answers, its
   certificate and the lookup that found it decide nothing. The file import
   stays (decision record 0001, section 4).
2. **The host fetches**, with its own client. The crates and the binary of
   Equipage reach nothing (decision record 0001, sections 2 and 3). Here the
   host is Alpaga. Sepia still reaches nothing when it starts: it reads the
   shared state or imports a file, and whether it ever fetches, on a user's
   gesture, is Sepia's decision.
3. **The request says nothing of the user.** It is `https` with the peer
   verified, to a host in the grammar of decision record 0003, rule 20: a DNS
   name, never an address literal or a single label. It carries no
   credential, no cookie and no identifier of an account or a device. A
   redirect is refused. The read stops at the bound of a bundle (decision
   record 0002, rule 1.11).
4. **Finding the address is a seam.** Every way yields an address and nothing
   else, so another way is added without touching the rest.
   - First, a link the organisation gives. Alpaga shows the host of the
     address before it contacts it.
   - Next, a lookup from the domain of the e-mail address the home server
     associates with the account, never from a domain guessed out of the user
     identifier (decision record 0002, section 4, rule 4). The resolver gets
     its own record (horizon H3). What it finds is no identity: `bind` still
     compares the account's Matrix server.
5. **The first import of an organisation is a user's gesture. Fetching it
   again is not.** Alpaga keeps, in its own files, the address of the first
   import and the organisation that import published. For that organisation
   it may fetch again while it runs, once a day at most, and whenever the
   user asks.
   - It is the import of rule 2.1, with the inputs of any import: the identity
     of the signed-in account and Alpaga's applied record. With no account
     signed in, nothing is fetched.
   - It is safe because a publication configures nothing (decision record
     0006, section 1): a renewal keeps the tools working, a revocation is
     published (decision record 0002, rule 5.8), and a new profile is
     offered. A new destination still waits for a consent in each tool.
   - A bundle that names another organisation than the kept one MUST NOT be
     published without a gesture. The import takes the expected organisation
     as one more input, which only adds a refusal (decision record 0006,
     section 7).
   - A state in conflict is left as it is: its only way out stays an import
     the user makes (decision record 0006, section 10). Alpaga MUST NOT
     publish without a gesture while its class is a conflict, or when the
     generation is absent.
   - A fetch that fails, or whose bundle is refused, changes nothing: what is
     stored stays judged by decision record 0002, section 6. The user is told
     on the schedule of the warning that section already sets, and at once
     when they asked for the fetch.
6. **Who may read the file.** A bundle is put at an address anyone can read
   only when it holds nothing internal: every host its delegation lists,
   standby hosts included, answers from the Internet, and the organisation
   accepts that its models, notices, e-mail domains and Matrix servers are
   read by anyone.
   - The lint that runs where profiles are signed refuses this use for a
     bundle that has a resource attested `private`. A delegated host that no
     resource uses is for the signers to judge.
   - An organisation with internal hosts keeps handing the file over, or
     serves it after authentication: that is the two-step resolver of
     decision record 0001, section 8, with its own record.

### 3. Sepia, offered by Alpaga

1. Where Sepia runs and is not installed, Alpaga's suite menu offers it.
   First it opens the page of Sepia's published release.
2. Next, Alpaga downloads the package its own release pins, as it does for
   iterion. It compares the size and the SHA-384 before anything opens the
   file, then hands the file to the system's installer. The system asks for
   the administrator's right: Alpaga MUST NOT ask for it, hold it or use it.
3. Alpaga MUST NOT replace, update or remove a Sepia that is installed,
   whatever its version. Its updates are Sepia's.
4. A newly installed Sepia reads the shared generation on the user's action,
   through the binary it carries, never when it starts (decision record 0001,
   section 3, rule 5). Once it has applied one, it may notice at start-up
   that the bytes changed, by the light read of decision record 0006,
   section 6, point 6. It shows the organisation as declared, since it has no
   identity to check (decision record 0002, section 4), and asks for its own
   consent and key.
5. On a platform where Sepia does not run, decision record 0008, rule 2.3,
   stands: Alpaga says so and offers nothing that would act.

### 4. A key issued to each tool

1. `typed-key` stays, and stays the only kind of the first slice.
2. An issued key comes from an approval: the tool opens the browser, the user
   signs in at the **issuer** and approves a key for that tool. The issuer is
   the service that issues the gateway's keys. It is not assumed to be the
   gateway, which may have no accounts.
3. One approval serves one tool, and names it. The key goes from the issuer
   to that tool. It MUST NOT pass through Equipage, the shared state, the
   address of section 2 or another tool: Alpaga never obtains Sepia's.
4. This is a new kind in `auth[]`, with its own contract and its own record.
   That record fixes:
   - the issuer's address, which the signed profile gives and whose host the
     root-signed delegation lists;
   - how the key comes back to the tool, never inside an address a browser
     keeps in its history;
   - how long a key lives, and how it is replaced and revoked.

   Its cryptographic choices go through
   [the pq-crypto skill](../../.agents/skills/pq-crypto/SKILL.md). A tool that
   does not know the kind uses `typed-key` when the profile lists it (decision
   record 0003, rule 4).
5. Rules 5 to 10 of decision record 0004 apply to an issued key unchanged.

### 5. The first slice is unchanged

Decision record 0001, section 7, stands as written: a file imported by hand,
a typed key, Linux, and the cross proof of lot 3b.

### 6. The order

| Step | What the user gains | Waits for |
| --- | --- | --- |
| 1. Alpaga carries Equipage | One import for the workstation | Gate A; the answer on a state directory outside Alpaga's own data (decision record 0001, "What stays open") |
| 2. The file at an address, by link | No file to pass around; renewals and revocations arrive alone | Step 1; Alpaga's own record |
| 3. Sepia offered by Alpaga | No tool to look for | Step 1; how Sepia learns the organisation; the agreement of Alpaga's teams and of Sepia's maintainers |
| 4. A key issued to each tool | No key to copy | The record of the kind; an issuer that issues a key to a named tool |
| 5. The address found from the e-mail domain | No link to open | The record of the resolver; the e-mail address read from a real home server |
| 6. Mac and Windows | The same entry point there | The record of those platforms |

Steps 2, 3 and 4 do not wait for one another. These rules bind Equipage, and
are the conditions on which it supports each step. What Alpaga, Sepia and
iterion do is decided in each of them, under its own rules, after the owner's
go, as decision record 0008, rule 1.6, says of Alpaga.

### 7. What changes on acceptance

Each change is a pull request that follows acceptance. An amendment is
written at the rule it amends, with a dated line.

| Where | Change |
| --- | --- |
| Decision record 0001, section 2, rule 2, the row "Reading a profile bundle" | The host reads a file the user imports, or fetches it under section 2 of this record |
| Decision record 0001, section 4, rule 2 | The address of section 2 is the first untrusted transport, ahead of the resolver |
| Decision record 0001, section 8, the row on a path a tool reads without a user's gesture, and the question on it in "What stays open"; the same question in decision record 0005 | "Every import is a user's gesture" gains its one exception, rule 2.5. A path on the disk stays open |
| Decision record 0001, section 8, the horizons | H2 gains steps 2 and 3. H3: the resolver looks up an address, and its two steps are for a file that holds internal hosts. H4: minted keys wait for "an issuer that issues a key to a named tool", no longer for the gateway's version and licence |
| Decision record 0002, section 6, rule 5 | A renewal reaches a workstation as a file the user imports, or from the address of section 2 |
| Decision record 0004, rule 11, and the question on the sign-in protocol in "What stays open" | "By a browser sign-in at the gateway" becomes "by a browser sign-in at the service that issues the gateway's keys, which need not be the gateway". The protocol depends on that issuer, not on the gateway's version and licence |
| [Decision record 0005](0005-threat-model.md), the scope line and section 5, the row "The source of a bundle" | An address, and the lookup that found it, are named beside a file and its place |
| Decision record 0005, section 8 | R8 no longer says "with file import only"; R13 says that fetching again can spread a snapshot without a gesture; one risk is added, the server of the address |
| Decision record 0006, section 7 | The expected organisation joins the inputs of a publication. Its refusal takes a code that the change that builds rule 2.5 adds to the closed registry, with its vectors |
| Decision record 0008, rule 2.3 | "A desktop without it" is split: where Sepia can run and is not installed, Alpaga may offer it under section 3 |
| The board | The epics H2, H3 and H4 follow the horizons above |
| The hosts | Alpaga's own record for steps 2 and 3; Sepia's decision on step 3; a request to iterion for step 4. Each on the owner's go |

## Consequences

**What it costs.**

- The server of the address sees each workstation that asks: its network
  address and the time, up to once a day.
- Whoever holds that server forges nothing and can withhold. If no newer
  snapshot arrives, each point of selection refuses once the snapshot held
  expires, 45 days at most on a clock that is right (decision record 0002,
  rule 6.4). If renewed snapshots are served with an old profile, that
  profile stays in use, and a newcomer is given it, until it expires or the
  floor passes it (rule 6.8 there). A Sepia session already open is flagged,
  not cut (decision record 0004, rule 6).
- Fetching again can carry what the `snapshot` role signs to a workstation
  with no gesture, a stolen key's signature included: a thief who also holds
  the address stops an organisation as each Alpaga fetches, where an import
  by hand delayed it (decision record 0005, R13). In return, this record
  promises no delay for a revocation: Alpaga may be closed.
- The suite has no single sign-in: each tool asks for its own consent, and
  for its own approval.
- The Sepia that Alpaga offers can be older than Sepia's last release.

**What it forbids.** An address, a server or a lookup that counts as trust. A
network call in Equipage. An organisation's address compiled into a tool. A
bundle with an internal host at an address anyone can read. Alpaga with an
administrator's right. A key obtained by one tool for another.

**What becomes possible.** A newcomer installs one application and is led to
the rest. A renewal is one file replaced in one place. A lost workstation
loses its keys without touching the others.

**What it locks, beyond today.** Little: the address has no standing, so how
it is found, where the file is served and by what can each change alone. What
stays fixed is the separation of roles: the host fetches, Equipage verifies,
the tool applies, the issuer gives the key.

**What stays open, and who answers.**

| Question | Answered by |
| --- | --- |
| Whether Alpaga accepts a state directory outside its own data. If not, one import per tool, said plainly to the user, and rule 1.2 falls | Alpaga's core team |
| How a tool that applied nothing learns which organisation the shared state holds. `org status`, `resolve` and `org apply` take it as an operand, and no verb gives it; the light read is for a tool that already applied. The first slice meets this too, since Sepia is to announce a bundle imported once in Alpaga (decision record 0001, section 7). Proposed: a verb of `equipage.cli/1` that lists the organisations of the shared state, each authenticated as a read is, for the user to choose from | The owner, before a host is built on it. `equipage.cli/1` is frozen, and no host implements it yet: the answer amends decision record 0001, section 3, rule 2, then the types, the schema and the vectors, in that major or in a new one |
| Whether the servers of the messaging service give Alpaga the account's e-mail address. If not, step 5 needs another anchor, and the link stays | Alpaga's teams, on a real account |
| What the lookup reads at an e-mail domain: a well-known location, which has to be registered (RFC 8615), or a DNS record | The record of the resolver |
| Whether the signed profile names the address of its next versions, so that a file can move without a new link. A reader may ignore such a member, so it can be added later (decision record 0003, rule 14) | The change that builds rule 2.5 |
| Whether the pin of Sepia's package stays in Alpaga's release or moves to the tool manifest | The record of the manifest (horizon H2) |
| How often Alpaga fetches again, once a day being a proposal | The owner, at acceptance |

## Verification

Every witness runs in the deterministic layer: a local server under a
reserved name, over TLS with a test authority, synthetic keys, scratch homes.
A "nothing received" counts only when the same install first went through the
normal path. The live layer is "not re-proven" until a disposable install
runs it.

| Guarantee | Positive witness | Negative witness, red on its mutation |
| --- | --- | --- |
| One import for the workstation (rule 1.2) | After an import in Alpaga, Sepia shows the same organisation, pair and digest, and applies it with no file given; with its own consent and a key bound, it sends | On that installation, with the key still bound, Sepia's own consent is withdrawn and Alpaga's is present: Sepia sends nothing. Mutation: Sepia's adapter takes Alpaga's consent for its own |
| The address gives no standing (rule 2.1) | The bundle served at the address is published | The same server, address and certificate serve a tampered bundle, an older one and one of another root: each is refused with the code the file import gives, and the state is unchanged to the byte. Mutation: a check skipped for a fetched bundle |
| Equipage reaches nothing (rule 2.2) | Alpaga's client reaches the server | The binary's verbs run under a trace that counts connections: zero (decision record 0001, "Verification"). Mutation: a fetch planted in one verb |
| The request says nothing of the user (rule 2.3) | The server receives the request | The recorded request holds no marked account identifier, token or cookie. A redirect is not followed, a body over the bound is not read to its end, and an address literal is refused before any connection. Mutations: the account in a header; the redirect followed; the bound removed; the host taken unchecked |
| A new destination waits, however the file came (rule 2.5) | A tool sends to the destination it applied. A newer profile that moves the resource to another delegated host, its floor not raised, is served at the address and published with no gesture. Once the tool applied it, with its consent and a key bound, the new destination receives a request | Published and not applied, the tool's position `superseded` and a key bound to the new destination by the fixture: it receives nothing. Mutation: the endpoint alone taken from the published generation. Then applied, with that consent alone withdrawn: it receives nothing. Mutation: the consent check removed at that site |
| Fetching again publishes only what a gesture opened (rule 2.5) | A renewal served at the address is published with no gesture, and Alpaga's `valid_until` moves | Four fixtures, each serving a bundle an import by hand would publish, and each refused without a gesture: a bundle of another organisation that lists the same Matrix server; a class in conflict that the bundle would end; no generation and no applied record, the address still kept; no account signed in, where the server receives nothing. Mutations, one each: the expected organisation not passed; the conflict not read; the absence not read; the fetch made with no account |
| A revocation arrives by the address (rule 2.5) | A withdrawal served at the address, on an installation that holds a generation, is `published` with the candidate verdict `revoked`; Alpaga and Sepia then refuse a send at their next point of selection | The same bundle on an installation with no generation is refused with `revoked` and creates nothing. Mutation: a `revoked` candidate dropped before the publication |
| No internal host in the open (rule 2.6) | The lint accepts a bundle whose resources are all `public` | Its twin, one resource `private`, is refused for that use. Mutation: the check removed. A delegated host no resource uses is not witnessed: it is read by the signers |
| The package is the pinned one, and Alpaga gains no right (rule 3.2) | The pinned package reaches the system's installer, a double that records what started it and with which rights | A package of the right size with one byte changed is never opened. Alpaga and its own helpers never hold an administrator's right, ask for one, or get back a credential or a privileged handle: the system's installer and its own prompt alone do. Mutations: the digest comparison removed; the elevation requested by Alpaga |
| Alpaga leaves an installed Sepia alone (rule 3.3) | With no Sepia, the menu offers it | With an older or a newer Sepia installed, nothing is downloaded and its files are unchanged. Mutation: the test of presence reads the version and offers the pinned one |
| A key goes to its tool alone (rule 4.3) | After an approval, the tool sends with its marked key | At the issuer's end, the recorded delivery reaches the approved tool and no other process, not even in passing; the marked key is in no store, log, file or shared state of another, nor in the browser's address. Mutations: the delivery relayed by another tool that stores nothing; the key written to the shared state. Owed by the record of the kind |

Rule 1.3 is witnessed by the rows of decision record 0001, "Verification", on
the binary that reaches nothing and holds no secret, and by the guard on the
dependencies of its crates. Not witnessed by a test: rule 1.4 and the hosts'
own decisions, checked by reading the hosts' records; that no tool's file is
written by Equipage's crates, checked in review; and an organisation's choice
to open its file to anyone, which is made outside Equipage.
