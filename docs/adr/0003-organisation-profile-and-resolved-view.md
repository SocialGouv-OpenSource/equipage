# 0003 — Organisation profile v1 and the resolved view

Status: Accepted by the owner on 2026-12-23, as written: what this record marks as proposed is accepted with it. Amended on 2026-12-23: rules 41, 42 and 44, the opening of the Verification and its rows "Admission" and "Consent", by the owner's answers on #42. Amended on 2026-12-24: rules 32, 34, 38 and 40, by the owner's answers B1 and B2 on #78, recorded in decision record 0007; rules 9 and 10, by the owner's answer R3 on #85, recorded in decision record 0007. Amended on 2026-12-25: rules 4, 27, 34 and 35, by the owner's answers R4 and R5 on #50 and on the precedence of #90, recorded in decision record 0007. Amended on 2026-12-26: rule 19, by the owner's answer A5 on #50, recorded in decision record 0007. Amended on 2026-12-26: rules 21 and 42, by the owner's answers R2 and on the consent entry on #50, recorded in decision record 0007. Amended on 2026-12-26: rules 41 and 42, by the owner's answers on the plan of #51, recorded in decision record 0007.

This record fixes the payload an organisation signs (`equipage.profile/1`),
the rules by which that format evolves, the canonical endpoint, the effort
vocabulary, the identifier grammar, and the view a tool receives after
verification (`equipage.resolved/1`). The key words MUST and MUST NOT are used
as in BCP 14 ([RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html),
section 2, read 2026-12-22): only in capitals, only for what an
implementation is held to.

How the payload is signed, chained and kept fresh is
[decision record 0002](0002-trust-chain-and-signed-envelope.md); where a key
lives is [decision record 0004](0004-one-key-per-tool.md); where a verified
bundle is kept is [decision record 0006](0006-shared-state-protocol.md).

## Context

The first slice configures one model gateway in two tools from one signed
document ([decision record 0001](0001-shape-and-scope.md)). The designs that
preceded this record described the profile four ways, the resolved view four
ways and the gateway address four ways, and defined no effort vocabulary. The
review of the plan added three findings: the model metadata and the effort
conversions were promised without being defined; an identifier that merely
passes a host's pattern is neither unique nor stable; and a field name
reserved for a later horizon guarantees nothing. The owner arbitrated. This
record writes the result down.

### What the hosts impose

| Constraint | Where it is read | What it imposes |
| --- | --- | --- |
| Sepia's provider identifier is `/^[a-z0-9][a-z0-9-]{0,63}$/` | `extensions/shared/provider-store.ts` of Sepia, line 61 | No dot, 64 characters at most: an identifier made by joining a dotted organisation identifier to a resource name is refused |
| Sepia's writer requires, per model, an `id`, a boolean `reasoning`, a boolean `images` and a positive safe integer `contextWindow`, and writes exactly those four | same file, lines 244 and 255 | The four values are needed before anything is written; the file has no place for a list of efforts |
| Sepia knows seven thinking levels: `off`, `minimal`, `low`, `medium`, `high`, `xhigh`, `max`; a profile's `thinking` and `classifier` may be `null` (not set) | `extensions/shared/profiles.ts` of Sepia, lines 63, 76 and 78 | One of the two effort lists |
| A Sepia session always has a thinking level. A profile whose `thinking` is not set leaves it alone: the session keeps an override made in it, else the level it had before the profile was chosen | `extensions/shared/session-profile.ts` of Sepia, line 13 (`Effective`) and line 200 | In Sepia an absent effort cannot mean "send none" (rule 28) |
| A provider Sepia's agent does not know has no default classifier: "its profile names its classifier, or takes the global list" | `extensions/shared/classifier-defaults.ts` of Sepia, lines 11 and 12 | The profile names a classifier model, or Sepia sends classifier calls elsewhere |
| Sepia asks an OpenAI-compatible endpoint for `{base}/models`, follows no redirect there, and keeps a base address of 2 048 characters at most | `extensions/shared/discovery.ts` of Sepia, lines 4, 120 and 123; `provider-store.ts`, line 237 | Sepia stores the form that ends in `/v1` |
| Sepia's strict session catalogue holds 64 models at most | `docs/strict-session-models.md` of Sepia, line 100 | A larger catalogue is Sepia's adapter to report, never to cut silently |
| Alpaga's digest accepts five efforts, `low`, `medium`, `high`, `xhigh`, `max`, or none at all; a model identifier of 200 characters at most with no space and no invisible character; an `https` address of 2 048 characters at most without user information, query or fragment, its trailing slash removed and a final `/v1` kept | `src-tauri/src/matrix/digest.rs` of Alpaga, lines 36, 37, 45, 53, 334 to 339, 383 and 392 to 401, in work in flight | The other effort list; the strictest bound of a model identifier; an address stored today may end in `/v1` |
| Neither host has a setting for an output-token limit: Alpaga's digest service holds an address, a model and an effort; Sepia's profile holds a provider, a model, a thinking level and a classifier | `digest.rs` of Alpaga, lines 50 to 54; `profiles.ts` of Sepia, lines 71 to 79 | No tool could apply a limit: v1 defines none (rule 27) |
| iterion takes "the gateway root (no trailing `/v1` required)" and its gateway client refuses every redirect | `docs/backends.md` of iterion, line 1508; `pkg/backend/compatgw/client.go`, lines 47 and 159 | Alpaga hands iterion the form without `/v1` |

Read on 2026-12-22. Sepia: its default branch, 14 commits after tag
`v0.1.0-preview.2`; the files cited do not differ from that tag. iterion:
tag `v7.60.0`. Alpaga's digest module is not on Alpaga's default branch (57
commits after tag `v0.4.15`): it is read in its published work in flight,
one commit ahead of that branch, and is read again when that work lands.
That Alpaga pins iterion `v7.60.0` is taken from the plan, not re-read.

### Facts looked up

| Fact | Source, read 2026-12-22 |
| --- | --- |
| A JSON text is `ws value ws`; `ws` is space, tab, line feed, carriage return | [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259.html), section 2 |
| "The names within an object SHOULD be unique"; otherwise behaviour "is unpredictable" and "many implementations report the last name/value pair only" | RFC 8259, section 4 |
| Integers in the range [-(2**53)+1, (2**53)-1] are interoperable | RFC 8259, section 6 |
| JSON exchanged between systems MUST be UTF-8; a byte order mark MUST NOT be added; a parser MAY ignore one | RFC 8259, section 8.1 |
| `serde_json` 1.0.157 builds an object with `values.insert(key, value)`: a repeated name keeps the last value and raises no error. `Deserializer::end` accepts trailing white space only | [source of `value/de.rs`](https://docs.rs/serde_json/latest/src/serde_json/value/de.rs.html), [`Deserializer::end`](https://docs.rs/serde_json/latest/serde_json/struct.Deserializer.html) |
| The default port of `https` is 443; the parser sets the port to null when it is the scheme's default; the serialiser appends a port only when it is non-null | WHATWG URL Standard, last updated 8 December 2026, sections 4.2, 4.4 (port state) and 4.5 |
| An ASCII domain is lower-cased by the host parser; a host whose last label is all digits, or hexadecimal after `0x`, is parsed as an IPv4 address | same standard, sections 3.3 and 3.5 ("ends in a number checker") |
| The origin of an `https` URL is the tuple (scheme, host, port, null); its serialisation is the scheme, `://`, the host, then `:` and the port only when the port is non-null | same standard, section 4.7; WHATWG HTML Standard, last updated 21 December 2026, section 7.1.1 |
| The `url` crate 2.5.9: `Url::port()` is `None` for `https://example.com:443/`; `Origin::ascii_serialization` leaves the default port out; a non-ASCII domain is punycode-encoded | [`Url`](https://docs.rs/url/latest/url/struct.Url.html), [source of `origin.rs`](https://docs.rs/url/latest/src/url/origin.rs.html) |
| SHA-384 has a message digest of 384 bits | [FIPS 180-4](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.180-4.pdf), August 2015, section 1 (figure 1) and section 6.5 |

Not verified: whether the model client of Sepia's agent and Alpaga's own
HTTP client refuse redirects; how each client spells an effort on the wire;
which efforts the pilot gateway accepts for each of its models. That a
payload at the bound of rule 9 fits, once encoded and signed, the bundle
bound of 131 072 bytes is computed by decision record 0002 (rule 3.8), which
owns that bound; no bundle was built to measure it.

## Options considered

| Question | Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- | --- |
| Shape of the profile | One section per tool | Each tool reads its own keys | Tools times organisations to maintain; a tool's vocabulary signed into every profile | A third tool arrives: every organisation re-signs its profile to add a section |
| | One flat gateway structure | Smallest document | A second gateway or a second kind of resource is a new major | An organisation runs two gateways: the second cannot be said |
| | **`resources[]` typed by capability, a catalogue, roles (chosen)** | One description for every tool; a new kind of resource is one more entry an old reader skips | A layer of indirection: a tool maps a role to its own setting | The organisation swaps the model behind `digest.fast`: no tool setting changes |
| Compatibility promise | Field names reserved now for later horizons | Looks ready | A name without semantics binds nobody; the later design inherits a shape chosen blind | A reserved list of allowed tools is read as "everything allowed" by one tool and "nothing" by another |
| | A version string compared by each tool, with a minimum tool version | Familiar | Each tool decides what a newer profile means; a restriction an old tool cannot read is dropped | An old tool ignores a rule that forbids a destination and keeps sending |
| | **Rules of evolution (chosen)** | An old reader knows, for anything it does not know, whether to ignore, skip or refuse | Adding a restriction costs a token and a release of the readers | A profile with a new enforced key is refused whole by an old reader instead of applied without the rule |
| Gateway address | Two addresses in the profile, with and without `/v1` | No derivation | Two signed values that can disagree | One address is moved and the other forgotten: two tools send to two hosts |
| | One address; each tool appends or strips `/v1` | One value | The same string edit written in every tool | A typed address already ending in `/v1` becomes `/v1/v1` in one tool |
| | One constructor over a general URL parser | Accepts every address a browser accepts | The trust decision rests on a large parser, and on its agreeing with each client's parser, for inputs nobody needs | A percent-encoded dot segment is one path to the core and another to a client |
| | **One constructor over a narrow grammar; three derived forms (chosen)** | One meaning per accepted string; nothing to disagree on | Refuses unusual but legitimate addresses | An address literal is refused: the organisation publishes a name |
| Efforts | Free strings passed to each tool | Nothing to define | A word one tool knows fails at save, or at the gateway, in the other | `minimal` is saved by Sepia and refused by Alpaga with no code a preview can show |
| | Nearest supported effort | Always configures something | A silent substitution of cost and behaviour | `none` becomes `low`: every digest reasons, nobody chose it |
| | **Closed vocabulary, a table per tool, an explicit code (chosen)** | A mismatch is known at preview and named | A role can be unusable in one tool | `minimal` on `digest.fast`: Alpaga's preview shows `effort_unsupported_by_host` and writes nothing |
| Provider identifier in Sepia | `org-<organisation>-<resource>` | Readable | Too long or dotted for Sepia's pattern; not injective, a dash being both a separator and a character | (`a-b`, `c`) and (`a`, `b-c`) give the same identifier |
| | Derived from the host | Short | Changes when the gateway moves, orphaning sessions and settings | The gateway moves: every saved Sepia profile points at a provider that no longer exists |
| | **`org-` and 20 hexadecimal characters of a digest of the two identifiers (chosen)** | Fixed length, fits the pattern, stable across renames and moves | Unreadable: the label carries the meaning | The organisation renames its gateway label: the identifier and every session bound to it stay |
| Resolved view | One output per tool, selected by a tool name | Each tool gets its own keys | A host's name and words inside the core; a fourth shape for each new tool | Sepia's protocol word for an API is signed off by the core and breaks when Sepia renames it |
| | **One tool-neutral view; each tool maps it (chosen)** | Two tools provably read the same thing; a new tool is an adapter | Each tool owns a mapping and its tests | Both tools announce the same organisation, version and digest because both read them from the same stored bundle |

## Decision

### The payload

1. A profile is one JSON document, the payload of the profile envelope of
   decision record 0002. This is the whole shape the first slice consumes:

   ```json
   {
     "schema": "equipage.profile/1",
     "must_understand": [],
     "org": { "id": "example-org" },
     "delegation_version": 4,
     "version": 12,
     "issued_at": "2026-12-22T10:00:00Z",
     "expires_at": "2027-01-21T10:00:00Z",
     "resources": [
       {
         "id": "llm-main",
         "capability": { "id": "llm.gateway", "v": 1 },
         "label": "Model gateway",
         "root": "https://llm.example.org/gateway",
         "hosts": ["llm.example.org"],
         "network": "public",
         "auth": [{ "kind": "typed-key" }],
         "notice": "llm-content"
       }
     ],
     "models": [
       { "resource": "llm-main", "id": "example-large", "context_window": 200000,
         "reasoning": true, "images": true, "efforts": ["low", "medium", "high"] },
       { "resource": "llm-main", "id": "example-small", "context_window": 128000,
         "reasoning": true, "images": false, "efforts": ["none", "low", "medium"] },
       { "resource": "llm-main", "id": "example-tiny", "context_window": 32000,
         "reasoning": false, "images": false, "efforts": [] }
     ],
     "roles": {
       "digest.fast": { "resource": "llm-main", "model": "example-small", "effort": "low" },
       "agent.reasoning": { "resource": "llm-main", "model": "example-large", "effort": "high" },
       "agent.classifier": { "resource": "llm-main", "model": "example-tiny" }
     },
     "aliases": [
       { "resource": "llm-main", "from": "example-small-2026-06", "to": "example-small" }
     ],
     "notices": [
       { "id": "llm-content", "version": 3, "default": "en",
         "text": { "en": "Your messages are sent to the model gateway of Example Organisation.",
                   "fr": "Vos messages sont envoyés à la passerelle de modèles d'Example Organisation." } }
     ],
     "policy": { "enforced": {} },
     "extensions": { "org.example.notes": { "contact": "see the intranet" } }
   }
   ```

2. Members. "Required" means a profile without it is refused.

   | Member | Required | Rule |
   | --- | --- | --- |
   | `schema` | yes | Exactly `equipage.profile/1` |
   | `must_understand` | yes | Array of feature tokens (rule 12). The first slice defines none |
   | `org.id` | yes | Organisation identifier (rule 15), equal to the delegation's. The displayed name, the e-mail domains and the Matrix servers are the delegation's, never repeated here |
   | `delegation_version` | yes | Integer. Owned by decision record 0002 (rule 3.3): the version of the delegation this profile is signed for. Its witness is the "Epoch" row of that record |
   | `version`, `issued_at`, `expires_at` | yes | Owned by decision record 0002: where it spells or types them differently, it wins |
   | `resources[]` | yes | Unique `id`; may be empty |
   | `resources[].id` | yes | Resource identifier (rule 15) |
   | `resources[].capability` | yes | `{ "id", "v" }`. The first slice knows `llm.gateway` at `v` 1 |
   | `resources[].label` | yes | Display string, 1 to 64 characters |
   | `resources[].root` | yes | The canonical root of the endpoint (rule 20) |
   | `resources[].hosts` | yes | Exact host names, in the grammar of rule 20. For `llm.gateway` 1: exactly one, the host of `root`. Each is among the hosts the delegation authorises |
   | `resources[].network` | yes | `public` or `private` (rule 3) |
   | `resources[].auth[]` | yes | Ordered, not empty; each entry has a `kind`. The first slice knows `typed-key` (rule 4) |
   | `resources[].notice` | no | The `id` of an entry of `notices` |
   | `models[]` | yes | The catalogue (rules 24 to 26) |
   | `roles` | yes | Object from role name to role (rule 27); may be empty |
   | `aliases[]` | no | Rule 31 |
   | `notices[]` | no | Rule 32 |
   | `policy.enforced` | no | Object. The first slice knows no key in it (rule 12) |
   | `extensions` | no | Object whose keys are reverse-DNS names (rule 12) |

3. `network` is the organisation's statement of where the endpoint answers:
   `public` from the Internet, `private` only from the organisation's
   network. It is an attestation, not a switch. A tool lifts its own refusal
   of private addresses only for a resource attested `private`, and only
   after the user consented to that resource (rule 42); for `public` it
   lifts nothing.
   An address typed by hand gains nothing from a profile.
4. `auth[]` lists the ways a tool may obtain a credential, in the
   organisation's order of preference. A tool tries only kinds the profile
   names and that it knows. `typed-key` means the user types a key into the
   tool, which keeps it under decision record 0004. The profile never says
   where a key is stored, under which name, or in which header it travels.

   *Amended on 2026-12-25 by the owner's answer R5, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* "That it knows" is the tool's knowledge, whatever
   the core's: the view keeps a kind the core does not know by its `kind`
   alone, in its place (rule 34).
5. A host MUST NOT parse the payload. It configures itself from the resolved
   view alone (rule 34).

### Never in a profile

6. A profile MUST NOT carry any of the following, in any member, an
   extension and an unknown member included. The rule binds whoever writes
   and signs a profile, in every version of this format; rule 7 says what a
   reader holds of it and what it cannot:

   | Never | Why |
   | --- | --- |
   | A secret: a key, a token, a password, a private key, or a value derived from one | A profile is copied to every workstation and kept in clear |
   | An administration or management endpoint of any service | A profile configures use, never operation |
   | A command, an argument, an executable or script path, an address of code to fetch | A signed document that names what to run is a remote execution channel for whoever signs |
   | The name or the value of an environment variable | Same channel, one step removed |
   | A header name or value, a proxy, a certificate authority, a file path | Each redirects or reads on the profile's word |
   | An identifier of a person, a team or a key | Not configuration; personal or internal data |
   | The classes of data a tool sends | They come from the code that sends (rule 42) |
   | A consent or a grant | A profile cannot consent for the user |

7. **What carries the rule.** A reader cannot prove that a secret is absent
   from content it does not interpret, and rule 12 has it accept and
   preserve such content: an unknown member, the content of `extensions`.
   The rule therefore rests on three things, and on the reader for the
   first alone:

   | Carried by | What it gives |
   | --- | --- |
   | The schema and the core | No member this format defines holds a row above, and opaque content never reaches the resolved view (rule 36): no host receives it, runs it or sends it |
   | The publisher's lint, run where profiles are signed, in the private profiles repository | Refuses secret-shaped values and the member names of the rows above, opaque content included |
   | The review of the signed bytes | A person reads the exact bytes before they are signed: a secret with no shape is caught there or nowhere |

   The verifier applies no heuristic that hunts for secrets: one that
   misses is a false assurance, one that fires refuses a legitimate
   profile. A profile whose opaque content holds a secret is accepted by
   every reader and kept in clear in the shared state: it is its
   publisher's defect, and nothing downstream repairs it.
8. A host MUST NOT pass a display string of a profile to a process launcher,
   an environment, a header, a file API or a markup renderer.

### Reading the payload

9. The core refuses the payload, before using any value of it, when:

   | Rule | Code |
   | --- | --- |
   | It is longer than 32 768 bytes (checked before parsing) | `document_too_large` |
   | It starts with a byte order mark (`EF BB BF`) | `byte_order_mark` |
   | It is not valid UTF-8 | `encoding_invalid` |
   | It is not a JSON text whose value is an object | `json_invalid` |
   | Anything but JSON white space follows the value | `json_trailing_bytes` |
   | A string or a member name, at any depth, holds an escape that decodes to a surrogate (U+D800 to U+DFFF) that is not part of a pair | `json_invalid` |
   | An object, at any depth, holds two members whose names are equal once escapes are decoded | `json_duplicate_name` |
   | A member of rule 2 is missing, has the wrong JSON type, or breaks a rule of this record | `profile_invalid`, with the name of the rule broken |

   *Amended on 2026-12-24 by the owner's answer R3, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The row of a lone surrogate is added.
   [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259.html), section 8.2,
   admits the escape (its example is `"\uDEAD"`) and leaves its reading
   unpredictable: "implementations might return different values for the
   length of a string value".
   [RFC 7493](https://www.rfc-editor.org/rfc/rfc7493.html), section 2.1,
   forbids it in I-JSON, escaped or not. A string that holds one has no
   count in the unit of rule 10. A pair that encodes one scalar value, such
   as `"\uD800\uDEAD"`, is read as that value. Both texts were read on
   2026-12-24.

10. A number of a member this record defines is an integer from 1 to
    2^53 - 1, written in decimal digits, without leading zero, fraction or
    exponent: the range of decision record 0002, and the only one. A string of a member this record defines holds no character
    in U+0000 to U+001F or U+007F to U+009F; a notice text alone may hold
    line feeds.

    *Amended on 2026-12-24 by the owner's answer R3, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* A character is a Unicode scalar value, that is, a
    code point other than a surrogate. A bound this record or decision
    record 0002 gives in characters (the label, 64; the organisation name,
    128; the notice text, 2 000) counts them, as JSON Schema `maxLength`
    does, and counts neither bytes of UTF-8 nor UTF-16 units.
11. The duplicate-name check is the core's own code: read into a map, the
    JSON library keeps the last value of a repeated name without an error.
    The core parses the very bytes whose signatures it verified, once, and
    never parses a re-serialisation.

### Rules of evolution

12. These rules are the only compatibility promise of the format.

    | A reader meets | It does | Code |
    | --- | --- | --- |
    | A `schema` other than `equipage.profile/1` | Refuses the profile | `schema_unsupported` |
    | A token of `must_understand` it does not know | Refuses the profile | `must_understand_unknown` |
    | A key under `policy.enforced` it does not know | Refuses the profile | `enforced_key_unknown` |
    | A known member whose value is outside its closed vocabulary (`network`, an effort) | Refuses the profile | `profile_invalid` |
    | A resource whose capability `id` or `v` it does not know | Skips the resource and every model, role and alias that names it; reports each | `capability_unknown` |
    | A resource none of whose `auth[]` kinds it knows | Same as above | `auth_unknown` |
    | A role with a key of `limits` it does not know | Drops the role; reports it | `limit_unknown` |
    | A role name it does not know | Carries it in the view unchanged; a tool uses the roles it knows | none |
    | Any other member it does not know, at any depth | Ignores it and preserves it | none |
    | A key of `extensions` | Checks its grammar, ignores its content | `profile_invalid` on a bad key |

13. "Preserves" means: what is stored is the bundle's original bytes
    (decision record 0006), and any program that rewrites a profile, the
    signer and its lint included, carries unknown members over unchanged.
14. What a writer may do inside major 1:

    | Change | Carried by |
    | --- | --- |
    | Add an optional member a reader may ignore safely; add a capability, an authentication kind, a role name | Nothing: the table of rule 12 covers it |
    | Add anything a reader must not ignore: a restriction, a new meaning of a known member, a new value of a closed vocabulary, the first enforced key | A token in `must_understand`, or the unknown enforced key itself |
    | Remove or retype a member; change a rule of this section | `equipage.profile/2` |

    No member name is reserved for a later horizon. What decision record
    0001 lists as not built arrives as its own versioned contract.

### Identifiers

15. Grammar. Every comparison of identifiers is byte-exact.

    | Identifier | Grammar | Length |
    | --- | --- | --- |
    | Organisation, resource, notice | `^[a-z0-9]([a-z0-9-]*[a-z0-9])?$`: small letters, digits and dashes, no dash first or last, **no dot** | 1 to 63 |
    | Model | Visible ASCII, U+0021 to U+007E; sent to the gateway unchanged | 1 to 200 |
    | Role name, capability `id`, feature token | Two or more segments `[a-z][a-z0-9-]*` joined by dots | 64 at most |
    | Extension key | Reverse-DNS: three or more segments `[a-z0-9-]+` joined by dots | 128 at most |

16. An identifier is an identity. It never changes when a label, a host or
    a model changes, and it is never given to something else. An
    organisation identifier is also a path component of the shared state,
    which is why it holds no dot and no capital.
17. The core derives, for each resource, a **slug**: the first 20
    hexadecimal characters, in small letters, of SHA-384 over the bytes of
    the organisation identifier, one zero byte, and the bytes of the
    resource identifier. For (`example-org`, `llm-main`) the slug is
    `ba9be02f3aa28973c573`.
18. The input of rule 17 is injective: neither identifier can hold a zero
    byte, so two different pairs never give the same bytes. The slug itself
    is 80 bits of a digest and is not injective: among n pairs an accidental
    collision has a probability of about n² / 2^81. No guarantee rests on
    those 80 bits: the slug is a name, not a security boundary, and rule 39
    is the guard. SHA-384 is the default hash of
    [the pq-crypto skill](../../.agents/skills/pq-crypto/SKILL.md).

### The endpoint

19. `Endpoint` is the canonical endpoint type of the contract. It has three
    members, all strings, and **one constructor**. No other way yields a
    value: no public field, no default, and deserialising an `Endpoint`
    runs the constructor.

    | Member | Value | Example |
    | --- | --- | --- |
    | `origin` | Scheme, host, and the port when it is not 443 | `https://llm.example.org` |
    | `root` | `origin` and the path prefix, without a trailing slash and without a final `/v1` | `https://llm.example.org/gateway` |
    | `openai_v1` | `root` followed by `/v1` | `https://llm.example.org/gateway/v1` |

    *Amended on 2026-12-26 by the owner's answer A5, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* the contract owns the wire form of the endpoint,
    its three members as strings, with its schema and its vectors; a wire
    endpoint carries no guarantee. The type with the one constructor, and
    the deserialisation that runs it, live in `equipage-core`, beside
    `Destination` and `admit()` (rule 41), and the core turns a wire
    endpoint into an `Endpoint` through the constructor alone.

20. The constructor accepts exactly this grammar, 1 024 bytes at most, and
    refuses everything else with `endpoint_invalid`:

    ```text
    input   = scheme host [ ":" port ] *( "/" segment ) [ "/" ]
    scheme  = the eight characters h t t p s : / /
    host    = label 1*( "." label )         ; 253 bytes at most
    label   = 1*63( a-z / 0-9 / "-" )       ; no dash first or last
    port    = 1 to 65535 in decimal, no leading zero, never 443
    segment = 1*( A-Z / a-z / 0-9 / "-" / "." / "_" / "~" )   ; never "." nor ".."
    ```

    The last label of the host starts with a letter. So are refused: another
    scheme, user information, a query, a fragment, a capital in the host, an
    explicit `:443`, a single-label host, an address literal, a
    percent-encoded byte, an empty segment, a dot segment.
21. The constructor normalises two things and nothing else: one trailing
    slash is dropped, then one final segment `v1` is dropped.
    `https://llm.example.org/gateway/v1/` and
    `https://llm.example.org/gateway` build the same `Endpoint`.

    *Amended on 2026-12-26 by the owner's answer R2, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* The grammar of rule 20 is then necessary and no
    longer sufficient: an input whose path, after these two
    normalisations, still ends in a segment `v1` is refused with
    `endpoint_invalid`, though the grammar holds it;
    `https://llm.example.org/gateway/v1/v1` is refused.
    So a `root` never ends in `/v1`, and the root the constructor rebuilds
    from a `root` is that `root` itself.
22. A profile stores the root only. A `root` that is not byte-equal to the
    `root` its own construction yields is refused (`endpoint_not_canonical`),
    and so is a resource whose endpoint host is not in its `hosts`
    (`host_not_listed`). Two endpoints are the same when `origin` and `root`
    are byte-equal: never by suffix, by prefix, by host alone, by origin
    alone, without regard to case, or after a name resolution.
23. Use by a host:

    - A host takes `root` or `openai_v1` whole and hands it to its client.
      It MUST NOT derive one form from another, append or strip `/v1`, or
      normalise a form again before comparing.
    - A host MUST NOT follow a redirect on any call to an organisation's
      endpoint: listing models, a completion, a classifier call, a call by
      a delegated agent, a retry. A redirect is a failure with the code
      `redirect_refused`, and the credential goes nowhere else.

### Catalogue, roles, efforts, aliases

24. Each entry of `models` has six members, **all mandatory**:

    | Member | Type | Meaning |
    | --- | --- | --- |
    | `resource` | resource identifier | The `llm.gateway` resource that serves the model |
    | `id` | model identifier | The exact string a tool sends as the model; unique within its resource |
    | `context_window` | integer, 1 or more | Tokens the model accepts |
    | `reasoning` | boolean | The model reasons before answering |
    | `images` | boolean | The model accepts images as input |
    | `efforts` | array of distinct efforts | The efforts the gateway accepts for this model; empty when `reasoning` is false |

25. The catalogue belongs to the organisation and is the only source of
    these values. By signing, the profile's signers answer for each of them.
    A tool MUST NOT complete, correct or default a missing value, and MUST
    NOT take a metadata value for an organisation's resource from the
    gateway's own listing. A missing value refuses the profile.
26. The effort vocabulary is closed and ordered: `none`, `minimal`, `low`,
    `medium`, `high`, `xhigh`, `max`. `none` asks the model not to reason.
    The words are the contract's; how a client spells an effort on the wire
    is that client's.
27. A role maps a job to a model. Its members: `resource` and `model`
    (mandatory, an entry of the catalogue), `effort` (optional, one of that
    model's `efforts`), `limits` (optional object). The first slice defines
    three role names and no key of `limits`: neither host has a setting a
    limit could map to, so a role that carries one is dropped and reported
    by rule 12, and the pilot profile carries none.

    | Name | Job |
    | --- | --- |
    | `digest.fast` | Summarising at low latency and cost |
    | `agent.reasoning` | The main model of an agent session |
    | `agent.classifier` | The small model that classifies an agent's actions |

    A role without `effort` recommends none: the tool keeps what it has,
    which rule 28 spells per host. It is not the statement "send no
    effort"; an organisation that wants no reasoning writes `none`. A role
    is a recommendation: the user may choose another model of the catalogue
    in a tool that offers the choice.

    *Amended on 2026-12-25 by the owner's answer on the precedence of #90,
    recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* For a role, a tool takes the user's explicit pick;
    failing one, the profile's recommendation. A later recommendation of
    the profile is shown, never applied over a pick. A role the tool needs
    and the view does not hold is reported, and the tool puts no model in
    its place (rule 37): the user's explicit pick still applies. The tool's
    own default holds for the effort of a role that recommends none (above)
    and outside any profile. Imposing a model or an effort is no
    recommendation: it would go through `policy.enforced`, which format
    version 1 leaves empty.
28. Conversion to a host's own setting, as the hosts stand in the context
    table:

    | Contract | Alpaga's digest | Sepia's `thinking` |
    | --- | --- | --- |
    | no `effort` | effort not set: none is sent | `null`, which is "not set" and not "none": the session keeps the level it has (context table). Sepia has no operation that unsets a level, so a session that was at `high` stays at `high` |
    | `none` | `effort_unsupported_by_host` | `off` |
    | `minimal` | `effort_unsupported_by_host` | `minimal` |
    | `low`, `medium`, `high`, `xhigh`, `max` | the same word | the same word |
29. A host converts when it builds its preview, before it writes anything.
    A role whose effort the host cannot express is not applied: it
    is never replaced by a neighbouring effort, never applied in part, and
    the host shows the code. The other roles are unaffected.
30. The table of rule 28 is data of the conformance corpus, one file per
    host, outside `equipage-core`. A host that changes what it accepts
    changes its file in a reviewed commit, and its adapter is tested against
    that file.
31. An alias `{ resource, from, to }` says a model identifier formerly
    served by the resource is now `to`. `to` is in the catalogue; `from` is
    not; one hop only; (`resource`, `from`) is unique. A tool holding a
    model identifier the catalogue no longer lists looks it up there: found,
    it uses `to` and shows the substitution; not found, it says the model is
    no longer offered. It never falls back to a role's model silently.

### Notices

32. A notice is a text the organisation wants shown when a user consents to
    a resource. Members: `id`, `version` (integer, 1 or more), `text` (an
    object from a language code of two small letters to a string of 2 000
    characters at most), `default` (a key of `text`). A changed text takes a
    higher `version`: the lint that runs where profiles are signed holds
    that, the core compares no texts.

    *Amended on 2026-12-24 by the owner's answer B2, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* The `id` of each entry of `notices` is unique; a
    profile that repeats one is refused with `profile_invalid`, its rule
    name `notice-id-duplicate`.
33. A tool shows the text of its interface language, otherwise the `default`
    one. It shows it as plain text, as the organisation's words, under a
    sentence of its own that names the organisation and the endpoint's host.
    A consent refers to a notice by its `id` and `version` (rule 42).

### The resolved view

34. `equipage.resolved/1` is what a tool configures itself from. For the
    payload of rule 1:

    ```json
    {
      "schema": "equipage.resolved/1",
      "core_version": "0.1.0",
      "organisation": { "id": "example-org", "name": "Example Organisation" },
      "profile": { "delegation_version": 4, "version": 12,
                   "sha384": "<96 hexadecimal characters>" },
      "validity": { "state": "valid", "cause": null,
                    "valid_until": "2027-01-21T10:00:00Z" },
      "generation": {
        "bundle_sha384": "<96 hexadecimal characters>",
        "position": {
          "delegation_version": 4, "profile_version": 12, "snapshot_version": 9,
          "delegation_sha384": "<96 hexadecimal characters>",
          "profile_sha384": "<96 hexadecimal characters>",
          "snapshot_sha384": "<96 hexadecimal characters>" } },
      "resources": [
        {
          "id": "llm-main",
          "slug": "ba9be02f3aa28973c573",
          "capability": { "id": "llm.gateway", "v": 1 },
          "label": "Model gateway",
          "endpoint": {
            "origin": "https://llm.example.org",
            "root": "https://llm.example.org/gateway",
            "openai_v1": "https://llm.example.org/gateway/v1"
          },
          "network": "public",
          "auth": [{ "kind": "typed-key" }],
          "notice": "llm-content"
        }
      ],
      "models": [],
      "roles": {},
      "aliases": [],
      "notices": [],
      "consents_required": [
        { "root": "<root fingerprint>",
          "organisation": { "id": "example-org", "name": "Example Organisation" },
          "resource": "llm-main",
          "destination": "https://llm.example.org/gateway",
          "network": "public",
          "notice": { "id": "llm-content", "version": 3 } }
      ],
      "reports": []
    }
    ```

    `models`, `roles`, `aliases` and `notices` are those of the payload,
    member for member, less what rule 12 skipped; they are emptied above for
    length only. `reports` lists what was skipped or dropped, as
    `{ "kind", "id", "code" }`. `core_version` is the version of
    `equipage-core` that built the view (rule 35). `organisation.name` comes
    from the delegation. `profile` carries the pair of versions and the digest of the
    payload's exact bytes: "the same organisation, version and digest" of
    decision record 0001 means the same organisation, the same pair and the
    same digest. Three members are owned elsewhere, and shown here whole so
    that one example serves every record:

    | Member | Owner | Content |
    | --- | --- | --- |
    | `validity` | Decision record 0002, rules 6.1 and 6.2 | The candidate verdict: `state`, `cause`, `valid_until`. The verdict on what a tool applied travels beside the view, never in it |
    | `generation` | Decision record 0006, section 10; its `position` is 0002, rule 5.3 | The identity of the generation the view was built from, and the hint of the light read |
    | `consents_required` | Rule 42 of this record | One entry per resource: the key of the consent a tool records |

    *Amended on 2026-12-24 by the owner's answer B2, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* The `kind` of an entry of `reports` is `resource`,
    `model`, `role` or `alias`: the kind of what rule 12 skipped or dropped.

    *Amended on 2026-12-25 by the owner's answers R4 and R5, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* A resource without a notice has `notice` present and
    null in the view, as in the consent entry. A served resource that lists
    an authentication kind the core does not know beside kinds it knows
    keeps it in `auth` by its `kind` alone, in its place, so that the
    organisation's order of preference stays whole (rule 4); a resource none
    of whose kinds the core knows is skipped with `auth_unknown` (rule 12).
35. The view is a function of the current generation, the compiled root,
    the time and the release of the core that builds it, and of nothing
    else: an applied record or an identity handed in changes nothing in it,
    and no parameter names a tool.

    | Compared | What holds |
    | --- | --- |
    | Within one release of the core: the call in process and the binary | The same bytes for the same inputs, whoever asks |
    | Across two releases, which one workstation runs side by side (decision record 0001) | Not the same bytes: `core_version` differs, and a capability, an authentication kind or a limit key that one release knows and the other does not changes `resources`, what names them and `reports` (rule 12). For a bundle that uses nothing either release lacks: the same view member for member, `core_version` apart, and the same refusals. In every case: the same destination for a resource both serve, never another one |

    A tool therefore compares what it reads with another tool's by
    `generation.position` and by the members it uses, never by the bytes of
    a view. No member is named after a tool or holds a tool's word: no
    protocol name of an agent library, no settings key, no file name of a
    host.

    *Amended on 2026-12-25 by the owner's answer R5, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* An authentication kind that one release knows and
    the other does not changes the view only where the two releases read
    the resource differently: a resource that also lists a kind both know
    stays in both views, the unknown kind by its `kind` alone (rule 34), so
    the views differ at most by that entry's members beyond `kind`; a
    resource whose other kinds neither knows is skipped by one release and
    kept by the other (rule 12).
36. The view never carries a key or whether one exists, the payload, an
    unknown member, the content of `extensions`, or anything the core did
    not verify.
37. Each tool maps the view itself, in its adapter. The first slice:

    | | Alpaga's digest | Sepia |
    | --- | --- | --- |
    | Endpoint form | `root` to the workflow engine it starts; `openai_v1` for its own listing call | `openai_v1` as the provider's base address |
    | Roles used | `digest.fast` | `agent.reasoning`, `agent.classifier` |
    | Catalogue | The models offered to the user | The provider's models: `id`, `reasoning`, `images`, `context_window` |
    | Identifier | none needed | `org-` and the slug (rule 39) |

    A role a tool needs and the view does not hold is reported by the tool
    (`role_not_offered`); the tool does not pick a model in its place. An
    endpoint is not a recommendation: an address typed by hand is a separate
    destination under decision record 0004, never an override of a resource.
38. Within `equipage.resolved/1` members are only added, and a reader
    ignores a member it does not know. A member a reader must honour is a
    new major, and a reader refuses a major it does not know.

    *Amended on 2026-12-24 by the owner's answer B1, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* A major of the view the reader does not know is
    refused with `view_unsupported`, of the class `host`: the host's adapter
    reports it from its own code.

### The provider identifier in Sepia

39. Sepia's adapter names the provider of a resource `org-` followed by the
    slug: 24 characters that match Sepia's pattern. It is stable when the
    organisation's name, the label, the host or the profile version changes,
    and it changes only with one of the two identifiers.

    - The prefix `org-` is reserved: Sepia's own commands refuse to create a
      provider whose identifier starts with it.
    - Sepia's record of what it wrote keeps the pair (organisation,
      resource) beside each identifier. An import whose identifier is
      already held by a hand-made provider, or recorded for another pair, is
      refused (`provider_id_taken`), and nothing is overwritten, adopted or
      renamed. The record, never the prefix, says what Equipage manages.
    - The provider's displayed name is built from the organisation's name
      and the resource's `label`; the identifier is never shown as a name.

    These three points are requirements on Sepia's adapter; Sepia's own
    decision record carries them under Sepia's rules.

### Codes

40. The codes named in this record enter the closed registry of decision
    record 0001. `effort_unsupported_by_host` is fixed by the owner's plan;
    the other names are proposed to the registry that lot 1 freezes. Each
    guard has its own code, or its own rule name under `profile_invalid`, so
    that a witness can tell its guard from a neighbour's.

    *Amended on 2026-12-24 by the owner's answer B2, recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* The rule names under `profile_invalid` are, one per
    guard: `member-missing` and `member-type` (rules 2 and 9);
    `integer-range` and `control-character` (rule 10); `org-id-grammar`,
    `resource-id-grammar`, `notice-id-grammar`, `model-id-grammar`,
    `role-name-grammar`, `capability-id-grammar`, `feature-token-grammar`
    and `extension-key-grammar` (rules 12 and 15); `resource-id-duplicate`,
    `label-length`, `hosts-not-endpoint-host`, `network-unknown`,
    `effort-unknown`, `auth-empty` and `notice-unknown` (rules 2, 3, 12 and
    26); `model-resource-unknown`, `model-id-duplicate`,
    `efforts-without-reasoning` and `efforts-duplicate` (rule 24);
    `role-model-unknown` and `role-effort-not-offered` (rule 27);
    `alias-to-unknown`, `alias-from-listed`, `alias-chain` and
    `alias-duplicate` (rule 31); `notice-default-missing`,
    `notice-text-length`, `notice-language-grammar` and
    `notice-id-duplicate` (rule 32); and `dates-order` (decision record
    0002, rule 1.11).

### Admission

41. `admit()` is the one function that yields a `Destination`:
    `{ organisation, resource, endpoint, network, valid_until }`, where
    `endpoint` is an `Endpoint`. A host that links the core hands a
    `Destination`, and nothing else, to every piece of its own code that
    sends to an organisation's resource. No public field, no default and no
    deserialisation yields one. Calling `admit()`, or `org admit` for a host
    that starts the binary, is how a tool obtains the applied verdict at a
    point of selection (decision record 0002, rule 6.3).

    | Input | Comes from |
    | --- | --- |
    | The current generation, authentic at this load, or the answer that there is none | The state layer (decision record 0006) |
    | The tool's applied record | The tool's own files (0002, rule 5.7) |
    | A resource identifier | The tool |
    | The identity, or its stated absence | The host (0002, section 4) |
    | The consents the tool recorded for that resource, in process only: `org admit` reads none (rule 44) | The tool's own store (rule 42) |
    | The time | `equipage-host-std`, never the host's code (decision record 0005, rule 5) |

    Checks, in order. The first that fails is the answer, and no
    `Destination` exists:

    | Check | Refusal |
    | --- | --- |
    | The `root` of the applied record is the fingerprint of the compiled root. This check is the first on every path, the one with no generation included (0002, rules 5.7 and 8.5) | `root_mismatch` |
    | There is an applied verdict, or the "No verdict" row of 0002, rule 6.3, still allows a send from the applied record alone | The code of the cause: `state_conflict` or another state code of 0006, `clock_regressed`, `applied_record_invalid` |
    | The applied verdict allows a send | `expired`, `revoked` |
    | `bind` answers for the identity given: against the current delegation, or, with no verdict, against the anchor of the record's `binding` | `identity_mismatch` |
    | The applied record lists the resource | `resource_unknown` |
    | With a current generation: the host of the record's endpoint is among `hosts` or `standby_hosts` of its delegation and, when the applied pair is the current one, the endpoint is the current profile's, by rule 22. With none, nothing authentic is at hand to compare with, and the record stands until its `valid_until` | `destination_mismatch` |
    | The record's entry for that resource (rule 42) is covered by a consent handed in | `consent_required`, with the entry in its `detail` |

    A host that starts the binary makes the last check in its adapter:
    `org admit` runs the first six, answers after the sixth with the
    description of the destination and the record's entry for the resource,
    and obtains no `Destination`. That host builds nothing to send to before
    the entry is equal, member for member, to the `entry` of a consent
    record in its own store.

    The answer of an admission, written as data, is open, as the view is
    (rule 38); the applied record it carries keeps its closedness (decision
    record 0002, rule 5.7).

    *Amended on 2026-12-26 by the owner's answer on the plan of #51,
    recorded in decision record 0007:* the refusal `consent_required`
    carries the entry not covered in its `detail`, and the answer of an
    admission is open.
    It then builds its stand-in: a type of its own language whose only
    constructor is the adapter function that started `org admit` for that
    send, parsed its answer and found its entry covered; never read back
    from a store, a page or a variable, and handed to every sending site as
    a `Destination` is.

    The endpoint of a `Destination` is built by the constructor of rule 20
    from the `destination` of the record's entry. It is the one the tool
    **applied**, never one that is only published: a newer generation
    changes what `admit()` builds only once the tool applied it, with its
    consents. `admit()` sees
    no key and no key store. The binding check of decision record 0004,
    rule 6, is the host's next step: it compares the endpoint of the
    `Destination`, or of its stand-in, with the destination its key is
    bound to.

    *Amended on 2026-12-23 by the owner's answers to decisions 10 and 18 of
    the design page of #42.*

### Consent

42. `equipage.consent/1` is the entry the core computes, one per resource a
    tool must not apply or send to before the user agreed. It stands in two
    places: in `consents_required` of the view (rule 34), for the current
    generation, and in the `resources` of an applied record (0002, rule
    5.7), for what a tool applied. The entry is the **key** of a consent:

    | Member | Value |
    | --- | --- |
    | `root` | The root fingerprint |
    | `organisation` | `id` and `name`, as the delegation attests them |
    | `resource` | The resource identifier |
    | `destination` | The `root` of the resource's endpoint |
    | `network` | `public` or `private` |
    | `notice` | `{ "id", "version" }` of the resource's notice, or null |

    A tool records the entry as it is, in its own store, with the time of
    the user's gesture and the classes of data its own sending code
    declares: the consent record `{ entry, given_at, data_classes }`. In
    process it hands that record back to `admit()` whole; the core checks
    its shape and decides nothing on `given_at` and `data_classes`. A host
    that starts the binary compares in its adapter (rule 41). A consent
    covers an entry when the record's `entry` and the entry are equal member
    for member. `given_at` is a time in the notation of decision record 0002
    (rule 1.11); `data_classes` is a list of unique
    strings of the identifier grammar (rule 15), each the name of a class
    its sending code declares. The consent record is closed, as the entry
    is.

    *Amended on 2026-12-23 by the owner's answer to decision 7 of the design
    page of #42.*

    *Amended on 2026-12-26 by the owner's answer on the plan of #51,
    recorded in decision record 0007:* the grammars of `given_at` and
    `data_classes`, and the consent record closed.

    *Amended on 2026-12-23 by the owner's answer to decision 10 of the
    design page of #42.*

    *Amended on 2026-12-26 by the owner's answer on the consent entry,
    recorded in
    [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
    "What stays open":* The entry is closed, wherever it stands: a reader
    refuses a member it does not know in it. A member added to the entry or
    changed is a new major of `equipage.consent/1` and of every document
    that carries it, the resolved view included: a member of the key is one
    a reader must honour (rule 38).
43. So a new consent is required when one member of the key changes, and
    for no other reason:

    | Event | New consent |
    | --- | --- |
    | Another destination for the resource (0004, rule 8) | Yes |
    | `network` changes, in either direction | Yes |
    | The notice changes its `id` or its `version` | Yes |
    | The organisation's attested name changes | Yes |
    | Another root, the production root after the pilot included (0002, rule 8.5) | Yes |
    | A renewal; a new profile version, a re-issued delegation, a changed catalogue, role or alias, none of which changes the key | No |

    The classes of data are not in the key and never come from a profile.
    A tool whose code starts to send another class asks again by its own
    rule, under its own record.
44. The core computes entries, and compares them for a host that links it;
    for a host that starts the binary, that host's adapter compares them,
    as rule 41 says. The core never records a consent, reads one from a
    disk or grants one. No option of the binary carries one, and a consent
    lives in no profile and in no shared state (decision records 0001 and
    0006).

    *Amended on 2026-12-23 by the owner's answer to decision 10 of the
    design page of #42.*

## Consequences

**What it costs.**

- The strict reader and the endpoint recogniser are code the core owns, not
  a library's defaults: each rule needs its vector and its mutation.
- The narrow endpoint grammar refuses addresses some organisations use: an
  address literal, a single-label intranet name, a percent-encoded prefix, a
  gateway whose prefix is itself named `v1`. Such an organisation publishes
  another address, or the grammar widens behind a `must_understand` token.
- The organisation maintains four values per model by hand. A wrong value is
  not caught by the profile: it fails at the gateway or wastes a context.
- A role can be unusable in one tool: `none` and `minimal` in Alpaga's
  digest today.
- A provider identifier in Sepia tells a person nothing; only the label does.

**What it forbids.** A secret, a command or a variable name in a profile; a
host that parses the payload; a tool that edits an address; a metadata value
invented by a tool; an effort replaced by a neighbour; a field reserved "for
later"; a host's name in the core; a redirect followed towards a gateway.

**What becomes possible.** A gateway moves: the organisation signs a new
`root`, and identifiers, sessions and user choices stay. A model is renamed:
one alias. A second gateway: a second resource. A new kind of resource: old
readers skip it and say so. A third tool: one adapter and one conversion
file, no change to the profile.

**What stays open.**

| Open | Who answers |
| --- | --- |
| Who, inside an organisation, maintains the catalogue's values, and who revokes a key | The owner, with the gateway's operator |
| The classifier model of the pilot | The owner, before lot 4 |
| The wire spelling of each effort by each client, and the value expected at the fake gateway | Each host's adapter, at the network gate |
| Redirect refusal by the model client of Sepia's agent and by Alpaga's own client: not verified | Each host's adapter, with the witness below |
| Whether a change of the delegation's anchors (its e-mail domains, its Matrix servers) with the same name asks for a new consent; the anchors are not in the key of rule 42 | The owner, at acceptance |
| How Sepia keeps its agent from sending an effort a model's `efforts` does not list, its writer having no such field | Sepia's own decision record |
| An address Alpaga stores today may end in `/v1`: whether stored settings are rewritten | Alpaga's ticket |
| The first enforced key | Its own record |
| Look-alike and direction-changing characters in a label or a notice: not treated here, and not listed by [decision record 0005](0005-threat-model.md) | The owner, as an addition to the threat model |

**Fixed by this record beyond the letter of the plan**, for the owner's
acceptance: the member names of rules 1 and 34; the bounds of rules 9, 15,
20 and 32; the narrow grammar of rule 20 instead of a general URL parser;
`hosts` limited to the endpoint's one host; `core_version` in the view and
the invariant across releases (rule 35); what an absent effort means (rules
27 and 28); the slug as a tool-neutral member, with `org-` added by Sepia; `limits` kept as an object with no key
in v1; `admit()` and its checks (rule 41); the key of a consent and what
asks for a new one (rules 42 and 43); the code names other than
`effort_unsupported_by_host`.

## Verification

Every guarantee has a positive and a negative witness; the negative one is
seen red on the mutation named. Vectors run through each host's real
binding, the call in process for Alpaga and the started binary for Sepia,
for every operation the binding matrix of decision record 0007 (section 3,
rule 6) assigns to that binding; an operation it assigns to one binding
runs through that one alone. Through the binary, admission runs up to the
sixth check of rule 41. The vectors of the seventh are those of the
operation `consent.cover`, run in process and not assigned to the binary:
a binary host's comparison in its adapter is that host's own witness, on
its own rules.

*Amended on 2026-12-23 by the owner's answer to decision 10 of the design
page of #42.*

Commands run unpiped and their exit code is read at once.

| Guarantee | Positive witness | Negative witness (red on its mutation) |
| --- | --- | --- |
| Strict reading (rules 9 to 11) | The payload of rule 1 is accepted and gives the view of rule 34 | One vector per row of rule 9, each one byte or one member away from its valid twin: a byte order mark; a trailing `x`; a name repeated through an escape; 32 769 bytes; `1e3` as a version; `0` as a version. Mutation: that guard removed, its vector alone is accepted |
| Evolution (rule 12) | An unknown member and an unknown role name are accepted, and the stored bundle is byte-identical; an unknown capability is skipped and reported while the known resource is served | An unknown `must_understand` token; a key under `policy.enforced`; `equipage.profile/2`. Mutation: refuse turned into ignore for the enforced key |
| Opaque content reaches no host (rules 7 and 36) | A marker string placed in an unknown member and in `extensions` is accepted by the core and kept in the stored bundle | The marker is searched in the view, in Sepia's files and in Alpaga's stored configuration after a real apply: absent. Mutation: unknown members passed through to the view. That a signed profile holds no secret is not witnessed here: the lint is tested where it runs, and review carries the rest (rule 7) |
| A display string is text (rules 8 and 33) | A label and a notice are shown by each tool | A label and a notice that hold markup, a shell metacharacter and a word shaped like an option: shown as plain text, and searched in the argument lists, the environments and the headers of what each tool starts and sends during a real apply: absent. Mutation: the label passed to a launcher |
| Private network (rule 3) | A resource attested `private` and consented to is reached at a private address of the test installation | The same address under a resource attested `public`: the tool's own refusal stands and the fake gateway receives nothing; attested `private` without the consent: nothing either. Mutation: the refusal lifted on `network` alone |
| One constructor (rules 19 to 21) | Canonical, trailing slash, final `/v1`, a port, a prefix: each gives the expected three strings, and the `url` crate and Node's `URL` give the same origin and path for the same input | `http`; user information; a query; a capital in the host; `:443`; a single label; an address literal; a last label of digits; a percent-encoded byte; `..`; an empty segment; a signed `root` with a trailing slash. Mutation: the fixed-point check of rule 22 removed |
| Exact comparison (rule 22) | Two constructions of the same address are the same endpoint | The same host with another prefix; the host as a suffix of another name; another port. Mutation: comparison by origin; by suffix |
| Admission (rule 41) | A valid, bound and consented resource yields a `Destination`, and each real client is given that value; through the binary, `org admit` answers the description and the entry, and the stand-in the adapter builds is what each real client is given | `admit` fixtures, one per check of the first six but the fourth, each one field from the valid twin and holding the stated absence of an identity: an unexpired record made under another root, with no generation and then with one (`root_mismatch`, the witness of 0002's "Root equality first" row); an expired applied verdict; a resource the record does not list; a record whose endpoint host the delegation does not list. Then a newer generation that moves the resource, published and not applied: the `Destination` is still the applied one. An identity of another organisation is a `bind` vector, driven through admission in process (decision record 0007, section 3, rule 2). A consent missing is a `consent.cover` vector, in process; through the binary, the adapter's own witness: an entry its store does not cover, and no stand-in is built and nothing is sent. One mutation per check |
| Consent (rules 42 to 44) | A recorded consent covers the entry it was recorded from; a renewal and a new profile version with the same key ask nothing | One fixture per row of rule 43: each asks again, and nothing is sent in between. These are `consent.cover` vectors, run in process; a binary host's adapter witnesses the same rows on its own comparison. A consent given as an option of the binary is a usage refusal. Mutation: the comparison reduced to the resource identifier |
| No redirect (rule 23) | The normal call reaches the fake gateway on the same installation | The fake gateway answers 307 towards a second listener: the second receives nothing, through each real client and each site of decision record 0004, rule 6 (Alpaga's own client, the workflow engine it pins, Sepia's discovery, the model client of Sepia's agent in a conversation, in a classifier call, in a delegated agent and on a retry). Mutation: the client's default redirect policy restored |
| Mandatory metadata (rules 24, 25) | The catalogue of rule 1 reaches Sepia's file with the four values unchanged | Each of the six members removed in turn; `reasoning` false with an effort; a role's effort outside its model's `efforts`. Mutation: a default substituted for a missing value |
| Efforts (rules 26 to 30) | `low` on `digest.fast` and `high` on `agent.reasoning`: the fake gateway receives the expected model and effort from each tool | `minimal` on `digest.fast`: Alpaga's preview shows `effort_unsupported_by_host`, its stored configuration is unchanged and the gateway receives nothing for it, while Sepia applies `minimal`. Mutation: fallback to `low` |
| An absent effort (rules 27, 28) | A role without `effort` in Alpaga's digest: the fake gateway receives the model and no effort | The same role chosen in a Sepia session whose level is `high`: the level stays `high` and the gateway receives it. The inheritance is **expected**, written as a test so that "sends none" cannot be claimed again. Mutation, in Sepia's adapter: an absent effort written as `off` |
| Slug and provider identifier (rules 17, 18, 39) | The pair of rule 17 gives its slug; two identifiers of 63 characters give 24 characters matching Sepia's pattern; a renamed label, a moved host, a removal then a new import give the same identifier | Two organisations with the same resource identifier coexist under two identifiers; a hand-made provider already holding the identifier: the import is refused and Sepia's files are byte-identical. Mutation: the zero byte removed, (`ab`, `c`) and (`a`, `bc`) collide |
| Reserved prefix (rule 39) | Sepia's own command creates a provider with an ordinary identifier | The same command asked for an identifier that starts with `org-`: refused, Sepia's files byte-identical. Mutation: the reservation removed |
| Tool-neutral view (rules 35, 36) | The view built in process and the one printed by the binary of the same release are byte-identical for the same bundle and time | A host's name or a host's word placed in `equipage-core` or `equipage-contract` is refused by the source guard of decision record 0001 |
| The view across two releases (rule 35) | The last released binary and the current library read one bundle that uses nothing either lacks: the views are equal member for member, `core_version` apart | A bundle with a capability only the newer release knows: the older one skips and reports it, the views differ there and nowhere else, and the destination of the resource both serve is the same. Mutation: `core_version` dropped from the view; a comparison of whole views between two releases then turns red on the bytes with nothing that says why |
| Aliases (rule 31) | A stored former identifier resolves to the new one, and the tool shows the substitution | An alias chain; an alias from a catalogue identifier; an alias to an absent model: each refused. Mutation: a second hop followed |

The live layer, a real gateway and a real profile, runs in no CI job: a
report names the target that ran, or writes "not re-proven"
([two layers](../agents/testing/testing.md#two-layers)).
