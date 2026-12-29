# State vectors: the documents, the windows, the traps

The vectors of `state.import`, `state.verdict`, `state.apply`, `state.read`
and `admit/no-verdict` (#59) assemble the documents below. Reuse them: a
new snapshot costs its signatures, about 10 000 bytes, a new profile
21 000, a new delegation 31 000, and a new vector about 3 500 in each
order. The trees are in
[state-trees.md](state-trees.md), the recipes in [recipes.md](recipes.md).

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
