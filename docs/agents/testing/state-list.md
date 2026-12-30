# The vectors of the list of the organisations

`state/list` is `org list`: every organisation of the shared state, for a
tool that does not know which one to ask for
([record 0006](../../adr/0006-shared-state-protocol.md#6-reading), section
6, point 7; #173). Its vectors are under `conformance/vectors/state.list/`,
over the documents and the stored files of
[state-vectors.md](state-vectors.md): none costs a signature.

| Group | What it holds |
|---|---|
| `organisations/` | One, two, under `HOME`, beside a directory without a generation, expired by its snapshot or its profile, withdrawn, beside names to leave alone |
| `clock/` | A clock set back by the tolerance, and by one second more: an organisation with no verdict |
| `empty/` | Each directory that may be missing, from the base down to a generation |
| `refused/`, `root/` | One entry refused beside a sound one, for each check of a read |
| `whole/` | The list refused: no base, and each directory down to `orgs/` that others can write, or that is a link or a file |

- **A check is proven again here.** The list reads as `state/read` does,
  through another entry point, and a core may forget a check on one path.
  The measure is that of [state-vectors.md](state-vectors.md#writing-a-case):
  one witness of each check on each path.
- **A list with a refused entry is a negative**, though the operation
  answers: its twin is the list where that entry is sound. Lint rule 4
  refuses the refusal in a positive.
- **One digest, one derivation, per entry.** Each entry that was read
  declares `bundle-sha384` at
  `/expect/organisations/<i>/generation/bundle_sha384`, from the `content`
  of the generation of **its** organisation, `nested: /bundle`. The carrier
  is written once in `derivations.json`, `*` for the entry. Two crossed
  sources are red under lint rule 7 even when the digests are equal; a
  digest typed by hand is red under rule 8. A refused entry has none.
- **A name shows only if a core would list it.** An empty directory is
  absent for every core, so `names-left-alone` holds files: a core that
  judges the name lists it as refused.
- **An order shows only against the others.** A directory may give its
  entries as they were created, or in reverse: `refused/organisation-link`
  creates `org-b`, `org-a`, `org-c`, which neither order sorts. `org--z`
  comes first by its bytes and last by a collation that skips the hyphen.
- **Each entry stands once, in the byte order of the identifiers**: lint
  rule 9, since no schema states it.
- **Owed by lot 2**, since no answer and no tree shows them: no lock taken,
  no other root and no name left alone opened, the time read once, and an
  enumeration or a read the system fails (`state_read_failed`).
