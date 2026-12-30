# State vectors: the documents, the windows, the traps

The vectors of the seven `state` operations and of `admit` (#59 to #61)
assemble the documents below. Reuse them: a new snapshot costs its
signatures, about 10 000 bytes, a new profile 21 000, a new delegation
31 000, and a new vector about 3 500 in each order. The trees are in
[state-trees.md](state-trees.md), the list of the organisations in
[state-list.md](state-list.md), the recipes in [recipes.md](recipes.md),
the sends in [admission-vectors.md](admission-vectors.md).

## The documents of `org-a`

A bundle is named `bundle-<delegation>-<profile>-<snapshot>`, its stored
form `generation-…`; the golden one, 4-12-9, is `bundle` and `generation`.
Each date is a midnight UTC but where a time is written. The root of
`test-root-1` lives from 2026-12-01 to 2027-12-01, and its compiled floor
is 2026-11-01.

| Payload | Issued, expires | What it is for |
|---|---|---|
| `delegation` | 2026-12-01, 2027-12-01 | Version 4 |
| `delegation-4-fork` | the same | Version 4 with another standby host: a fork |
| `delegation-5` | 2027-01-05, 2027-03-10 | The first document of its bundles to expire, with a snapshot 11 |
| `profile` | 2026-12-20, 2027-03-20 | Version 12, destination `/llm` |
| `profile-10`, `-11`, `-13` | 10: 2026-12-02, 2027-03-01; the others: 2027-01-05, 2027-04-05 | Before and after 12. Every profile but the golden one has the destination `/llm-next` |
| `profile-12-fork` | 2027-01-05, 2027-04-05 | Version 12, another digest |
| `profile-14` | 2027-01-05, 2027-02-01 | Expires before its snapshot |
| `profile-5-10` | 2027-01-05, 2027-03-15 | Under delegation 5: a lower version than the golden one, and the version of `profile-10` |
| `snapshot` | 2026-12-20, 2027-02-02 | Version 9, floor (4, 12) |
| `snapshot-7`, `-7-early` | 2026-11-01 and one second before it, 2026-12-10 | On the compiled floor, and under it |
| `snapshot-8`, `-10` | 2027-01-05, 2027-02-18 | Before and after 9 |
| `snapshot-11` | 2027-02-20, 2027-04-01 | Outlives the golden profile |
| `-floor-11`, `-floor-13` | those of the version | A floor that lets profile 11 through; one that revokes profile 12 |
| `-withdrawn` | 8 and 10: 2027-01-05, 2027-02-18; 14: 2027-03-16, 2027-04-25 | A floor above every pair issued |
| `snapshot-10-45-days`, `-45-days-over`, `-ten-years` | from 2027-01-05 | The compiled maximum, one second over it, far over it |

## Stored files, records and trees

None of these costs a signature: each reuses the envelopes above (#60).

| Name | What it is for |
|---|---|
| `generation-trust-<document>-version`, `-digest` | One member of `trust` that is not the bundle's, five others that are |
| `generation-flipped-trust-snapshot-version` | A bad signature and a bad `trust`: the signature is answered |
| `generation-as-org-b`, `generation-root-2-as-root-1` | A whole generation under the directory of another organisation, of another root, its `org` or `root` rewritten |
| `generation-writer-64` | A `writer` at its bound |
| `payloads/state/<fault>.json` | One seed for each fault of the file read alone. `valid.json` is the seed under every edit; `-4-12-10` is the view of that generation, for the twins of a verdict |
| `payloads/applied/org-a-<delegation>-<profile>-<snapshot>.json` | A record, derived whole from the three documents it names |

Against the golden generation, nine records give an answer of 0006, section
10: `org-a` is `in-sync`; `4-12-11` and `4-13-9` are `behind`; six are
`diverged`, three by one digest (`4-fork-12-9`, `4-12-fork-9`,
`4-12-9-floor-11`), two by their order (`4-13-8`, `4-11-10-floor-11`), and
`4-fork-12-10` by a digest under later versions, never `behind`.

**Which path proves which check.** `state.read` holds every fault of the
file, and what an import judges of a bundle and a read does not: a stored
generation before its issue, under the compiled floor, over the maximum or
withdrawn is `present`. The other paths each hold one witness of each group.

| Group | Import | Apply, verdict, class |
|---|---|---|
| The file alone, the format | `state.tree/orphan/kept-on-…` | `unreadable/`, for a verdict `none/` |
| The signatures | `state.import/stored/renewal-over-bad-signature` | `bad-signature` |
| `trust` | `state.tree/publish/no-lock-over-another-trust` | `trust-other-version` |
| The organisation of the bundle | `state.tree/publish/over-another-bundle` | `…-over-another-bundle` |
| A mode others can write | `state.tree/publish/…-writable` | `untrusted` |
| A conflict | the applied record, `state.import/record/` | `state.apply/conflict/` and `cells/missing`, `none/`, `conflict/` |

- **A record twin lists every record its positive serves**, since `clear` is
  the same on both sides: `class/in-sync` names six files for the records
  that differ by their order, `class/in-sync-resigned` four for those that
  differ by one digest.
- **An environment twin starts from no entry.** An entry stands under a
  variable whose value is `scratch`, so a tree would be a second change.
- **A reader that locks shows on a chain without a lock** (`read/no-orgs`),
  and one that judges what lies above the base on a `.local` others can
  write (`publish/home-default`, `environment/xdg-empty-home-read`).
- **The two orders of one generation have two hints.** A record names the
  digest of the first order, so the vector in the other order turns red too
  under a core that returns the hint it was handed.

**Silent in 0006, so in no vector:** whether a publication judges a temporary
file, a link or a mode others can write, before it removes it; and a base
whose last component is a link.

## Two faults, a size, a missing base

Five forms of [record 0007](../../adr/0007-conformance-vectors-and-the-tools-of-lot-1.md),
section 3, rule 2 (#157), and what the lint says of each.

- **An `order` vector between two seeds.** The vector and its two twins
  each hold a seed at one `generation.json` of the starting tree, never at
  its temporary file, and name it at the same place in `clear`. The seed of the vector has both faults: it fails its
  schema at every place its twins declare in `fails_at`, no more and no
  less, and names one of them itself (lint rule 3). Each `change` stands at
  the place where the *other* twin differs from its own twin (lint rule 4):
  the vector differs from the twin of the bad `root` by the bad
  `state_format`, and the other way round. An `edit` may be one of the two
  faults. The seed under it is valid, so its twin declares no `fails_at`
  and the vector fails at the one other place.
- **`fraction` and `exponent`.** `1.0` and `1e0` are `state_corrupt` (0006
  section 3, point 6), and no schema sees them: the two are one number for
  JSON Schema. So the seed validates, and the fault is the `edit`.
- **`padding`.** `{"assemble": …, "sha384": …, "len": …, "padding": n}`
  brings a stored generation, no other file, to 262 144 bytes, or to one
  more, with `bound` at `/tree/<i>/content` on both sides. The change is a
  `member-set` at `/tree/<i>/content/padding`; `follows` declares
  `length-updated` and `digest-recomputed`. Write the same content at the same key of the
  expected tree. Two siblings hold one count, since the two orders of one
  file have one length.
- **The base created under `HOME`.** Start from `.` alone, or from `.` and
  `.local`. A publication that goes past step 2 lists `.local` and
  `.local/state`: mode 0700 for the one it creates, and the mode of the
  starting tree for a `.local` that was there. One that fails at step 2 with
  `state_io` lists the prefix it reached: nothing new, `.local` alone, or
  both. A file at `.local` is that answer, and the tree does not change. A
  base refused once created, `state_dir_untrusted`, lists its whole path and
  nothing below it. A read lists nothing new.
- **A seed by position.** `[1, "<root>", "<org>", …]`, or `trust` as the
  array of its six values, in the order of the template: `serde` takes such
  an array for the struct unless the reader refuses it. The change is a
  `member-set` at `""` or at `/trust`, its value the array. An `order`
  vector takes the second alone: a file written whole by position has no
  member left to hold another fault.

**Not writable, owed by lot 2.** A variable of value `scratch` names a
directory that exists. No vector holds a `$HOME` that does not (a
publication is `state_dir_unavailable`), nor an `$XDG_STATE_HOME` that does
not (a publication creates it). The lint also refuses a symbolic link at
`.local`, which a core follows: it resolves no target.

## Writing a case

- **Take each answer from the rule, twice.** The lint judges the form of a
  vector, never a date, a threshold or the code expected. Compute the
  answer in two models written apart from the text of the records, and
  read a sample by eye against the dates.
- **Name in `reddens` what a wrong core really changes.** An `unchanged`
  answer that names the incoming digest differs from the right one only
  where the two bundles have other bytes: a re-signed or a padded one,
  never the bundle that is stored. A mutation that turns a vector red only
  under one internal order of two checks is not named there either: 0002,
  rule 6.1 gives none between a conflict and a regressed clock. A
  wrong comparison says in `forbidden` what it takes for equal: ordered by
  the pair alone, a renewal is `unchanged` in one core and published in
  another.
- **`record_mutation` is the row that names the mutation**, not the row
  the vector covers: the checks of 0002-V14 are those of an import, and an
  entry of `state.verdict` for the same check has none.
- **One field, one refusal.** A negative that would also fail a later
  check is still a negative, and the answer names the first document of
  the chain. A case that proves an order between two refusals has the kind
  `order` and one twin for each.
- **A twin that hands another applied record** changes
  `/input/applied/file`, since a record is an exact file. Both files stand
  in `clear`, in one order, in the vector and in its twin; the two files
  differ by the position and by the digest of the bundle that holds it.
- **A twin that hands a record its schema refuses** changes the member of
  its own file: `{ "op": "member-set", "file": <that file>, "at":
  "/applied_format", "value": 2 }`. Each side names its own record alone in
  `clear`, the refused one with `fails_at`, and the two documents differ
  there and nowhere else (#137). For an order with a twin by name, every
  `clear` lists the valid record first, then the vector's own.
- **A record is derived from its own profile**: destination, notice,
  dates and digest. A record copied from another organisation's passes the
  schema and lies.
- **The trees of these vectors stand under `XDG_STATE_HOME`**, the shorter
  of the two bases. The lint wants the entry `.` in each tree of an import.
- **A refusal under the lock leaves the chain.** With no generation
  stored, a refusal of the first group leaves `.` alone; one of the
  second group leaves `equipage/roots/<root>/orgs/` and the empty `lock`.
- **A check that two paths share is proven on each path.** A core may carry
  it on the ordinary import and forget it on the revocation import, whose
  table is 0002, rule 5.8. `state.import/revocation` proves again there the
  applied record, the order, the digests and the expiry of the snapshot. It
  does not prove again the tolerance and the two compiled bounds. The
  measure is one witness for each check on each path: a fault that needs a
  third condition, such as digests compared only when a record is handed,
  is not hunted.
- **The refused side alone is witnessed for the root's two dates.** The
  other side needs a delegation, a profile and a snapshot of its own.
- **A stored twin keeps its versions.** The versions of a stored document
  stand in `trust` too, so a change of one is a second difference: change
  its floor, or the document that comes in.
- **Before you drop a document, list what its cases alone separate.** A
  lighter pair with the same answer may leave a wrong core through.
- **Coverage names a pair of orders once**, by the vector without
  `-reversed`; `reddens` names both.
