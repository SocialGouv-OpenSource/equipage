# Admission vectors: the send, the record handed in, the consent

The vectors of `admit` and `consent.cover`, and those of an applied record
handed in on every other path (#61). They assemble the documents of
[state-vectors.md](state-vectors.md): no signature is new. Read that page
first for the dates, the twins by record and the two orders.

## Which case holds which check

The checks of record 0003, rule 41, in their order. The fourth is `bind`'s
own operation: `admit` states the absence of an identity.

| Check | Cases |
|---|---|
| 1. The root of the record | `root/`, with a generation and with none; before the cause of no verdict, before the format |
| The record itself (0002, rule 5.7) | `record/`: each object closed on its own, the wrong types, the bytes cut, a destination the constructor refuses |
| 2. A verdict, or a send from the record alone | `no-verdict/`: for each cause, admitted before `valid_until` and refused from it on; refused at once when the cause is the clock |
| 3. The verdict allows a send | `verdict/` |
| 5. The resource | `resource/` |
| 6. The destination | `destination/` |
| 7. The consent | `consent.cover/entry/`, in process alone: a host that starts the binary compares in its adapter |

The record is handed in on seven paths. Each holds two refusals, a record of
another root and one of a later format: `admit`, `state.read/record`,
`state.continuity/record`, `state.verdict/record`, `state.apply/record`,
`state.import/record/record-…` and `state.import/revocation/record-…`.

## The records

| `payloads/applied/` | What it is for |
|---|---|
| `org-a-root-2` | The golden position under the second test root, whole: the record a tool brings from another build |
| `org-a-5-10-11` | The pair of delegation 5, whose delegation expires first |
| `org-a-host-not-listed`, `-host-around-a-listed-one`, `-standby-host`, `-other-path`, `-other-resource` | One entry altered. The second host begins and ends with a listed one; the third has a port and another path |
| `org-a-host-over-its-bound` | A host of 255 bytes: the schema takes it, the endpoint constructor does not |
| `org-a-other-root`, `-later-format`, `-other-root-later-format` | The two faults of `root/before-the-format`, each alone and both. The second is also the one of the other paths |
| `org-a-<fault>`, `test-root-1-<fault>` | One member away from `org-a` or `test-root-1`. The second has a verified binding, so an anchor |

An altered record serves a refusal, but for two that prove a host: one
listed as standby, one that nothing authentic contradicts.

## Traps

- **The host is compared under a newer pair.** Under the current pair the
  whole endpoint is compared too, so a record with another host there proves
  nothing about the host alone. `destination/host-around-a-listed-one` stands
  over 4-13-10, `not-the-current-profile-s` over 4-12-10.
- **A conflict still has a current generation.** 0002, rule 6.1 gives no
  verdict in a conflict, and the host is compared all the same; with a
  generation that is not read, or none, the record stands alone. The
  refreshed record is null in both.
- **The verdict judges the applied documents.**
  `verdict/superseded-under-an-expired-delegation` is admitted while the
  delegation published has expired: a core that takes the candidate verdict
  refuses it.
- **`valid_until` of the record is no bound under a verdict.**
  `verdict/valid` sends after it: the snapshot was renewed, and the answer
  carries the record refreshed.
- **One date at a time.** `verdict/delegation-expired` stands at the second
  the applied delegation ends, five days before the applied profile does. A
  later time gives the same answer, and lets through a core that names the
  delegation but whose refusal rests on the profile. `verdict/delegation-before-profile` holds the order
  of the two once both have ended.
- **A threshold is proven one second over it.** `verdict/over-the-maximum`
  holds a snapshot of 45 days and one second: ten years would let a wrong
  constant through, and a comparison in whole days.
- **One pair for the two forms of `diverged`.** At one time, the record of
  an unordered position still allows a send (`no-verdict/unordered`) and the
  one of a fork has ended (`no-verdict/fork`).
- **Several consents.** The covering one stands in the middle, so neither
  the first nor the last alone gives the answer, and
  `split-between-consents` holds each member of the entry in one of them.
- **The compiled floor needs a twin with no generation.** No record is
  older than snapshot 7, so `verdict/early-record-alone` starts from the
  tree without its generation, and the refused case adds it.
- **A record by its bytes.** Bytes cut short are no JSON, so no file named
  in `clear`: `record/truncated` holds them as `b64u`, and so does its twin.
- **`fails_at` stops at a `oneOf`.** An unknown member of a `notice` fails
  at the notice, one of an `anchor` at the binding. One of a verified
  `binding` fails at itself; one of a declared binding fails at two places,
  which no `fails_at` says: take the verified one.

**Not writable.** A send admitted over a generation of a later format: a
positive vector names no file its schema refuses, and `state_format` is a
constant there. Its refusal is `no-verdict/later-format`; the fallback is
proven on the other causes.
