# Mutations seen red

A test that has never failed proves nothing. Each row below is one change
made to a copy of this crate that disables or weakens a rule the way a
careless edit would: a comparison flipped, a check skipped, an exact match
turned into a substring test, one reading of a file dropped. With the change
in place, the named test failed on one of its own `assert!` or `assert_eq!`
lines.

## What the table is, and what it is not

It is a list of 1415 rows, each a mutation seen red, in thirteen tables.

- The first holds the 107 rows of the sandbox: `sandbox.rs`,
  `sandbox_probe.rs`, their commands in `cli.rs`, the task in
  `Taskfile.yml`. They were run before the guards of the agent tree, of
  links and of the public-repository rule were rewritten, which edits no
  line a row of this table changes. Each ran one test target, the one that
  holds its named test: its "+N more" counts within that target, run as
  the row ran (inside the sandbox, nine tests apart, or outside; see
  below). A mutation that two targets see makes one row per target. The 36
  rows of the rule `sandbox filter`, the 7 of the rule `sandbox tools`,
  the 3 of the rule `sandbox trampoline`, the row of the open descriptors
  no longer checked and the row of `sandbox-probe` without a command ran
  on the sandbox as it stands, among its 56 tests. The other 59 ran before
  the filter allowed only stream and seqpacket pairs, refused the keyring
  calls, and allowed three socket families alone, before bubblewrap and
  `perl` came from the devbox profile, and before bubblewrap was started
  through the trampoline: edits that changed no line they change. Their "+N
  more" counts among the 41 tests of the sandbox then.
- The second holds the 166 rows of the board check: `board.rs`, its
  command in `cli.rs`, its task in `Taskfile.yml`. They were run before the
  sandbox and before the rewrite of the guards, which edit no line a row of
  this table changes. Their "+N more" counts among the 324 tests of that
  state: the 56 tests of the sandbox and the tests the rewrite added are
  not in it.
- The third holds the 491 rows run after the rewrite of the guards, before
  the sandbox: every other row of the earlier tables, run again, and the
  rows written with the rewrite. A mutation that turns red the tests of
  several rules has one row for each rule. Their "+N more" counts among the
  428 tests of the crate then, or the 434 it held for the eight rows of the
  last fix to P1 and P3: the 56 tests of the sandbox are not in it.
- The fourth holds the 41 rows of the guards of the contract crate:
  `deps.rs`, its JSON reader `json.rs`, `contract_sources.rs`, the command of `contract-sources` in
  `cli.rs`, their tasks and `check` in `Taskfile.yml`, and the gate job of
  the CI workflow. They ran on the code as it stands, each inside
  `task -x sandbox:run`, on a copy whose workspace drops the contract crate
  (its `serde` is not in the scratch's empty cargo home, and no row needs
  it). Each ran one test target, the one that holds its named test: `--lib`,
  `--test deps`, `--test gate` or `--test cli`, and its "+N more" counts
  within that target. A row of `deps` whose named test went red on `red`, the helper
  that asserts exit 1, saw the guard pass the broken miniature. Its 25 rows of `deps.rs` stand in the sixth table: the guard came to
  measure the conformance crate too, which edits lines they change, and
  each was run again on the code as it stands.
- The fifth holds the 4 rows of `contract:cross`, the build of the contract
  crate for the two phone targets: its task in `Taskfile.yml`. They ran as
  the fourth did, each inside `task -x sandbox:run`, one copy per row and an
  unmutated copy whose `--test contract_cross` and `--test gate` passed.
  Each mutation ran both targets, so it has one row for each; the three
  tests of `contract_cross.rs` each failed under at least one row.
- The sixth holds the 131 rows of the tools of the vector format (#45):
  the crate `equipage-conformance` (its reader, index, schema profile and
  validator, lint and command line), `conformance_sources.rs` and its
  command in `cli.rs`, `deps.rs` as it measures both crates (the 25 rows
  of the fourth table run again, and 6 of its own), and
  `conformance:check` in `Taskfile.yml`. They ran on the code as it
  stands, each inside `task -x sandbox:run`, one test target, the one
  that holds its named test, and its "+N more" counts within that
  target. A row of `xtask` ran on a copy whose workspace holds `xtask`
  alone; a row of `equipage-conformance` on a copy that keeps the whole
  workspace, its crates.io packages read from a vendored directory
  (below). A row whose named test went red on `red` or `one`, the
  helpers of `tests/deps.rs` and `tests/lint.rs` that assert the exit
  code and the number of findings, saw the tool pass the broken
  miniature. Not mutated, so unguarded as far as this table says: the
  check that `openssl` is 3.5 (no other release is at hand to stage),
  the bound on nested `$ref` (its mutant overflows the stack, a crash
  and no assertion), the removal of the scratch of `openssl`, and the
  `$ref` a scalar table's definition is followed through to find its
  rules. The 17 rows written with the fixes of the first review round
  ran on the code as it stands; so did nine earlier rows run again,
  because the fixes rewrote the line they change or the test they name:
  the `oneOf` row, the `additionalProperties` row of the profile, the
  re-export and assembled-bytes rows of `conformance_sources.rs`, and
  the rows of `bindings.json`, the fixture message, the two cell rules
  and the blocked count of `lint.rs`. The row of `bindings.schema.json`
  changes two adjacent lines, one edit. With the second review round the
  matrix of `bindings.json` is compared, cell by cell, with the matrix
  record 0007, section 3, rule 6 fixes, held by the lint: the four rows
  of the checks that comparison replaced (an open cell, an operation
  assigned to no binding, the class primitive off `core-test`, an open
  cell named by a vector) left with their code; the 10 rows written in
  that round, and four rows run again because it rewrote their line,
  ran on the code as it stands. The comparison of the cell itself is
  not mutated alone: the schema of `bindings.json` ties `by` to
  `not-assigned`, so a cell that changes changes its `by` too, which a
  row of the table sees. The third round adds one row, run on the code as
  it stands.
- The seventh holds the 61 rows of the registries (#47): the
  contract crate's `code.rs`, `vocab.rs`, `refusal.rs`, `limits.rs`,
  `id.rs` and `evolution.rs`, lint rules 6 and 12 in `registries.rs` and
  their hook in `lint.rs`, `efforts.schema.json`, and the data rows that
  remove an entry from the crate while the published registry stays as it
  was. They ran on the code as it stands, each through
  `xtask sandbox --root target/sandbox`, the command `sandbox:run` runs,
  on a fresh copy of the whole workspace with `docs`, its crates.io
  packages read from the vendored directory, one test target per row and
  its "+N more" counts within that target. The copies shared one cargo
  target directory under the scratch, so that the vendored packages build
  once; each copy's own crates rebuild from their own path. An unmutated
  copy passed each of the four targets (`--test lint`, `--test annex`, and
  `--lib` of both crates). Each edit was matched exactly once and the
  copy compared with the original before the run. The data rows that
  remove a code, an effort or a constant from the crate turn the test of
  the repository tree red, and every miniature with it, since each copies
  the published registry of the repository: hence their "+76 more". A row
  whose named test went red on `one`, the helper of `tests/lint.rs` that
  asserts a single finding, saw the lint pass the broken miniature.
  The six rows written with the fixes of the first review round ran the
  same way; three of them change data, not code (the annex text, the
  pending entries, the record of a contract), since what `tests/annex.rs`
  guards is the agreement of two texts: a test that reads data is seen
  red on broken data. Removing its own comparison of a witness kind leaves
  it green on the true annex, and is no row.
  The second round made `absent` of a host table `{ "sends": null }`
  alone: the row that relaxed the conversion `absent` used to share is
  replaced by the three rows of that round, run on the code as it stands.
  The third round adds one row, run on the code as it stands.
  The owner's answer R3 (#85) has lint rule 12 measure a constant in
  characters by the Unicode scalar values of a string: seven rows join
  the table, six of `registries.rs` and one of `limits.rs`, and the seven
  earlier rows of lint rule 12 ran again on the new code, two of them
  under the test's new name. They ran each inside `task -x sandbox:run`,
  on a fresh copy of the whole workspace with `docs`, its crates.io
  packages read from the vendored directory and a target directory
  shared in the scratch, one test target per row, and its "+N more"
  counts within that target: 205 tests of `--test lint`, 50 of the
  conformance crate's `--lib`, 24 of the contract crate's `--lib`. An
  unmutated copy passed the three. Each edit was one exact text
  replacement, matched exactly once, and the copy was compared with the
  original before the run: one file differed, the one the row names.
  The message of a place inside a byte input then stopped claiming a
  measurement, and its test gained the case of a constant in characters:
  the row of that place measured as a string ran again, and one row
  joins it, the same check skipped for a constant in characters, both
  among the 212 tests `--test lint` then held.
- The eighth holds the 66 rows of the relational rules of the
  lint (#46): `relational.rs` (lint rules 4, 5, 7 and 8 in their share of
  #46, with `SHAPES`, the five shapes the record fixes, which
  `derivations.json` is compared with), its hooks in `lint.rs` and
  `index.rs`, and the committed `derivations.json`, whose shapes the four
  vectors of `id.slug` in the miniature are judged by. They ran on the code as it stands, each inside
  `task -x sandbox:run`, on a copy that keeps the whole workspace, its
  crates.io packages read from the vendored directory, with the whole
  test suite of `equipage-conformance`: "+N more" counts within its 173
  tests, 24 of the library, 3 of `tests/annex.rs` and 146 of
  `tests/lint.rs`, after the rebase onto the registries of #47; the copy
  holds `docs` too, which `tests/annex.rs` reads. An unmutated copy passed them all. Each named test failed on an
  assertion of its own or of `red` and `one`, never on a compile error.
- The ninth holds the 42 rows of the owner's answers B1 and B2 (#78):
  the five codes B1 names and the codes it reuses in `code.rs`, the
  emitter as a set, the pending table emptied, the vocabularies B2
  confirms in `vocab.rs` and `detail.rs`, the detail `{ step, uncertain }`
  of `state_io` in `detail.rs` and `refusal.rs`, the document kinds of
  `refusal.rs`, the contract rows of `id.rs` and the row of `evolution.rs`
  that names `view_unsupported`; lint rule 6 in `registries.rs` and the
  published `errors.json`; and the traceability annex, which
  `tests/annex.rs` holds to the registry. They ran on the code as it
  stands, each inside `task -x sandbox:run`, on a fresh copy of the whole
  workspace with `docs`, its crates.io packages read from the vendored
  directory, one test target per row, and its "+N more" counts within
  that target: 24 tests of the contract crate's `--lib`, 27 of the
  conformance crate's `--lib`, 147 of `--test lint` and 3 of `--test
  annex`. An unmutated copy passed each of the four. Each edit was one
  exact text replacement, matched exactly once, and the copy was compared
  with the original before the run. Each named test failed on an
  assertion of its own or of `red` and `one`, never on a compile error, an
  `expect` or an `unwrap`; a row whose named test went red on `red` saw
  the lint pass the broken miniature. The four rows of the annex text
  change data, not code, as in the seventh table. The row of a step
  number read modulo 256 first left its test green: the test then gained
  the number 262, and the row was run again.
- The tenth holds the 136 rows of the record lock, the coverage and the
  state of each contract (#48): lint rules 10 and 11 (b) in
  `coverage.rs`, their hook in `lint.rs`, the states and counts the
  binary prints in `main.rs`, and the committed lock, annex and shards,
  which `tests/coverage.rs` pins. Of its last rows, 21 came with the
  first review round (a `share` for a guard that holds part of a row, a
  misnamed record, a reduction held to a gate record 0007 still lists,
  to rules its records hold and to an operation or member that keeps
  its contract open), and 9 with the second (an annex row without its
  outer pipes, the gates read only from the subsections that block a
  freeze or the close, the lettered steps a rule writes, a member's own
  mark and the gate it waits for), and 5 after it (each gate heading of
  record 0007 found exactly once and holding a point, or no reduction
  judged). Each round changed the code of earlier rows too, so all 111
  ran again on the code as it stands (the last row, the rules of a
  pending refusal, came after and ran alone, among the 49 tests the
  `--lib` target then held: it changes only the code it adds), each inside
  `task -x sandbox:run`, on a fresh copy of the whole workspace with
  `docs`, its crates.io packages read from the vendored directory and a
  target directory shared in the scratch, one test target per row, and
  its "+N more" counts within that target: 48 tests of the conformance
  crate's `--lib`, 203 of `--test lint` and 4 of `--test coverage`. An
  unmutated copy passed each of the three. Each edit was one exact text
  replacement, matched exactly once, and the copy was compared with the
  original before and after it: one file differed, the one the row
  names. Each named test failed on an assertion of its own or of `red`,
  `one`, `red_with` and `state_of`, never on a compile error, an
  `expect` or an `unwrap`. Two rows of the first run did not compile (a
  filter that borrowed the lock map the loop changes, a match whose arm
  lost its type); each was rewritten to another edit of the same check.
  Two rows of the second round first left their test green (the open
  points read past their section, any indented word read as a step):
  the test text then gained a gate subsection last and an indented
  word, and every row of that test ran again.
  The five data rows change data, not code, as in the seventh table.
  Its last nine rows came with the owner's answer R3 (#85). The first
  five: an `open` entry of a shard names a point record 0007 still lists,
  and a record 0007 that cannot be read is red on its own, whatever the
  shards hold, and before they are read. Every miniature then holds
  record 0007, and three tests of the lock and of the reductions changed
  with it: the four rows that name them, the order of the lock and the
  three rows of lint rule 11 (b) on a gate heading missing, gates that
  cannot be read and reductions without record 0007, ran again. The last
  four: a row of the open points is any line that opens with a pipe, its
  first cell trimmed and held to the identifier grammar `DECISION`, which
  the `decision` definition of the vector schema writes again and a test
  holds to it. These thirteen ran on the code as it stands, as the rows
  before them did, one test target per row (`--test lint` holding 209,
  210 or 212 tests as they came, `--lib` 51, `--test coverage` 5); an
  unmutated copy passed each, and each copy differed from the original
  in the one file its row names. Its last seven rows came with the
  state read through `$ref` (#48, revealed by #49): a contract is open
  while a schema its schemas reach, transitively, carries
  `x-provisional`, or a reference names no contract schema. They ran
  as the rows before them did, on a copy of the workspace with `docs`,
  one test target per row (`--lib` holding 55 tests, `--test lint`
  213); an unmutated copy passed each, and each copy differed from the
  original in `coverage.rs` alone. The mutation without the cycle guard
  failed its test on the ten-second bound the test puts on the walk,
  never by hanging. The mutation that stops the walk at the schemas of
  the row ran twice: the first edit, a schema followed only from the
  row's, still reached the second hop and left the test green, and the
  row was rewritten to read the references of the row's schema alone.
  Its last five rows came with the first review round of that change: a
  reduction may name a member of a schema its contract reaches, owned
  by each contract that reaches it; the values of `const` and `enum` are
  data, never a mark, while a property named `const` is a schema; and
  the reached schemas are loaded past the first hop. They ran the same
  way (`--lib` holding 57 tests, `--test lint` 216); an unmutated copy
  passed each, and each copy differed from the original in
  `coverage.rs` alone, one replacement matched exactly once. The two
  rows after them read the references of a schema the way the marks are
  read, through one decision in `schema.rs` between a keyword and a
  name: a `$ref` beneath a property named `const` is judged by lint
  rule 2 and followed by the state, and the value of the keyword `const`
  stays data. They ran the same way on `--lib` (59 tests), each copy
  differing in `schema.rs` alone; `--test lint` stays green under the
  first, which no binary miniature reaches. The last row came with the
  second review round: a row's schemas are walked as one closure, in
  sorted order, so a reference two of them reach is reported once, and
  a schema several of them reach is reported through the first that
  reaches it. It ran the same way on `--lib` (60 tests), its copy
  differing in `coverage.rs` alone.
- The eleventh holds the 49 rows of the scalar grammars and the schemas
  of the signed and stored documents (#49): the contract schemas under
  `crates/equipage-contract/schemas/`, the scalar tables under
  `conformance/scalars/` that lint rule 3 judges, the schema fixtures
  that `tests/schemas.rs` judges, the shards it fills, and one line of
  `schema.rs`. Each grammar has one row that widens its definition and
  turns the test of the repository tree red on that grammar's table
  alone; each closed object has one row that sets its
  `additionalProperties: false` to `{}`, the effect of removing it, which
  turns its unknown-member fixture accepted (removing the line is also
  red under lint rule 2, which these rows keep apart); the profile has two
  rows that close an object it leaves open. They ran on the code as it
  stands, each inside `xtask sandbox --root target/sandbox`, the command
  `sandbox:run` runs, on a fresh copy of the whole workspace with `docs`,
  its crates.io packages read from the vendored directory and a target
  directory shared in the scratch, one test target per row, and its "+N
  more" counts within that target: 212 tests of `--test lint`, 5 of
  `--test schemas` and 5 of `--test coverage`. An unmutated copy passed
  each of the three. Each edit was one exact text replacement, matched
  exactly once, or one file added, and the copy was compared with the
  original before the run: one file differed, the one the row names.
  Each named test failed on an assertion of its own, never on a compile
  error, an `expect` or an `unwrap`, and the finding it printed named the
  row of the table or the fixture the mutation aims at. All rows but one
  change data, not code, as in the seventh table; the row of `schema.rs`
  counts a length in bytes, which the label, name and notice rows of 64,
  128 and 2 000 scalar values over that many bytes see (answer R3). The
  input schema of `id.slug` refers to the shared identifier, and the
  miniature of its vectors copies `scalars.schema.json` of the
  repository: the row that narrows the shared pattern turns those
  vectors red through the reference. The first review round added nine
  rows (the host part of a Matrix server bounded in each branch of its
  port, the first two characters of an ES384 key, the fixtures keyed by
  their full path under the root of their kind, the inventory of member
  names) and changed `tests/schemas.rs`, so every row of the table ran
  again on the code as it stands. The row of `access_code` leaves the
  word deny-list green: the inventory alone sees it. After the rebase onto
  the answer R3 (#85), every row ran again on the code as it stands, with
  the counts above.
- The twelfth holds the 67 rows of the oracle of the test keys (#53):
  `crypto.rs` (the manifest and its inventory, the import in a fresh scratch, the raw key
  `asn1parse` locates, the `kid`, the positive and negative controls,
  the triples and their `not-judged` forms, the golden envelope, the
  files under `keys/`), the pinned release in `index.rs`,
  `key-manifest.schema.json`, the committed keys, controls and golden
  envelope, `conformance:crypto` in `Taskfile.yml`, and the guard a
  coverage share may name in `coverage.rs`. They ran on the code as it
  stands, inside `task -x sandbox:run`, each on a fresh copy of the
  whole workspace with `docs`, every file of the copy given a fresh
  modification time so that the target directory the copies share never
  holds the build of another row, its crates.io packages read from the
  vendored directory, one test target per row, and its "+N more" counts
  within that target: 39 tests of `--test crypto` (44 for the rows of the
  fifth round, 46 for the sixth, 47 for the seventh), 55 of the conformance
  crate's `--lib`, 203 of `--test lint` and 7 of `xtask`'s `--test
  gate`. An unmutated copy passed each of the five targets the campaign
  ran (those four and `--test coverage`). Each edit was one exact text
  replacement, matched exactly once, and the copy was compared with the
  original before the run: one file differed, two for the row that swaps
  two private halves. Each named test failed on an assertion of its own
  or of `red`, `green` and `unjudged`, never on a compile error, an
  `expect` or an `unwrap`. The rows of another release of OpenSSL, of an
  outcome that is neither, and of a negative control that verifies run
  the real binary behind a double of `openssl` the test writes in its
  scratch; the double answers `version` or `pkeyutl` and hands every
  other call to the real program. The five data rows change data, not
  code, as in the seventh table. Not mutated, so unguarded as far as this
  table says: the removal of what the run writes in its scratch, the
  count of `openssl` calls, and the summary words beyond what
  `the_repository_keys_pass_and_the_member_says_what_it_judged` pins.
  All 46 ran again after the first review round, which added the
  inventory, the whole walk of a DER signature, the structure of a wrapped
  key and the refusal of a triple declared twice, and rewrote the test of
  the `not-judged` forms: two rows of that round first left their test
  green (bytes after the INTEGERs and a sequence length off its body,
  each seen by both checks), the test then gained a case for each check
  alone, and every row ran again. The second round restricted a judged
  triple to an input the oracle assembles, refused every `held_for` that
  is not `null` (which removed the row of a held signer counted), and
  held the key a wrapped key holds to the form of rule 2.1: its three
  rows came with it, and all 48 ran again. The third round decided the
  DER form of a signature by its walk at any length, checked a triple
  declared twice before any expectation, and carried the findings of the
  walk of `conformance/`: its four rows came with it, and all 52 ran
  again. The fourth round carried the schema-profile findings of the
  schemas the member loads and recorded each verified control among the
  triples judged once: its two rows came with it, and all 54 ran again
  on the code of that round. The fifth round told a completed refusal of
  `asn1parse` or of the import from a failure of the tool (a signal, an
  exit code or an outcome that matches neither), which can never judge:
  its three rows ran on the code as it stands, each behind a double of
  `openssl` that dies by a signal, and the 54 rows before them were not
  run again after it. The sixth round closed the refusals of `asn1parse`
  and of the import on the outcomes measured on OpenSSL 3.5 (`0680007B
  header too long`, `0680009B too long` and `offset out of range`; the
  `unsupported` lines of the store and of the decoder), and made a zero
  exit of `version` or `dgst` with anything on standard error an error:
  its three rows ran on the code as it stands, the two of the closed sets
  against the unit test of the outcomes, and the earlier rows were not
  run again after it. The seventh round required at least one measured
  line in a refused import, listing lines only before `Error in encoding`,
  a `version` of one line, and read a single zero byte as the minimal
  INTEGER 0: its four rows ran on the code as it stands, and the earlier
  rows were not run again after it. The eighth round required a listing
  of listing lines for a parse that succeeds, and the measured
  `EncryptedPrivateKeyInfo` structure in the decoder line of a refused
  import: its two rows ran on the code as it stands. The rebase onto the
  shared grammars of #49 made the member load the contract schemas too,
  as the lint does: the `id.slug` input refers to `scalars.schema.json`.
  Its row is the code before that change, run on the rebased tree: the
  test of the repository's keys went red on two dangling references.
- The thirteenth holds the 54 rows of the templates, the recipes and the
  generator (#54): `recipes.rs` (lint rule 8 but its derivations, the
  recipe shares of rules 4 and 7), `assembled.rs`, the `build.json` and
  container-class checks of `lint.rs`, the recipe entries and held keys
  of `crypto.rs`, and `conformance/gen/generate.py`. They ran on the code
  as it stands, inside `task -x sandbox:run`, on one copy of the whole
  workspace with `docs`, its crates.io packages read from the vendored
  directory: per row, the file restored from the worktree, one exact text
  replacement matched exactly once, the copy compared with the original,
  the named test run alone (`--exact`, so no "+N more" is counted), the
  file restored. The four generator rows each ran on a fresh copy of
  `conformance/`: the mutated generator wrote its output, the output was
  copied over the copy, and `conformance:crypto`, built from the code as
  it stands, judged it; an unmutated generator run the same way verified
  its 28 distinct entries and found nothing. The generator also refuses
  on its own a signature of another length: left with that check, the
  row of a DER signature never reaches the gate, so the row removes the
  check too. Its first run judged the generator rows with a binary the
  last code row had built and the restore had not rebuilt, which judged
  no recipe entry: the driver now builds again before them, and the
  unmutated generator's count of verified entries is read. One row first
  left its test green (an array entry repeated), the test gained that
  case, and the row ran again. The first review round added the
  exclusivity of a held key, the root schema of a build root and of a
  root slot, the shapes of the verify expectations and of the base
  payloads, and the generator's check of `typ` against its payload's
  `schema`: their seven rows ran on the code of that round. The last of
  them is the generator's own: no tool of lot 1 may decide a
  `typ_mismatch` (record 0007, section 2), so with that check removed the
  generator signs the broken plan and the gate accepts it; the row is
  seen red by the generator's refusal. The second round required a
  vector of two signature entries or more to name its sibling, the two
  siblings to assemble recipes in the other order, let a held key serve
  its negative's sibling as well, bound the document and the role of a
  table, and made the generator refuse a payload whose `schema` is no
  string: their six rows ran on the code of that round, the last a
  generator row whose mutant dies on a `TypeError` instead of refusing.
  The third round required the other order at each input of two entries
  or more, the same recipe at each other input, a template of one entry
  at least, and a plan of its shape before anything is signed: their four
  rows ran on the code of that round. The fourth round, by the owner's
  choice, refused a free-shape recipe in a pair of twins or of siblings
  until #56 defines their change, and made the generator refuse a
  `$signer` that is no identifier and a path that leaves its output
  directory: their four rows ran on the code of that round; the mutant of
  the path wrote outside the output directory, inside the sandbox's
  scratch.
  #54 renamed or removed tests the twelfth
  table names: `a_triple_over_an_input_the_oracle_did_not_assemble_is_red_until_54`
  is `a_triple_over_an_input_of_no_recipe_and_no_control_is_red`; the two
  tests of a held signer red until #54 became
  `a_signer_held_for_a_vector_leaves_its_issuer_short_of_the_inventory`
  and `a_signer_held_for_a_vector_is_outside_the_inventory_and_has_keys_of_its_own`;
  the golden envelope's byte, clear twin and signing input are judged by
  lint rule 8 and the recipe entries (`the_pinned_bytes_changed_by_one_byte_are_red`,
  `a_changed_clear_payload_changes_the_pinned_envelope`,
  `an_entry_whose_declared_signing_input_drops_the_separator_fails`).
  Not mutated, so unguarded as far as this table says: the routing of a
  twin to the recipe share, `follows` declared or missing in that share
  beyond the rows below, the free-shape operations but those of
  `assembled.rs`, and the counts of the summary line.

The test the two `gate` rows of the third table name was called
`check_runs_its_six_members_in_order` when they ran; it took its present
name when `check` grew to eight members, with the same assertion.

Eight rows of the earlier tables are not run again: the code they changed
is rewritten, and the row that makes the same change to the new code stands
in the third table.

- `public.rs`: two slashes in running text judged whatever follows them (the reviewed defect); its row now: "two slashes in running text judged whatever follows them".
- `public.rs`: a quotation mark ends the authority before `@` is looked for (the reviewed defect); its row now: "a quotation mark ends the authority before `@` is looked for".
- `agents_tree.rs`: code spans no longer masked; its row now: "code spans kept in what every reading shows as prose".
- `markdown.rs`: a fence opens at any indentation (the reviewed defect); its row now: "a fence, a comment or a list item opens at any indentation".
- `markdown.rs`: headings inside fenced blocks become anchors; its row now: "fence handling dropped (no line opens a fence)".
- `markdown.rs`: fence on the first line of a list item missed; its row now: "what follows a list marker on its line read as text: a fence there is missed".
- `markdown.rs`: fence inside a block quote missed; its row now: "what follows a quote marker that opens a block quote read as text: a fence there is missed".
- `markdown.rs`: a backtick opens a code span in an indented code block (the reviewed defect); its row now: "an indented code block read as inline markup: a backtick opens a code span in it, a tag declares an anchor".

Five rows of the seventh table are not run again: the answers B1 and B2
changed the code or the test they name, and the row that makes the same
change to the new code, where one exists, stands in the ninth table.

- `registries.rs`: the table `pending` no longer compared; its row now: "the table `pending` no longer compared", seen by `a_pending_refusal_the_crate_does_not_hold_is_red`, since the crate holds no pending refusal.
- `registries.rs`: `unset` accepted in a vector that is not provisional; its row now: "`unset` accepted in a vector that is not provisional".
- `registries.rs`: the `document` of a vector no longer judged; its row now: "the `document` of a vector no longer judged".
- `code.rs`: 0001-C01 and 0004-C01 swapped between `usage` and `key-binding-mismatch`; no row now: both refusals are codes, and the rows "the annex entry 0006-C12 dropped from `state_org_invalid`" and "the witness of 0001-C01 rewritten" change what the annex binds them by.
- `annex.rs`: every unnamed row read as the usage refusal; no row now: no row of the annex is unnamed, and one that is turns `every_code_entry_of_the_annex_points_at_the_registry_and_back` red.

Two rows of the seventh table are not run again: the answer R3 changed
the code and the test they name, and the rows that make the change the
new code allows stand in the same table.

- `registries.rs`: a constant counted in characters measured as bytes; its rows now: "a string under a constant in characters measured by its UTF-8 bytes" and "a constant counted in characters refused as no length, as before the answer R3".
- `limits.rs`: a bound counted in characters marked confirmed; its row now: "a bound counted in characters left provisional on R3".

No other row describes code that has changed since the row was run. The board
check and then the sandbox each add a command to `cli.rs` and a task to
`Taskfile.yml`, and edit no line a row of an older table changes; the
rewrite of the guards edits no line a row of the board check or of the
sandbox changes. The sandbox adds its own lines to the lists of
`gh_is_started_at_one_place_of_the_sources`, the inventory of the places
that start a program; the older rows that name that test were not run
again. Most rows change the production code under `src/`; the rows of the
rule `allow-list` that name `public-hosts.txt` change the shipped
allow-list, and the rows of the rules `gate` and `board task` change
`Taskfile.yml` or the CI workflow, which `tests/gate.rs` and
`tests/board.rs` read. No row changes a test.

It is not a coverage claim. A change that is not in the table may leave
every test green. These did and stay unguarded, the first on the sources
before the sandbox and the rewrite of the guards, the others after the
rewrite, before the sandbox:

- `cli.rs`: `board-sync` left out of the usage text.
- `git.rs`: the push remote of the first branch listed, not of the branch itself.
- `git.rs`: an error writing the revisions to git ignored.
- `denylist.rs`: a line joined after a hyphen that follows any character, not only a letter or a digit.
- `cli.rs`: the tree listed by the name `HEAD` instead of the commit resolved once.
- `denylist.rs`: one character removed from the invisible list.
- `denylist.rs`: one character removed from the hyphen-like list.
- `markdown.rs`: one tag removed from the block-level list.
- `markdown.rs`: an ordered list marker of any length.
- `tree.rs`: UTF-16 recognised from half of the units instead of a quarter.
- `tree.rs`: UTF-16 recognised when one parity merely outnumbers the other.

Of the 490 tests of the crate, 468 failed under at least one row, as its
named test or among its "+N more". The campaign says nothing of the other
22, which no row turned red:

- `a_blob_header_must_answer_the_request`
- `a_clean_report_prints_nothing_on_standard_output_and_exits_0`
- `a_clean_tree_and_clean_texts_pass`
- `a_link_in_prose_is_found_with_its_line`
- `a_link_inside_an_html_comment_is_ignored`
- `a_malformed_allow_list_entry_is_an_error_naming_its_line`
- `a_truncated_or_malformed_listing_is_an_error`
- `a_violation_prints_path_line_rule_and_detail`
- `a_violation_stays_on_one_line_when_the_path_holds_a_newline`
- `allow_list_comments_and_blank_lines_are_not_entries`
- `brackets_followed_by_parentheses_are_not_always_a_link`
- `bytes_that_are_not_utf8_are_read_around`
- `each_guard_parses_with_and_without_untracked`
- `help_prints_the_usage_and_exits_0`
- `index_records_keep_paths_with_spaces_tabs_and_newlines`
- `markdown_is_recognised_by_extension_in_any_case`
- `p3_an_address_is_read_out_of_its_surroundings`
- `plain_path_listings_are_split_on_nul_only`
- `publish_check_collects_one_denylist_and_every_text`
- `tree_finds_an_entry_by_its_exact_path_only`
- `tree_records_carry_mode_type_object_and_path`
- `tree_refuses_a_path_listed_twice`

Nor does a row say anything about what no test of this crate exercises: git
itself and its versions, platforms other than Linux, a repository so large
that a guard is slow, and the pages that describe the rules. The rows of
the board check run against a `gh` and a forge that are doubles: they say
what the check does with an answer, not what the forge answers.

The rows of the sandbox ran on one Linux kernel, x86_64, that grants
unprivileged user namespaces; a kernel that denies them, and aarch64 outside
the unit tests of its filter, are not covered. Not mutated, so unguarded as
far as this table says: the options `--die-with-parent` and
`--new-session`; the list of system trees; the place the probe is bound;
the refusal of a lock file that is not a regular file; the error when
`perl` or bubblewrap cannot start, and the trampoline's other failures
(a listing of `/proc/self/fd` it cannot read or close, a descriptor it
cannot close, a filter it cannot open); the code of a command killed by a signal;
the length limit of the report; the relay's retry on an interrupted read,
its panic and missing-pipe branches, and the error when the launcher's own
output cannot be duplicated; the refusal of a tool that is not
executable, or that the user can write, at the launch (the unit tests of
the check alone see it), and the error when `DEVBOX_PROJECT_ROOT` is not
set. The rules of the filter are read by a BPF interpreter in the unit
tests, every family from 0 to 63 on both architectures. Live, the probe
tries by raw `syscall` a unix socket of each type from 0 to 10 and a unix
pair of each but stream and seqpacket, each type bare and with
`SOCK_CLOEXEC`, `SOCK_NONBLOCK` or both, then a socket and a pair of
`AF_PACKET`, `AF_ALG` and `AF_VSOCK`, and accepts only the filter's own
`EAFNOSUPPORT`, then the three keyring calls, answered `EPERM`. A kernel
without a family answers `EAFNOSUPPORT` itself: on a kernel without vsock
the live check of `AF_VSOCK` proves nothing, and the refusal of a weaker
filter rests on `AF_PACKET`, which this kernel answers `EPERM` without the
filter. A Nix store the user owns, as a single-user install makes, is
refused. No live check reaches io_uring, x32 or a call of another
architecture: those rules stand on the unit tests and the filter count
alone. The lock belongs to the open file: in a process
that starts programs from several threads, a forked child holds it until
its `exec`, so the tests give each run its own root.

## How the campaign runs

- On a copy. The workspace files (`Cargo.toml`, `Cargo.lock`, `xtask/`, and
  the two gate files) are copied under cargo's `target/` directory, which
  git ignores and `cargo clean` reclaims. The real sources are only read; a
  digest of them is compared before and after the campaign.
- With a home of its own. Cargo and every test run with `HOME`, `TMPDIR`
  and `CARGO_TARGET_DIR` set to directories created under `target/` for the
  campaign, so a mutant that mishandles a path reaches a scratch home, never
  the real one. The binary-level tests add their own isolation: scratch
  repositories under cargo's temporary directory, an emptied environment, a
  scratch home for git. Nothing is deleted.
- One mutation per copy. A mutation is one exact text replacement, seldom
  two, each of which must match the copy exactly once; the two rows that
  name a file outside `src/` also add that file to the copy. Every mutation
  starts from the real sources, copied afresh or restored. The whole suite
  runs with `cargo test -p xtask --no-fail-fast`.
- A restored file gets a new modification time. Cargo rebuilds what is
  newer than its last build: a file put back with the time of its original
  leaves the mutant of the row before in the binary, and the next row is
  judged on it.
- A row counts when the named test fails and the source line its panic names
  starts an assert macro. A compile error, an `expect` or an `unwrap` that
  panics, or another test failing alone does not make a row.
- "+N more" counts the other tests the same mutation turned red.
- A suite that runs past four minutes, as the long-line test of P1 does
  under a mutation that makes a reader scan again from each character, is
  stopped and run again without that test, which then counts as failed on
  its time bound. No row names that test on this ground: its rows saw it
  fail on its own assertion.
- The rows of the board check and of the rewrite ran as above, before the
  sandbox existed. The rows of the sandbox ran inside `task -x sandbox:run`,
  built from a copy identical to the sources, which the campaign copied
  again, from inside, into a directory it had just created in the scratch:
  every mutant, and the sandbox it nests, saw the sources read-only.
  Nested, the outer filter refuses what the inner one does, so nine tests
  cannot run there: the six `a_filter_that_allows_...` tests stage a filter
  weaker than the outer one; the two `a_datagram_listener_...` tests bind
  their listener outside; and
  `a_key_written_inside_does_not_reach_the_session_keyring` joins a
  keyring outside. The nested rows skip them; the sixteen rows marked
  "outside the sandbox" ran on a copy with a scratch `HOME` and `TMPDIR`
  and a `CARGO_TARGET_DIR` of the campaign, each mutant read first, under
  a session keyring the campaign joined fresh, so that a keyring call of a
  mutant met a decoy: they change the filter and the probe only. The four
  rows of the trampoline and of the open descriptors, also marked "outside
  the sandbox", ran on such a copy without that keyring: they change no
  call the filter answers.
  Unmutated, the copy's tests pass nested, those nine apart, and outside,
  as they pass alone.
- No command of this repository reruns the campaign: the script that drove
  it is not part of the tree. A row is redone by hand, as below.

## Redo a row by hand

After touching the code a row names, from the top level of the repository:

```sh
run=by-hand-$(date +%s%N)
devbox run -- task -x sandbox:run -- mkdir "$run" &&
devbox run -- task -x sandbox:run -- cp -R "$PWD/Cargo.toml" \
  "$PWD/Cargo.lock" "$PWD/Taskfile.yml" "$PWD/xtask" "$PWD/.github" "$run/" &&
devbox run -- task -x sandbox:run -- perl -0pi -e \
  's/members = \[[^]]*\]/members = ["xtask"]/' "$run/Cargo.toml"
# Make the change the row describes under target/sandbox/scratch/$run, then:
devbox run -- task -x sandbox:run -- \
  cargo test --manifest-path "$run/Cargo.toml" -p xtask <name of the test>
```

The sandbox runs each command from its scratch, with `HOME` and `TMPDIR`
inside it, and cargo builds under the copy. The copy's workspace holds
`xtask` alone: the contract crate needs `serde`, which the scratch's empty
cargo home cannot fetch, and no row reads it. The copy is made inside the
sandbox, into a directory its `mkdir` has just created: after a run the
scratch holds what the command left, and a copy or an edit from outside
into a directory a command ran in follows the symbolic links it planted,
to the home or the repository. `mkdir` fails on a name that exists, a
planted link included, and stops the recipe. One directory per row: never
edit a copy a mutant has run in.

`task` passes the words after `--` on with each run of white space
inside an argument collapsed to one space: an edit that relies on
indentation writes it as a count (`/^ {4}runs-on/`, `" " x 4`), or it
changes nothing and the test stays green for that reason alone. A `$`
in an argument is expanded by a shell on the way: `$1` in a replacement
arrives empty, so a capture is kept with a lookbehind instead. Compare
the copy with the original before running the test.

A row of `equipage-conformance` needs `serde_json`, `base64` and
`regex`, which the scratch's empty cargo home cannot fetch. Vendor them
once, outside the sandbox, under cargo's `target/` directory, which the
sandbox reads through the working directory; keep the whole workspace in
the copy, with `crates` and `conformance`; and point cargo at the
vendored directory:

```sh
devbox run -- cargo vendor --locked --versioned-dirs target/vendor
run=by-hand-$(date +%s%N)
devbox run -- task -x sandbox:run -- mkdir "$run" &&
devbox run -- task -x sandbox:run -- cp -R "$PWD/Cargo.toml" \
  "$PWD/Cargo.lock" "$PWD/Taskfile.yml" "$PWD/xtask" "$PWD/.github" \
  "$PWD/crates" "$PWD/conformance" "$run/"
# Make the change the row describes under target/sandbox/scratch/$run, then:
devbox run -- task -x sandbox:run -- cargo test --offline \
  --config "source.crates-io.replace-with='vendored'" \
  --config "source.vendored.directory='$PWD/target/vendor'" \
  --manifest-path "$run/Cargo.toml" -p equipage-conformance <name of the test>
```

The tests of the lint run the real `openssl` of the devbox profile,
which the sandbox reaches through its `PATH`.

See the test fail on its own assertion, not on a compile error. Nothing is
restored afterwards: the copy is thrown away with `target/`, and the real
sources never held the change. A row that no longer goes red is a missing
test: write the test, then run the row again.

## The table

### The sandbox, run before the rewrite of the guards, its filter rows on the sandbox as it stands

| rule | mutation applied | test that went red |
| --- | --- | --- |
| sandbox probe | `sandbox.rs`: the self-check removed, the command started directly | `a_decoy_writable_inside_is_refused_before_the_command` (+19 more) |
| sandbox probe | `sandbox_probe.rs`: the write to the decoy no longer tried | `a_decoy_writable_inside_is_refused_before_the_command` (+1 more) |
| sandbox probe | `sandbox_probe.rs`: a write to the decoy that fails for any reason accepted, not only on a read-only file system | `a_decoy_that_refuses_a_write_otherwise_than_read_only_is_refused` |
| sandbox probe | `sandbox_probe.rs`: the real home no longer checked | `a_writable_real_home_is_refused_before_the_command` |
| sandbox probe | `sandbox_probe.rs`: the write to the scratch no longer tried | `a_scratch_that_refuses_a_write_is_refused` |
| sandbox probe | `sandbox_probe.rs`: the mount table no longer checked | `a_writable_subdirectory_of_the_real_home_is_refused_before_the_command` |
| sandbox probe | `sandbox_probe.rs`: the namespaces no longer compared | `a_namespace_shared_with_the_caller_is_refused` |
| sandbox probe | `sandbox_probe.rs`: the seccomp filter count no longer checked | `a_sandbox_without_the_seccomp_filter_is_refused` |
| sandbox probe | `sandbox_probe.rs`: the open descriptors no longer checked (outside the sandbox) | `a_descriptor_open_before_the_probe_is_refused` (+1 more) |
| sandbox probe | `sandbox_probe.rs`: a descriptor 0, 1 or 2 that is not a pipe accepted | `a_descriptor_that_is_not_a_pipe_is_refused` |
| sandbox probe | `sandbox_probe.rs`: the command started with the report channel as its standard input | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` |
| sandbox probe | `sandbox_probe.rs`: a command that cannot start answers 2, not 127 | `the_code_of_a_started_command_is_passed_through` |
| sandbox probe | `sandbox_probe.rs`: descriptor 3 accepted | `a_descriptor_above_2_or_one_that_is_not_a_pipe_is_refused` |
| sandbox probe | `sandbox_probe.rs`: a namespace shared with the caller accepted | `a_namespace_shared_with_the_caller_or_not_given_is_refused` |
| sandbox probe | `sandbox_probe.rs`: as many filters as the caller accepted, not one more | `the_filter_of_the_sandbox_is_one_more_than_the_caller_has` |
| sandbox probe | `sandbox_probe.rs`: a descriptor 0, 1 or 2 that is not a pipe accepted | `a_descriptor_above_2_or_one_that_is_not_a_pipe_is_refused` |
| sandbox mounts | `sandbox_probe.rs`: a writable mount under the scratch allowed | `only_the_scratch_proc_pts_and_device_nodes_stay_writable` |
| sandbox mounts | `sandbox_probe.rs`: any `devtmpfs` mount on a device name allowed, not only the node itself | `only_the_scratch_proc_pts_and_device_nodes_stay_writable` |
| sandbox mounts | `sandbox_probe.rs`: a `proc` mount allowed on any point that starts with `/proc` | `only_the_scratch_proc_pts_and_device_nodes_stay_writable` |
| sandbox mounts | `sandbox_probe.rs`: `ro` found as a substring of the options, not as one option | `only_the_scratch_proc_pts_and_device_nodes_stay_writable` |
| sandbox mounts | `sandbox_probe.rs`: an empty mount table accepted | `only_the_scratch_proc_pts_and_device_nodes_stay_writable` |
| sandbox mounts | `sandbox_probe.rs`: the escapes of the mount table not decoded | `a_mount_line_is_read_with_its_escapes_and_its_optional_fields` (+1 more) |
| sandbox plan | `sandbox.rs`: the decoy left writable, bound with `--bind` | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+10 more) |
| sandbox plan | `sandbox.rs`: the caller's working directory bound writable | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+7 more) |
| sandbox plan | `sandbox.rs`: the root left writable, `--remount-ro /` dropped | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+16 more) |
| sandbox plan | `sandbox.rs`: `/dev` left writable | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+7 more) |
| sandbox plan | `sandbox.rs`: the seccomp filter not loaded | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+18 more) |
| sandbox plan | `sandbox.rs`: `--unshare-all` replaced by `--unshare-user`, the other namespaces shared | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+18 more) |
| sandbox plan | `sandbox.rs`: no `/tmp` directory, where a nested sandbox mounts its root | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` |
| sandbox plan | `sandbox.rs`: `HOME` set to the real home | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` |
| sandbox plan | `sandbox.rs`: `XDG_CACHE_HOME` set to the real home | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` |
| sandbox plan | `sandbox.rs`: `XDG_DATA_HOME` set to the real home | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` |
| sandbox plan | `sandbox.rs`: `XDG_STATE_HOME` set to the real home | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` |
| sandbox plan | `sandbox.rs`: the environment of the caller passed on | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` |
| sandbox plan | `sandbox.rs`: `TMPDIR` set to the decoy | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` |
| sandbox plan | `sandbox.rs`: the working directory not set to the scratch | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+1 more) |
| sandbox identity | `sandbox.rs`: the probe given the decoy's identity as the scratch's | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+7 more) |
| sandbox identity | `sandbox_probe.rs`: the identity of the scratch no longer compared | `a_foreign_directory_mounted_on_the_scratch_path_is_refused` (+1 more) |
| sandbox identity | `sandbox_probe.rs`: the identity of the decoy no longer compared | `a_directory_mounted_on_the_decoy_path_is_refused` |
| sandbox identity | `sandbox_probe.rs`: any identity accepted but an empty one | `a_directory_of_another_identity_is_refused` |
| sandbox identity | `sandbox_probe.rs`: any identity accepted but an empty one | `the_real_home_mounted_on_the_scratch_path_is_refused` (+2 more) |
| sandbox filter | `sandbox.rs`: `AF_UNIX` added to the socket families the filter allows | `the_filter_refuses_a_unix_socket_io_uring_and_foreign_calls_on_x86_64` (+3 more) |
| sandbox filter | `sandbox.rs`: the io_uring calls allowed | `the_filter_refuses_a_unix_socket_io_uring_and_foreign_calls_on_x86_64` (+1 more) |
| sandbox filter | `sandbox.rs`: x32 calls allowed | `the_filter_refuses_a_unix_socket_io_uring_and_foreign_calls_on_x86_64` |
| sandbox filter | `sandbox.rs`: calls of another architecture allowed | `the_filter_refuses_a_unix_socket_io_uring_and_foreign_calls_on_x86_64` (+1 more) |
| sandbox filter | `sandbox.rs`: the `socket` number of x86_64 used on aarch64 | `the_filter_refuses_a_unix_socket_and_io_uring_on_aarch64` (+3 more) |
| sandbox filter | `sandbox.rs`: the filter count read from the `Seccomp:` line, the mode | `the_filter_count_is_read_from_the_process_status` (+1 more) |
| sandbox filter | `sandbox.rs`: the pair types enumerated, `SOCK_DGRAM` alone refused, which leaves a raw pair to the kernel's datagram socket | `the_filter_refuses_a_unix_datagram_pair_and_allows_a_connected_one` |
| sandbox filter | `sandbox.rs`: the type of a pair compared with its flags, `SOCK_STREAM \| SOCK_CLOEXEC` refused | `the_filter_refuses_a_unix_datagram_pair_and_allows_a_connected_one` |
| sandbox filter | `sandbox.rs`: the `socketpair` number of x86_64 used on aarch64 | `the_filter_refuses_a_unix_datagram_pair_and_allows_a_connected_one` (+2 more) |
| sandbox filter | `sandbox.rs`: the keyring calls allowed | `the_filter_refuses_the_keyring_calls_with_eperm` |
| sandbox filter | `sandbox.rs`: the keyring numbers of x86_64 used on aarch64 | `the_filter_refuses_the_keyring_calls_with_eperm` |
| sandbox filter | `sandbox.rs`: a unix socket refused with `EPERM`, not the filter's own `EAFNOSUPPORT` | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+19 more) |
| sandbox filter | `sandbox.rs`: the pair types enumerated, `SOCK_DGRAM` alone refused, which leaves a raw pair to the kernel's datagram socket (outside the sandbox) | `a_datagram_listener_receives_nothing_from_a_raw_or_any_other_pair` (+22 more) |
| sandbox filter | `sandbox.rs` and `sandbox_probe.rs`: the pair types enumerated, `SOCK_DGRAM` alone refused, which leaves a raw pair to the kernel's datagram socket, and the probe no longer makes the calls of `perl` (outside the sandbox) | `a_datagram_listener_receives_nothing_from_a_raw_or_any_other_pair` (+4 more) |
| sandbox filter | `sandbox.rs`: the keyring calls allowed (outside the sandbox) | `a_key_written_inside_does_not_reach_the_session_keyring` (+22 more) |
| sandbox filter | `sandbox.rs` and `sandbox_probe.rs`: the keyring calls allowed, and the probe no longer tries them (outside the sandbox) | `a_key_written_inside_does_not_reach_the_session_keyring` (+1 more) |
| sandbox filter | `sandbox_probe.rs`: the calls of `perl` no longer made, a raw pair and the keyring calls untried (outside the sandbox) | `a_filter_that_allows_a_unix_raw_pair_is_refused` (+3 more) |
| sandbox filter | `sandbox_probe.rs`: the raw pair no longer due | `every_due_call_is_reported_in_order_and_failed_with_its_errno` |
| sandbox filter | `sandbox_probe.rs`: a reported call that is not due accepted | `every_due_call_is_reported_in_order_and_failed_with_its_errno` |
| sandbox filter | `sandbox_probe.rs`: the keyring calls no longer tried (outside the sandbox) | `a_filter_that_allows_the_keyring_calls_is_refused` |
| sandbox filter | `sandbox_probe.rs`: the filter no longer tried with a unix socket by the standard library (outside the sandbox) | `a_filter_that_allows_a_unix_socket_is_refused` (+1 more) |
| sandbox filter | `sandbox_probe.rs`: the filter no longer tried with a unix datagram pair by the standard library (outside the sandbox) | `a_filter_that_allows_a_unix_datagram_pair_is_refused` |
| sandbox filter | `sandbox_probe.rs`: any failure of a refused call taken for the filter's answer (outside the sandbox) | `a_filter_that_refuses_a_unix_socket_with_another_answer_is_refused` (+1 more) |
| sandbox filter | `sandbox_probe.rs`: any failure of a refused call taken for the filter's answer | `only_the_answer_of_the_filter_counts_as_its_refusal` (+1 more) |
| sandbox filter | `sandbox_probe.rs`: a refused call that succeeds accepted (outside the sandbox) | `a_filter_that_allows_a_unix_socket_is_refused` (+4 more) |
| sandbox filter | `sandbox.rs` and `sandbox_probe.rs`: `socketpair(AF_UNIX, SOCK_DGRAM)` allowed, and the probe no longer tries a pair (outside the sandbox) | `a_datagram_listener_in_a_bound_tree_receives_nothing_from_inside` (+6 more) |
| sandbox filter | `sandbox.rs`: the socket families enumerated, `AF_UNIX` alone refused, which leaves `AF_VSOCK` and every other family open | `the_filter_allows_the_socket_families_of_its_allowlist_alone` |
| sandbox filter | `sandbox.rs`: the socket families enumerated, `AF_UNIX` alone refused (outside the sandbox) | `a_socket_of_a_family_outside_the_allowlist_is_refused_inside` (+22 more) |
| sandbox filter | `sandbox.rs` and `sandbox_probe.rs`: the socket families enumerated, `AF_UNIX` alone refused, and the probe no longer tries a foreign family (outside the sandbox) | `a_socket_of_a_family_outside_the_allowlist_is_refused_inside` (+1 more) |
| sandbox filter | `sandbox_probe.rs`: a socket or a pair of a foreign family no longer tried (outside the sandbox) | `a_filter_that_allows_a_socket_of_another_family_is_refused` |
| sandbox filter | `sandbox_probe.rs`: a socket or a pair of a foreign family no longer due | `every_due_call_is_reported_in_order_and_failed_with_its_errno` |
| sandbox filter | `sandbox.rs`: `AF_VSOCK` added to the families the filter allows | `the_filter_allows_the_socket_families_of_its_allowlist_alone` |
| sandbox filter | `sandbox.rs`: a pair of any family but `AF_UNIX` allowed | `the_filter_allows_the_socket_families_of_its_allowlist_alone` |
| sandbox filter | `sandbox_probe.rs`: the types tried live without `SOCK_CLOEXEC` and `SOCK_NONBLOCK` (outside the sandbox) | `a_filter_that_allows_a_flagged_unix_datagram_pair_is_refused` |
| sandbox filter | `sandbox_probe.rs`: a pair made by `perl`'s own `socketpair`, which adds `SOCK_CLOEXEC` to every type tried (outside the sandbox) | `a_filter_that_allows_a_flagged_unix_datagram_pair_is_refused` |
| sandbox filter | `sandbox_probe.rs`: the types due without `SOCK_CLOEXEC` and `SOCK_NONBLOCK` | `every_due_call_is_reported_in_order_and_failed_with_its_errno` |
| sandbox tools | `sandbox.rs`: bubblewrap started by its name, looked up on the `PATH` | `a_bwrap_or_perl_earlier_on_the_path_is_never_run` |
| sandbox tools | `sandbox_probe.rs`: the probe's `perl` started by its name, looked up on the `PATH` | `a_bwrap_or_perl_earlier_on_the_path_is_never_run` |
| sandbox tools | `sandbox.rs`: a tool outside the Nix store accepted | `a_tool_outside_the_store_is_refused_and_never_run` |
| sandbox tools | `sandbox.rs`: a tool outside the Nix store accepted | `a_program_is_refused_outside_the_store_or_as_no_regular_executable` |
| sandbox tools | `sandbox.rs`: a directory of the store accepted as a tool | `a_program_is_refused_outside_the_store_or_as_no_regular_executable` |
| sandbox tools | `sandbox.rs`: a file of the store that is not executable accepted as a tool | `a_program_is_refused_outside_the_store_or_as_no_regular_executable` |
| sandbox tools | `sandbox.rs`: a file the user owns, without a write bit, taken for one the user cannot write | `a_file_the_user_owns_or_that_has_a_write_bit_is_writable` |
| sandbox relay | `sandbox.rs`: the caller's standard output given to the command, not a relayed pipe | `the_standard_output_of_the_caller_is_never_the_command_s` (+14 more) |
| sandbox relay | `sandbox.rs` and `sandbox_probe.rs`: the caller's standard output given to the command, and a descriptor that is not a pipe accepted | `the_standard_output_of_the_caller_is_never_the_command_s` (+7 more) |
| sandbox relay | `sandbox.rs`: the output relayed by `std::io::copy`, which splices at an offset of its own | `the_relayed_output_moves_the_position_the_caller_shares` |
| sandbox relay | `sandbox.rs`: an output that could not be relayed ignored | `the_standard_output_of_the_caller_is_never_the_command_s` |
| sandbox relay | `sandbox.rs`: half of each chunk relayed | `the_output_of_the_command_is_relayed` (+2 more) |
| sandbox launcher | `sandbox.rs`: the report of the probe not read, the code passed on | `a_decoy_writable_inside_is_refused_before_the_command` (+13 more) |
| sandbox launcher | `sandbox.rs`: the newline left at the end of the report | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+6 more) |
| sandbox launcher | `sandbox.rs`: the root not locked | `a_second_run_on_a_held_root_is_refused` |
| sandbox launcher | `sandbox.rs`: a working directory that holds the real home accepted | `the_command_line_exits_with_the_command_code_or_125_on_a_refusal` |
| sandbox trampoline | `sandbox.rs`: bubblewrap started by the shell that opens the filter, the trampoline bypassed, every inherited descriptor handed on (outside the sandbox) | `an_inherited_descriptor_never_reaches_the_command` |
| sandbox trampoline | `sandbox.rs`: the trampoline closes no descriptor (outside the sandbox) | `an_inherited_descriptor_never_reaches_the_command` |
| sandbox trampoline | `sandbox.rs`: the filter opened close-on-exec, `$^F` left at 2 (outside the sandbox) | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+31 more) |
| sandbox layout | `sandbox.rs`: the decoy left writable, made inside the scratch | `the_command_runs_in_the_scratch_with_its_own_namespaces_and_environment` (+10 more) |
| sandbox layout | `sandbox.rs`: a real home inside the scratch accepted | `prepare_refuses_what_it_did_not_create_and_a_home_inside_the_scratch` |
| sandbox layout | `sandbox.rs`: a symbolic link to a directory accepted as the scratch or the decoy | `prepare_refuses_what_it_did_not_create_and_a_home_inside_the_scratch` |
| sandbox layout | `sandbox.rs`: a relative real home accepted | `prepare_refuses_what_it_did_not_create_and_a_home_inside_the_scratch` |
| sandbox command line | `cli.rs`: no command after `--` accepted | `sandbox_takes_its_root_then_the_command_word_for_word` |
| sandbox command line | `cli.rs`: `sandbox-probe` without a command accepted | `sandbox_probe_takes_eight_words_then_the_command` |
| sandbox command line | `cli.rs`: an unset `HOME` replaced by `/` | `the_command_line_exits_with_the_command_code_or_125_on_a_refusal` (+1 more) |
| sandbox command line | `cli.rs`: a failed sandbox exits 2, as a command may, not 125 | `the_command_line_exits_with_the_command_code_or_125_on_a_refusal` (+2 more) |
| sandbox command line | `cli.rs`: a usage error of `sandbox` exits 2, not 125 | `a_sandbox_error_exits_125_and_another_command_2` |
| sandbox task | `Taskfile.yml`: the sandbox root moved from `target/sandbox` to `target` | `the_task_runs_the_sandbox_under_target_sandbox_outside_the_gate` (+1 more) |
| board writes | `sandbox.rs`: a second place that starts a program, `gh` | `gh_is_started_at_one_place_of_the_sources` |

### The board check, run before the sandbox and the rewrite of the guards

| rule | mutation applied | test that went red |
| --- | --- | --- |
| board core | `board.rs`: a label that starts with `epic` makes an epic | `only_the_label_epic_makes_an_epic` (+1 more) |
| board core | `board.rs`: the label `epic` matched whatever its case | `only_the_label_epic_makes_an_epic` |
| board core | `board.rs`: any value accepted below an epic | `a_value_that_differs_from_the_epic_above_is_divergent` (+15 more) |
| board core | `board.rs`: a divergent item keeps its own value as the fix | `a_value_that_differs_from_the_epic_above_is_divergent` (+8 more) |
| board core | `board.rs`: an empty field below an epic accepted | `an_empty_field_below_an_epic_is_unset` (+14 more) |
| board core | `board.rs`: an empty field with no epic above accepted | `an_empty_field_with_no_epic_above_is_no_epic_open_or_closed` (+5 more) |
| board core | `board.rs`: an empty field accepted on a closed item | `an_empty_field_with_no_epic_above_is_no_epic_open_or_closed` |
| board core | `board.rs`: a closed item with a value and no parent reported ORPHAN | `a_closed_item_keeps_its_value_without_a_parent` (+11 more) |
| board core | `board.rs`: an open item with a value and no parent accepted | `a_value_without_a_parent_on_an_open_item_is_orphan` (+15 more) |
| board core | `board.rs`: an epic without a value of its own not reported | `an_epic_without_a_value_of_its_own_is_unmapped` (+4 more) |
| board core | `board.rs`: the value of an epic not looked up among the options | `an_epic_whose_value_names_no_option_is_unmapped` (+1 more) |
| board core | `board.rs`: an option shared by two epics accepted | `two_epics_sharing_an_option_are_both_unmapped` (+1 more) |
| board core | `board.rs`: a value below an unmapped epic reported ORPHAN | `an_item_below_an_unmapped_epic_is_given_no_value` |
| board core | `board.rs`: the field of the parent read as the authority | `the_epic_is_found_through_two_levels_and_not_in_the_field_of_the_parent` (+1 more) |
| board core | `board.rs`: only the direct parent looked at for an epic | `the_epic_is_found_through_two_levels_and_not_in_the_field_of_the_parent` (+11 more) |
| board core | `board.rs`: the farthest epic wins | `the_nearest_epic_wins_over_an_epic_above_it` (+9 more) |
| board core | `board.rs`: an epic below an epic judged as a ticket | `a_clean_board_has_no_finding` (+35 more) |
| board core | `board.rs`: a parent off the board read as no parent | `parents_that_reach_no_epic_back_no_value` |
| board core | `board.rs`: a chain that ends on a ticket read as no parent | `parents_that_reach_no_epic_back_no_value` |
| board core | `board.rs`: closed items keeping a value not counted | `a_closed_item_keeps_its_value_without_a_parent` (+5 more) |
| board core | `board.rs`: epics not counted | `an_epic_without_a_value_of_its_own_is_unmapped` (+7 more) |
| board core | `board.rs`: cycle detection removed | `a_cycle_of_parents_is_an_error` |
| board core | `board.rs`: an issue that is its own parent not seen at once | `a_cycle_of_parents_is_an_error` |
| board core | `board.rs`: nine ancestors allowed | `eight_ancestors_are_resolved_and_a_ninth_is_an_error` |
| board core | `board.rs`: seven ancestors allowed only | `eight_ancestors_are_resolved_and_a_ninth_is_an_error` |
| board core | `board.rs`: the depth of a chain not bounded | `eight_ancestors_are_resolved_and_a_ninth_is_an_error` |
| board core | `board.rs`: an issue listed twice accepted | `an_issue_or_an_option_listed_twice_is_an_error` |
| board core | `board.rs`: two options of one name accepted | `an_issue_or_an_option_listed_twice_is_an_error` |
| board core | `board.rs`: the findings in the order of the listing | `two_epics_sharing_an_option_are_both_unmapped` (+1 more) |
| board core | `board.rs`: a closed epic judged as a ticket | `a_closed_epic_is_still_the_epic_of_its_items` |
| board core | `board.rs`: an empty field accepted on a closed item below an epic | `a_closed_item_below_an_epic_is_judged_like_an_open_one` |
| board core | `board.rs`: any value accepted on a closed item below an epic | `a_closed_item_below_an_epic_is_judged_like_an_open_one` (+1 more) |
| board report | `board.rs`: a finding printed with its control characters | `an_escaped_name_is_read_back_as_the_forge_holds_it` (+1 more) |
| board report | `board.rs`: a consistent board exits 1 | `a_clean_board_is_read_in_two_calls_and_exits_0_with_its_count` (+11 more) |
| board report | `board.rs`: findings exit 0 | `each_kind_is_printed_and_the_run_exits_1_without_a_write` (+4 more) |
| board report | `board.rs`: findings --apply cannot fix exit 0 | `the_run_after_an_apply_is_the_proof` (+1 more) |
| board report | `board.rs`: a run that wrote its fixes exits 0 | `apply_writes_the_epic_above_on_each_divergent_or_unset_item_in_one_call_each` (+4 more) |
| board report | `board.rs`: the kinds counted in another order | `each_kind_is_printed_and_the_run_exits_1_without_a_write` |
| board report | `board.rs`: the epics left out of the count of items read | `a_clean_board_has_no_finding` (+7 more) |
| board report | `board.rs`: a consistent verdict that cannot be printed still exits 0 | `a_report_that_cannot_be_printed_is_an_error_and_nothing_is_written` |
| board report | `board.rs`: a finding that cannot be printed does not stop the run | `a_report_that_cannot_be_printed_is_an_error_and_nothing_is_written` |
| board report | `board.rs`: an error printed with the control characters it holds | `another_failure_of_gh_is_an_error_that_says_what_gh_said` (+10 more) |
| board report | `board.rs`: an error of the report after a write does not say what was written (the reviewed defect) | `an_error_after_a_write_names_the_writes_confirmed_and_sends_no_other` |
| board report | `board.rs`: the issues written left out of an error that follows them | `an_error_after_a_write_names_the_writes_confirmed_and_sends_no_other` (+2 more) |
| board report | `board.rs`: a last line that cannot be printed after the writes is not an error | `an_error_after_a_write_names_the_writes_confirmed_and_sends_no_other` |
| board apply | `board.rs`: fixes written without --apply | `each_kind_is_printed_and_the_run_exits_1_without_a_write` (+3 more) |
| board apply | `board.rs`: the first option of the field written | `apply_writes_the_epic_above_on_each_divergent_or_unset_item_in_one_call_each` (+3 more) |
| board apply | `board.rs`: the first item of the board written | `apply_writes_the_epic_above_on_each_divergent_or_unset_item_in_one_call_each` (+6 more) |
| board apply | `board.rs`: the variables of the write bound with `-F` | `apply_writes_the_epic_above_on_each_divergent_or_unset_item_in_one_call_each` (+3 more) |
| board apply | `board.rs`: each write sent in two calls instead of one | `apply_writes_the_epic_above_on_each_divergent_or_unset_item_in_one_call_each` (+7 more) |
| board apply | `board.rs`: an orphan given its own value as a fix, so `--apply` writes it | `apply_writes_the_epic_above_on_each_divergent_or_unset_item_in_one_call_each` (+6 more) |
| board apply | `board.rs`: a write `gh` fails does not stop the others | `the_binary_stops_at_the_first_write_gh_fails` (+1 more) |
| board apply | `board.rs`: a write whose answer is not its item does not stop the others | `a_write_that_does_not_answer_with_its_item_stops_the_writes` |
| board apply | `board.rs`: a fix written not counted | `apply_writes_the_epic_above_on_each_divergent_or_unset_item_in_one_call_each` (+3 more) |
| board apply | `board.rs`: the answer of a write not compared with its item | `a_write_that_does_not_answer_with_its_item_stops_the_writes` |
| board apply | `board.rs`: a fix whose item is not on the board skipped | `a_plan_names_the_item_and_the_option_of_each_fix_or_is_an_error` |
| board apply | `board.rs`: a fix whose value names no option skipped | `a_plan_names_the_item_and_the_option_of_each_fix_or_is_an_error` |
| board apply | `board.rs`: only a failure that says "rate limit" stops the writes (the reviewed defect) | `a_gh_that_fails_during_apply_stops_the_writes_whatever_it_says` (+1 more) |
| board apply | `board.rs`: a write whose answer is not its item sent a second time | `a_write_that_does_not_answer_with_its_item_stops_the_writes` |
| board apply | `board.rs`: a `fixed` line that cannot be printed does not stop the writes | `an_error_after_a_write_names_the_writes_confirmed_and_sends_no_other` |
| board apply | `board.rs`: an error of the writes without the count of the writes confirmed | `a_gh_that_fails_during_apply_stops_the_writes_whatever_it_says` (+3 more) |
| board apply | `board.rs`: an answer that holds the item written read as its confirmation | `a_write_that_does_not_answer_with_its_item_stops_the_writes` |
| board apply | `board.rs`: an answer that starts with the item written read as its confirmation | `a_write_that_does_not_answer_with_its_item_stops_the_writes` |
| board apply | `board.rs`: an answer that ends with the item written read as its confirmation | `a_write_that_does_not_answer_with_its_item_stops_the_writes` |
| board writes | `board.rs`: a mutation that redefines a field added to the sources | `the_only_write_the_sources_hold_sets_the_value_of_an_item` |
| board writes | `board.rs`: writes of other shapes added to the sources: `gh project` subcommands, a REST call with `--method`, a write without variables | `the_only_write_the_sources_hold_sets_the_value_of_an_item` |
| board writes | `board.rs`: a named write that redefines a field added to the sources, its API name put together at run time | `the_only_write_the_sources_hold_sets_the_value_of_an_item` |
| board writes | `board.rs`: a second place that starts `gh`, with any arguments | `gh_is_started_at_one_place_of_the_sources` |
| board writes | `cli.rs`: a second place that starts `gh`, the type that starts it under another name | `gh_is_started_at_one_place_of_the_sources` |
| board writes | `board.rs`: a second place that starts a program, the type under another name and the program named at run time | `gh_is_started_at_one_place_of_the_sources` |
| board writes | `board.rs`: a second place that starts `gh`, kept in a file outside `src/` and brought in with `include!` | `gh_is_started_at_one_place_of_the_sources` |
| board writes | `cli.rs`: a second place that starts a program, the type under another name and the program named at run time | `gh_is_started_at_one_place_of_the_sources` |
| board writes | `board.rs`: a second place that starts `gh`, kept in a file outside `src/` and brought in with `#[path]` | `gh_is_started_at_one_place_of_the_sources` |
| board gh | `board.rs`: `--hostname` dropped from every call | `every_call_names_the_host_and_the_board` (+3 more) |
| board gh | `board.rs`: the project number bound as a string | `every_call_names_the_host_and_the_board` (+1 more) |
| board gh | `board.rs`: another project number | `every_call_names_the_host_and_the_board` (+7 more) |
| board gh | `board.rs`: `--paginate` dropped from the listing | `the_two_reads_are_these_calls_and_the_listing_alone_is_paginated` (+4 more) |
| board gh | `board.rs`: `--paginate` added to the first read | `the_two_reads_are_these_calls_and_the_listing_alone_is_paginated` (+4 more) |
| board gh | `board.rs`: pages of thirty items and labels | `the_two_reads_are_these_calls_and_the_listing_alone_is_paginated` |
| board gh | `board.rs`: the cursor not passed to the listing | `the_two_reads_are_these_calls_and_the_listing_alone_is_paginated` |
| board gh | `board.rs`: a rate limit reported as any failure | `a_rate_limit_answer_is_named_as_such_and_never_asked_again` (+2 more) |
| board gh | `board.rs`: a rate limit recognised in small letters only | `a_rate_limit_answer_is_named_as_such_and_never_asked_again` |
| board gh | `board.rs`: only the primary rate limit recognised | `a_rate_limit_answer_is_named_as_such_and_never_asked_again` |
| board gh | `board.rs`: a failed call tried a second time | `a_rate_limit_answer_is_named_as_such_and_never_asked_again` (+4 more) |
| board gh | `board.rs`: the exit code of gh ignored | `another_failure_of_gh_is_an_error_that_says_what_gh_said` (+4 more) |
| board gh | `board.rs`: a gh ended by a signal read as a success | `another_failure_of_gh_is_an_error_that_says_what_gh_said` (+1 more) |
| board gh | `board.rs`: what gh said on standard error dropped | `the_binary_exits_2_on_a_rate_limit_after_one_call` (+1 more) |
| board gh | `board.rs`: the exit code of the real gh read as 0 | `the_binary_exits_2_on_a_rate_limit_after_one_call` (+1 more) |
| board gh | `board.rs`: another organisation | `every_call_names_the_host_and_the_board` (+7 more) |
| board gh | `board.rs`: the real gh started without its arguments | `the_binary_reads_the_board_through_the_gh_on_its_path` (+3 more) |
| board gh | `board.rs`: a gh that cannot start read as an empty answer | `the_binary_exits_2_when_gh_cannot_start_or_an_argument_is_unknown` |
| board gh | `board.rs`: bytes that are not UTF-8 replaced instead of refused | `the_binary_exits_2_when_gh_prints_bytes_that_are_not_utf8` |
| board gh | `board.rs`: the real gh inherits the standard input of the command | `the_gh_the_binary_starts_reads_nothing_from_standard_input` |
| board gh | `board.rs`: the real gh given the arguments of the first read, whatever the request | `the_binary_reads_the_board_through_the_gh_on_its_path` (+3 more) |
| board gh | `board.rs`: a gh ended by a signal run a second time | `another_failure_of_gh_is_an_error_that_says_what_gh_said` (+1 more) |
| board projection | `board.rs`: the number and the state of the issue projected in the other order | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board projection | `board.rs`: the labels of an item not projected | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board projection | `board.rs`: the labels of an item that has no issue iterated | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board projection | `board.rs`: the value of the field `Epic` not projected | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board projection | `board.rs`: the repository of the parent not projected | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board projection | `board.rs`: the count of the API not projected | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board projection | `board.rs`: the options of a field that has none iterated | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board projection | `board.rs`: the identifier of an option projected after its name | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board projection | `board.rs`: the title of a draft not asked for | `the_two_reads_are_these_calls_and_the_listing_alone_is_paginated` |
| board projection | `board.rs`: the title of an item not projected | `the_projections_print_the_lines_the_check_reads` (+1 more) |
| board head | `board.rs`: a board without its field `Epic` accepted | `a_board_without_its_project_or_its_epic_field_is_an_error` |
| board head | `board.rs`: an answer without a project accepted | `a_board_without_its_project_or_its_epic_field_is_an_error` |
| board head | `board.rs`: an option without a name accepted | `a_board_without_its_project_or_its_epic_field_is_an_error` |
| board head | `board.rs`: an option without an identifier accepted | `a_board_without_its_project_or_its_epic_field_is_an_error` |
| board head | `board.rs`: a second project line accepted | `a_board_without_its_project_or_its_epic_field_is_an_error` |
| board head | `board.rs`: a second field line accepted | `a_board_without_its_project_or_its_epic_field_is_an_error` |
| board head | `board.rs`: the lines of the first read not checked | `an_answer_that_stops_inside_a_line_is_cut_and_nothing_is_read_from_it` (+1 more) |
| board head | `board.rs`: an option line accepted before the field line | `the_head_is_read_in_the_order_the_projection_prints_it` |
| board head | `board.rs`: a field line accepted before the project line | `the_head_is_read_in_the_order_the_projection_prints_it` |
| board head | `board.rs`: an option line accepted between the project line and the field line | `the_head_is_read_in_the_order_the_projection_prints_it` |
| board listing | `board.rs`: a listing that stops at a page saying another follows accepted | `a_listing_cut_at_a_page_boundary_is_an_error` |
| board listing | `board.rs`: the items read not compared with the count of the API | `a_listing_cut_at_a_page_boundary_is_an_error` |
| board listing | `board.rs`: a page after the last accepted | `a_listing_cut_at_a_page_boundary_is_an_error` |
| board listing | `board.rs`: a count that changes between two pages accepted | `a_listing_cut_at_a_page_boundary_is_an_error` |
| board listing | `board.rs`: an item before the first page accepted | `a_listing_cut_at_a_page_boundary_is_an_error` |
| board listing | `board.rs`: an output without a page read as an empty board | `a_listing_cut_at_a_page_boundary_is_an_error` |
| board listing | `board.rs`: a board without an item reported consistent | `a_board_without_an_item_is_an_error_not_a_pass` |
| board listing | `board.rs`: an item that is no issue read as one | `an_item_that_is_no_issue_is_an_error_that_names_what_finds_it` (+1 more) |
| board listing | `board.rs`: an issue of another repository accepted | `an_item_the_check_cannot_judge_is_an_error` |
| board listing | `board.rs`: a parent in another repository resolved by its number | `an_item_the_check_cannot_judge_is_an_error` |
| board listing | `board.rs`: the labels read not compared with their count | `an_item_the_check_cannot_judge_is_an_error` (+2 more) |
| board listing | `board.rs`: an item without an identifier accepted | `an_item_the_check_cannot_judge_is_an_error` |
| board listing | `board.rs`: an unknown state read as open | `an_item_the_check_cannot_judge_is_an_error` |
| board listing | `board.rs`: a closed issue read as open | `a_clean_board_is_read_in_two_calls_and_exits_0_with_its_count` (+8 more) |
| board listing | `board.rs`: a `label` line that has no name field skipped instead of refused | `an_item_the_check_cannot_judge_is_an_error` (+1 more) |
| board listing | `board.rs`: an unknown escape read as a backslash | `an_item_the_check_cannot_judge_is_an_error` |
| board listing | `board.rs`: an escaped tab read as the letter t | `an_escaped_name_is_read_back_as_the_forge_holds_it` (+2 more) |
| board listing | `board.rs`: an escaped backslash kept doubled | `an_escaped_name_is_read_back_as_the_forge_holds_it` (+1 more) |
| board listing | `board.rs`: a second page of the same count refused | `a_board_over_several_pages_is_read_whole` (+5 more) |
| board listing | `board.rs`: a page that does not say `true` read as the last | `a_listing_cut_at_a_page_boundary_is_an_error` |
| board listing | `board.rs`: a count that is no number read as zero | `a_listing_cut_at_a_page_boundary_is_an_error` (+1 more) |
| board listing | `board.rs`: a label before the first item dropped | `a_listing_cut_at_a_page_boundary_is_an_error` (+1 more) |
| board listing | `board.rs`: an escaped line feed read as the letter n | `an_escaped_name_is_read_back_as_the_forge_holds_it` (+1 more) |
| board listing | `board.rs`: an escaped carriage return read as the letter r | `an_escaped_name_is_read_back_as_the_forge_holds_it` |
| board listing | `board.rs`: the title of an item that is no issue not named | `an_item_that_is_no_issue_is_an_error_that_names_what_finds_it` (+1 more) |
| board listing | `board.rs`: the number of a pull request not named | `an_item_that_is_no_issue_is_an_error_that_names_what_finds_it` |
| board listing | `board.rs`: the repository of a pull request not named | `an_item_that_is_no_issue_is_an_error_that_names_what_finds_it` |
| board listing | `board.rs`: an item that is no issue named by a title it does not have | `an_item_that_is_no_issue_is_an_error_that_names_what_finds_it` |
| board listing | `board.rs`: a title accepted on the line of an issue | `an_item_the_check_cannot_judge_is_an_error` |
| board listing | `board.rs`: a number with a sign or a leading zero read as a number | `a_number_with_a_sign_or_a_leading_zero_is_no_number` |
| board listing | `board.rs`: the number of an issue read without that check | `a_number_with_a_sign_or_a_leading_zero_is_no_number` |
| board listing | `board.rs`: the number of a parent read without that check | `a_number_with_a_sign_or_a_leading_zero_is_no_number` |
| board listing | `board.rs`: the count of labels read without that check | `a_number_with_a_sign_or_a_leading_zero_is_no_number` |
| board listing | `board.rs`: the count of a page read without that check | `a_number_with_a_sign_or_a_leading_zero_is_no_number` |
| board listing | `board.rs`: a label line read into the item of the page before | `a_label_line_belongs_to_the_item_of_its_own_page` |
| board listing | `board.rs`: the labels of an item not counted when the next item starts | `an_item_the_check_cannot_judge_is_an_error` |
| board listing | `board.rs`: the labels of the last item not counted | `the_last_item_of_the_listing_has_as_many_labels_as_it_says` |
| board listing | `board.rs`: an answer that stops inside a line read as a whole one | `an_answer_that_stops_inside_a_line_is_cut_and_nothing_is_read_from_it` |
| board listing | `board.rs`: the lines of the listing not checked | `an_answer_that_stops_inside_a_line_is_cut_and_nothing_is_read_from_it` (+1 more) |
| board listing | `board.rs`: a carriage return accepted in a line | `a_carriage_return_is_no_part_of_a_line_end` |
| board listing | `board.rs`: a label with an empty name accepted | `a_label_without_a_name_is_an_error` |
| command line | `cli.rs`: any single argument of board-sync read as --apply | `an_unknown_or_incomplete_argument_is_an_error` (+1 more) |
| command line | `cli.rs`: --apply parsed and not passed on | `the_binary_writes_only_with_apply` (+1 more) |
| command line | `cli.rs`: board-sync always applies | `the_binary_writes_only_with_apply` (+1 more) |
| command line | `cli.rs`: board-sync without a flag applies | `board_sync_parses_with_and_without_apply` (+2 more) |
| command line | `cli.rs`: an argument that starts with `--apply` read as `--apply` | `an_unknown_or_incomplete_argument_is_an_error` |
| board task | `Taskfile.yml`: a value of APPLY other than 1 accepted | `the_task_adds_apply_only_for_apply_1_on_its_command_line` |
| board task | `Taskfile.yml`: an exported APPLY accepted | `the_task_adds_apply_only_for_apply_1_on_its_command_line` |
| board task | `Taskfile.yml`: the task always applies | `the_task_adds_apply_only_for_apply_1_on_its_command_line` |
| board task | `Taskfile.yml`: the task never applies | `the_task_adds_apply_only_for_apply_1_on_its_command_line` |
| board task | `Taskfile.yml`: `board:epics:sync` made a member of `check` | `the_task_is_not_a_member_of_the_gate` (+3 more) |

### Run after the rewrite of the guards, before the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| A1 | `agents_tree.rs`: budget comparison off by one (`> limit + 1`) | `a1_agents_md_at_its_budget_passes_and_one_byte_over_is_reported` (+4 more) |
| A1 | `agents_tree.rs`: budget comparison `>` flipped to `>=` | `a1_agents_md_at_its_budget_passes_and_one_byte_over_is_reported` (+4 more) |
| A1 | `agents_tree.rs`: AGENTS.md budget raised by one byte | `a1_agents_md_at_its_budget_passes_and_one_byte_over_is_reported` |
| A1 | `agents_tree.rs`: CLAUDE.md budget raised by one byte | `a1_claude_md_at_its_budget_passes_and_one_byte_over_is_reported` |
| A1 | `agents_tree.rs`: index budget raised by one byte | `a1_an_index_at_its_budget_passes_and_one_byte_over_is_reported` (+1 more) |
| A1 | `agents_tree.rs`: page budget raised by one byte | `a1_a_page_at_its_budget_passes_and_one_byte_over_is_reported` |
| A1 | `agents_tree.rs`: an index gets the page budget | `a1_an_index_at_its_budget_passes_and_one_byte_over_is_reported` (+1 more) |
| A1 | `agents_tree.rs`: any file type under docs/agents accepted as a page | `a1_a_file_that_is_not_markdown_under_docs_agents_is_reported` |
| A1 | `agents_tree.rs`: directory test turned into a prefix test (`docs/agents-archive` governed) | `a1_budgets_do_not_reach_outside_the_tree` |
| A1 | `agents_tree.rs`: budget check skipped | `a1_agents_md_at_its_budget_passes_and_one_byte_over_is_reported` (+5 more) |
| A2 | `markdown.rs`: a closing fence read behind any indentation and any number of quote markers, in both readings (the reviewed defect) | `a2_an_import_line_in_a_raw_html_block_is_reported` (+7 more) |
| A2 | `markdown.rs`: what every reading shows as prose taken from the container reading alone | `a2_an_import_line_one_reading_alone_shows_is_reported` (+1 more) |
| A2 | `markdown.rs`: what every reading shows as prose taken from the marker reading alone | `a2_an_import_line_one_reading_alone_shows_is_reported` (+1 more) |
| A2 | `markdown.rs`: code spans kept in what every reading shows as prose | `a2_an_import_inside_a_code_span_is_reported` |
| A2 | `markdown.rs`: the lines of a raw HTML block kept in what every reading shows as prose (the reviewed defect) | `a2_an_import_line_in_a_raw_html_block_is_reported` (+3 more) |
| A2 | `agents_tree.rs`: the import line looked for in what any reading shows as prose | `a2_an_import_line_one_reading_alone_shows_is_reported` (+5 more) |
| A2 | `markdown.rs`: fence handling dropped (no line opens a fence) | `a2_an_import_inside_a_fenced_code_block_is_reported` (+38 more) |
| A2 | `agents_tree.rs`: masking of code and comments dropped | `a2_an_import_inside_a_fenced_code_block_is_reported` (+8 more) |
| A2 | `agents_tree.rs`: exact line match turned into a substring test | `a2_an_import_that_is_not_the_whole_line_is_reported` |
| A2 | `agents_tree.rs`: import check skipped | `a2_a_claude_md_without_the_import_is_reported` (+10 more) |
| A2 | `markdown.rs`: a line between angle brackets opens a raw HTML block whatever it holds, and a `>` in an attribute value ends its tag (the reviewed defect) | `a2_an_import_line_under_a_line_that_resembles_a_tag_is_accepted` (+5 more) |
| A2 | `markdown.rs`: the lines of a block of raw text kept in what every reading shows as prose | `a2_an_import_line_in_a_block_of_raw_text_is_reported` (+1 more) |
| A2 | `markdown.rs`: a reference definition kept in what every reading shows as prose (the reviewed defect) | `a2_an_import_line_that_a_definition_takes_is_reported` (+2 more) |
| A2 | `markdown.rs`: the lines of a definition left in the text of their paragraph: in its heading, in its code spans (the reviewed defects) | `a2_an_import_line_that_a_definition_takes_is_reported` (+6 more) |
| A2 | `agents_tree.rs`: the message of A2 names code blocks and comments alone (the reviewed defect) | `a2_the_message_names_what_the_import_line_stands_outside_of` |
| A3 | `markdown.rs`: a link the container reading alone calls navigable counts | `a3_a_link_one_reading_alone_shows_does_not_count` (+1 more) |
| A3 | `markdown.rs`: a link the marker reading alone shows keeps its navigability | `a3_a_link_one_reading_alone_shows_does_not_count` (+1 more) |
| A3 | `markdown.rs`: a comment opened at the start of a line and never closed leaves the rest navigable | `a_link_in_indented_code_or_raw_html_is_checked_and_not_navigable` (+4 more) |
| A3 | `markdown.rs`: indentation counted from the margin inside a list item | `a3_a_link_in_an_indented_code_block_does_not_count` (+8 more) |
| A3 | `markdown.rs`: an indented line after a heading read as its continuation | `each_line_is_placed_in_its_containers` (+1 more) |
| A3 | `markdown.rs`: a link in indented code or raw HTML navigable | `a3_a_link_in_an_indented_code_block_does_not_count` (+7 more) |
| A3 | `markdown.rs`: raw HTML blocks not recognised | `a3_a_link_in_a_raw_html_block_does_not_count` (+21 more) |
| A3 | `markdown.rs`: a raw HTML block no longer ends at a blank line | `a3_a_link_in_a_raw_html_block_does_not_count` (+6 more) |
| A3 | `markdown.rs`: an inline tag alone on its line opens a block inside a paragraph | `a_link_in_indented_code_or_raw_html_is_checked_and_not_navigable` (+3 more) |
| A3 | `markdown.rs`: indented code blocks not recognised | `a3_a_link_in_an_indented_code_block_does_not_count` (+7 more) |
| A3 | `markdown.rs`: an indented line always code, even inside a paragraph | `each_line_is_placed_in_its_containers` (+1 more) |
| A3 | `markdown.rs`: a link text judged on white space alone (the reviewed defect) | `a3_a_link_whose_text_shows_nothing_does_not_count` (+1 more) |
| A3 | `markdown.rs`: a reference counts whatever its text shows | `a3_a_link_whose_text_shows_nothing_does_not_count` (+1 more) |
| A3 | `agents_tree.rs`: a deeper index looked for in its parent's index, not in the root index (the reviewer's surviving mutation) | `a3_an_index_two_levels_deep_is_linked_from_the_root_index` (+1 more) |
| A3 | `agents_tree.rs`: index check skipped | `a3_a_page_missing_from_the_index_of_its_directory_is_reported` (+17 more) |
| A3 | `agents_tree.rs`: a link from the root index counts for any page | `a3_a_link_from_another_index_does_not_count` (+54 more) |
| A3 | `agents_tree.rs`: images, empty texts and unused definitions count as links | `a3_a_link_nobody_can_follow_does_not_count` (+5 more) |
| A3 | `agents_tree.rs`: root-relative links count | `a3_a_link_to_a_page_of_the_same_name_elsewhere_does_not_count` |
| A3 | `agents_tree.rs`: sub-directory indexes no longer checked | `a3_a_sub_directory_index_missing_from_the_root_index_is_reported` (+1 more) |
| A3 | `agents_tree.rs`: a page whose directory has no index passes | `a3_a_page_whose_directory_has_no_index_is_reported` |
| A3 | `agents_tree.rs`: a link written as a directory counts | `a3_a_link_nobody_can_follow_does_not_count` |
| A3 | `markdown.rs`: closing tag of a verbatim block matched with regard to case | `a3_a_link_in_a_raw_html_block_does_not_count` |
| A3 | `markdown.rs`: the letters of a character reference read as link text | `a_link_text_shows_something_when_a_letter_or_a_digit_is_left` (+1 more) |
| A3 | `markdown.rs`: a link in indented code or raw HTML navigable (the reviewed defect) | `a3_a_link_in_an_indented_code_block_does_not_count` (+7 more) |
| A3 | `markdown.rs`: a line between angle brackets opens a raw HTML block whatever it holds, and a `>` in an attribute value ends its tag (the reviewed defect) | `a3_a_link_under_a_tag_whose_attribute_holds_an_angle_bracket_does_not_count` (+5 more) |
| A3 | `markdown.rs`: a definition read on any line of a paragraph (the reviewed defect) | `a3_a_definition_written_inside_a_paragraph_does_not_count` (+3 more) |
| A3 | `markdown.rs`: an inline link read when its title or its closing parenthesis is missing (the reviewed defect) | `a3_a_link_that_does_not_close_does_not_count` (+2 more) |
| A4 | `agents_tree.rs`: symlink check skipped | `a4_a_symbolic_link_at_agents_md_is_reported` (+4 more) |
| A4 | `agents_tree.rs`: AGENTS.md no longer governed | `a4_a_symbolic_link_at_agents_md_is_reported` (+1 more) |
| A4 | `agents_tree.rs`: CLAUDE.md no longer governed | `a4_a_symbolic_link_at_claude_md_is_reported` (+1 more) |
| A4 | `agents_tree.rs`: docs/agents no longer governed | `a4_a_symbolic_link_among_the_pages_is_reported` (+6 more) |
| A4 | `git.rs`: loader ignores git mode 120000 | `a_link_recorded_by_git_is_reported_by_a4_even_when_checked_out_as_a_file` |
| A4 | `git.rs`: loader follows links instead of recording them | `an_untracked_link_is_reported_by_a4` (+1 more) |
| A4 | `git.rs`: commit loader ignores git mode 120000 | `an_allow_list_that_is_a_link_is_an_error_in_the_working_tree_and_in_the_commit` |
| A5 | `agents_tree.rs`: required-file check skipped | `a5_a_missing_agents_md_is_reported` (+2 more) |
| A5 | `agents_tree.rs`: AGENTS.md no longer required | `a5_a_missing_agents_md_is_reported` |
| A5 | `agents_tree.rs`: CLAUDE.md no longer required | `a5_a_missing_claude_md_is_reported` |
| A5 | `agents_tree.rs`: root index no longer required | `a5_a_missing_root_index_is_reported` |
| A6 | `markdown.rs`: what any reading shows as prose taken from the container reading alone | `a6_an_import_one_reading_alone_shows_is_reported` (+1 more) |
| A6 | `markdown.rs`: what any reading shows as prose taken from the marker reading alone | `a6_an_import_one_reading_alone_shows_is_reported` (+4 more) |
| A6 | `markdown.rs`: a fence left open runs to the end of the file, whatever its container | `a6_an_import_after_a_fence_left_open_in_a_list_item_is_reported` (+22 more) |
| A6 | `markdown.rs`: a block quote goes on without its marker: a fence left open never ends with its block quote | `a6_an_import_after_a_fence_left_open_in_a_block_quote_is_reported` (+9 more) |
| A6 | `markdown.rs`: a list item goes on whatever the indentation: a fence left open never ends with its list item | `a6_an_import_after_a_fence_left_open_in_a_list_item_is_reported` (+23 more) |
| A6 | `markdown.rs`: a comment left open in a list item or a block quote runs to the next `-->` of the source (the reviewed defect) | `a6_an_import_after_a_container_ends_a_comment_or_a_quote_is_reported` (+1 more) |
| A6 | `markdown.rs`: an ordered marker other than 1 opens a list item right under a line of a paragraph (the reviewed defect) | `a6_an_import_under_a_marker_that_opens_no_list_item_is_reported` (+4 more) |
| A6 | `markdown.rs`: a fence, a comment or a list item opens two columns in at most | `a6_an_import_after_a_closed_fence_under_a_marker_that_opens_no_item_is_reported` (+1 more) |
| A6 | `agents_tree.rs`: an import looked for in what every reading shows as prose | `a6_an_import_one_reading_alone_shows_is_reported` (+4 more) |
| A6 | `markdown.rs`: a raw HTML block takes the lines that have left its containers (the reviewed defect) | `a_raw_html_block_ends_with_its_container` (+3 more) |
| A6 | `agents_tree.rs`: imports searched in code and comments too | `a6_an_at_sign_that_imports_nothing_is_accepted` (+7 more) |
| A6 | `agents_tree.rs`: A6 not checked (the reviewed defect) | `a6_an_import_besides_the_one_line_of_claude_md_is_reported_at_its_line` (+12 more) |
| A6 | `agents_tree.rs`: AGENTS.md not checked for imports | `a6_any_import_in_agents_md_is_reported` (+10 more) |
| A6 | `agents_tree.rs`: every `@AGENTS.md` line accepted, in both files | `a6_an_import_besides_the_one_line_of_claude_md_is_reported_at_its_line` (+1 more) |
| A6 | `agents_tree.rs`: an e-mail address read as an import | `a6_an_at_sign_that_imports_nothing_is_accepted` |
| A6 | `markdown.rs`: a line between angle brackets opens a raw HTML block whatever it holds, and a `>` in an attribute value ends its tag (the reviewed defect) | `a6_an_import_after_a_fence_under_a_line_that_resembles_a_tag_is_reported` (+5 more) |
| A6 | `markdown.rs`: the comments written inside a raw HTML block not blanked (the reviewed defect) | `a6_an_import_in_a_comment_inside_a_raw_html_block_is_accepted` (+4 more) |
| A6 | `markdown.rs`: what `script`, `style` or `textarea` opens read as HTML: its comments blanked, its tags read | `a6_an_import_in_a_comment_inside_a_raw_html_block_is_accepted` (+3 more) |
| A6 | `markdown.rs`: the lines of a definition left in the text of their paragraph: in its heading, in its code spans (the reviewed defects) | `a6_an_import_after_a_definition_whose_title_holds_a_backtick_is_reported` (+6 more) |
| L1 | `markdown.rs`: the links of the container reading alone | `l1_a_broken_link_one_reading_alone_shows_is_reported` (+2 more) |
| L1 | `markdown.rs`: the links of the marker reading alone | `l1_a_broken_link_one_reading_alone_shows_is_reported` (+13 more) |
| L1 | `markdown.rs`: fenced blocks no longer masked for link extraction | `a_link_inside_a_backtick_fence_is_ignored` (+31 more) |
| L1 | `markdown.rs`: the line that leaves the container of a fence read as its last line of code | `l1_a_broken_link_after_a_fence_left_open_in_a_list_item_is_reported` (+15 more) |
| L1 | `markdown.rs`: a comment that never closes hides the rest of the page | `a_comment_that_never_closes_hides_nothing` (+2 more) |
| L1 | `markdown.rs`: HTML comment handling dropped | `l1_a_broken_link_inside_code_or_a_comment_is_ignored` (+3 more) |
| L1 | `markdown.rs`: code spans no longer masked | `l1_a_broken_link_inside_code_or_a_comment_is_ignored` (+9 more) |
| L1 | `markdown.rs`: a fence, a comment or a list item opens at any indentation | `a_fence_opens_only_at_an_indentation_of_three_or_less_in_its_container` (+7 more) |
| L1 | `markdown.rs`: a definition searched at the start of the line, not of its content | `a_definition_in_a_list_item_or_a_block_quote_is_read` (+2 more) |
| L1 | `markdown.rs`: reference definitions no longer checked | `l1_a_broken_reference_definition_is_reported_at_its_line` (+12 more) |
| L1 | `markdown.rs`: a destination on the next line not read (the reviewed defect) | `a_definition_whose_destination_is_on_the_next_line_is_read` (+3 more) |
| L1 | `markdown.rs`: a definition read at any indentation | `a_definition_in_a_list_item_or_a_block_quote_is_read` |
| L1 | `markdown.rs`: an inline destination after a line break not read | `an_inline_destination_may_start_after_one_line_break` (+1 more) |
| L1 | `markdown.rs`: `%2F` decoded to a separator (the reviewed defect) | `an_escaped_slash_separates_nothing` (+1 more) |
| L1 | `links.rs`: the content of a symbolic link read for links (the reviewer's surviving mutation) | `l1_a_symbolic_link_named_like_markdown_is_not_read_for_links` |
| L1 | `links.rs`: missing target accepted | `l1_a_link_to_a_file_that_is_not_listed_is_reported` (+23 more) |
| L1 | `tree.rs`: directory test turned into a prefix test | `l1_a_link_to_a_directory_without_a_listed_file_is_reported` (+2 more) |
| L1 | `links.rs`: trailing slash accepted on a file | `l1_a_trailing_slash_is_satisfied_by_a_directory_only` |
| L1 | `links.rs`: link leaving the repository accepted | `l1_a_link_leaving_the_repository_is_reported` |
| L1 | `links.rs`: empty target accepted | `l1_an_empty_target_is_reported` |
| L1 | `markdown.rs`: links resolved from the top level instead of the file's directory | `l1_a_target_is_resolved_from_the_directory_of_its_file` (+73 more) |
| L1 | `markdown.rs`: external links read as paths | `l1_an_external_link_and_a_mailto_are_not_checked` (+2 more) |
| L1 | `markdown.rs`: percent-decoding dropped | `l1_a_path_with_a_space_is_reached_by_escape_or_angle_brackets` (+3 more) |
| L1 | `links.rs`: every file read as markdown | `l1_only_markdown_files_are_read_for_links` |
| L1 | `links.rs`: link check skipped | `l1_a_link_to_a_file_that_is_not_listed_is_reported` (+39 more) |
| L1 | `markdown.rs`: a leading slash read from the directory of the file | `l1_a_leading_slash_is_read_from_the_top_level` (+1 more) |
| L1 | `markdown.rs`: query string kept in the path | `resolve_decodes_percent_escapes_and_drops_the_query` |
| L1 | `markdown.rs`: an unclosed comment hides the rest of the page (the reviewed defect) | `a_comment_that_never_closes_hides_nothing` |
| L1 | `markdown.rs`: a line between angle brackets opens a raw HTML block whatever it holds, and a `>` in an attribute value ends its tag (the reviewed defect) | `l1_a_broken_link_after_a_fence_under_a_line_that_resembles_a_tag_is_reported` (+5 more) |
| L1 | `markdown.rs`: the comments written inside a raw HTML block not blanked (the reviewed defect) | `l1_a_broken_link_in_a_comment_inside_a_raw_html_block_is_ignored` (+4 more) |
| L1 | `markdown.rs`: a definition read on any line of a paragraph (the reviewed defect) | `l1_a_definition_written_inside_a_paragraph_is_text` (+3 more) |
| L1 | `markdown.rs`: an inline link read when its title or its closing parenthesis is missing (the reviewed defect) | `l1_a_link_that_does_not_close_is_no_link` (+2 more) |
| L1 | `markdown.rs`: an inline link closed after the end of its paragraph or of its heading | `l1_a_link_that_does_not_close_is_no_link` (+2 more) |
| L1 | `markdown.rs`: a destination read with a parenthesis left open | `l1_a_link_that_does_not_close_is_no_link` (+1 more) |
| L2 | `markdown.rs`: the anchors of the container reading alone | `l2_a_heading_one_reading_alone_shows_is_not_a_target` (+1 more) |
| L2 | `markdown.rs`: the anchors of the marker reading alone | `l2_a_heading_one_reading_alone_shows_is_not_a_target` (+1 more) |
| L2 | `markdown.rs`: a hyphen alone under a line of a paragraph underlines no heading (the reviewed defect) | `a_marker_that_does_not_interrupt_a_paragraph_opens_no_list_item` (+3 more) |
| L2 | `markdown.rs`: an underline that has left the containers of the paragraph makes it a heading | `a_heading_in_a_list_item_or_a_block_quote_is_an_anchor` (+1 more) |
| L2 | `markdown.rs`: the text of a heading read from the start of its line, not of its content (the reviewed defect) | `l2_a_heading_written_in_a_list_item_is_a_target` (+1 more) |
| L2 | `links.rs`: a fragment checked against the content of a symbolic link (the reviewer's surviving mutation) | `l2_a_fragment_on_a_symbolic_link_is_not_checked` |
| L2 | `links.rs`: fragment check skipped | `l2_a_fragment_matching_no_heading_of_the_target_is_reported` (+13 more) |
| L2 | `links.rs`: exact anchor match turned into a substring test | `l2_a_fragment_is_matched_whole_and_in_lower_case` |
| L2 | `links.rs`: fragment matched against the linking page | `l2_a_fragment_is_matched_against_the_target_not_the_linking_page` (+6 more) |
| L2 | `markdown.rs`: duplicate headings no longer suffixed | `l2_duplicate_headings_are_reached_by_their_suffix` (+2 more) |
| L2 | `markdown.rs`: anchors no longer lower-cased | `l2_a_fragment_is_matched_whole_and_in_lower_case` (+32 more) |
| L2 | `markdown.rs`: punctuation kept in anchors | `l2_a_heading_with_inline_code_and_punctuation_is_reached_by_its_text` (+5 more) |
| L2 | `markdown.rs`: heading markup no longer removed | `a_heading_with_inline_code_or_punctuation_keeps_only_its_text` (+3 more) |
| L2 | `links.rs`: fragment checked on any file type | `l2_a_fragment_on_a_file_that_is_not_markdown_is_not_checked` |
| L2 | `links.rs`: bare fragments no longer checked | `l2_a_bare_fragment_matching_no_heading_of_the_page_is_reported` (+10 more) |
| L2 | `markdown.rs`: spaces dropped instead of hyphenated | `slug_follows_the_published_rule` (+13 more) |
| L2 | `markdown.rs`: fragment no longer percent-decoded | `resolve_decodes_percent_escapes_and_drops_the_query` |
| L2 | `markdown.rs`: explicit HTML anchors no longer offered | `an_explicit_html_anchor_is_offered` (+5 more) |
| L2 | `markdown.rs`: an indented code block read as inline markup: a backtick opens a code span in it, a tag declares an anchor (the reviewed defects) | `l2_an_anchor_is_declared_by_a_tag_a_browser_reads` (+2 more) |
| L2 | `markdown.rs`: a line between angle brackets opens a raw HTML block whatever it holds, and a `>` in an attribute value ends its tag (the reviewed defect) | `l2_a_heading_under_a_line_that_resembles_a_tag_is_a_target` (+5 more) |
| L2 | `markdown.rs`: explicit anchors read between any `<` and the next `>` of a line, whatever the line (the reviewed defect) | `l2_an_anchor_is_declared_by_a_tag_a_browser_reads` (+2 more) |
| L2 | `markdown.rs`: an escaped `<` opens a tag that declares an anchor | `l2_an_anchor_is_declared_by_a_tag_a_browser_reads` (+1 more) |
| L2 | `markdown.rs`: in a heading and in a link text, what stands between `<` and `>` after a name is dropped as a tag (the reviewed defect) | `l2_a_heading_keeps_the_text_that_only_resembles_a_tag` (+1 more) |
| L2 | `markdown.rs`: the comments written inside a raw HTML block not blanked (the reviewed defect) | `l2_an_anchor_declared_in_a_comment_inside_a_raw_html_block_is_no_target` (+4 more) |
| L2 | `markdown.rs`: what `script`, `style` or `textarea` opens read as HTML: its comments blanked, its tags read | `l2_an_anchor_is_declared_by_a_tag_a_browser_reads` (+3 more) |
| L2 | `markdown.rs`: the lines of a definition left in the text of their paragraph: in its heading, in its code spans (the reviewed defects) | `l2_a_heading_under_reference_definitions_is_a_target` (+6 more) |
| P1 | `public.rs`: what the opening quotation marks hold not read on its own: a quoted host is judged only when the whole word is a dotted name (the reviewed defect) | `p1_a_quoted_host_is_judged_whatever_follows_its_closing_mark` (+4 more) |
| P1 | `public.rs`: where the quoted host and the word around it differ, the word is the host (the reviewed defect) | `p1_a_quoted_host_and_the_word_around_it_are_both_read` (+1 more) |
| P1 | `public.rs`: where the quoted host and the word around it differ, the quoted host is the host | `p1_a_quoted_host_and_the_word_around_it_are_both_read` (+1 more) |
| P1 | `public.rs`: the word a shell makes of a quoted authority not read: a host partly quoted is not judged | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+2 more) |
| P1 | `public.rs`: quotation marks that open an authority end it, whatever follows them | `p1_a_host_quoted_right_after_its_scheme_is_judged` (+9 more) |
| P1 | `public.rs`: an authority that names no host read past its opening quotation marks | `p1_quotation_marks_after_a_scheme_name_no_host_unless_a_host_follows` (+4 more) |
| P1 | `public.rs`: between quotation marks, user information read as the host | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+2 more) |
| P1 | `public.rs`: quotation marks read only at the start of an authority, not after its user information (the reviewed defect) | `p1_marks_that_open_the_host_after_user_information_are_read` |
| P1 | `public.rs`: a quotation mark anywhere in an authority read as opening a host | `p1_an_at_sign_after_a_quotation_mark_makes_the_host_ambiguous` |
| P1 | `public.rs`: a brace closed before it is opened accepted in a label (the reviewed defect) | `p1_a_brace_closed_before_it_is_opened_starts_no_host` |
| P1 | `public.rs`: the backslash of an escaped quotation mark ends the authority (the reviewed defect) | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` |
| P1 | `public.rs`: backslash no longer ends the host | `p1_a_slash_or_a_backslash_ends_the_host_before_an_at_sign` (+2 more) |
| P1 | `public.rs`: a quotation mark escaped by more than one backslash is no mark | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+1 more) |
| P1 | `public.rs`: only the double quotation mark is read when escaped | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` |
| P1 | `public.rs`: an escaped quotation mark is no mark | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+1 more) |
| P1 | `public.rs`: a hyphen refused in a label of the word a shell makes | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+5 more) |
| P1 | `public.rs`: an underscore refused in a label of the word a shell makes | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+1 more) |
| P1 | `public.rs`: a letter outside ASCII refused in a label of the word a shell makes | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+1 more) |
| P1 | `public.rs`: `$` refused in a label of the word a shell makes | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+2 more) |
| P1 | `public.rs`: `{` refused in a label of the word a shell makes | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+2 more) |
| P1 | `public.rs`: `}` refused in a label of the word a shell makes | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` (+2 more) |
| P1 | `public.rs`: a quoted host that starts with a format is no host (the reviewed defect) | `p1_a_quoted_host_is_compared_as_written` |
| P1 | `public.rs`: a quoted host that starts with a pattern is no host (the reviewed defect) | `p1_a_quoted_host_is_compared_as_written` |
| P1 | `public.rs`: a quoted host that starts with an underscore is no host | `p1_a_quoted_host_is_compared_as_written` |
| P1 | `public.rs`: a quoted host that starts with a variable is no host (the reviewed defect) | `p1_a_quoted_host_is_compared_as_written` |
| P1 | `public.rs`: a quoted host that starts with a placeholder is no host (the reviewed defect) | `p1_a_quoted_host_is_compared_as_written` |
| P1 | `public.rs`: what the opening quotation marks hold is a host whatever it starts with | `p1_quotation_marks_after_a_scheme_name_no_host_unless_a_host_follows` (+3 more) |
| P1 | `public.rs`: what the opening quotation marks hold is a host without a dot | `p1_quotation_marks_after_a_scheme_name_no_host_unless_a_host_follows` (+3 more) |
| P1 | `public.rs`: the colon of a variable read as the colon of a port (the reviewed defect) | `p1_a_quoted_host_is_compared_as_written` |
| P1 | `public.rs`: between quotation marks, anything between brackets read as an address literal | `p1_quotation_marks_after_a_scheme_name_no_host_unless_a_host_follows` |
| P1 | `public.rs`: in the word a shell makes, anything between brackets read as an IPv6 literal | `p1_quotation_marks_after_a_scheme_name_no_host_unless_a_host_follows` |
| P1 | `public.rs`: `"` removed from the quotation marks | `p1_a_host_quoted_right_after_its_scheme_is_judged` (+15 more) |
| P1 | `public.rs`: `'` removed from the quotation marks | `p1_a_host_quoted_right_after_its_scheme_is_judged` (+9 more) |
| P1 | `public.rs`: the backtick removed from the quotation marks | `p1_a_host_quoted_right_after_its_scheme_is_judged` (+4 more) |
| P1 | `public.rs`: in running text, two slashes judged through quotation marks (the reviewed defect) | `p1_a_quoted_word_after_two_slashes_in_running_text_names_no_host` (+1 more) |
| P1 | `public.rs`: two slashes after a colon that ends no scheme not judged (the reviewed defect) | `p1_two_slashes_after_what_is_no_scheme_are_judged_before_an_address` |
| P1 | `public.rs`: two slashes after a comma not judged (the reviewed defect) | `p1_two_slashes_after_what_is_no_scheme_are_judged_before_an_address` |
| P1 | `public.rs`: two slashes after a backtick not judged (the reviewed defect) | `p1_two_slashes_after_what_is_no_scheme_are_judged_before_an_address` |
| P1 | `public.rs`: two slashes after `<` not judged when no `>` closes it | `p1_two_slashes_after_an_angle_bracket_nothing_closes_are_judged_before_an_address` |
| P1 | `public.rs`: `<` opens the scheme-relative form whatever follows (the reviewed defect) | `p1_two_slashes_after_an_angle_bracket_nothing_closes_are_judged_before_an_address` (+1 more) |
| P1 | `public.rs`: after `<`, `//` judged only before an address | `p1_a_scheme_relative_destination_in_angle_brackets_is_judged` (+2 more) |
| P1 | `public.rs`: the two slashes of a URL judged a second time without their scheme | `p1_two_slashes_after_what_is_no_scheme_are_judged_before_an_address` (+10 more) |
| P1 | `public.rs`: two slashes in running text judged whatever follows them | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` (+5 more) |
| P1 | `public.rs`: two slashes in running text never judged | `p1_a_scheme_relative_url_is_judged_after_an_opening` (+3 more) |
| P1 | `public.rs`: after an opening, `//` judged only before an address | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` (+2 more) |
| P1 | `public.rs`: scheme-relative `//host` never judged | `p1_a_scheme_relative_url_is_judged_after_an_opening` (+6 more) |
| P1 | `public.rs`: `//` judged wherever it stands | `p1_a_scheme_relative_url_is_judged_after_an_opening` (+27 more) |
| P1 | `public.rs`: an authority that lists several hosts judged as one string (the reviewed defect) | `p1_every_host_of_an_authority_is_judged` |
| P1 | `public.rs`: a wildcard covers any text before its suffix (the reviewed defect) | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` (+2 more) |
| P1 | `public.rs`: a wildcard does not cover a pattern written with `*` | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` |
| P1 | `public.rs`: a wildcard allows a host made of its suffix alone | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` |
| P1 | `public.rs`: only the first URL of a line judged | `p1_every_url_of_a_line_is_judged` (+1 more) |
| P1 | `public.rs`: an empty authority reported as a host | `p1_only_an_empty_authority_names_no_host` (+12 more) |
| P1 | `public.rs`: a quotation mark ends the authority before `@` is looked for | `p1_an_at_sign_after_a_quotation_mark_makes_the_host_ambiguous` |
| P1 | `public.rs`: an ambiguous host read as its first reading | `p1_an_at_sign_after_a_quotation_mark_makes_the_host_ambiguous` |
| P1 | `public.rs`: user information taken for the host | `p1_a_url_with_user_information_is_judged_on_its_real_host` (+3 more) |
| P1 | `public.rs`: slash no longer ends the host | `p1_the_host_is_read_before_the_port_the_path_the_query_and_the_fragment` (+45 more) |
| P1 | `public.rs`: a host split by its quotation marks reported as a host that its closing punctuation changes | `p1_a_quoted_host_and_the_word_around_it_are_both_read` |
| P1 | `public.rs`: the backslashes of an escaped quotation mark kept in the host it ends | `p1_quotation_marks_after_a_scheme_name_no_host_unless_a_host_follows` (+1 more) |
| P1 | `public.rs`: in running text, a version number read as a host | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, an IPv4 literal not read | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, a single label read as a host | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` (+6 more) |
| P1 | `public.rs`: in running text, an empty label accepted in a name | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` (+3 more) |
| P1 | `public.rs`: in running text, an underscore or a hyphen refused in a label | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, any text after the colon read as a port | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, a colon without a port accepted | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, an IPv6 literal not read | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, anything between brackets read as an IPv6 literal | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, the punctuation after a host kept in it | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, the punctuation after a port kept in it | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, a closing bracket or quotation mark kept in the host | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: trailing punctuation kept in the host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` (+4 more) |
| P1 | `public.rs`: port kept in the host | `p1_the_host_is_read_before_the_port_the_path_the_query_and_the_fragment` (+11 more) |
| P1 | `public.rs`: IPv6 literal handling dropped | `p1_an_ip_literal_is_refused_unless_listed` (+6 more) |
| P1 | `public.rs`: a backslash after the scheme not read as a slash | `p1_two_slashes_or_backslashes_in_any_mix_start_an_authority` (+1 more) |
| P1 | `public.rs`: an escaped slash counted as two separators | `p1_two_slashes_or_backslashes_in_any_mix_start_an_authority` (+1 more) |
| P1 | `public.rs`: a web scheme needs two slashes | `p1_a_web_scheme_is_read_after_any_number_of_slashes` |
| P1 | `public.rs`: every scheme read after any number of slashes | `p1_a_web_scheme_is_read_after_any_number_of_slashes` (+2 more) |
| P1 | `public.rs`: `.` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` (+5 more) |
| P1 | `public.rs`: `,` removed from the punctuation that follows a host | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: `;` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `!` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `*` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `_` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `]` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` (+1 more) |
| P1 | `public.rs`: `}` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` (+1 more) |
| P1 | `public.rs`: `\|` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: only eight network schemes judged (the reviewed defect) | `p1_every_scheme_is_judged` (+7 more) |
| P1 | `public.rs`: a drive letter read as a scheme | `p1_a_drive_letter_is_not_a_scheme` (+2 more) |
| P1 | `public.rs`: scheme compared with regard to case | `p1_a_web_scheme_is_read_after_any_number_of_slashes` |
| P1 | `public.rs`: reported host keeps its case | `hosts_and_addresses_are_reported_in_lower_case` (+7 more) |
| P1 | `public.rs`: host check skipped | `p1_a_url_whose_host_is_not_listed_is_reported_with_its_line` (+35 more) |
| P1 | `public.rs`: host read after the first `@` instead of the last | `p1_a_url_with_user_information_is_judged_on_its_real_host` |
| P1 | `public.rs`: documentation address ranges not allowed by the rule | `p1_an_address_of_a_documentation_range_is_allowed_by_the_rule_itself` (+2 more) |
| P1 | `public.rs`: first documentation range widened to a /16 | `p1_an_address_of_a_documentation_range_is_allowed_by_the_rule_itself` |
| P1 | `public.rs`: IPv6 documentation range widened to a /16 | `p1_an_address_of_a_documentation_range_is_allowed_by_the_rule_itself` |
| P1 | `public.rs`: exact host match turned into a suffix test | `p1_a_host_that_only_ends_with_an_allowed_host_is_refused` (+3 more) |
| P1 | `public.rs`: exact host match turned into a prefix test | `p1_a_host_that_only_starts_with_an_allowed_host_is_refused` (+2 more) |
| P1 | `public.rs`: `*.suffix` allows the suffix itself and any host ending with it | `p1_a_wildcard_allows_sub_domains_and_not_the_suffix_itself` (+3 more) |
| P1 | `public.rs`: host no longer lower-cased before comparison | `the_allow_list_itself_compares_without_regard_to_case` |
| P1 | `public.rs`: allow-list entries no longer lower-cased | `the_allow_list_itself_compares_without_regard_to_case` (+1 more) |
| P1 | `public.rs`: exemption widened to any file of that name | `p1_p3_the_allow_list_file_is_exempt_from_hosts_and_mail_only` |
| P1 | `public.rs`: whether a run of backslashes escapes a quotation mark scanned again from each of its backslashes, where the ends of the authorities are found | `p1_a_long_line_is_read_in_one_pass` |
| P1 | `public.rs`: a quoted host before an `@` judged alone, whatever host follows the `@` (the reviewed defect) | `p1_a_quoted_host_before_an_at_sign_is_judged_with_the_host_after_it` (+1 more) |
| P1 | `public.rs`: the host after the `@` looked for before the closing bracket that stands before the `@` | `p1_a_quoted_host_before_an_at_sign_is_judged_with_the_host_after_it` |
| P1 | `public.rs`: an `@` after any quoted run names a host, the prefix of source code included | `p1_a_quoted_host_before_an_at_sign_is_judged_with_the_host_after_it` |
| P1 | `public.rs`: the word a shell makes read past the bracket that closes it (the reviewer's surviving mutation) | `p1_a_host_partly_quoted_is_judged_as_its_unquoted_form` |
| P1 | `public.rs`: the backslashes that escape a quotation mark read again from each of them (the reviewed quadratic scan) | `p1_a_long_line_is_read_in_one_pass` (+3 more) |
| P1 | `public.rs`: the `>` that closes a `<//` searched again from each `<//` (the reviewed quadratic scan) | `p1_a_long_line_is_read_in_one_pass` |
| P1 | `public.rs`: a format directive that fills a label refused under a wildcard (the reviewed defect) | `p1_a_format_directive_that_fills_a_label_is_covered_by_a_wildcard` (+1 more) |
| P1 | `public.rs`: `%` admitted among the characters of a label under a wildcard: a percent escape covered | `p1_a_format_directive_that_fills_a_label_is_covered_by_a_wildcard` (+2 more) |
| P1 | `public.rs`: a digit read as the letter of a format directive | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` |
| P1 | `public.rs`: a format directive followed by other text in its label covered | `p1_a_format_directive_that_fills_a_label_is_covered_by_a_wildcard` (+1 more) |
| P1 | `public.rs`: a `$` with no position before it read as the position of a format directive | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` |
| P1 | `public.rs`: any text before `$` read as the position of a format directive | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` |
| P1 | `public.rs`: `%{}` read as a format directive | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` |
| P1 | `public.rs`: any text between the braces of a format directive | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` |
| P1 | `public.rs`: a format directive whose brace nothing closes | `a_wildcard_covers_the_labels_of_a_sub_domain_and_no_other_text` |
| P1 | `public.rs`: a host that a wildcard ends without covering it reported as any unknown host | `p1_a_host_that_a_wildcard_ends_without_covering_it_is_reported_with_the_wildcard` |
| P1 | `public.rs`: the joined word after quoted user information read only up to its first `)` or `>`, never after its last `@` (the reviewed defect) | `p1_a_closing_bracket_before_an_at_sign_after_quoted_user_information_is_ambiguous` |
| P1 | `public.rs`: the `}` that closes a JSON object kept in the joined word when its braces are checked (the reviewed defect) | `p1_the_brace_that_closes_a_json_object_is_not_part_of_the_host` |
| P1 | `public.rs`: the joined word not cut at a shell operator glued to it (the reviewed defect) | `p1_a_shell_operator_glued_to_a_quoted_authority_ends_its_word` |
| P1 | `public.rs`: the joined word cut at a shell operator even when an `@` or a dot follows it | `p1_a_shell_operator_glued_to_a_quoted_authority_ends_its_word` |
| P1 | `public.rs`: an authority not ended where the slashes of the next URL start, each escaped mark after a web scheme read to the end of the line (the reviewed quadratic scan) | `p1_escaped_marks_after_web_schemes_are_read_in_linear_work` |
| P1 | `public.rs`: the backslashes that escape a quotation mark read as the end of an authority | `p1_the_ends_of_authorities_match_a_walk_from_each_start` (+4 more) |
| P2 | `public.rs`: a slash escaped as JSON writes it read as a backslash (the reviewed defect) | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: an escaped slash read as a backslash then a slash | `p2_a_home_path_is_reported_in_each_of_its_spellings` (+2 more) |
| P2 | `public.rs`: the `~name` shorthand not read before an escaped slash | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: a path written with backslashes not read | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: repeated separators no longer collapsed | `p2_a_home_path_is_reported_in_each_of_its_spellings` (+1 more) |
| P2 | `public.rs`: `~word` reported without a path after it | `p2_a_path_that_only_resembles_a_home_path_is_not_reported` |
| P2 | `public.rs`: the `~name` shorthand not read | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: home-path check skipped | `p2_a_path_under_a_linux_home_is_reported` (+11 more) |
| P2 | `public.rs`: Linux home root no longer searched | `p2_a_path_under_a_linux_home_is_reported` (+13 more) |
| P2 | `public.rs`: macOS home root no longer searched | `p2_a_path_under_a_macos_home_is_reported` (+3 more) |
| P2 | `public.rs`: a path glued to a flag read as a relative path (the reviewed defect) | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: `var/home` and `export/home` no longer roots | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: `mnt/<x>/Users` no longer a root | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: the home of root no longer a root | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: the home of root reported with nothing under it | `p2_a_path_that_only_resembles_a_home_path_is_not_reported` |
| P2 | `public.rs`: `users` after backslashes compared with regard to case | `p2_a_home_path_is_reported_in_each_of_its_spellings` |
| P2 | `public.rs`: a home root reported wherever it stands in a path | `p2_a_path_that_only_resembles_a_home_path_is_not_reported` (+3 more) |
| P2 | `public.rs`: allow-list file exempt from P2 too | `p1_p3_the_allow_list_file_is_exempt_from_hosts_and_mail_only` |
| P2 | `public.rs`: placeholders reported as home paths | `p2_a_placeholder_or_a_relative_path_names_nobody` (+1 more) |
| P3 | `public.rs`: `%40` and `&#64;` not read as `@` | `p3_an_encoded_at_sign_is_read_as_an_at_sign` |
| P3 | `public.rs`: an `xn--` top-level domain not a domain | `p3_a_punycode_top_level_domain_is_a_domain` |
| P3 | `public.rs`: a quoted local part not read | `p3_a_quoted_local_part_is_read` |
| P3 | `public.rs`: any letter after a backslash dropped from the local part (the reviewed defect) | `p3_a_letter_after_a_backslash_belongs_to_the_name_unless_it_is_an_escape` |
| P3 | `public.rs`: the letter of `\n` kept in the local part | `p2_p3_the_letter_of_an_escape_sequence_is_not_part_of_a_name` (+1 more) |
| P3 | `public.rs`: allow-list file no longer exempt | `p1_p3_the_allow_list_file_is_exempt_from_hosts_and_mail_only` |
| P3 | `public.rs`: e-mail check skipped | `p3_an_address_whose_domain_is_not_listed_is_reported` (+15 more) |
| P3 | `public.rs`: an exact address allows its whole domain | `p3_an_exact_address_does_not_allow_its_whole_domain` (+2 more) |
| P3 | `public.rs`: host entries allow mailboxes | `p3_a_host_entry_allows_no_mailbox` (+1 more) |
| P3 | `public.rs`: missing allow-list read as an empty one | `a_tree_without_its_allow_list_is_an_error_not_a_pass` (+1 more) |
| P3 | `public.rs`: address no longer lower-cased before comparison | `the_allow_list_itself_compares_without_regard_to_case` |
| P3 | `public.rs`: version pins reported as addresses | `p3_an_at_sign_that_is_not_an_address_is_ignored` (+2 more) |
| P3 | `public.rs`: a symbolic link accepted as allow-list | `an_allow_list_that_is_a_symbolic_link_is_an_error` (+1 more) |
| P3 | `public.rs`: exact domain match turned into a suffix test | `p3_a_domain_entry_allows_that_domain_exactly` (+2 more) |
| P3 | `public.rs`: a `;` searched up to the end of the line from each `%` and `&` (the reviewed quadratic scan) | `p3_character_references_are_read_in_linear_work` |
| allow-list | `public.rs`: a wildcard over a top-level domain accepted (the reviewed defect) | `a_wildcard_over_a_whole_top_level_domain_is_refused_by_line` (+1 more) |
| allow-list | `public.rs`: reserved names refused as wildcard suffix | `a_wildcard_over_a_whole_top_level_domain_is_refused_by_line` (+54 more) |
| allow-list | `public-hosts.txt`: `*.test` removed | `the_shipped_allow_list_accepts_every_reserved_fixture_name` |
| allow-list | `public-hosts.txt`: `*.example.org` removed (the reviewed defect) | `the_shipped_allow_list_accepts_every_reserved_fixture_name` |
| allow-list | `public-hosts.txt`: `mail:@*.test` removed | `the_shipped_allow_list_accepts_every_reserved_fixture_name` |
| allow-list | `public-hosts.txt`: one host cited by the copied skill removed | `the_shipped_allow_list_accepts_the_hosts_its_tree_cites` |
| allow-list | `public-hosts.txt`: one address widened to its whole domain | `the_shipped_allow_list_stays_narrow` |
| command line | `cli.rs`: an I/O error exits 0 | `the_public_guard_without_its_allow_list_is_an_error` (+16 more) |
| command line | `cli.rs`: a usage error exits 0 | `a_usage_error_exits_2_with_the_usage_on_standard_error` (+2 more) |
| command line | `cli.rs`: violations exit 0 | `a_report_prints_violations_then_a_count_and_exits_1` (+20 more) |
| command line | `cli.rs`: report write error ignored (the reviewer's surviving mutation) | `a_report_that_cannot_be_written_is_an_error_not_a_verdict` |
| command line | `main.rs`: a non-UTF-8 argument exits 0 (the reviewer's surviving mutation) | `an_argument_that_is_not_utf8_is_a_usage_error` |
| command line | `cli.rs`: an empty listing reported as a pass (the reviewed defect) | `a_listing_without_any_file_is_an_error_not_a_pass` |
| command line | `cli.rs`: the scope line does not name the repository (the reviewed defect) | `every_guard_passes_on_a_clean_tree_from_a_sub_directory` (+8 more) |
| command line | `git.rs`: the scope line names the repository by its absolute path | `every_guard_passes_on_a_clean_tree_from_a_sub_directory` (+14 more) |
| command line | `cli.rs`: any single argument accepted as --untracked | `an_unknown_or_incomplete_argument_is_an_error` (+1 more) |
| deny-list | `denylist.rs`: only the plain view scanned: a wrap behind a marker not put back together (the reviewed defect) | `an_entry_wrapped_inside_a_block_quote_is_reported_where_it_starts` (+8 more) |
| deny-list | `denylist.rs`: `>` removed from the markers skipped at the start of a wrapped line | `an_entry_wrapped_inside_a_block_quote_is_reported_where_it_starts` (+2 more) |
| deny-list | `denylist.rs`: `/` removed from the markers skipped at the start of a wrapped line | `an_entry_wrapped_inside_a_slash_comment_is_reported_where_it_starts` |
| deny-list | `denylist.rs`: `#` removed from the markers skipped at the start of a wrapped line | `an_entry_wrapped_inside_a_hash_comment_is_reported_where_it_starts` (+2 more) |
| deny-list | `denylist.rs`: `*` removed from the markers skipped at the start of a wrapped line | `an_entry_wrapped_inside_a_star_comment_is_reported_where_it_starts` (+1 more) |
| deny-list | `denylist.rs`: `!` removed from the markers skipped at the start of a wrapped line | `an_entry_wrapped_inside_a_bang_comment_is_reported_where_it_starts` |
| deny-list | `denylist.rs`: `-` removed from the markers skipped at the start of a wrapped line | `an_entry_wrapped_inside_a_dash_comment_is_reported_where_it_starts` |
| deny-list | `denylist.rs`: `;` removed from the markers skipped at the start of a wrapped line | `an_entry_wrapped_inside_a_semicolon_comment_is_reported_where_it_starts` (+1 more) |
| deny-list | `denylist.rs`: white space among the markers ends their run | `white_space_among_the_markers_of_a_wrapped_line_is_skipped_with_them` (+2 more) |
| deny-list | `denylist.rs`: only the unwrapped view scanned: an entry that starts with a marker lost at the start of a line | `a_marker_that_belongs_to_an_entry_still_matches_at_the_start_of_a_line` |
| deny-list | `denylist.rs`: a word broken after its hyphen at a line end not joined (the reviewed defect) | `an_entry_broken_after_its_hyphen_at_a_line_end_is_reported_where_it_starts` |
| deny-list | `denylist.rs`: a line joined after any hyphen, also one that ends no word | `an_entry_broken_after_its_hyphen_at_a_line_end_is_reported_where_it_starts` |
| deny-list | `denylist.rs`: a space left at the end of a line keeps a broken word apart | `an_entry_broken_after_its_hyphen_at_a_line_end_is_reported_where_it_starts` |
| deny-list | `denylist.rs`: the markers of the first line skipped too | `a_marker_that_belongs_to_an_entry_still_matches_at_the_start_of_a_line` (+9 more) |
| deny-list | `denylist.rs`: a line break no longer folded (matching line by line, the reviewed defect) | `an_entry_wrapped_over_a_line_break_is_reported_where_it_starts` (+11 more) |
| deny-list | `denylist.rs`: only ASCII white space folded | `white_space_of_any_kind_and_amount_matches_one_space` |
| deny-list | `denylist.rs`: a run of white space no longer folded to one space | `white_space_of_any_kind_and_amount_matches_one_space` (+3 more) |
| deny-list | `denylist.rs`: hyphen variants and underscores no longer folded | `a_hyphen_variant_or_an_underscore_matches_a_hyphen` (+3 more) |
| deny-list | `denylist.rs`: soft hyphens and zero-width characters kept in the scanned text | `an_invisible_character_inside_a_word_does_not_hide_it` |
| deny-list | `denylist.rs`: a match at the start of a line reported on the line before | `an_entry_found_on_several_lines_is_reported_once_per_line` (+4 more) |
| deny-list | `denylist.rs`: an entry reported once per match instead of once per line | `an_entry_found_on_several_lines_is_reported_once_per_line` (+26 more) |
| deny-list | `denylist.rs`: file names compared without normalisation | `an_entry_in_a_file_name_is_matched_in_normalised_form` (+2 more) |
| deny-list | `denylist.rs`: only the UTF-8 reading scanned | `an_entry_in_a_utf16_file_is_reported_at_its_line` (+1 more) |
| deny-list | `denylist.rs`: content scan skipped | `an_entry_in_a_file_is_reported_by_number_without_the_entry` (+36 more) |
| deny-list | `denylist.rs`: text and entries no longer lower-cased | `matching_ignores_case_and_needs_no_word_boundary` (+20 more) |
| deny-list | `denylist.rs`: an entry found twice in a file name reported twice | `an_entry_in_a_file_name_is_reported` (+3 more) |
| deny-list | `denylist.rs`: leading byte-order mark kept in the first entry | `a_leading_byte_order_mark_is_not_part_of_the_first_entry` (+1 more) |
| deny-list | `denylist.rs`: an entry with a control or invisible character accepted | `an_entry_holding_a_control_or_invisible_character_is_refused_by_line` (+1 more) |
| deny-list | `cli.rs`: missing deny-list replaced by a default | `publish_check_never_passes_without_a_usable_deny_list` |
| deny-list | `cli.rs`: public rules not applied to the committed files | `publish_check_reads_the_commit_not_the_working_tree` (+4 more) |
| deny-list | `denylist.rs`: empty deny-list accepted | `an_empty_deny_list_is_an_error_not_a_pass` (+1 more) |
| deny-list | `denylist.rs`: report prints the entry | `the_deny_list_never_prints_its_entries` (+37 more) |
| deny-list | `denylist.rs`: ambiguous trailing comment accepted as part of the entry | `a_trailing_comment_is_refused_without_printing_the_entry` |
| deny-list | `denylist.rs`: file names not scanned | `an_entry_in_a_file_name_is_reported` (+3 more) |
| deny-list | `denylist.rs`: texts about to be posted not scanned | `an_entry_in_a_text_about_to_be_posted_is_reported` (+1 more) |
| gate | `Taskfile.yml`: one member removed from `check` | `check_runs_its_members_in_order` (+2 more) |
| gate | `Taskfile.yml`: two members of `check` swapped | `check_runs_its_members_in_order` (+2 more) |
| gate | `ci.yml`: the gate run outside devbox | `ci_runs_the_gate_through_devbox` (+1 more) |
| loader | `git.rs`: merge-conflict de-duplication removed (the reviewer's surviving mutation) | `a_path_in_a_merge_conflict_is_listed_once` |
| loader | `git.rs`: submodule skip removed (the reviewer's surviving mutation) | `publish_check_notes_a_submodule_and_reads_the_rest` |
| loader | `git.rs`: git children inherit `GIT_DIR` and its kin (the reviewed defect) | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: --untracked ignored | `an_untracked_file_is_judged_only_with_the_flag_and_an_ignored_one_never` (+3 more) |
| loader | `git.rs`: untracked files always listed | `an_untracked_file_is_judged_only_with_the_flag_and_an_ignored_one_never` (+1 more) |
| loader | `git.rs`: ignored files listed | `an_untracked_file_is_judged_only_with_the_flag_and_an_ignored_one_never` |
| loader | `git.rs`: `-z` dropped from the tracked listing | `a_path_with_a_space_or_a_letter_outside_ascii_is_listed_whole` (+12 more) |
| loader | `git.rs`: top level replaced by the current directory | `every_guard_passes_on_a_clean_tree_from_a_sub_directory` (+1 more) |
| loader | `git.rs`: commit listing no longer recursive | `publish_check_reads_the_commit_not_the_working_tree` (+16 more) |
| loader | `git.rs`: git children inherit `GIT_DIR` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: git children inherit `GIT_WORK_TREE` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: git children inherit `GIT_INDEX_FILE` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: git children inherit `GIT_OBJECT_DIRECTORY` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: git children inherit `GIT_COMMON_DIR` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| markdown scanner | `markdown.rs`: a closing fence that has left its containers taken behind any number of quote markers | `the_marker_reading_closes_a_fence_behind_the_quote_markers_of_its_opener` |
| markdown scanner | `markdown.rs`: a closing fence taken at any column once the containers are set aside | `the_marker_reading_closes_a_fence_behind_the_quote_markers_of_its_opener` |
| markdown scanner | `markdown.rs`: a closing fence taken at any indentation inside its containers | `a_closing_fence_stands_in_the_containers_of_its_opener` (+2 more) |
| markdown scanner | `markdown.rs`: a closing fence refused three columns in | `a_closing_fence_stands_in_the_containers_of_its_opener` (+1 more) |
| markdown scanner | `markdown.rs`: a closing fence that has left its containers measured from the margin, not from where the containers of its opener end | `the_marker_reading_closes_a_fence_behind_the_quote_markers_of_its_opener` |
| markdown scanner | `markdown.rs`: a closing fence that has left its list item refused behind the quote marker of its opener | `the_marker_reading_closes_a_fence_behind_the_quote_markers_of_its_opener` |
| markdown scanner | `markdown.rs`: the closing marker looked for before the line is known to stay in its containers | `a_fence_marker_outside_the_container_closes_nothing` |
| markdown scanner | `markdown.rs`: a shorter fence closes a longer one | `a_fence_closes_only_on_a_fence_at_least_as_long` |
| markdown scanner | `markdown.rs`: a fence closed by the other fence character | `a_tilde_fence_is_not_closed_by_backticks` |
| markdown scanner | `markdown.rs`: fenced blocks kept in the view that hides blocks only | `mask_keeps_length_and_line_breaks` |
| markdown scanner | `markdown.rs`: a comment closes only after `<!--`: `<!-->` and `<!--->` stay open | `the_shortest_comments_are_closed` |
| markdown scanner | `markdown.rs`: a code span and a comment written in a paragraph searched to the end of the source (the reviewed defect) | `a_code_span_ends_in_its_paragraph` (+9 more) |
| markdown scanner | `markdown.rs`: a code span never runs over two lines | `a_code_span_running_over_two_lines_is_ignored` (+9 more) |
| markdown scanner | `markdown.rs`: an escaped backtick opens a code span | `an_escaped_backtick_opens_no_code_span` |
| markdown scanner | `markdown.rs`: an empty marker opens a list item right under a line of a paragraph (the reviewed defect) | `a_marker_that_does_not_interrupt_a_paragraph_opens_no_list_item` |
| markdown scanner | `markdown.rs`: no list marker interrupts a paragraph | `a_marker_that_interrupts_a_paragraph_opens_a_list_item` (+5 more) |
| markdown scanner | `markdown.rs`: a marker after a lazy line read as text of the paragraph, as under a line that stays in its containers | `a_marker_that_interrupts_a_paragraph_opens_a_list_item` (+2 more) |
| markdown scanner | `markdown.rs`: the number 1 written with leading zeros does not start a list | `a_marker_that_interrupts_a_paragraph_opens_a_list_item` |
| markdown scanner | `markdown.rs`: what follows a list marker on its line read as text: a fence there is missed | `a_fence_under_a_list_item_or_a_quote_is_a_fence` (+18 more) |
| markdown scanner | `markdown.rs`: an empty list item stays open past the blank line after it | `an_empty_list_item_ends_at_the_blank_line_after_it` (+1 more) |
| markdown scanner | `markdown.rs`: every list item ends at a blank line | `a_fence_left_open_ends_with_its_list_item` (+16 more) |
| markdown scanner | `markdown.rs`: a list item opened by a marker alone stays empty whatever follows | `a_list_item_that_holds_a_line_does_not_end_at_a_blank_line` |
| markdown scanner | `markdown.rs`: a list item with text on its line counted as empty | `a_fence_left_open_ends_with_its_list_item` (+14 more) |
| markdown scanner | `markdown.rs`: a line at the column of the content of the item leaves it | `a_fence_in_a_list_item_runs_over_what_the_item_holds` (+30 more) |
| markdown scanner | `markdown.rs`: a line is placed in the outermost container alone | `a_fence_left_open_ends_with_its_list_item` (+7 more) |
| markdown scanner | `markdown.rs`: five columns after a list marker all belong to it | `a_link_in_indented_code_or_raw_html_is_checked_and_not_navigable` |
| markdown scanner | `markdown.rs`: a line of a paragraph written left of its list item closes the item (the reviewed defect) | `a_lazy_line_keeps_its_list_item_open` |
| markdown scanner | `markdown.rs`: a block quote written right inside a list item not read (the reviewed defect) | `a_block_quote_is_read_after_a_list_marker` (+1 more) |
| markdown scanner | `markdown.rs`: what follows a quote marker that opens a block quote read as text: a fence there is missed | `a_fence_under_a_list_item_or_a_quote_is_a_fence` (+15 more) |
| markdown scanner | `markdown.rs`: a quote marker read after any number of spaces | `a_fence_left_open_ends_with_its_block_quote` |
| markdown scanner | `markdown.rs`: a nested block quote goes on while the first marker is there | `a_fence_left_open_ends_with_its_block_quote` (+4 more) |
| markdown scanner | `markdown.rs`: a blank line without the marker stays in the block quote | `a_fence_left_open_ends_with_its_block_quote` |
| markdown scanner | `markdown.rs`: after a quote marker the column starts again from zero and the space of the marker is not taken (the reviewed defect) | `a_tab_after_a_quote_marker_is_measured_where_it_stands` (+3 more) |
| markdown scanner | `markdown.rs`: a tab always worth four columns | `a_tab_after_a_quote_marker_is_measured_where_it_stands` |
| markdown scanner | `markdown.rs`: a tab worth one column | `a_fence_in_a_list_item_runs_over_what_the_item_holds` (+2 more) |
| markdown scanner | `markdown.rs`: the space after a quote marker counted in the indentation of the line | `each_line_is_placed_in_its_containers` (+2 more) |
| markdown scanner | `markdown.rs`: a rule drawn with bullets opens list items | `a_rule_drawn_with_bullets_opens_no_list_item` (+3 more) |
| markdown scanner | `markdown.rs`: `* * *` draws no rule | `a_rule_drawn_with_bullets_opens_no_list_item` (+1 more) |
| markdown scanner | `markdown.rs`: `- - -` draws no rule | `a_rule_drawn_with_bullets_opens_no_list_item` (+3 more) |
| markdown scanner | `markdown.rs`: `+ + +` draws a rule | `bullets_that_draw_no_rule_open_list_items` |
| markdown scanner | `markdown.rs`: two bullets draw a rule | `bullets_that_draw_no_rule_open_list_items` |
| markdown scanner | `markdown.rs`: three bullets draw a rule whatever stands between them | `bullets_that_draw_no_rule_open_list_items` |
| markdown scanner | `markdown.rs`: a processing instruction opens no raw HTML block (the reviewed limit) | `a_raw_html_block_ends_as_its_opening_says` |
| markdown scanner | `markdown.rs`: CDATA opens no raw HTML block (the reviewed limit) | `a_raw_html_block_ends_as_its_opening_says` |
| markdown scanner | `markdown.rs`: a declaration opens no raw HTML block (the reviewed limit) | `a_raw_html_block_ends_as_its_opening_says` |
| markdown scanner | `markdown.rs`: `<!` opens a declaration whatever follows it | `a_raw_html_block_ends_as_its_opening_says` |
| markdown scanner | `markdown.rs`: the closing tag of `pre` alone on its line opens no raw HTML block | `a_raw_html_block_ends_as_its_opening_says` |
| markdown scanner | `markdown.rs`: a block that closes on its opening line runs on | `a_raw_html_block_ends_as_its_opening_says` |
| markdown scanner | `markdown.rs`: a line of any white space is blank, a form feed included (the reviewed defect) | `a_blank_line_holds_spaces_and_tabs_only` |
| markdown scanner | `markdown.rs`: a carriage return alone ends no line (the reviewed defect) | `a_carriage_return_alone_ends_a_line` |
| markdown scanner | `markdown.rs`: images navigable | `an_image_or_an_empty_text_is_a_link_nobody_can_follow` (+1 more) |
| markdown scanner | `markdown.rs`: unused reference definitions navigable | `a_reference_definition_is_a_link_navigable_when_its_label_is_used` (+3 more) |
| markdown scanner | `markdown.rs`: a lone backtick hides prose up to the end of the page | `a_lone_backtick_does_not_hide_the_links_after_it` (+6 more) |
| markdown scanner | `markdown.rs`: a verbatim block ended by the closing tag of `pre` alone | `a_raw_html_block_ends_as_its_opening_says` (+3 more) |
| markdown scanner | `markdown.rs`: a verbatim block ended by a tag whose name only starts with a verbatim one | `a_raw_html_block_ends_as_its_opening_says` |
| markdown scanner | `markdown.rs`: an indented code block read as inline markup: a backtick opens a code span in it, a tag declares an anchor (the reviewed defects) | `a_code_span_ends_in_its_paragraph` (+2 more) |
| markdown scanner | `markdown.rs`: an attribute of a tag read without white space before it | `a_tag_is_read_as_commonmark_spells_it` |
| markdown scanner | `markdown.rs`: a closing tag read with attributes | `a_tag_is_read_as_commonmark_spells_it` (+1 more) |
| markdown scanner | `markdown.rs`: a closing tag read with a `/` before its `>` | `a_tag_is_read_as_commonmark_spells_it` |
| markdown scanner | `markdown.rs`: a tag whose `=` no value follows read as a tag | `a_tag_is_read_as_commonmark_spells_it` (+1 more) |
| markdown scanner | `markdown.rs`: an attribute value written without quotation marks may hold `=` | `a_tag_is_read_as_commonmark_spells_it` |
| markdown scanner | `markdown.rs`: an attribute name may start with a digit | `a_tag_is_read_as_commonmark_spells_it` (+3 more) |
| markdown scanner | `markdown.rs`: a tag never runs over two lines | `a_tag_is_read_as_commonmark_spells_it` (+2 more) |
| markdown scanner | `markdown.rs`: no white space read before the `=` of an attribute | `a_tag_is_read_as_commonmark_spells_it` |
| markdown scanner | `markdown.rs`: no white space read after the `=` of an attribute | `a_tag_is_read_as_commonmark_spells_it` |
| markdown scanner | `markdown.rs`: a backslash escapes a `<` in a raw HTML block too | `an_explicit_anchor_is_declared_by_a_tag_a_browser_reads` |
| markdown scanner | `markdown.rs`: a heading read as no inline markup | `an_explicit_anchor_is_declared_by_a_tag_a_browser_reads` |
| markdown scanner | `markdown.rs`: each line of a raw HTML block read alone: a tag never runs over two | `an_explicit_anchor_is_declared_by_a_tag_a_browser_reads` |
| markdown scanner | `markdown.rs`: the text after a definition read as the rest of the paragraph before it | `a_definition_is_no_prose_a_rule_may_require` (+1 more) |
| markdown scanner | `markdown.rs`: a comment of a raw HTML block searched to the end of the source | `a_comment_inside_a_raw_html_block_is_blanked` (+2 more) |
| markdown scanner | `markdown.rs`: a comment runs from a raw HTML block into the next one | `a_comment_inside_a_raw_html_block_is_blanked` |
| markdown scanner | `markdown.rs`: a link in a block of raw text navigable | `a_block_of_raw_text_holds_no_comment_and_no_tag` (+1 more) |
| markdown scanner | `markdown.rs`: a link written in a reference definition navigable | `a_definition_is_read_where_a_paragraph_starts` |
| markdown scanner | `markdown.rs`: a paragraph made of definitions is underlined: the line after it starts no paragraph | `definitions_are_no_text_of_a_heading` |
| markdown scanner | `markdown.rs`: a title glued to the destination of a definition read as its title | `a_definition_ends_with_its_destination_or_with_its_title` |
| markdown scanner | `markdown.rs`: a definition read with text after its title | `a_definition_ends_with_its_destination_or_with_its_title` |
| markdown scanner | `markdown.rs`: a definition read with text after its destination | `a_definition_ends_with_its_destination_or_with_its_title` |
| markdown scanner | `markdown.rs`: a definition whose next line starts as a title and goes on as text is none | `a_definition_ends_with_its_destination_or_with_its_title` |
| markdown scanner | `markdown.rs`: an escaped `]` closes the label of a definition | `a_definition_ends_with_its_destination_or_with_its_title` |
| markdown scanner | `markdown.rs`: a footnote definition read as a link | `a_footnote_definition_is_not_a_link` |
| markdown scanner | `markdown.rs`: an inline link closes on the line of its bracket | `an_inline_destination_may_start_after_one_line_break` (+3 more) |
| markdown scanner | `markdown.rs`: an inline link written outside a span closes anywhere after it | `an_inline_link_closes_in_the_text_that_holds_it` |
| markdown scanner | `markdown.rs`: a title glued to the destination of an inline link read as its title | `an_inline_link_closes_in_the_text_that_holds_it` |
| markdown scanner | `markdown.rs`: two links written at the same place taken for one whatever their destinations | `destinations_accept_titles_angle_brackets_and_nested_parentheses` (+1 more) |
| public | `public.rs`: a file holding a NUL byte skipped (the reviewed defect) | `a_file_holding_a_nul_byte_is_scanned_like_any_other` (+2 more) |
| public | `tree.rs`: a NUL byte no longer a line break | `a_nul_byte_is_a_line_break_in_every_reading` (+2 more) |
| public | `tree.rs`: UTF-16 never decoded | `a_utf16_file_is_decoded_before_the_three_rules` (+6 more) |
| public | `tree.rs`: little-endian UTF-16 recognised by its byte-order mark only | `utf16_without_a_byte_order_mark_is_recognised_by_its_nul_pattern` (+2 more) |
| public | `tree.rs`: big-endian UTF-16 recognised by its byte-order mark only | `utf16_without_a_byte_order_mark_is_recognised_by_its_nul_pattern` (+1 more) |
| public | `tree.rs`: big-endian byte-order mark not recognised | `utf16_with_a_byte_order_mark_has_a_decoded_reading` |
| public | `tree.rs`: a file guessed UTF-16 loses its UTF-8 reading | `a_wrong_guess_of_utf16_never_removes_the_utf8_reading` (+3 more) |
| public | `public.rs`: a finding reported once per occurrence instead of once per line | `a_finding_repeated_on_a_line_is_reported_once` |
| public | `tree.rs`: any file holding a NUL byte at an odd offset read as UTF-16 | `a_file_with_few_or_scattered_nul_bytes_is_not_utf16` (+1 more) |
| publish-check | `git.rs`: a local branch used as upstream bounds the commits (the reviewed defect) | `publish_check_judges_a_commit_that_sits_only_on_a_local_upstream` |
| publish-check | `git.rs`: a branch without upstream judged whole, whatever its remote holds (the reviewed defect) | `publish_check_judges_only_the_new_commit_of_a_branch_created_without_tracking` (+2 more) |
| publish-check | `git.rs`: the references of the remote ignored, every reachable commit judged | `publish_check_judges_the_commits_its_remote_lacks_and_no_other` (+4 more) |
| publish-check | `git.rs`: the push always counted against `origin` | `publish_check_counts_against_the_push_remote_of_the_branch_and_no_other` (+1 more) |
| publish-check | `git.rs`: the remote of the upstream read in place of the push remote | `publish_check_counts_against_the_push_remote_of_the_branch_and_no_other` |
| publish-check | `git.rs`: the references of every remote bound the commits | `publish_check_counts_against_the_push_remote_of_the_branch_and_no_other` (+1 more) |
| publish-check | `git.rs`: a remote whose name starts with the name of the push remote counts as it | `publish_check_counts_against_the_push_remote_of_the_branch_and_no_other` |
| publish-check | `git.rs`: the repository itself (`.`) taken as the remote of a local upstream | `publish_check_judges_a_commit_that_sits_only_on_a_local_upstream` |
| publish-check | `git.rs`: a detached HEAD always counted against `origin` | `publish_check_judges_every_commit_when_its_remote_has_no_ref` |
| publish-check | `git.rs`: a detached HEAD without a default push remote is an error | `publish_check_judges_every_commit_when_its_remote_has_no_ref` |
| publish-check | `git.rs`: a remote without any reference here is an error | `publish_check_judges_every_commit_when_the_upstream_was_never_fetched` (+12 more) |
| publish-check | `git.rs`: only the references directly under the name of the remote count | `publish_check_judges_only_the_new_commit_of_a_branch_created_without_tracking` |
| publish-check | `cli.rs`: a file already judged under another name is not read again (the reviewer's surviving mutation) | `publish_check_keeps_a_private_word_of_an_old_file_name_after_a_rename` |
| publish-check | `cli.rs`: the scope line does not name the remote | `a_commit_range_is_worded_with_its_count_and_its_remote` (+5 more) |
| publish-check | `cli.rs`: a remote without any reference worded as a bound | `a_commit_range_is_worded_with_its_count_and_its_remote` (+5 more) |
| publish-check | `cli.rs`: only the commit at HEAD judged (the reviewed defect) | `publish_check_judges_every_commit_when_its_remote_has_no_ref` (+7 more) |
| publish-check | `cli.rs`: a violation of an older commit reported without its commit id | `publish_check_judges_every_commit_when_its_remote_has_no_ref` (+7 more) |
| publish-check | `cli.rs`: nothing to judge reported as a pass | `publish_check_judges_the_commits_its_remote_lacks_and_no_other` (+3 more) |
| publish-check | `cli.rs`: a commit id abbreviated to seven characters | `a_commit_range_is_worded_with_its_count_and_its_remote` (+10 more) |
| publish-check | `cli.rs`: a file judged again in every commit that holds it | `publish_check_reports_a_file_once_however_many_commits_hold_it` (+1 more) |
| publish-check | `cli.rs`: a remote name printed with its control characters | `a_commit_range_is_worded_with_its_count_and_its_remote` |
| publish-check | `git.rs`: the author read in place of the committer | `publish_check_applies_the_deny_list_alone_to_the_identities_of_a_commit` (+3 more) |
| publish-check | `cli.rs`: a posted text gets the deny-list only (the reviewed defect) | `publish_check_applies_the_three_rules_and_the_deny_list_to_each_text` (+1 more) |
| publish-check | `cli.rs`: a posted text not matched against the deny-list | `publish_check_applies_the_three_rules_and_the_deny_list_to_each_text` |
| publish-check | `cli.rs`: identities not judged (the reviewed defect) | `publish_check_applies_the_deny_list_alone_to_the_identities_of_a_commit` |
| publish-check | `cli.rs`: identities also judged by the public rules | `publish_check_applies_the_deny_list_alone_to_the_identities_of_a_commit` |
| publish-check | `cli.rs`: public rule on the commit message narrowed to P1 (the reviewer's surviving mutation) | `publish_check_applies_the_three_rules_and_the_deny_list_to_a_commit_message` |
| publish-check | `cli.rs`: deny-list not applied to the commit message | `publish_check_applies_the_three_rules_and_the_deny_list_to_a_commit_message` |
| publish-check | `cli.rs`: a submodule noted again for every commit that holds it | `publish_check_notes_a_submodule_and_reads_the_rest` |

### The guards of the contract crate, run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| C1 | `contract_sources.rs`: `#![no_std]` no longer looked for | `c1_no_std_missing_is_red` (+1 more) |
| C2 | `contract_sources.rs`: `std` no longer refused in the code | `c2_a_std_path_is_red` |
| C2 | `contract_sources.rs`: line comments read as code | `c2_std_in_a_comment_or_a_literal_is_no_path` (+20 more) |
| C3 | `contract_sources.rs`: `serde(other)`, `serde(default)` and `serde(flatten)` no longer refused | `c3_a_catch_all_serde_attribute_is_red` |
| C3 | `contract_sources.rs`: only the first argument of a `serde` attribute read | `c3_a_catch_all_serde_attribute_is_red` |
| C3 | `contract_sources.rs`: `non_exhaustive` and `Default` no longer refused | `c3_non_exhaustive_and_default_are_red` (+1 more) |
| C4 | `contract_sources.rs`: `Destination` left out of the refused type names | `c4_a_type_named_destination_is_red` |
| C4 | `contract_sources.rs`: `Endpoint` left out of the refused type names | `c4_a_type_named_endpoint_is_red` |
| C5 | `contract_sources.rs`: host names no longer refused | `c5_a_host_name_is_red_in_any_case_and_inside_an_identifier` (+2 more) |
| C5 | `contract_sources.rs`: an identifier no longer split where a lower-case letter meets an upper-case one | `c5_a_host_name_is_red_in_any_case_and_inside_an_identifier` (+2 more) |
| C6 | `contract_sources.rs`: host words no longer refused | `c6_a_listed_host_word_is_red` (+1 more) |
| C6 | `contract_sources.rs`: a host word matched as a substring, not bounded | `c6_a_listed_host_word_is_red` |
| C7 | `contract_sources.rs`: "tamper-proof" no longer refused | `c7_tamper_proof_is_red` |
| C7 | `contract_sources.rs`: "secure store" no longer refused | `c7_secure_store_is_red` |
| C7 | `contract_sources.rs`: the two words of a wording joined only on one line | `c7_secure_store_is_red` |
| gate | `Taskfile.yml`: `deps:check` removed from `check` | `check_runs_its_members_in_order` (+3 more) |
| gate | `Taskfile.yml`: `contract:sources` removed from `check` | `check_runs_its_members_in_order` (+3 more) |
| C1 | `contract_sources.rs`: `#![no_std]` accepted anywhere in the text of `lib.rs` | `c1_no_std_inside_a_macro_or_after_an_item_is_inert_and_red` |
| C8 | `contract_sources.rs`: `include!` no longer refused | `c8_include_is_red` (+1 more) |
| C8 | `contract_sources.rs`: the `path` attribute no longer refused | `c8_a_path_attribute_is_red` |
| C8 | `contract_sources.rs`: a `path` attribute inside `cfg_attr` missed | `c8_a_path_attribute_is_red` |
| C8 | `contract_sources.rs`: a file under `src/` that is not a `.rs` file no longer refused | `c8_a_file_under_src_that_is_not_rust_is_red` |
| C3 | `contract_sources.rs`: `IgnoredAny` left out of the refused identifiers | `c3_ignored_any_is_red` |
| C5 | `contract_sources.rs`: the whole run no longer compared, its camel-case parts alone | `c5_a_host_name_in_mixed_case_is_red_as_a_whole_run` (+3 more) |
| gate | `Taskfile.yml`: `deps:check` runs `true` instead of its guard | `the_gate_tasks_run_their_guards` (+1 more) |
| gate | `Taskfile.yml`: `contract:sources` runs the guard `links` | `the_gate_tasks_run_their_guards` (+1 more) |
| C1..C8 | `cli.rs`: the violations of `contract-sources` dropped before the report | `contract_sources_names_its_rule_and_exits_1_through_the_binary` |
| C5 | `contract_sources.rs`: a host name reported once per word, not once per line | `c5_a_host_name_is_red_in_any_case_and_inside_an_identifier` |
| C8 | `contract_sources.rs`: `include` refused only when `!` follows it: an alias passes | `c8_an_aliased_include_is_red` |
| C8 | `contract_sources.rs`: a symbolic link read as the text of its target | `c8_a_symbolic_link_in_the_crate_is_red` |
| gate | `Taskfile.yml`: `status: [true]` added to `check`: the whole gate is skipped | `the_gate_tasks_run_their_guards` |
| gate | `ci.yml`: `continue-on-error: true` on the step that runs the gate | `ci_runs_the_gate_through_devbox` (+1 more) |
| gate | `ci.yml`: `if: ${{ false }}` on the job `check` | `ci_runs_the_gate_through_devbox` (+1 more) |
| C5 | `contract_sources.rs`: only each part and the whole run compared, no join of parts | `c5_a_host_name_spread_over_camel_case_parts_is_red` (+1 more) |
| gate | `ci.yml`: the step that runs the gate moved out of `check` into a job of its own | `ci_runs_the_gate_through_devbox` (+1 more) |
| C6 | `contract_sources.rs`: every host word looked for in the line alone: no camel-case join compared | `c6_a_listed_host_word_is_red_in_any_case` |
| C6 | `contract_sources.rs`: host words compared in the case they are listed in | `c6_a_listed_host_word_is_red_in_any_case` (+1 more) |
| gate | `ci.yml`: `needs:` on the job `check`: a skipped prerequisite skips it | `ci_runs_the_gate_through_devbox` (+1 more) |
| json | `json.rs`: a member present twice read as its first value, no longer refused | `a_member_is_found_once_or_refused` |
| json | `json.rs`: text after the value no longer refused | `text_outside_the_grammar_is_an_error` |
| json | `json.rs`: a control character no longer ends the plain run of a string, so it is read into the string | `text_outside_the_grammar_is_an_error` |

### The build of the contract crate for the phone targets, run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| cross | `Taskfile.yml`: `aarch64-apple-ios` dropped from the list of `contract:cross` | `a_miniature_refused_for_ios_only_is_red` (+1 more) |
| gate | `Taskfile.yml`: `aarch64-apple-ios` dropped from the list of `contract:cross` | `the_gate_tasks_run_their_guards` (+1 more) |
| cross | `Taskfile.yml`: `ignore_error: true` on the build of `contract:cross`: its exit status ignored | `a_miniature_refused_for_android_only_is_red` (+1 more) |
| gate | `Taskfile.yml`: `ignore_error: true` on the build of `contract:cross`: its exit status ignored | `the_gate_tasks_run_their_guards` |

### The tools of the vector format, run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-1 | `reader.rs`: a name written twice in one object no longer refused | `a_name_written_twice_is_refused` |
| lint-1 | `reader.rs`: a byte-order mark no longer refused | `what_a_clear_file_never_holds_is_refused` |
| lint-1 | `reader.rs`: a number with an exponent no longer refused, a fraction alone is | `what_a_clear_file_never_holds_is_refused` |
| lint-1 | `reader.rs`: bytes after the value no longer refused | `what_a_clear_file_never_holds_is_refused` |
| lint-1 | `index.rs`: the digest of a file no longer compared with the index | `a_file_changed_at_equal_length_with_the_index_left_as_it_was_is_red` (+1 more) |
| lint-1 | `index.rs`: the length of a file no longer compared with the index | `a_file_of_another_length_with_the_index_left_as_it_was_is_red` |
| lint-1 | `index.rs`: a file of the roots the index does not name no longer reported | `a_file_of_the_roots_the_index_does_not_name_is_red` |
| lint-1 | `index.rs`: an entry of the index that names no file no longer reported | `an_index_that_names_a_missing_file_is_red` |
| lint-1 | `index.rs`: every name of `conformance/` taken for a root | `a_file_outside_the_index_roots_is_red` |
| lint-1 | `index.rs`: a symbolic link no longer recognised as one | `a_symbolic_link_in_the_roots_is_red` |
| lint-1 | `index.rs`: the path a `dgst` line names no longer compared, its length alone | `dgst_output_is_read_line_by_line_and_nothing_else` |
| lint-1 | `index.rs`: the order of the index no longer checked | `the_index_is_compared_both_ways_digest_and_length` |
| lint exit 2 | `index.rs`: the first directory of the `PATH` taken for the one that holds `openssl` | `a_lint_without_openssl_is_exit_2_never_a_pass` |
| lint-2 | `schema.rs`: `title`, `description` and the other annotations of JSON Schema no longer named as annotations | `an_annotation_other_than_x_provisional_is_red` |
| lint-2 | `schema.rs`: an `x-` keyword other than `x-provisional` no longer named an annotation | `an_extension_annotation_is_red` |
| lint-2 | `schema.rs`: a keyword outside the subset accepted | `a_keyword_outside_the_subset_is_red` |
| lint-2 | `schema.rs`: a property that cites no rule accepted | `a_property_that_cites_no_rule_is_red` |
| lint-2 | `schema.rs`: `x-provisional` accepted whatever it holds | `x_provisional_that_holds_no_decision_is_red` |
| lint-2 | `schema.rs`: `x-provisional` accepted off a property | `x_provisional_off_a_property_is_red` |
| lint-2 | `schema.rs`: an object schema without `additionalProperties` accepted | `an_object_schema_without_additional_properties_is_red` |
| lint-2 | `schema.rs`: the pattern subset no longer applied to a schema | `a_pattern_construct_outside_the_subset_is_red` |
| lint-2 | `schema.rs`: any escape accepted in a pattern (`\d`, `\w`, `\u`) | `constructs_outside_the_subset_are_refused` (+1 more) |
| lint-2 | `schema.rs`: a negated class accepted | `constructs_outside_the_subset_are_refused` |
| lint-2 | `schema.rs`: `.` accepted | `constructs_outside_the_subset_are_refused` |
| lint-2 | `schema.rs`: a lazy or possessive quantifier accepted | `constructs_outside_the_subset_are_refused` |
| lint-2 | `schema.rs`: a pattern no longer required to start with `^` | `constructs_outside_the_subset_are_refused` |
| lint-2 | `schema.rs`: a second schema of one `$id` replaces the first, unreported | `two_schemas_of_one_id_are_red` |
| lint-2 | `schema.rs`: a `$ref` that resolves to nothing no longer reported by the profile | `a_reference_that_resolves_to_nothing_is_red` |
| lint-2 | `schema.rs`: a sibling of `$ref` accepted | `each_rule_of_the_profile_is_red_alone` |
| lint-2 | `schema.rs`: `required` may name a member `properties` does not define | `each_rule_of_the_profile_is_red_alone` |
| lint-1 | `schema.rs`: `required` no longer judged | `an_input_outside_its_operation_schema_is_red` (+1 more) |
| lint-1 | `schema.rs`: `additionalProperties: false` no longer judged | `a_member_outside_the_vector_format_is_red` |
| lint-3 | `schema.rs`: a member `additionalProperties: false` refuses reported at its object | `each_keyword_fails_at_the_place_it_judges` |
| lint-1 | `schema.rs`: `pattern` no longer judged | `each_keyword_fails_at_the_place_it_judges` |
| lint-1 | `schema.rs`: `oneOf` passes when several branches match | `each_keyword_fails_at_the_place_it_judges` |
| lint-3 | `schema.rs`: `minimum` no longer judged | `each_keyword_fails_at_the_place_it_judges` |
| lint-3 | `schema.rs`: `maxLength` no longer judged | `each_keyword_fails_at_the_place_it_judges` |
| lint-11a | `schema.rs`: `unset` passes a contested property whatever decision the vector names | `unset_passes_a_contested_property_of_the_decision_named_alone` |
| lint-1 | `schema.rs`: `enum` no longer judged | `unset_outside_a_provisional_vector_is_judged_by_the_schema` |
| lint-1 | `lint.rs`: a vector no longer validated against `vector.schema.json` | `a_member_outside_the_vector_format_is_red` |
| lint-1 | `lint.rs`: an operation without its input or expect schema no longer reported | `a_vector_of_an_operation_without_its_schema_is_red` |
| lint-1 | `lint.rs`: byte inputs no longer read | `a_byte_input_that_is_not_canonical_base64url_is_red` |
| lint-1 | `lint.rs`: two vectors of one identifier no longer reported | `two_vectors_of_one_identifier_are_red` |
| lint-1 | `lint.rs`: the grammar a table names no longer compared with its file name | `a_scalar_table_named_after_another_grammar_is_red` |
| lint-1 | `lint.rs`: `bindings.json` validated against another schema than its own | `bindings_without_an_operation_are_red` (+49 more) |
| lint-1 | `lint.rs`: a missing `index.json` no longer reported | `a_missing_index_is_red` |
| lint-3 | `lint.rs`: a schema negative whose file validates no longer reported | `a_schema_negative_that_validates_is_red` |
| lint-3 | `lint.rs`: a schema negative that fails elsewhere than its declared place no longer reported | `a_schema_negative_that_fails_elsewhere_than_its_declared_place_is_red` |
| lint-3 | `lint.rs`: a clear file that fails its schema no longer reported for a vector that is no schema negative | `a_semantic_negative_that_fails_its_schema_is_red` (+1 more) |
| lint-3 | `lint.rs`: a schema negative that declares no place accepted | `a_schema_negative_that_declares_no_place_is_red` |
| lint-3 | `lint.rs`: `fails_at` accepted on a vector that is no schema negative | `a_place_declared_by_a_vector_that_is_no_schema_negative_is_red` |
| lint-3 | `lint.rs`: a container vector without a fixture accepted | `a_container_vector_without_a_fixture_is_red` |
| lint-3 | `lint.rs`: the verdict a scalar row states no longer compared with its definition | `a_scalar_row_whose_stated_verdict_its_definition_contradicts_is_red` |
| lint-3 | `lint.rs`: the keyword that rejects a row no longer compared with the row's kind | `a_scalar_row_rejected_for_another_reason_than_its_kind_is_red` |
| lint-9 | `lint.rs`: a time without `requires: ["time"]` accepted | `a_time_without_requires_is_red` |
| lint-9 | `lint.rs`: `requires: ["time"]` without a time accepted | `requires_time_without_a_time_is_red` |
| lint-9 | `lint.rs`: a `build` that names no entry of `build.json` accepted | `a_build_that_names_no_entry_is_red` |
| lint-9 | `lint.rs`: a `build` accepted when `build.json` does not exist | `a_build_without_build_json_is_red` |
| lint-9 | `lint.rs`: a vector of an operation assigned to no binding accepted | `a_vector_of_an_operation_assigned_to_no_binding_is_red` |
| lint-9 | `lint.rs`: the place a `bound` names no longer looked for | `a_bound_at_no_place_of_the_input_is_red` |
| lint-9 | `lint.rs`: a vector with `input` and `steps` accepted | `a_vector_with_input_and_steps_is_red` |
| lint-11a | `lint.rs`: a written contested member no longer reported | `a_provisional_vector_whose_contested_member_is_written_is_red` |
| lint-11a | `lint.rs`: a provisional vector without its contested member accepted | `a_provisional_vector_without_its_contested_member_is_red` |
| lint-11a | `lint.rs`: a provisional vector no longer counted as blocked | `the_miniature_as_built_passes_and_names_what_it_judged` |
| lint exit 1 | `main.rs`: exit 0 whatever the findings | `a_file_outside_the_index_roots_is_red` (+44 more) |
| S1 | `conformance_sources.rs`: `serde_json` outside the reader no longer refused | `s1_serde_json_outside_the_reader_is_red` |
| S1 | `conformance_sources.rs`: `serde_json` re-exported by the reader accepted | `s1_serde_json_re_exported_by_the_reader_is_red` |
| S2 | `conformance_sources.rs`: a role outside the closed list accepted | `s2_a_role_outside_the_closed_list_is_red` |
| S2 | `conformance_sources.rs`: a role of the closed list missing accepted | `s2_a_role_outside_the_closed_list_is_red` |
| S3 | `conformance_sources.rs`: the assembled-bytes type no longer looked for in the reader | `s3_a_reader_function_that_takes_the_assembled_bytes_is_red` |
| S1 | `conformance_sources.rs`: the reader judged as any other file: its own `serde_json` refused | `a_clean_crate_passes` (+4 more) |
| S1..S3 | `cli.rs`: the violations of `conformance-sources` dropped before the report | `conformance_sources_names_its_rule_and_exits_1_through_the_binary` |
| D10 | `deps.rs`: any name accepted as a direct dependency of the conformance crate | `a_second_direct_dependency_of_the_conformance_crate_is_red` (+1 more) |
| D10 | `deps.rs`: a direct dependency of the conformance crate dropped or declared twice accepted | `a_direct_dependency_of_the_conformance_crate_dropped_is_red` |
| D1 | `deps.rs`: the conformance crate no longer measured | `a_hash_crate_added_to_the_conformance_crate_is_red` (+5 more) |
| D8 | `deps.rs`: D8 asked of the conformance crate, whose own listing holds it | `the_miniature_as_built_passes` (+6 more) |
| D7 | `deps.rs`: the rules of the contract crate's manifest asked of the conformance crate | `the_contract_rules_are_not_asked_of_the_conformance_crate` (+26 more) |
| deps exit 2 | `deps.rs`: a crate the workspace does not hold skipped | `a_missing_conformance_crate_is_exit_2` |
| gate | `Taskfile.yml`: `conformance:check` removed from `check` | `check_runs_its_members_in_order` (+3 more) |
| gate | `Taskfile.yml`: `conformance:check` runs `true` instead of the lint | `the_gate_tasks_run_their_guards` (+1 more) |
| gate | `Taskfile.yml`: `conformance:check` runs the guard `contract-sources` | `the_gate_tasks_run_their_guards` (+1 more) |
| D1 | `deps.rs`: a package measured and not listed no longer reported (D1 dropped) | `a_package_added_is_red` (+7 more) |
| D1 | `deps.rs`: D1 judged for `linked` only: an unlisted `build` package passes | `a_line_removed_is_red` (+2 more) |
| D2 | `deps.rs`: a listed line no longer looked for in the measure (D2 dropped) | `a_line_listed_and_not_measured_is_red` (+1 more) |
| D3 | `deps.rs`: the licence no longer compared (D3 dropped) | `a_licence_changed_is_red` |
| D5 | `deps.rs`: any identifier accepted as a licence: the list is no longer closed | `a_licence_outside_the_closed_list_is_red` |
| D4 | `deps.rs`: the features no longer compared (D4 dropped) | `a_feature_added_is_red` |
| D1 | `deps.rs`: a measured package matched by name alone: its context and target no longer compared | `a_package_moved_from_build_to_linked_is_red` |
| D1 | `deps.rs`: the listing of the CI runner taken for every target | `a_dependency_for_one_phone_target_is_red_on_that_target_alone` (+1 more) |
| D1 | `deps.rs`: the build set read from the listing of the runner target, not from `A(all)` | `a_dependency_a_macro_takes_on_one_build_platform_is_red_on_any_machine` |
| D1 | `deps.rs`: listing B ignored: a package reached through a build edge only is not measured | `a_build_dependency_of_a_transitive_package_is_red` |
| D7 | `deps.rs`: the features of the contract crate no longer judged | `a_feature_table_in_the_contract_crate_is_red` |
| D7 | `deps.rs`: a development dependency looked for under a kind cargo never prints | `a_development_dependency_of_the_contract_crate_is_red` |
| D7 | `deps.rs`: a build script looked for under a target kind cargo never prints | `a_build_script_of_the_contract_crate_is_red` |
| D8 | `deps.rs`: `equipage-conformance` no longer recognised in the graph | `equipage_conformance_in_the_graph_is_red` |
| D6 | `deps.rs`: every parenthesised path normalised to `(workspace)` | `a_path_outside_the_workspace_is_red_and_never_written` |
| D6 | `deps.rs`: listings written while one still holds a path | `a_path_outside_the_workspace_is_red_and_never_written` |
| deps exit 2 | `deps.rs`: a non-zero exit of `cargo` read as a success | `a_failing_cargo_is_exit_2_never_a_pass` |
| deps exit 2 | `deps.rs`: an empty listing accepted as a listing of nothing | `a_malformed_line_or_listing_is_an_error` (+1 more) |
| D7 | `deps.rs`: any name accepted as the direct dependency | `a_second_direct_dependency_of_the_contract_crate_is_red` |
| D7 | `deps.rs`: the features asked of `serde` no longer compared | `the_direct_dependency_asked_for_another_feature_is_red` |
| D7 | `deps.rs`: a `[features]` header no longer read from the manifest text | `an_empty_feature_table_in_the_contract_crate_is_red` (+1 more) |
| D9 | `deps.rs`: a name measured twice with two different lines no longer reported | `one_name_measured_twice_in_one_context_is_red` |
| D9 | `deps.rs`: one name of two versions on two targets no longer reported | `one_name_of_two_versions_on_two_targets_is_red` |
| deps exit 2 | `deps.rs`: a second line for one package and context accepted | `two_lines_for_one_package_and_context_are_exit_2` |
| D7 | `deps.rs`: a single-quoted table name no longer unquoted | `a_features_table_is_read_from_the_manifest_text_even_empty` |
| lint-9 | `lint.rs`: the matrix no longer judged on its own | `an_open_cell_is_red_with_no_vector_of_its_operation` (+8 more) |
| lint-1 | `bindings.schema.json`: a `must-run` cell no longer required to name its source | `a_cell_without_its_source_is_red` (+1 more) |
| lint-3 | `lint.rs`: a container fixture whose class is unchecked no longer counted | `a_container_fixture_that_exists_is_counted_with_its_class_unchecked` |
| lint-1 | `lint.rs`: a value written twice in one scalar table accepted | `a_value_written_twice_in_one_scalar_table_is_red` |
| lint-3 | `lint.rs`: a pattern row judged whether its definition holds a `pattern` or not | `a_pattern_row_whose_definition_has_no_pattern_is_red` |
| lint-3 | `lint.rs`: a value row judged whether its definition holds a range, a length or an enumeration or not | `a_value_row_whose_definition_has_no_range_length_or_enumeration_is_red` (+1 more) |
| lint-2 | `schema.rs`: a `|` outside a group accepted: `^a|b$` matches `a!` and `!b` | `constructs_outside_the_subset_are_refused` |
| lint-2 | `schema.rs`: `additionalProperties` required by `type: object` alone, not by an object applicator | `each_rule_of_the_profile_is_red_alone` |
| lint-11a | `schema.rs`: a `oneOf` whose branches differ by a contested member refuses a provisional vector | `branches_told_apart_by_a_contested_member_pass_a_provisional_vector` |
| lint-11a | `schema.rs`: a member passed as `unset` no longer noted: a branch that matched through it counts as a strict match | `branches_told_apart_by_a_contested_member_pass_a_provisional_vector` |
| S1 | `conformance_sources.rs`: a visibility with a scope (`pub(super)`, `pub(in …)`) no longer read as one | `s1_serde_json_re_exported_by_the_reader_is_red` |
| S1 | `conformance_sources.rs`: `pub extern crate serde_json` no longer read | `s1_serde_json_re_exported_by_the_reader_is_red` |
| S1 | `conformance_sources.rs`: only the first name of a `use` item compared: `pub use self::{serde_json as j}` passes | `s1_serde_json_re_exported_by_the_reader_is_red` |
| S3 | `conformance_sources.rs`: the module `assembled` no longer refused in the reader: a glob import brings the type in | `s3_an_alias_of_the_assembled_bytes_in_the_reader_is_red` |
| lint-9 | `lint.rs`: the fixed matrix holds `resolve` not assigned to `binary`: `bindings.json` changed alike passes | `a_changed_cell_in_a_row_with_no_vector_is_red` (+55 more) |
| lint-9 | `lint.rs`: the `by` of a cell no longer compared with the fixed matrix | `a_cell_emptied_by_another_rule_is_red` |
| lint-9 | `lint.rs`: the `source` of a cell no longer compared with the fixed matrix | `a_cell_of_another_source_is_red` (+1 more) |
| lint-9 | `lint.rs`: C1 taken for the source of every operation, the class primitive included | `a_cell_of_another_source_is_red` (+55 more) |
| lint-3 | `lint.rs`: a schema positive or limit without a clear file accepted | `a_schema_positive_without_a_clear_file_is_red` |
| lint-3 | `lint.rs`: a schema limit without a clear file accepted | `a_schema_positive_without_a_clear_file_is_red` |
| lint-3 | `lint.rs`: a value row judged by a rule that cannot apply to the value's type | `a_value_row_whose_rule_does_not_apply_to_its_type_is_red` |
| lint-3 | `lint.rs`: the branches of a `oneOf` no longer searched for the rule that judges a row | `a_pattern_row_is_judged_through_the_branches_of_one_of` |
| lint-3 | `lint.rs`: a `$ref` no longer followed to the rule that judges a row | `a_pattern_row_is_judged_through_a_reference` |
| lint-3 | `lint.rs`: a row rejected by a `oneOf` judged by `oneOf`, not by the keywords of its branches | `a_pattern_row_is_judged_through_the_branches_of_one_of` |
| lint-3 | `lint.rs`: an accepted row judged by its kind though the branch it matches holds no rule of that kind | `an_accepted_pattern_row_decided_by_another_branch_is_red` |

### The registries, run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-6 | `registries.rs`: an entry of the crate missing from the published registry no longer reported | `a_code_missing_from_the_published_registry_is_red_alone` (+3 more) |
| lint-6 | `registries.rs`: a published entry the crate does not hold no longer reported | `a_code_the_crate_does_not_hold_is_red_alone` |
| lint-6 | `registries.rs`: a member whose published value differs from the crate's no longer reported | `a_member_of_a_published_code_that_differs_is_red` (+3 more) |
| lint-6 | `registries.rs`: a published member the crate does not render no longer reported | `a_member_that_differs_or_is_added_or_missing_is_red` |
| lint-6 | `registries.rs`: a published table the crate does not hold no longer reported | `a_missing_published_file_or_a_table_the_crate_does_not_hold_is_red` |
| lint-6 | `registries.rs`: a missing published file skipped, no finding | `a_missing_published_file_or_a_table_the_crate_does_not_hold_is_red` |
| lint-6 | `registries.rs`: the table `pending` no longer compared | `a_pending_refusal_missing_from_the_published_registry_is_red` (+1 more) |
| lint-6 | `registries.rs`: a code of a vector outside the registry no longer reported | `a_code_outside_the_registry_is_red` (+1 more) |
| lint-6 | `registries.rs`: a detail no longer compared with the words of its code's vocabulary | `a_detail_outside_the_vocabulary_of_its_code_is_red` (+1 more) |
| lint-6 | `registries.rs`: any detail accepted on a code that carries none | `a_detail_outside_the_vocabulary_of_its_code_is_red` |
| lint-6 | `registries.rs`: `unset` accepted in a vector that is not provisional | `a_detail_or_a_document_whose_words_wait_for_b2_is_red_unless_unset_in_a_provisional_vector` |
| lint-6 | `registries.rs`: the `document` of a vector no longer judged | `a_detail_or_a_document_whose_words_wait_for_b2_is_red_unless_unset_in_a_provisional_vector` |
| lint-6 | `registries.rs`: an effort of a host table no longer looked for in the vocabulary | `an_effort_outside_the_vocabulary_in_a_host_table_is_red` |
| lint-6 | `registries.rs`: an effort with two rows in a host table accepted | `an_effort_twice_or_without_a_row_in_a_host_table_is_red` |
| lint-6 | `registries.rs`: an effort of the vocabulary without a row in a host table accepted | `an_effort_twice_or_without_a_row_in_a_host_table_is_red` |
| lint-6 | `registries.rs`: the code a host table refuses with no longer looked for in the registry | `a_host_table_that_refuses_with_an_unknown_code_or_breaks_its_schema_is_red` |
| lint-1 | `registries.rs`: a host table no longer validated against `efforts.schema.json` | `a_host_table_that_refuses_with_an_unknown_code_or_breaks_its_schema_is_red` |
| lint-12 | `registries.rs`: the measured length no longer compared with the constant plus the offset | `a_boundary_vector_one_byte_off_its_constant_and_offset_is_red` (+1 more) |
| lint-12 | `registries.rs`: a `b64u` input measured by its encoded length | `a_boundary_vector_at_the_length_its_constant_and_offset_give_passes` (+1 more) |
| lint-12 | `registries.rs`: the `len` of an `assemble` input no longer read | `a_boundary_vector_at_the_length_its_constant_and_offset_give_passes` (+1 more) |
| lint-12 | `registries.rs`: a constant counted in characters measured as bytes | `a_bound_on_a_constant_that_is_no_length_in_bytes_is_red` |
| lint-12 | `registries.rs`: a constant counted in seconds measured as bytes | `a_bound_on_a_constant_that_is_no_length_is_red` |
| lint-12 | `registries.rs`: a bound on a constant the registry does not hold skipped, no finding | `a_bound_on_a_constant_that_is_no_length_is_red` |
| lint-12 | `registries.rs`: a string under a constant in characters measured by its UTF-8 bytes | `a_bound_in_characters_counts_the_unicode_scalar_values_of_a_string` |
| lint-12 | `registries.rs`: a string under a constant in characters measured by its UTF-16 units | `a_bound_in_characters_counts_the_unicode_scalar_values_of_a_string` |
| lint-12 | `registries.rs`: a constant counted in characters refused as no length, as before the answer R3 | `a_bound_in_characters_counts_the_unicode_scalar_values_of_a_string` (+1 more) |
| lint-12 | `registries.rs`: a length in characters reported in bytes | `a_bound_in_characters_counts_the_unicode_scalar_values_of_a_string` |
| lint-12 | `registries.rs`: a byte input under a constant in characters no longer told apart, read as no string | `a_bound_in_characters_on_a_byte_input_is_red` |
| lint-12 | `registries.rs`: a place that holds no string measured as zero characters | `a_bound_in_characters_at_a_place_that_holds_no_string_is_red` |
| lint-6 | `registries.rs`: an operation of a contract outside the closed list accepted | `an_operation_outside_the_list_or_in_no_contract_is_red` |
| lint-6 | `registries.rs`: an operation of the closed list that no contract names accepted | `an_operation_outside_the_list_or_in_no_contract_is_red` |
| lint-6, lint-12 | `lint.rs`: rules 6 and 12 no longer run by `check` | `the_miniature_as_built_passes_and_names_what_it_judged` (+20 more) |
| refusal | `refusal.rs`: a detail accepted, and dropped, on a code that carries none | `a_detail_outside_the_vocabulary_of_its_code_fails` |
| refusal | `refusal.rs`: no detail accepted on a code that carries one | `a_detail_outside_the_vocabulary_of_its_code_fails` |
| refusal | `refusal.rs`: a word outside the vocabulary of the code read as a detail | `a_detail_outside_the_vocabulary_of_its_code_fails` |
| refusal | `refusal.rs`: an unknown member read and dropped | `an_unknown_code_or_member_and_a_missing_or_repeated_member_fail` |
| refusal | `refusal.rs`: a member written twice accepted, its last value kept | `an_unknown_code_or_member_and_a_missing_or_repeated_member_fail` |
| refusal | `refusal.rs`: a missing `detail` read as null | `an_unknown_code_or_member_and_a_missing_or_repeated_member_fail` |
| refusal | `refusal.rs`: `detail_fits` true for a detail of another vocabulary | `a_refusal_built_by_hand_says_whether_its_detail_fits` |
| code | `code.rs`: `ErrorCode::parse` folds case and trims | `every_code_deserialises_and_an_unknown_string_fails` |
| vocab | `vocab.rs`: a vocabulary's `parse` matches a word inside a longer one | `every_word_deserialises_to_its_value_and_an_unknown_word_fails` |
| lint-6 | `code.rs` and `id.rs`: the code `state_locked` removed from the crate, the published registry left as it was | `the_repository_tree_passes` (+76 more) |
| lint-6 | `vocab.rs`: the effort `xhigh` removed from the crate, the published registry left as it was | `the_repository_tree_passes` (+76 more) |
| lint-6 | `limits.rs`: the constant `clock_tolerance_seconds` removed from the crate, the published registry left as it was | `the_repository_tree_passes` (+76 more) |
| annex | `code.rs`: the annex entry 0003-C24 dropped from `root_mismatch` | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | `code.rs`: the ticket #61 dropped from the witness of `root_mismatch` | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| constants | `limits.rs`: a bound counted in characters marked confirmed | `a_bound_in_characters_waits_for_r3_and_no_other_does` |
| constants | `limits.rs`: a bound counted in characters left provisional on R3 | `every_constant_is_confirmed_the_three_bounds_in_characters_included` |
| contracts | `id.rs`: `consent_required` named by no contract | `every_code_belongs_to_a_contract` |
| evolution | `evolution.rs`: two rows of one contract that meet the same case | `each_row_is_unique_in_its_contract_and_names_what_exists` |
| lint-12 | `registries.rs`: a place inside a byte input measured as a string (the reviewed defect) | `a_bound_inside_a_byte_input_is_red` |
| lint-12 | `registries.rs`: a place that holds no bytes measured as zero bytes | `a_bound_at_a_place_that_holds_no_bytes_is_red` |
| lint-12 | `registries.rs`: a place inside a byte input measured as a string when the constant counts characters | `a_bound_inside_a_byte_input_is_red` |
| annex | annex: the witness of 0003-C24 rewritten `waiver: lot 61`, the registry left as it was (the reviewed case) | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | `code.rs`: 0001-C01 and 0004-C01 swapped between `usage` and `key-binding-mismatch` (the reviewed case) | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | `annex.rs`: every unnamed row read as the usage refusal | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | `id.rs`: `equipage.cli-test/1` said frozen by record 0001 (the reviewed defect) | `the_record_each_contract_names_defines_it` |
| contracts | `id.rs`: `json_duplicate_name` dropped from the snapshot's row | `every_signed_kind_with_a_row_names_the_codes_of_every_signed_kind` |
| lint-1 | `efforts.schema.json`: `absent` takes any object | `an_absent_effort_that_sends_a_setting_or_refuses_is_red` (+2 more) |
| lint-6 | `registries.rs`: `absent` no longer held to `{ "sends": null }` | `an_absent_effort_that_sends_or_refuses_is_red_without_the_schema` |
| lint-6 | `registries.rs`: a refused row of a host table accepted with any code of the registry, `expired` included (the reviewed defect) | `a_host_table_that_refuses_with_an_unknown_code_or_breaks_its_schema_is_red` |

### The relational rules of the lint, run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `relational.rs`: a negative without a twin accepted | `a_negative_without_a_twin_is_red` |
| lint-4 | `relational.rs`: a positive that names a twin accepted | `a_positive_that_names_a_twin_is_red` |
| lint-4 | `relational.rs`: a negative with two twins accepted | `a_negative_with_two_twins_is_red` |
| lint-4 | `relational.rs`: an order vector with one twin accepted | `an_order_vector_with_one_twin_is_red` |
| lint-4 | `relational.rs`: a difference outside the change and its dependents no longer reported | `a_second_difference_outside_the_declared_dependents_is_red` (+2 more) |
| lint-4 | `relational.rs`: the members a runner hands the operation no longer compared | `a_second_difference_outside_the_declared_dependents_is_red` (+7 more) |
| lint-4 | `relational.rs`: the differences inside two clear files no longer kept | `a_second_difference_in_a_clear_file_is_red` (+115 more) |
| lint-4 | `relational.rs`: a dependent neither recomputable nor declared no longer reported | `a_dependent_neither_recomputable_nor_declared_is_red` |
| lint-4 | `relational.rs`: an assembled digest declared in follows taken for recomputed | `an_assembled_dependent_declared_is_red_before_the_recipe_share` |
| lint-4 | `relational.rs`: a recomputed dependent accepted without digest-recomputed in follows | `a_recomputed_dependent_not_declared_is_red` |
| lint-4 | `relational.rs`: a derived value of the vector alone taken for a recomputed dependent, the twin declaring none | `a_derived_value_its_twin_does_not_declare_is_a_second_difference` |
| lint-4 | `relational.rs`: a dependent declared that nothing needs accepted | `a_dependent_declared_that_nothing_needs_is_red` |
| lint-4 | `relational.rs`: a member removed taken for the difference whatever the two sides hold | `a_declared_change_that_is_not_the_difference_is_red` |
| lint-4 | `relational.rs`: the value a change declares no longer compared with the vector | `a_declared_value_the_vector_does_not_hold_is_red` |
| lint-4 | `relational.rs`: a changed file the vector does not name accepted | `a_changed_file_the_vector_does_not_name_is_red` |
| lint-4 | `relational.rs`: `signer-removed` judged by the clear-file share | `a_change_of_the_recipe_share_is_red` |
| lint-4 | `relational.rs`: a twin that names no vector accepted | `a_twin_that_names_no_vector_is_red` |
| lint-4 | `relational.rs`: the twin of a negative no longer required valid | `the_twin_of_a_negative_that_is_not_valid_is_red` |
| lint-4 | `relational.rs`: a valid twin of an order vector accepted | `a_twin_of_an_order_vector_that_is_valid_is_red` |
| lint-4 | `relational.rs`: a twin of an order vector without a valid twin of its own accepted | `a_twin_of_an_order_vector_without_a_valid_twin_is_red` |
| lint-4 | `relational.rs`: two twins of an order vector at one place accepted | `two_twins_of_an_order_vector_at_one_place_are_red` |
| lint-4 | `relational.rs`: a twin red by another rule compared all the same | `a_positive_whose_clear_file_fails_is_red` (+1 more) |
| lint-4 | `lint.rs`: a vector red by another rule judged by rules 4 and 8 all the same | `an_input_outside_its_operation_schema_is_red` (+9 more) |
| lint-5 | `relational.rs`: an entry that reddens a vector which does not cite it accepted | `a_mutation_entry_that_names_a_vector_which_does_not_cite_it_is_red` |
| lint-5 | `relational.rs`: a vector that cites an entry which does not name it accepted | `a_vector_that_cites_an_entry_which_does_not_name_it_is_red` |
| lint-5 | `relational.rs`: a cited entry that no shard holds accepted | `a_vector_that_cites_no_entry_of_any_shard_is_red` |
| lint-5 | `relational.rs`: a negative that cites no entry accepted | `a_negative_that_cites_no_entry_is_red` |
| lint-5 | `relational.rs`: an entry that reddens no vector accepted | `an_entry_that_reddens_no_vector_is_red` |
| lint-5 | `relational.rs`: one identifier in two shards accepted | `two_entries_of_one_identifier_are_red` |
| lint-5 | `relational.rs`: a shard outside mutations/<operation>/<group>.json read as a shard of one operation | `a_shard_outside_its_path_is_red` |
| lint-5 | `lint.rs`: an unreadable vector file no longer noted: an entry that names it reported as naming no vector | `a_name_written_twice_is_red` |
| lint-7 | `relational.rs`: a sibling that does not name the vector back accepted | `a_permutation_that_is_not_reciprocal_is_red` |
| lint-7 | `relational.rs`: two siblings of two expects accepted | `siblings_of_two_expects_are_red` |
| lint-7 | `relational.rs`: a vector that is its own sibling accepted | `a_vector_that_is_its_own_sibling_is_red` |
| lint-7 | `relational.rs`: a sibling that is no vector accepted | `a_sibling_that_is_no_vector_is_red` |
| lint-8 | `relational.rs`: the literal no longer compared with the digest of its parts | `a_slug_typed_by_hand_is_red` (+1 more) |
| lint-8 | `relational.rs`: two part lists of one preimage accepted | `the_separator_removed_with_the_literals_rewritten_still_collides` (+2 more) |
| lint-8 | `relational.rs`: the separator bytes of the shape left out of the preimage | `the_four_slug_vectors_pass_each_slug_recomputed_by_openssl` (+5 more) |
| lint-8 | `relational.rs`: one character more kept than the slice of the shape | `the_four_slug_vectors_pass_each_slug_recomputed_by_openssl` (+7 more) |
| lint-8 | `relational.rs`: a part that points at another file read as the input the shape names | `a_part_that_points_at_another_file_is_red` |
| lint-8 | `relational.rs`: a part at another place of the input read at the place the shape names | `swapped_parts_are_red` |
| lint-8 | `relational.rs`: any indexed file taken for a payload | `a_part_that_points_at_another_file_than_a_payload_is_red` |
| lint-8 | `relational.rs`: a vector of id.slug that declares no slug accepted | `a_slug_vector_without_its_derivation_is_red` |
| lint-8 | `relational.rs`: a derivation of no shape skipped | `a_derivation_of_no_shape_is_red` |
| lint-8 | `relational.rs`: a count of parts off the shape accepted | `a_count_of_parts_off_the_shape_is_red` |
| lint-8 | `relational.rs`: a literal place that holds no string skipped | `a_literal_that_is_no_string_is_red` |
| lint-8 | `relational.rs`: a reference no tree holds read as no bytes | `a_reference_no_tree_holds_yet_is_red` |
| lint-8 | `relational.rs`: a shape of the record missing from derivations.json accepted | `a_shape_missing_from_derivations_is_red` |
| lint-8 | `relational.rs`: the rule a shape cites no longer compared with the fixed shape | `a_shape_that_cites_another_rule_is_red` |
| lint-8 | `relational.rs`: the parts of a shape compared as a set, their order ignored | `a_part_reordered_in_a_shape_is_red` |
| lint-8 | `relational.rs`: the bytes of a separator of the file no longer read into the comparison | `a_separator_changed_in_a_shape_is_red` |
| lint-8 | `relational.rs`: the encoding of a shape no longer compared with the fixed shape | `an_encoding_changed_in_a_shape_is_red` |
| lint-8 | `relational.rs`: the characters a shape keeps no longer compared with the fixed shape | `a_keep_changed_in_a_shape_is_red` |
| lint-8 | `relational.rs`: the operations that carry a shape no longer compared with the fixed shape | `a_carrier_dropped_from_a_shape_is_red` |
| lint-8 | `relational.rs`: a shape the record does not fix accepted | `a_shape_the_record_does_not_ask_for_is_red` |
| lint-8 | `relational.rs`: the fixed slug keeps 24 characters, the committed file 20 | `the_miniature_as_built_passes_and_names_what_it_judged` (+124 more) |
| lint-1 | `relational.rs`: derivations.json no longer required | `a_missing_derivations_file_is_red` |
| lint-8 | `index.rs`: the preimages written in the reverse order of their names | `the_four_slug_vectors_pass_each_slug_recomputed_by_openssl` (+9 more) |
| lint-8 | `derivations.json`: the zero byte removed from the shape of the slug | `the_four_slug_vectors_pass_each_slug_recomputed_by_openssl` (+127 more) |
| lint-8 | `derivations.json`: 24 characters kept from the slug, not 20 | `the_four_slug_vectors_pass_each_slug_recomputed_by_openssl` (+126 more) |
| lint-4 | `relational.rs`: a member set above two differing places taken for one change | `a_member_set_above_two_changed_members_is_red` |
| lint-4 | `relational.rs`: a member set refused whatever place it names | `a_member_set_at_the_one_changed_member_passes` (+115 more) |
| lint-8 | `relational.rs`: the hash of a shape no longer compared with the fixed shape | `a_hash_changed_in_a_shape_and_its_schema_is_red` |
| lint-8 | `relational.rs`: a payload hashed without the vector naming it in `clear` | `a_payload_part_the_vector_does_not_name_in_clear_is_red` |
| lint-8 | `relational.rs`: collisions keyed by preimage alone, whatever the shape | `a_value_of_another_shape_over_the_same_bytes_does_not_mask_a_collision` |
| lint-5 | `relational.rs`: an entry in the shard of another operation than its vectors accepted | `an_entry_in_the_shard_of_another_operation_is_red` |

### The owner's answers B1 and B2, run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| code | `code.rs`: `usage_invalid` emitted by the core, not the binary | `the_codes_of_answer_b1_are_named_and_none_waits` |
| code | `code.rs`: rule 3.7 of record 0002 dropped from `bundle_invalid` | `the_codes_of_answer_b1_are_named_and_none_waits` |
| code | `code.rs`: the detail of `header_member_invalid` read in `header_member`, the forbidden names | `the_codes_of_answer_b1_are_named_and_none_waits` (+1 more) |
| code | `code.rs`: the usage refusal left pending beside its code | `the_codes_of_answer_b1_are_named_and_none_waits` |
| code | `code.rs`: `document_too_large` emitted by the core alone | `each_code_names_a_set_of_emitters_and_only_the_descriptor_codes_have_more_than_one` |
| code | `code.rs`: `usage_invalid` emitted by the binary twice | `each_code_names_a_set_of_emitters_and_only_the_descriptor_codes_have_more_than_one` (+1 more) |
| detail | `detail.rs`: the step 9 added to the steps of a publication | `a_publication_step_is_one_of_the_steps_of_the_record_and_no_other` |
| vocab | `vocab.rs`: `profile_rule` left provisional on B2 | `the_names_of_answer_b2_are_confirmed_and_an_unknown_word_fails` |
| vocab | `vocab.rs`: `notice-id-duplicate` spelled `alias-duplicate`, one word twice | `the_names_of_answer_b2_are_confirmed_and_an_unknown_word_fails` |
| vocab | `vocab.rs`: the document kind `bundle` spelled `payload` | `a_document_kind_of_the_vocabulary_reads_and_another_fails` (+1 more) |
| refusal | `detail.rs`: a word outside `header_required_member` read as `kid` | `a_missing_header_member_is_named_in_its_own_vocabulary` |
| contracts | `id.rs`: `view_unsupported` dropped from the row of `equipage.resolved/1` | `every_code_belongs_to_a_contract` |
| lint-6 | `registries.rs`: `unset` accepted in a vector that is not provisional | `a_detail_or_a_document_of_answer_b2_passes_its_words_alone_and_unset_only_when_provisional` |
| lint-6 | `registries.rs`: the `document` of a vector no longer judged | `a_detail_or_a_document_of_answer_b2_passes_its_words_alone_and_unset_only_when_provisional` |
| lint-6 | `registries.rs`: a detail never found among the words of its vocabulary | `a_detail_or_a_document_of_answer_b2_passes_its_words_alone_and_unset_only_when_provisional` (+1 more) |
| lint-6 | `registries.rs`: the table `pending` no longer compared | `a_pending_refusal_the_crate_does_not_hold_is_red` (+126 more) |
| lint-6 | `registries.rs`: the emitter set rendered as its first word | `an_emitter_set_that_differs_on_the_published_side_is_red` (+126 more) |
| lint-6 | `registries.rs`: a finding on a vocabulary that waits no longer names the decision and `unset` | `a_finding_on_a_vocabulary_that_waits_names_the_decision_and_unset` |
| lint-6 | `errors.json`: `usage_invalid` published as emitted by the core, the crate left as it is | `the_repository_tree_passes` (+126 more) |
| lint-6 | `evolution.rs`: the unknown major of the view answered by no code, the published registry left as it was | `the_repository_tree_passes` (+126 more) |
| annex | annex: the row 0006-C12 removed | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | annex: the witness of 0001-C01 rewritten `waiver: lot 2`, the registry left as it was | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | annex: the count of distinct strings written 62 | `the_registry_holds_63_strings_as_the_annex_counts` |
| annex | `code.rs`: the annex entry 0006-C12 dropped from `state_org_invalid` | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | `code.rs`: the witness of `key_binding_mismatch` written a vector of #61 | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| detail | `detail.rs`: a step number compared modulo 256 | `a_publication_step_is_one_of_the_steps_of_the_record_and_no_other` |
| refusal | `refusal.rs`: `step` written twice in the detail of `state_io` accepted, its last value kept | `a_detail_of_state_io_off_its_shape_fails` |
| refusal | `refusal.rs`: a missing `uncertain` read as false | `a_detail_of_state_io_off_its_shape_fails` |
| refusal | `refusal.rs`: an unknown member of the detail of `state_io` read and dropped | `a_detail_of_state_io_off_its_shape_fails` |
| refusal | `refusal.rs`: the object `{ step, uncertain }` accepted on any code that carries a detail | `a_detail_of_state_io_off_its_shape_fails` |
| refusal | `detail.rs`: `uncertain` written under another name | `a_refusal_of_state_io_reads_and_writes_its_detail_as_json` |
| lint-6 | `registries.rs`: every integer `step` of an expected detail read as step 2 | `an_expected_detail_of_state_io_is_judged_member_by_member` |
| lint-6 | `registries.rs`: the members of an expected detail of `state_io` counted, not compared | `an_expected_detail_of_state_io_is_judged_member_by_member` |
| lint-6 | `registries.rs`: the steps 2 and 3 dropped from the published shape of `state_io` | `the_repository_tree_passes` (+126 more) |
| lint-6 | `registries.rs`: an expected detail of `state_io` no longer judged | `a_detail_or_a_document_of_answer_b2_passes_its_words_alone_and_unset_only_when_provisional` |
| annex | annex: the row 0006-C13 removed | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | `code.rs`: the annex entry 0006-C13 dropped from `document_too_large` | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| annex | `code.rs`: the ticket #60 dropped from the witness of `document_too_large` | `every_code_entry_of_the_annex_points_at_the_registry_and_back` |
| detail | `detail.rs`: a publication uncertain from step 7 on | `the_detail_of_state_io_is_a_step_of_the_record_and_a_flag` (+1 more) |
| refusal | `refusal.rs`: `uncertain` no longer compared with the step when a refusal is read | `a_detail_of_state_io_off_its_shape_fails` |
| refusal | `refusal.rs`: `detail_fits` true for a publication whatever its `uncertain` | `a_publication_built_by_hand_fits_only_when_uncertain_is_true_at_step_8_alone` |
| lint-6 | `registries.rs`: the `uncertain` of an expected detail no longer compared with its step | `an_expected_detail_of_state_io_is_judged_member_by_member` |

### The record lock, the coverage and the state of each contract, run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-10 | `coverage.rs`: the SHA-384 of a record no longer compared with the lock | `an_edited_record_byte_is_red` (+1 more) |
| lint-10 | `coverage.rs`: the length of a record no longer compared with the lock | `a_record_of_another_length_is_red_by_its_length_and_its_digest` |
| lint-10 | `coverage.rs`: a record the lock does not name skipped | `a_record_the_lock_does_not_name_is_red` |
| lint-10 | `coverage.rs`: a lock entry that names no record left unreported | `a_lock_that_names_no_record_is_red` |
| lint-10 | `coverage.rs`: a missing lock no longer named as such | `a_missing_lock_is_red` |
| lint-10 | `coverage.rs`: the order of the lock no longer checked | `a_lock_out_of_order_is_red` |
| lint-10 | `coverage.rs`: any `.md` file read as a record | `a_record_name_is_four_digits_a_dash_and_a_lowercase_name` |
| lint-10 | `coverage.rs`: the lock no longer validated against its schema | `a_lock_outside_its_schema_is_red` |
| lint-10 | `coverage.rs`: any file under `records/` accepted | `a_file_under_records_that_is_no_shard_is_red` |
| lint-10 | `coverage.rs`: a record directory of any name accepted | `a_file_under_records_that_is_no_shard_is_red` |
| lint-10 | `coverage.rs`: a shard of any name accepted | `a_file_under_records_that_is_no_shard_is_red` |
| lint-10 | `coverage.rs`: the `record` of a shard no longer compared with its directory | `a_shard_whose_record_or_ticket_is_not_its_place_is_red` |
| lint-10 | `coverage.rs`: the `ticket` of a shard no longer compared with its file | `a_shard_whose_record_or_ticket_is_not_its_place_is_red` |
| lint-10 | `coverage.rs`: a shard no longer validated against its schema | `a_shard_outside_its_schema_is_red` |
| lint-10 | `coverage.rs`: a row of the annex of another shape read | `annex_lines_are_read_by_their_cells_and_a_row_of_another_shape_is_an_error` |
| lint-10 | `coverage.rs`: a line written twice in the annex accepted | `a_line_written_twice_in_the_annex_is_red` |
| lint-10 | `coverage.rs`: a missing annex read as an empty one | `a_missing_annex_is_red` |
| lint-10 | `coverage.rs`: a line of the annex in no shard left unreported | `a_line_of_the_annex_in_no_shard_is_red` (+1 more) |
| lint-10 | `coverage.rs`: an entry in two shards accepted | `a_row_in_two_shards_is_red` (+2 more) |
| lint-10 | `coverage.rs`: a shard line that is no line of the annex skipped | `a_shard_line_that_is_no_line_of_the_annex_is_red` |
| lint-10 | `coverage.rs`: the ticket of a line no longer compared with the annex | `a_ticket_other_than_the_annex_writes_is_red` |
| lint-10 | `coverage.rs`: the witness of a code entry no longer compared with the annex | `a_witness_other_than_the_annex_writes_is_red` |
| lint-10 | `coverage.rs`: a Verification row without a disposition accepted | `a_row_without_disposition_is_red` |
| lint-10 | `coverage.rs`: a row of a later lot accepted whatever its disposition | `a_row_of_a_later_lot_that_is_not_not_data_is_red` |
| lint-10 | `coverage.rs`: a row of lot 1 accepted as `not-data` | `a_row_of_lot_1_written_not_data_is_red` (+1 more) |
| lint-10 | `coverage.rs`: a disposition on a deliverable or a code entry ignored | `a_deliverable_with_a_disposition_is_red` |
| lint-10 | `coverage.rs`: an entry in the shard of another record accepted | `a_line_in_the_shard_of_another_record_is_red` |
| lint-10 | `coverage.rs`: a pair in no shard left unreported | `a_pair_without_disposition_is_red` |
| lint-10 | `coverage.rs`: a pair the registry does not define skipped | `a_pair_the_registry_does_not_define_is_red` |
| lint-10 | `coverage.rs`: the disposition of a pair no longer held to its code's witness | `a_waived_pair_written_otherwise_is_red` (+3 more) |
| lint-10 | `coverage.rs`: the lot of a waived pair no longer compared | `a_waived_pair_written_otherwise_is_red` |
| lint-10 | `coverage.rs`: a waiver accepted on a pair whose code has vectors | `a_waiver_of_a_pair_whose_code_has_vectors_is_red` |
| lint-10 | `coverage.rs`: host data accepted on a pair whose code has vectors | `host_data_for_a_pair_whose_code_has_a_vector_witness_is_red` |
| lint-10 | `coverage.rs`: a pair planned for any ticket | `a_pair_planned_for_no_witness_ticket_of_its_code_is_red` |
| lint-10 | `coverage.rs`: the pairs of `state_io` all certain | `the_miniature_as_built_passes_and_names_what_it_judged` (+179 more) |
| lint-10 | `coverage.rs`: one pair alone for a code whose detail is a word | `the_miniature_as_built_passes_and_names_what_it_judged` (+179 more) |
| lint-10 | `coverage.rs`: a cited rule in no shard left unreported | `a_rule_the_registry_cites_in_no_shard_is_red` |
| lint-10 | `coverage.rs`: a rule no entry cites accepted | `a_rule_no_entry_of_the_registry_cites_is_red` |
| lint-10 | `coverage.rs`: the rules the constants cite no longer collected | `the_miniature_as_built_passes_and_names_what_it_judged` (+179 more) |
| lint-10 | `coverage.rs`: a disposition that names no vector accepted | `a_vector_that_does_not_name_its_row_or_does_not_exist_is_red` |
| lint-10 | `coverage.rs`: a blocked vector counted as coverage | `a_provisional_vector_counted_as_coverage_is_red` |
| lint-10 | `coverage.rs`: a vector counted for what it does not name | `a_vector_that_does_not_name_its_row_or_does_not_exist_is_red` (+4 more) |
| lint-10 | `coverage.rs`: a row looked for in the vector's rules, not its coverage | `a_vector_that_covers_its_row_is_counted` (+1 more) |
| lint-10 | `coverage.rs`: a vector counted for any pair | `a_vector_counts_for_a_pair_it_expects_and_no_other` |
| lint-10 | `coverage.rs`: a vector counted for any rule | `a_vector_counts_for_a_rule_it_cites_and_no_other` |
| lint-10 | `coverage.rs`: the steps of a vector no longer read | `the_facts_of_a_vector_read_the_expectation_of_each_step` (+2 more) |
| lint-10 | `coverage.rs`: a guard of any name accepted | `a_guard_that_is_no_member_of_the_gate_is_red` |
| lint-10 | `coverage.rs`: a planned entry accepted in the shard of another ticket | `a_planned_entry_in_the_shard_of_another_ticket_is_red` |
| lint-10 | `coverage.rs`: a host table that does not exist accepted | `host_data_that_names_no_host_table_is_red` |
| lint-10 | `coverage.rs`: any file accepted as a host table | `host_data_that_names_no_host_table_is_red` |
| lint-11b | `coverage.rs`: `x-provisional` no longer seen in a contract schema | `a_property_that_carries_x_provisional_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: a schema that does not exist left out of the state | `a_schema_it_names_that_does_not_exist_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: an operation without its schemas left out of the state | `an_operation_without_its_schemas_or_a_missing_cell_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: an `open` cell counted as filled | `an_open_cell_of_its_operation_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: a missing cell counted as filled | `an_operation_without_its_schemas_or_a_missing_cell_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: a blocked vector left out of the state | `a_blocked_vector_of_its_operation_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: an unconfirmed code left out of the state | `an_unconfirmed_code_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: a code outside the registry left out of the state | `a_code_outside_the_registry_or_a_pending_refusal_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: a pending refusal left out of the state | `a_code_outside_the_registry_or_a_pending_refusal_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: the blocked vectors no longer gathered by operation | `a_blocked_vector_leaves_the_contract_of_its_operation_open` |
| lint-11b | `coverage.rs`: the contract schemas no longer read | `a_contract_whose_schema_exists_and_waits_for_nothing_is_computed_frozen` (+2 more) |
| lint-11b | `main.rs`: the states no longer printed | `a_contract_whose_schema_carries_x_provisional_is_computed_open` (+3 more) |
| lint-11b | `main.rs`: the frozen contracts no longer counted | `a_contract_whose_schema_exists_and_waits_for_nothing_is_computed_frozen` |
| lint-11b | `coverage.rs`: a reduction of an operation of frozen contracts accepted | `a_reduction_that_names_nothing_open_is_red` |
| lint-11b | `coverage.rs`: a reduction of a member of frozen contracts accepted | `a_reduction_that_names_nothing_open_is_red` |
| lint-11b | `coverage.rs`: a reduction of no contract no longer named as such | `a_reduction_of_no_contract_or_of_a_schema_that_does_not_exist_is_red` |
| lint-11b | `coverage.rs`: a member of an unknown schema read as one of a known schema | `a_reduction_of_no_contract_or_of_a_schema_that_does_not_exist_is_red` |
| lint-11b | `coverage.rs`: a reduction that names a vector not blocked accepted | `a_reduction_that_names_a_vector_not_blocked_or_no_ticket_is_red` |
| lint-11b | `coverage.rs`: a reduction that names no vector accepted | `a_reduction_that_names_a_vector_not_blocked_or_no_ticket_is_red` |
| lint-11b | `coverage.rs`: a reduction that names no lot 2 ticket accepted | `a_reduction_that_names_a_vector_not_blocked_or_no_ticket_is_red` |
| lint-11b | `coverage.rs`: the findings on the reductions dropped | `a_reduction_that_names_nothing_open_is_red` (+4 more) |
| lint-10 | `lint.rs`: `check` no longer runs rules 10 and 11 (b) | `a_row_without_disposition_is_red` (+56 more) |
| lint-11b | `lint.rs`: the reductions no longer handed to rule 11 (b) | `a_reduction_that_names_nothing_open_is_red` (+9 more) |
| coverage | `records/coverage/0006/48.json`: the row 0006-V19 removed | `the_shards_give_each_row_pair_and_rule_its_disposition_as_pinned` |
| coverage | annex: the row 0006-V20 removed | `the_annex_holds_335_lines_as_its_counts_state` (+1 more) |
| coverage | annex: the row 0006-V20 given to #60 | `the_dispositions_of_the_annex_point_at_tickets_as_its_counts_state` |
| coverage | `records/coverage/0004/49.json`: 0004-V07 written `guard: deps:check` again | `the_shards_give_each_row_pair_and_rule_its_disposition_as_pinned` |
| lint-10 | `records/lock.json`: the length of record 0001 off by one | `the_repository_tree_passes` |
| lint-10 | `coverage.rs`: a share accepted beside a guard that claims the whole row | `a_share_beside_a_guard_that_claims_the_whole_row_is_red` |
| lint-10 | `coverage.rs`: a share of any guard name accepted | `a_share_that_names_no_guard_of_the_gate_is_red` |
| lint-10 | `coverage.rs`: a row of lot 1 accepted as `not-data` without a share | `a_row_of_lot_1_written_not_data_is_red` (+1 more) |
| lint-10 | `coverage.rs`: the share of a row of lot 1 left to a later lot ignored | `a_row_of_lot_1_whose_share_landed_may_leave_the_rest_to_a_later_lot` (+179 more) |
| lint-10 | `coverage.rs`: a misnamed record skipped by the lock | `a_misnamed_record_is_red_and_cannot_be_locked` |
| lint-10 | `coverage.rs`: `lock` writes a lock beside a misnamed record | `a_misnamed_record_is_red_and_cannot_be_locked` |
| lint-11b | `coverage.rs`: a reduction of any gate accepted | `a_reduction_of_a_gate_the_record_does_not_list_is_red` (+1 more) |
| lint-11b | `coverage.rs`: a reduction that omits any rule accepted | `a_reduction_that_omits_a_rule_its_record_does_not_hold_is_red` (+1 more) |
| lint-11b | `coverage.rs`: any step of an existing rule accepted | `a_reduction_that_omits_a_step_its_rule_does_not_write_is_red` |
| lint-11b | `coverage.rs`: any capitalised cell read as an open point | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: the open points read past their section | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: the rules read outside the section "Decision" | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: a rule read without its section | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: the pointer of a member left out no longer resolved | `a_reduction_of_a_member_that_does_not_exist_is_red` |
| lint-11b | `coverage.rs`: a member left out that carries no `x-provisional` accepted | `a_reduction_of_what_keeps_nothing_open_in_an_open_contract_is_red` (+1 more) |
| lint-11b | `coverage.rs`: an operation left out that keeps nothing open accepted | `a_reduction_of_what_keeps_nothing_open_in_an_open_contract_is_red` |
| lint-11b | `coverage.rs`: an operation without its schemas no longer open on its own | `a_reduction_of_an_open_operation_passes` (+4 more) |
| lint-11b | `coverage.rs`: the open points of record 0007 no longer read | `a_reduction_of_an_open_operation_passes` (+4 more) |
| lint-11b | `coverage.rs`: the rules of the records no longer read | `a_reduction_of_an_open_operation_passes` (+3 more) |
| lint-10 | `coverage.rs`: an annex row read only behind a leading pipe | `an_annex_row_without_its_outer_pipes_is_read` |
| lint-10 | `coverage.rs`: a row whose identifier is not its first cell skipped | `annex_lines_are_read_by_their_cells_and_a_row_of_another_shape_is_an_error` |
| lint-10 | `coverage.rs`: an identifier read inside a longer word | `annex_lines_are_read_by_their_cells_and_a_row_of_another_shape_is_an_error` (+4 more) |
| lint-11b | `coverage.rs`: a point that blocks nothing read as a gate | `a_reduction_of_a_point_that_blocks_nothing_is_red` (+7 more) |
| lint-11b | `coverage.rs`: a point outside any subsection read as a gate | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: the steps a rule writes in a table no longer read | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: any indented word read as a step | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: a member that waits for another gate accepted | `a_reduction_of_a_member_is_judged_by_its_own_mark_and_the_gate_it_answers` |
| lint-11b | `coverage.rs`: a mark below the member read as its own | `a_reduction_of_a_member_is_judged_by_its_own_mark_and_the_gate_it_answers` |
| lint-11b | `coverage.rs`: a gate heading that is missing accepted | `a_reworded_gate_heading_of_record_0007_leaves_no_reduction_judged` |
| lint-11b | `coverage.rs`: a gate heading written twice accepted | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: a gate subsection that holds no point accepted | `the_open_points_and_the_rules_are_read_from_the_record_text` |
| lint-11b | `coverage.rs`: gates that cannot be read taken as none | `a_reworded_gate_heading_of_record_0007_leaves_no_reduction_judged` (+1 more) |
| lint-11b | `coverage.rs`: reductions without record 0007 judged against no gate | `a_reduction_without_record_0007_is_not_judged_and_is_red` |
| lint-10 | `coverage.rs`: the rules a pending refusal cites no longer collected | `a_rule_a_pending_refusal_cites_needs_a_disposition` |
| lint-10 | `coverage.rs`: an `open` entry no longer judged | `an_open_entry_on_a_point_record_0007_no_longer_lists_is_red` |
| lint-10 | `coverage.rs`: an `open` entry accepted on any point while record 0007 lists one | `an_open_entry_on_a_point_record_0007_no_longer_lists_is_red` |
| lint-10 | `coverage.rs`: a record 0007 that cannot be read left unreported | `a_missing_record_0007_is_red_without_any_open_entry` (+4 more) |
| lint-10 | `coverage.rs`: record 0007 read after the shards, so missing shards return before it is reported | `a_missing_record_0007_is_red_beside_missing_shards` |
| lint-10 | `coverage.rs`: the first cell of a row of the open points no longer trimmed | `a_point_is_the_trimmed_first_cell_of_a_row_in_the_identifier_grammar` (+2 more) |
| lint-10 | `coverage.rs`: the first cell of a row of the open points no longer trimmed | `an_open_entry_passes_on_a_row_written_without_spaces_or_with_more` (+184 more) |
| lint-10 | `coverage.rs`: any non-empty first cell read as an open point, the identifier grammar no longer checked | `a_point_is_the_trimmed_first_cell_of_a_row_in_the_identifier_grammar` (+1 more) |
| lint-10 | `vector.schema.json`: the suffix dropped from the pattern of `decision`, the lint's grammar left as it is | `the_decision_grammar_of_the_vector_schema_is_the_lint_s` |
| lint-10 | `coverage.rs`: an `open` entry on R4, a point record 0007 still lists, refused | `an_open_entry_on_a_point_record_0007_still_lists_passes` |
| lint-11b | `coverage.rs`: the references of a contract schema no longer followed | `a_mark_in_a_schema_reached_by_ref_leaves_the_contract_open` (+2 more) |
| lint-11b | `coverage.rs`: the references of a contract schema no longer followed | `a_contract_is_open_while_a_schema_it_reaches_by_ref_carries_x_provisional` |
| lint-11b | `coverage.rs`: only the references of the schema the row names followed, one hop | `a_mark_two_references_away_leaves_the_contract_open` (+1 more) |
| lint-11b | `coverage.rs`: a schema reached twice followed again, the cycle guard removed | `a_cycle_of_references_ends_and_keeps_nothing_open` |
| lint-11b | `coverage.rs`: the marks of a reached schema found, then dropped before they are reported | `a_mark_in_a_schema_reached_by_ref_leaves_the_contract_open` (+1 more) |
| lint-11b | `coverage.rs`: a reference that names no contract schema left unreported | `a_reference_to_no_contract_schema_leaves_the_contract_open` |
| lint-11b | `coverage.rs`: the schemas the named ones reach no longer loaded from the registry | `a_contract_is_open_while_a_schema_it_reaches_by_ref_carries_x_provisional` |
| lint-11b | `coverage.rs`: a reduction's member owned only by the contracts that name its schema, not by those that reach it | `a_reduction_of_a_member_only_frozen_contracts_reach_is_red` (+1 more) |
| lint-11b | `coverage.rs`: the `$id` of a schema given to the reductions only when a row names it | `a_reduction_of_a_member_its_contract_reaches_by_ref_passes` (+1 more) |
| lint-11b | `coverage.rs`: the values of `const` and `enum` read as schemas, their `x-provisional` member counted as a mark | `a_mark_in_a_const_or_an_enum_value_is_data_and_keeps_nothing_open` |
| lint-11b | `coverage.rs`: the names under `properties` and `$defs` read as keywords | `a_property_named_const_or_enum_is_a_schema_whose_mark_is_seen` |
| lint-11b | `coverage.rs`: the reached schemas loaded one hop only | `a_contract_is_open_while_a_schema_two_references_away_carries_x_provisional` |
| lint-2 | `schema.rs`: the names under `properties` and `$defs` read as keywords by the references, a property named `const` or `enum` skipped | `a_reference_beneath_a_property_named_const_is_read_and_one_in_a_const_value_is_data` (+1 more) |
| lint-2 | `schema.rs`: the value of the keyword `const` read as a schema by the references | `a_reference_beneath_a_property_named_const_is_read_and_one_in_a_const_value_is_data` |
| lint-11b | `coverage.rs`: one walk per schema the row names again, a reference two of them reach reported twice | `a_reference_two_named_schemas_reach_gives_one_reason` |

### The scalar grammars and the schemas of the signed and stored documents (#49), run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-3 | `scalars.schema.json`: a dot allowed inside an identifier | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a dash refused inside an identifier, which the input of `id.slug` refers to | `the_four_slug_vectors_pass_each_slug_recomputed_by_openssl` (+8 more) |
| lint-3 | `scalars.schema.json`: a space allowed in a model identifier | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a dotted name of one segment accepted | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: an extension key of two segments accepted | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a digest of 95 to 97 digits accepted | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a second 60 accepted in a time | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: the integer bound raised to 2^53 | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: the unused bits of a last group of two characters no longer checked (R6) | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a last label of a host that starts with a digit accepted | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a Matrix port up to 65539 accepted | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a label of 65 scalar values accepted (R3) | `the_repository_tree_passes` |
| fixture | `scalars.schema.json`: a label of 65 scalar values accepted (R3) | `every_fixture_gets_the_verdict_its_table_states` |
| lint-3 | `scalars.schema.json`: an organisation name of 129 scalar values accepted (R3) | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a notice text of 2 001 scalar values accepted (R3) | `the_repository_tree_passes` |
| lint-3 | `scalars.schema.json`: a language code of three letters accepted | `the_repository_tree_passes` |
| lint-3 | `root.schema.json`: an ML-DSA-87 key of 3 455 to 3 457 characters accepted | `the_repository_tree_passes` |
| lint-3 | `root.schema.json`: the unused bits of an ES384 key no longer checked (R6) | `the_repository_tree_passes` |
| lint-3 | `schema.rs`: `minLength` and `maxLength` count bytes, not scalar values (R3) | `the_repository_tree_passes` |
| fixture | `envelope.schema.json`: the envelope left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `envelope.schema.json`: a signature entry left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `protected-header.schema.json`: the protected header left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `bundle.schema.json`: the bundle left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `root.schema.json`: the root left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `root.schema.json`: `roles` left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `root.schema.json`: a signer table left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `root.schema.json`: a signer left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `root.schema.json`: `keys` left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `delegation.schema.json`: the delegation left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `snapshot.schema.json`: the snapshot left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `snapshot.schema.json`: `floor` left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `generation-file.schema.json`: the generation file left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `generation-file.schema.json`: the position of `trust` left open | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `profile.schema.json`: the profile closed to an unknown member | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `profile.schema.json`: a resource closed to an unknown member | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `root.schema.json`: `keys` no longer required in a signer | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `root.schema.json`: the ES384 key no longer required in `keys` | `every_fixture_gets_the_verdict_its_table_states` |
| members | `profile.schema.json`: a member `api_key` added to a resource | `no_schema_defines_a_member_for_a_secret_a_tool_key_a_tier_or_a_tool` (+1 more) |
| fixture | `payloads/fixtures/snapshot/`: a fixture added that the table does not list | `the_fixtures_on_disk_are_the_fixtures_of_the_table` |
| coverage | `coverage/0003/49.json`: rule 3 of record 0003 left `planned` | `the_shards_give_each_row_pair_and_rule_its_disposition_as_pinned` |
| fixture | `scalars.schema.json`: a Matrix server with a port of one digit bounded at 259 characters, not 255 | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `scalars.schema.json`: a Matrix server with a port of two digits bounded at 259 characters, not 256 | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `scalars.schema.json`: a Matrix server with a port of three digits bounded at 259 characters, not 257 | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `scalars.schema.json`: a Matrix server with a port of four digits bounded at 259 characters, not 258 | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `scalars.schema.json`: a Matrix server with a port of five digits bounded at 260 characters, not 259 | `every_fixture_gets_the_verdict_its_table_states` |
| lint-3 | `root.schema.json`: the second character of an ES384 key any of the alphabet, the first byte no longer 0x04 | `the_repository_tree_passes` |
| fixture | `format/fixtures/profile/`: a profile fixture added under the root of the containers | `each_schema_keeps_its_fixtures_under_the_root_of_its_kind` (+1 more) |
| fixture | `format/fixtures/profile/`: the same fixture added, and the document fixture of that name made invalid | `every_fixture_gets_the_verdict_its_table_states` (+2 more) |
| members | `profile.schema.json`: a member `access_code` added to a resource | `the_member_names_of_the_schemas_are_the_pinned_inventory` |

### The oracle of the test keys, run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| crypto | `crypto.rs`: a key whose control is missing skipped without a finding | `a_control_removed_is_red` |
| crypto | `crypto.rs`: a control that gives the failure outcome taken as verified | `a_flipped_byte_of_a_control_signature_is_red_for_each_algorithm` |
| crypto | `crypto.rs`: a triple's key found by its algorithm alone, not by its signer | `a_swapped_key_is_red` (+21 more) |
| crypto | `crypto.rs`: the public key an import gives no longer compared with the manifest's | `a_private_key_swapped_in_the_manifest_is_red` |
| crypto | `crypto.rs`: an import that fails no longer a finding | `a_private_key_that_does_not_load_is_a_finding_and_never_a_refused_signature` |
| crypto | `index.rs`: the pinned release `OpenSSL 3.5.` widened to `OpenSSL 3.` | `an_openssl_of_another_minor_could_not_judge` |
| crypto | `crypto.rs`: the failure line on standard output alone taken as a failed verification | `an_outcome_that_is_neither_success_nor_failure_could_not_judge` |
| crypto | `crypto.rs`: the failure line on standard output alone taken as a failed verification | `only_the_exact_outcomes_are_a_success_or_a_failure` (+1 more) |
| crypto | `crypto.rs`: a negative control that verifies counted as one that failed | `a_negative_control_that_verifies_could_not_judge` |
| crypto | `crypto.rs`: `not-judged` (length) accepted on a signature of the right length | `not_judged_on_a_well_formed_signature_is_red_and_its_twin_verifies` |
| crypto | `crypto.rs`: a signature of another length handed to OpenSSL under `fails` | `fails_on_a_signature_of_another_length_is_red_and_its_twin_is_not_judged` |
| crypto | `crypto.rs`: `fails` read as `verifies` | `a_flipped_signature_declared_fails_is_confirmed` (+2 more) |
| crypto | `crypto.rs`: the raw key no longer compared with the bytes asn1parse locates | `a_raw_key_that_is_not_the_located_bytes_is_red` |
| crypto | `crypto.rs`: the lines asn1parse prints no longer compared with the structure of the algorithm | `the_raw_key_is_the_bit_string_asn1parse_locates` |
| crypto | `crypto.rs`: the kid no longer compared with its derivation | `a_kid_off_its_derivation_is_red` |
| crypto | `crypto.rs`: a kid shared by two keys no longer a finding | `a_kid_shared_by_two_keys_is_red` |
| crypto | `crypto.rs`: a control's signing input no longer compared with its signer's entry | `a_control_signed_over_another_signers_payload_is_red` |
| crypto | `crypto.rs`: the golden envelope no longer compared with its rebuilt bytes | `the_golden_envelope_changed_by_one_byte_is_red` |
| crypto | `crypto.rs`: the golden payload segment no longer compared with its clear twin | `a_golden_segment_off_its_clear_twin_is_red` (+1 more) |
| crypto | `crypto.rs`: a golden signing input no longer compared with its segments | `a_golden_signing_input_off_its_segments_is_red` |
| crypto | `crypto.rs`: a file under keys/ no one names left unreported | `a_file_under_keys_no_one_names_is_red` |
| crypto | `key-manifest.schema.json`: `test_only` any boolean | `a_manifest_that_is_not_marked_test_only_is_red` |
| crypto | `crypto.rs`: the ML-DSA-87 failure line read with the function of ECDSA | `the_outcomes_are_the_committed_measure` (+1 more) |
| crypto | `crypto.rs`: `not-judged` (der-signature) accepted on R then S of 96 bytes | `each_not_judged_reason_is_held_to_its_declared_form` |
| crypto | `crypto.rs`: the DER form of a signature decided only off the length of R and S, a DER of 96 bytes read as R and S | `a_der_signature_of_96_bytes_is_not_judged_and_never_read_as_r_and_s` |
| crypto | `crypto.rs`: a judged triple on a DER of 96 bytes handed to OpenSSL as R and S | `a_der_signature_of_96_bytes_is_not_judged_and_never_read_as_r_and_s` |
| crypto | `crypto.rs`: the duplicate check left after the return of a `not-judged` triple | `a_not_judged_triple_declared_twice_is_red_and_counted_once` |
| crypto | `crypto.rs`: the findings of the walk of `conformance/` dropped | `a_symbolic_link_under_the_triples_is_red_for_the_member_alone` (+1 more) |
| crypto | `crypto.rs`: `not-judged` (compressed-point) accepted on an uncompressed prefix | `each_not_judged_reason_is_held_to_its_declared_form` |
| crypto | `crypto.rs`: a judged triple under a key file left unreported | `a_judged_triple_under_a_key_file_is_red` |
| crypto | `crypto.rs`: an issuer with fewer signers than the inventory gives accepted | `L` (+2 more) |
| crypto | `crypto.rs`: a signer of an issuer outside the inventory counted without a finding | `a_signer_of_an_issuer_outside_the_inventory_is_red` |
| crypto | `crypto.rs`: two signers per organisation in the inventory | `the_repository_keys_pass_and_the_member_says_what_it_judged` (+21 more) |
| crypto | `crypto.rs`: `example-org` dropped from the organisations of the inventory | `an_organisation_removed_is_red` (+20 more) |
| crypto | `crypto.rs`: one `snapshot` signer per test root in the inventory | `a_root_signer_removed_is_red` (+20 more) |
| crypto | `crypto.rs`: a DER INTEGER negative or padded with a zero accepted | `a_der_signature_is_walked_whole` (+3 more) |
| crypto | `crypto.rs`: bytes after the two INTEGERs of a DER signature accepted | `each_not_judged_reason_is_held_to_its_declared_form` |
| crypto | `crypto.rs`: the sequence length of a DER signature no longer compared with its body | `each_not_judged_reason_is_held_to_its_declared_form` |
| crypto | `crypto.rs`: a wrapped key whose BIT STRING holds another length than rule 2.1 accepted | `each_not_judged_reason_is_held_to_its_declared_form` |
| crypto | `crypto.rs`: a wrapped key recognised by its leading `0x30` alone | `each_not_judged_reason_is_held_to_its_declared_form` |
| crypto | `crypto.rs`: a triple declared twice judged and counted twice | `a_triple_declared_twice_is_judged_once_and_red` (+2 more) |
| crypto | `crypto.rs`: a judged triple over a signing input the oracle did not assemble (neither the key's control nor its golden entry) judged | `a_triple_over_an_input_the_oracle_did_not_assemble_is_red_until_54` (+1 more) |
| crypto | `crypto.rs`: a signer held for a vector accepted before #54 | `a_fourth_organisation_signer_held_for_a_vector_is_red` (+1 more) |
| crypto | `crypto.rs`: the key a wrapped key holds judged by its length alone, not its form | `each_not_judged_reason_is_held_to_its_declared_form` |
| crypto | `crypto.rs`: the schema-profile findings of the schemas the member loads dropped | `a_schema_outside_the_profile_is_red_for_the_member_alone` |
| crypto | `crypto.rs`: the identity of a verified control not recorded among the triples judged once | `a_control_declared_again_as_a_triple_is_red_and_not_judged_again` |
| crypto | `crypto.rs`: a failed `asn1parse` of a wrapped key taken as proof that the key is not wrapped | `a_wrapped_key_whose_parse_dies_by_a_signal_could_not_judge` |
| crypto | `crypto.rs`: every `asn1parse` run that is neither a listing nor its exact refusal classed as a refusal | `a_manifest_key_whose_parse_dies_by_a_signal_could_not_judge` |
| crypto | `crypto.rs`: every import run that is neither an import nor its exact refusal classed as a refusal | `an_import_that_dies_by_a_signal_could_not_judge` |
| crypto | `index.rs`: a zero exit of `openssl` with something on standard error taken as a success | `a_version_that_writes_on_its_standard_error_could_not_judge` (+1 more) |
| crypto | `crypto.rs`: any `068000xx` code and reason of `ASN1_get_object` taken as the refusal of `asn1parse` | `asn1parse_and_pkey_outcomes_are_read_exactly` |
| crypto | `crypto.rs`: any error line of the store taken as part of the refusal of an import | `asn1parse_and_pkey_outcomes_are_read_exactly` |
| crypto | `crypto.rs`: a refused import with no diagnostic line taken as a refusal | `asn1parse_and_pkey_outcomes_are_read_exactly` |
| crypto | `crypto.rs`: any text before `Error in encoding` taken as part of the refusal of `asn1parse` | `asn1parse_and_pkey_outcomes_are_read_exactly` |
| crypto | `crypto.rs`: a single zero byte of an INTEGER read as padding | `a_der_signature_is_walked_whole` |
| crypto | `index.rs`: a `version` with a line after it taken as the release | `a_version_with_a_line_after_it_could_not_judge` |
| crypto | `crypto.rs`: a zero exit of `asn1parse` taken as a listing whatever it printed | `asn1parse_and_pkey_outcomes_are_read_exactly` |
| crypto | `crypto.rs`: any input structure taken in the decoder line of a refused import | `asn1parse_and_pkey_outcomes_are_read_exactly` |
| crypto | `crypto.rs`: the contract schemas not loaded beside those of the format | `the_repository_keys_pass_and_the_member_says_what_it_judged` |
| crypto data | a committed control triple moved out of the tree | `the_repository_keys_pass_and_the_member_says_what_it_judged` (+19 more) |
| crypto data | one byte of a committed control signature flipped | `the_repository_keys_pass_and_the_member_says_what_it_judged` (+19 more) |
| crypto data | two committed private halves of one algorithm swapped | `the_repository_keys_pass_and_the_member_says_what_it_judged` (+21 more) |
| crypto data | one byte of the committed golden envelope flipped | `the_repository_keys_pass_and_the_member_says_what_it_judged` (+18 more) |
| crypto data | one byte of the golden ES384 signature flipped | `the_repository_keys_pass_and_the_member_says_what_it_judged` (+20 more) |
| gate | `Taskfile.yml`: `conformance:crypto` removed from `check` | `check_runs_its_members_in_order` (+3 more) |
| gate | `Taskfile.yml`: `conformance:crypto` runs `check` | `the_gate_tasks_run_their_guards` (+1 more) |
| lint-10 | `coverage.rs`: `conformance:crypto` no member of the guards a share may name | `the_repository_tree_passes` (+179 more) |

### The templates, the recipes and the generator (#54), run inside the sandbox

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `recipes.rs`: a template applied to its accept fixture no longer compared with the fixture's bytes | `a_literal_of_a_skeleton_changed_is_red` |
| lint-8 | `recipes.rs`: the assembled bytes of a pinned recipe no longer compared with the pinned file | `the_pinned_bytes_changed_by_one_byte_are_red` |
| lint-8 | `recipes.rs`: a payload segment no longer compared with the base64url of its clear twin | `a_malformed_segment_must_still_hold_its_clear_payload` |
| lint-8 | `recipes.rs`: a protected segment no longer compared with the base64url of its header literal | `a_protected_segment_off_its_header_literal_is_red` |
| lint-8 | `recipes.rs`: a declared signing input no longer compared with the template's | `a_declared_signing_input_other_than_the_templates_is_red` |
| lint-8 | `recipes.rs`: the `typ` of a header literal no longer held to the document kinds of the key's role | `a_key_that_signs_outside_its_signer_and_role_is_red` |
| lint-8 | `recipes.rs`: the `kid` of a header literal no longer held to the key's | `a_key_that_signs_outside_its_signer_and_role_is_red` |
| lint-8 | `recipes.rs`: a key held for a negative accepted in a recipe that vector does not assemble | `a_key_held_for_a_negative_signs_for_that_vector_alone` |
| lint-8 | `recipes.rs`: a root slot's payload accepted whatever its `kind` | `a_root_of_another_kind_is_red` |
| lint-8 | `recipes.rs`: a root literal no longer compared with the fingerprint of its root payload | `a_root_literal_off_its_fingerprint_is_red` |
| lint-8 | `recipes.rs`: a segment of another form accepted without a `slot-form` operation | `a_segment_of_another_form_is_red_unless_an_operation_names_it` |
| lint-8 | `recipes.rs`: a file under `segments/` that no recipe names accepted | `a_segment_no_recipe_names_is_red` |
| lint-8 | `recipes.rs`: an operation without its fixture, or a fixture without its operation, accepted | `an_operation_without_its_fixture_is_red` |
| lint-7 | `recipes.rs`: a recipe of two entries or more accepted without `permutation_of` | `a_recipe_without_its_sibling_or_with_one_in_the_same_order_is_red` |
| lint-7 | `recipes.rs`: a sibling's entries compared in the same order, not the reverse | `the_recipes_of_the_repository_pass_and_the_lint_says_what_it_judged` |
| lint-8 | `recipes.rs`: the declared length of an `assemble` input no longer compared with its recipe's | `an_assembled_input_off_its_recipe_is_red` |
| lint-8 | `recipes.rs`: the declared digest of an `assemble` input no longer compared with its recipe's | `an_assembled_input_off_its_recipe_is_red` |
| lint-8 | `lint.rs`: the fingerprint of a root of `build.json` no longer compared with its payload's SHA-384 | `a_build_off_its_root_is_red` |
| lint-8 | `lint.rs`: a root of `build.json` accepted whatever its `kind` | `a_build_off_its_root_is_red` |
| lint-3 | `lint.rs`: a container vector's fixture taken as of its class whatever it is | `a_container_fixture_of_its_class_passes_and_another_is_red` |
| lint-4 | `recipes.rs`: a slot of the twin's recipe that differs taken as equal | `a_twin_whose_second_segment_differs_is_red` |
| crypto | `crypto.rs`: the entries of the recipes collected and not judged | `a_flipped_byte_of_a_golden_signature_is_red` |
| crypto | `crypto.rs`: a triple file over a recipe entry's input refused, the recipe inputs left out of what the member assembles | `a_flipped_signature_declared_fails_is_confirmed` |
| crypto | `crypto.rs`: an entry two recipes share judged red the second time, not once | `the_copy_as_made_passes` |
| crypto | `crypto.rs`: a signer held for a vector counted in its issuer's inventory | `a_signer_held_for_a_vector_is_outside_the_inventory_and_has_keys_of_its_own` |
| crypto | `recipes.rs`: the byte `0x2E` dropped from the signing input an entry declares | `the_copy_as_made_passes` |
| crypto | `crypto.rs`: the recipes' entries judged after the triple files, so that a triple file that declares one again is not the duplicate | `a_triple_declared_twice_is_judged_once_and_red` |
| lint-8 | `assembled.rs`: the separator between two members of an object no longer written | `a_filled_skeleton_is_written_with_its_literals` |
| lint-8 | `assembled.rs`: an array entry repeated left as it was | `each_operation_edits_the_tree_at_its_place` |
| generator | `generate.py`: ML-DSA-87 signed with the context `equipage` | `conformance:crypto` on the generated tree: 14 entries declared `verifies` give the exact failure |
| generator | `generate.py`: the decoded payload signed in place of its segment | `conformance:crypto` on the generated tree: 28 entries give the exact failure |
| generator | `generate.py`: the byte `0x2E` dropped from the signing input | `conformance:crypto` on the generated tree: 28 entries give the exact failure |
| generator | `generate.py`: the DER `Ecdsa-Sig-Value` left as the ES384 signature, its length check removed | `conformance:crypto` on the generated tree: 14 ES384 entries red as DER signatures declared `verifies` |
| lint-8 | `recipes.rs`: a key held for one negative accepted when another vector assembles its recipe too | `a_key_held_for_a_negative_and_assembled_by_another_vector_is_red` |
| lint-8 | `lint.rs`: a root of `build.json` no longer validated against the root schema | `a_build_off_its_root_is_red` |
| lint-8 | `recipes.rs`: the payload of a root slot no longer validated against the root schema | `a_root_slot_that_is_no_root_document_is_red` |
| schema | `verify/bundle/expect.schema.json`: `authentic` without its organisation and versions accepted | `the_expectations_of_the_verify_operations_hold_their_shape` |
| schema | `verify/table/expect.schema.json`: a table of a profile accepted as a document | `the_expectations_of_the_verify_operations_hold_their_shape` |
| data | `payloads/org-a/profile.json`: a required member removed | `the_payloads_of_the_base_bundles_validate_against_their_schemas` |
| generator | `generate.py`: the `typ` of an envelope no longer checked against its payload's `schema` | the generator over a plan that signs the root of `test-root-1` under the delegation `typ`: refused, and with the check removed signed and accepted by the gate |
| lint-7 | `relational.rs`: a vector of two signature entries or more accepted without `permutation_of` | `a_vector_of_two_entries_without_its_sibling_is_red` |
| lint-7 | `relational.rs`: two siblings that assemble the same recipes accepted | `siblings_that_assemble_the_same_recipe_are_red` |
| lint-7 | `relational.rs`: two recipes at one place of two siblings taken as siblings whatever they are | `siblings_that_assemble_unrelated_recipes_are_red` |
| lint-8 | `recipes.rs`: a held key's recipe refused when its negative's sibling in the other order assembles it | `a_key_held_for_a_negative_also_serves_its_sibling_in_the_other_order` |
| schema | `verify/table/input.schema.json`: a delegation's table accepted with the role of a root | `the_input_of_verify_table_binds_its_document_and_role` |
| generator | `generate.py`: a payload whose `schema` is no string no longer refused | the generator over a plan whose snapshot of `org-a` has `"schema": []`: refused by name, and with the check removed dead on a `TypeError` |
| lint-7 | `relational.rs`: an input of two entries or more that a sibling leaves in its order accepted | `a_sibling_that_leaves_one_input_of_two_entries_in_its_order_is_red` |
| lint-7 | `relational.rs`: an input of fewer than two entries that a sibling changes accepted | `a_sibling_that_changes_an_input_of_fewer_than_two_entries_is_red` |
| lint-8 | `template.schema.json`: a template whose entries may be none accepted | `a_template_of_no_entry_at_least_is_red` |
| generator | `generate.py`: the plan no longer checked for its shape before signing | the generator over a plan whose envelope of `org-a`'s snapshot has no `typ`: refused by name, and with the check removed dead on a `KeyError` |
| lint-4 | `recipes.rs`: a twin pair that holds a free-shape recipe compared by its slots alone | `a_twin_pair_that_holds_a_free_shape_recipe_is_refused_until_56` |
| lint-7 | `recipes.rs`: the sibling of a free-shape recipe compared by its entries before the operation | `a_sibling_pair_of_free_shape_recipes_is_refused_until_56` |
| generator | `generate.py`: a `$signer` that is no string no longer refused | the generator over a plan whose delegation of `org-b` lists `{"$signer": []}`: refused by name, and with the check removed dead on a `TypeError` |
| generator | `generate.py`: a payload path that climbs out of the output directory no longer refused | the generator over a plan that writes `payloads/../../gen-escaped.json`: refused by name, and with the check removed the file written outside the output directory |

### The wire types, the schemas of the view, the consent entry and the identity input, the endpoint grammars and the operation schemas (#50), edited by hand

Each mutation is an edit of a type attribute, a vocabulary word, a schema or a registry file, restored byte for byte after its run: none starts a program, touches a path or reads a home directory, so none runs under `sandbox:run` (record 0007, section 6, rule 7, last sentence). Tests are `tests/wire.rs`, `tests/schemas.rs` and `tests/lint.rs` of the conformance crate, and the unit tests of the contract crate.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| wire | `view.rs`: `present` removed from `Resource.notice` | `a_required_nullable_member_is_never_read_from_its_absence` (+1 more) |
| wire | `verdict.rs`: `present` removed from `Verdict.cause` | `a_required_nullable_member_is_never_read_from_its_absence` (+1 more) |
| wire | `consent.rs`: `present` removed from `ConsentEntry.notice` | `a_required_nullable_member_is_never_read_from_its_absence` (+1 more) |
| wire | `consent.rs`: `deny_unknown_fields` removed from `ConsentEntry` | `an_unknown_member_is_ignored_by_the_view_and_refused_in_a_consent_entry` (+1 more) |
| wire | `consent.rs`: `deny_unknown_fields` removed from `ConsentOrganisation` | `an_unknown_member_is_ignored_by_the_view_and_refused_in_a_consent_entry` (+1 more) |
| wire | `consent.rs`: `deny_unknown_fields` removed from `NoticeRef` | `an_unknown_member_is_ignored_by_the_view_and_refused_in_a_consent_entry` (+1 more) |
| wire | `identity.rs`: `deny_unknown_fields` removed from `Identity` | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `identity.rs`: the variant `email_domain` renamed `email` | `the_identity_forms_are_the_words_of_the_vocabulary` (+2 more) |
| wire | `view.rs`: the `schema` tag turned into a `String`, the comparison with its own major removed | `the_view_accepts_its_own_major_only` (+1 more) |
| wire | `view.rs`: the member `slug` removed from `Resource` | `a_known_accept_fixture_validates_and_round_trips_to_an_equal_value` (+2 more) |
| wire | `view.rs`: `skip_serializing_if` removed from `Role.effort` | `an_optional_member_absent_stays_absent` (+2 more) |
| wire | `view.rs`: `deny_unknown_fields` added to `Resolved` | `a_forward_fixture_is_accepted_and_every_known_member_survives` |
| wire | `view.rs`: `deny_unknown_fields` added to `Resource` | `a_forward_fixture_is_accepted_and_every_known_member_survives` |
| wire | `vocab.rs`: the word `expired` of `ValidityState` spelt `lapsed` | `a_verdict_of_each_state_round_trips` (+3 more) |
| wire | `vocab.rs`: the word `expired` of `ValidityState` spelt `lapsed`, in the contract crate | `the_names_of_answer_b2_are_confirmed_and_an_unknown_word_fails` |
| wire | `vocab.rs`: the word `absent` of `IdentityKind` spelt `none` | `the_identity_forms_are_the_words_of_the_vocabulary` |
| schema | `resolved.schema.json`: the grammar of a report's code widened to capitals and dashes | `every_fixture_gets_the_verdict_its_table_states` |
| data | `resolved/accept-catalogue.json`: a report written with `chain_mismatch`, a code of another class | `the_schema_enumerations_are_the_words_of_the_vocabularies` |
| schema | `profile.schema.json`: `null` added to the efforts, which the view's roles reach by `$ref` | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `profile.schema.json`: a role's `limits` no longer typed as an object | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `scalars.schema.json`: the last segment of a root allowed to be `v1` | `every_fixture_gets_the_verdict_its_table_states` |
| lint-3 | `scalars.schema.json`: the last segment of a root allowed to be `v1` | `endpoint-root.json`: two rows red |
| fixture | `scalars.schema.json`: the port 443 allowed in an origin | `every_fixture_gets_the_verdict_its_table_states` |
| lint-3 | `scalars.schema.json`: the port 443 allowed in an origin | `endpoint-origin.json`: one row red |
| lint-3 | `scalars.schema.json`: the bound of a root raised from 1 024 to 1 025 characters | `endpoint-root.json`: one row red |
| fixture | `consent.schema.json`: the notice object opened | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `consent.schema.json`: the organisation object opened | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `consent.schema.json`: the entry opened at the top | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `resolved.schema.json`: `superseded` accepted with a cause | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `resolved.schema.json`: `superseded` accepted with no cause | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `resolved.schema.json`: `release` accepted as a cause | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `resolved.schema.json`: `cause` no longer required of a verdict | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `resolved.schema.json`: `notice` no longer required of a resource | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `resolved.schema.json`: the `const` of `schema` removed | `every_fixture_gets_the_verdict_its_table_states` |
| fixture | `resolved.schema.json`: the view closed | `every_fixture_gets_the_verdict_its_table_states` |
| members | `resolved.schema.json`: the property `slug` removed | `the_member_names_of_the_schemas_are_the_pinned_inventory` (+1 more) |
| fixture | `identity.schema.json`: the stated absence allowed to carry a value | `every_fixture_gets_the_verdict_its_table_states` |
| lint-6 | `constants.json`: `superseded` dropped from the vocabulary `validity_state` | `the_repository_tree_passes` |
| lint-6 | `contracts.json`: the schema name of the identity row altered | `the_repository_tree_passes` |
| lint-1 | `index.rs`: `wire` removed from the index roots | `the_repository_tree_passes` |
| schema | `resolve/expect.schema.json`: the view of a vector no longer closed, so `core_version` may be pinned | `the_input_and_expectation_of_resolve_hold_their_shape` |
| schema | `resolve/input.schema.json`: the input left open, so a bundle may be handed in | `the_input_and_expectation_of_resolve_hold_their_shape` |
| schema | `endpoint.canonical/expect.schema.json`: `endpoint_not_canonical` accepted as its refusal | `the_operations_on_the_endpoint_hold_their_shape` |
| schema | `endpoint.canonical/expect.schema.json`: the canonical endpoint no longer judged by the wire endpoint | `the_operations_on_the_endpoint_hold_their_shape` |
| schema | `endpoint.equal/expect.schema.json`: a third input named in a refusal | `the_operations_on_the_endpoint_hold_their_shape` |
| lint-10 | `lint.rs`: the point of the miniature spelt `Z8` while two tests name `Z9` | `an_open_entry_passes_on_a_row_written_without_spaces_or_with_more` (+1 more) |
| lint-10 | `lint.rs`: the helper `with_rule_open_on` writing a planned entry in place of an open one | `an_open_entry_on_a_point_record_0007_no_longer_lists_is_red` |
| lint-10 | `coverage.rs`: the check of an `open` entry inverted, a listed point refused | `an_open_entry_on_a_point_record_0007_still_lists_passes` (+3 more) |

### The applied record, the answer of `bind`, the answers of the host operations, the consent record and their operation schemas (#51), edited by hand

Each mutation is an edit of a type attribute, a vocabulary word, a schema, a registry file or a branch of the lint, restored byte for byte after its run (the file's bytes compared with those saved before): none starts a program, touches a path or reads a home directory, so none runs under `sandbox:run` (record 0007, section 6, rule 7, last sentence). Tests are `tests/wire.rs`, `tests/schemas.rs` and `tests/lint.rs` of the conformance crate, its unit tests, and the unit tests of the contract crate.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| wire | `applied.rs`: `deny_unknown_fields` removed from `AppliedRecord` | `an_unknown_member_is_refused_at_every_closed_depth_of_the_documents_of_51` (+1 more) |
| wire | `position.rs`: `deny_unknown_fields` removed from `ClosedPosition` | `an_unknown_member_is_refused_at_every_closed_depth_of_the_documents_of_51` (+1 more) |
| wire | `binding.rs`: `deny_unknown_fields` removed from `Binding` | `an_unknown_member_is_refused_at_every_closed_depth_of_the_documents_of_51` (+1 more) |
| wire | `binding.rs`: `deny_unknown_fields` removed from `Anchor` | `an_unknown_member_is_refused_at_every_closed_depth_of_the_documents_of_51` (+1 more) |
| wire | `consent.rs`: `deny_unknown_fields` removed from `ConsentRecord` | `an_unknown_member_is_refused_at_every_closed_depth_of_the_documents_of_51` (+1 more) |
| wire | `applied.rs`: `AppliedFormat` accepts any unsigned integer | `the_applied_record_accepts_its_own_format_only` (+1 more) |
| wire | `read.rs`: `present` removed from `ReadAnswer.applied` | `a_required_nullable_member_of_an_answer_is_never_read_from_its_absence` |
| wire | `read.rs`: `present` removed from `ReadAnswer.generation` | `a_required_nullable_member_of_an_answer_is_never_read_from_its_absence` (+1 more) |
| wire | `read.rs`: `present` removed from `Continuity.renewal` | `a_required_nullable_member_of_an_answer_is_never_read_from_its_absence` (+1 more) |
| wire | `admission.rs`: `present` removed from `AdmissionAnswer.applied_verdict` | `a_required_nullable_member_of_an_answer_is_never_read_from_its_absence` |
| wire | `binding.rs`: the variant `declared` renamed `declare` | `the_forms_of_the_answer_of_bind_are_the_words_of_the_vocabularies` (+2 more) |
| wire | `vocab.rs`: the word `in-sync` of `ContinuityClass` spelt `in_sync` | `the_schema_words_of_the_answers_are_the_words_of_the_vocabularies` (+4 more) |
| wire | `vocab.rs`: the word `in-sync` spelt `in_sync`, in the contract crate | `the_names_of_answer_b2_are_confirmed_and_an_unknown_word_fails` |
| wire | `vocab.rs`: the word `conflict` added to `ContinuityClass` | `the_closed_sets_of_the_answers_refuse_an_unknown_word` (+2 more) |
| wire | `read.rs`: `deny_unknown_fields` added to `ReadAnswer` | `a_forward_fixture_is_accepted_and_every_known_member_survives` |
| wire | `publication.rs`: `deny_unknown_fields` added to `PublicationAnswer` | `a_forward_fixture_is_accepted_and_every_known_member_survives` |
| wire | `admission.rs`: `deny_unknown_fields` added to `WireDestination` | `a_forward_fixture_is_accepted_and_every_known_member_survives` |
| wire | `position.rs`: the member `delegation_version` of `ClosedPosition` renamed `delegation_number` on the wire | `the_three_positions_hold_the_same_six_members_with_the_same_grammars` (+3 more) |
| vocab | `vocab.rs`: the word `declared` of `BindAnswer` spelt `declare` | `the_names_of_answer_b2_are_confirmed_and_an_unknown_word_fails` |
| vocab | `vocab.rs`: the word `unchanged` of `PublicationOutcome` spelt `same` | `the_schema_words_of_the_answers_are_the_words_of_the_vocabularies` (+2 more) |
| vocab | `vocab.rs`: the word `present` of `ReadOutcome` spelt `stored` | `a_known_accept_fixture_validates_and_round_trips_to_an_equal_value` (+3 more) |
| schema | `applied-record.schema.json`: the record opened (`additionalProperties` false to {}) | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `applied-record.schema.json`: the position opened | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `bind-answer.schema.json`: the anchor opened | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `applied-record.schema.json`: the `const` 1 of `applied_format` turned into any integer | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `bind-answer.schema.json`: `maxProperties` 1 removed from the declared form | `every_fixture_gets_the_verdict_its_table_states` (+1 more) |
| schema | `publication-answer.schema.json`: `first_import` false removed from the unchanged form | `every_fixture_gets_the_verdict_its_table_states` (+1 more) |
| schema | `publication-answer.schema.json`: `validity` pointed at the applied verdict, which allows superseded | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `read-answer.schema.json`: `conflict` added to the classes of the continuity | `every_fixture_gets_the_verdict_its_table_states` (+1 more) |
| schema | `read-answer.schema.json`: `conflict` added to the classes of the continuity | `the_schema_words_of_the_answers_are_the_words_of_the_vocabularies` |
| schema | `read-answer.schema.json`: the absent form allowed a generation | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `read-answer.schema.json`: the applied form allowed a null generation (F3) | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `read-answer.schema.json`: the applied form allowed a null validity (F3) | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `admission-answer.schema.json`: the sendable verdict replaced by the applied verdict, which allows expired | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `consent-record.schema.json`: the record opened | `every_fixture_gets_the_verdict_its_table_states` |
| schema | `consent-record.schema.json`: `uniqueItems` removed from `data_classes` (F13) | `every_fixture_gets_the_verdict_its_table_states` (+1 more) |
| schema | `bind-answer.schema.json`: the grammar of a matrix_server anchor widened to any string | `every_fixture_gets_the_verdict_its_table_states` |
| members | `consent-record.schema.json`: the member `given_at` renamed `given` | `the_member_names_of_the_schemas_are_the_pinned_inventory` (+2 more) |
| never | `admission-answer.schema.json`: a member `validity` placed under the destination (F11) | `no_schema_defines_a_member_for_a_secret_a_tool_key_a_tier_or_a_tool` (+1 more) |
| never | `publication-answer.schema.json`: the member `validity` renamed `candidate`, its allowed place left stale | `no_schema_defines_a_member_for_a_secret_a_tool_key_a_tier_or_a_tool` (+2 more) |
| operations | `state/import/input.schema.json`: the stated absence widened to any identity | `import_admit_and_apply_hold_the_stated_absence_and_bind_holds_an_identity` |
| operations | `admit/input.schema.json`: the stated absence widened to any identity | `import_admit_and_apply_hold_the_stated_absence_and_bind_holds_an_identity` |
| operations | `state/apply/input.schema.json`: the stated absence widened to any identity | `import_admit_and_apply_hold_the_stated_absence_and_bind_holds_an_identity` |
| operations | `host-operations.schema.json`: `tree` no longer required in a publication | `every_state_expectation_gives_the_tree_it_leaves_refusals_included` |
| operations | `publication-answer.schema.json`: step 4 added to the steps of `state_io_detail` | `the_state_io_detail_of_the_schema_is_the_one_the_refusal_type_writes` (+1 more) |
| operations | `publication-answer.schema.json`: `uncertain` at step 8 widened to any boolean | `the_state_io_detail_of_the_schema_is_the_one_the_refusal_type_writes` (+1 more) |
| operations | `state/read/expect.schema.json`: the refusal of a publication, its object of `state_io` with it, accepted | `the_object_of_state_io_is_the_refusal_of_a_publication_alone` |
| operations | `consent.cover/expect.schema.json`: the refusal accepting any code | `consent_cover_refuses_with_consent_required_and_the_entry_alone` |
| operations | `state/read/input.schema.json`: `applied` no longer required (F2) | `every_state_input_holds_the_applied_record_or_null_and_admit_a_record` (+1 more) |
| operations | `bind/input.schema.json`: the admission form accepting a null record (F4) | `bind_holds_one_form_per_entry_point` |
| operations | `state/read/input.schema.json`: the organisation held to the identifier grammar (F12) | `the_organisation_of_a_state_input_is_a_raw_string_the_state_layer_judges` (+1 more) |
| operations | `state/verdict/input.schema.json`: the organisation given a `minLength`, apart from the two other inputs of org status | `the_three_operations_of_org_status_share_one_input` (+1 more) |
| operations | `admit/expect.schema.json`: the sendable verdict replaced by the applied verdict, which allows expired | `the_expectations_of_admit_and_of_the_reads_hold_their_forms` |
| operations | `state/tree/expect.schema.json`: the read replaced by the class of `state/continuity` | `state_tree_takes_the_input_of_an_import_or_of_a_read_and_answers_one_of_three` (+2 more) |
| lint-6 | `constants.json`: the word `ahead` dropped from `continuity_class` | `the_repository_tree_passes` |
| lint-6 | `contracts.json`: the schema `bind-answer.schema.json` of `applied_format 1` named `bind.schema.json` | `the_repository_tree_passes` |
| lint-6 | `registries.rs`: the detail of `consent_required` rendered null | `the_repository_tree_passes` |
| lint-6 | `registries.rs`: an expected detail of `consent_required` accepted whatever the consent schema says | `the_detail_of_consent_required_is_a_consent_entry` |
| lint-10 | `coverage.rs`: the one pair of `consent_required` defined with a null detail | `the_repository_tree_passes` |
| lint-10 | `coverage.rs`: the one pair of `consent_required` defined with a null detail, in the crate | `an_entry_of_consent_required_covers_its_one_pair` |
| lint-10 | `coverage.rs`: an entry of `consent_required` no longer covers its pair | `an_entry_of_consent_required_covers_its_one_pair` |
| lint-11b | `applied-record.schema.json`: the position pointed at the generation file's, whose `x-provisional` marks R1 and R7 it then reached | `the_repository_tree_passes` (the pinned states) |
| lint-1 | `lint.rs`: a byte input judged by `b64u` and `assemble` alone, `file` beside them uncounted | `a_file_byte_input_beside_another_form_is_red` |
| lint-1 | `vector.schema.json`: the form `file` given a second required member | `a_file_byte_input_named_in_clear_passes` |
| lint-9 | `lint.rs`: the check that the index holds a `file` input removed | `a_file_byte_input_the_index_does_not_hold_is_red` |
| lint-9 | `lint.rs`: the check that `clear` names a `file` input disabled | `a_file_byte_input_not_named_in_clear_is_red` |
| lint-9 | `lint.rs`: the check that a `file` input lies under `payloads/` disabled | `a_file_byte_input_outside_payloads_is_red` |
| detail | `code.rs`: `consent_required` carrying no detail | `the_codes_of_answer_b1_are_named_and_none_waits` (+2 more) |
| detail | `refusal.rs`: a detail holding the members of both objects read as an entry | `a_detail_of_consent_required_off_the_entry_fails` |
| detail | `refusal.rs`: a missing notice of an entry read as null | `a_detail_of_consent_required_off_the_entry_fails` |
| detail | `refusal.rs`: the arm that reads an entry for `consent_required` removed | `the_detail_of_consent_required_is_the_entry_no_consent_covers` |
| lint-9 | `lint.rs`: the check that a `file` input is named in `clear` with a contract schema disabled (review F1) | `a_file_byte_input_judged_by_a_schema_of_the_format_is_red` |
| lint-9 | `lint.rs`: the check that an `applied` file input is named with the applied-record schema disabled (review F1) | `an_applied_record_judged_by_another_contract_schema_is_red` |
| lint-3 | `lint.rs`: a vector of the `bytes` layer returning before its carried files are judged (review F1) | `the_file_a_byte_input_carries_is_judged_on_the_bytes_layer_too` |
| lint-3 | `lint.rs`: the entries of `clear` of a `bytes` vector all skipped, a carried file included (review F1) | `the_file_a_byte_input_carries_is_judged_on_the_bytes_layer_too` |
| lint-1 | `lint.rs`: `byte_inputs` adding every object of the input that holds `b64u`, `assemble` or `file`, the recursive search (review F3) | `an_object_that_is_no_byte_input_is_never_judged_as_one` |
| schema | `schema.rs`: a `oneOf` branch noting its marks into the caller's log even when it does not match (review F3) | `a_mark_notes_the_places_a_definition_judges_through_the_branches_that_match` |
| schema | `schema.rs`: a `$ref` to the marked definition no longer noted (review F3) | `a_mark_notes_the_places_a_definition_judges_through_the_branches_that_match` |
| lint-1 | `schema.rs`: a `$ref` to the marked definition no longer noted, so no byte input is found (review F3) | `a_byte_input_that_is_not_canonical_base64url_is_red` |
| operations | `state/tree/pair.schema.json`: the input of a read paired with every answer of `state/tree` (review F2) | `state_tree_pairs_each_form_of_its_input_with_the_answers_of_that_form` |
| lint-1 | `lint.rs`: the pair schema of an operation never judged (review F2) | `the_pair_schema_of_an_operation_judges_its_input_and_expectation_together` |
| lint-8 | `lint.rs`: the assembled definition dropped from `BYTES_DEFINITIONS`, so a bundle is no byte input (review round 2 F1) | `a_bundle_input_is_a_byte_input_whose_recipe_digest_and_length_are_checked` |
| format | `host-operations.schema.json`: the bundle written again as its own definition, without the assembled one (review round 2 F1) | `every_definition_that_holds_a_byte_form_is_one_the_lint_marks` |
| format | `verify/primitive/input.schema.json`: the key written as its own `b64u` object (review round 2 F1) | `every_definition_that_holds_a_byte_form_is_one_the_lint_marks` |
| lint-9 | `lint.rs`: `judges_at_its_root` taking `$comment` and `$defs` for root keywords (review round 2 F2) | `a_file_byte_input_judged_by_a_contract_schema_of_definitions_only_is_red` |
| lint-9 | `lint.rs`: the pinned schema of the `applied` carrier keyed on another member (review round 2 F2) | `an_applied_record_judged_by_another_contract_schema_is_red` |
| format | `host-operations.schema.json`: the bundle written as a closed `{ file }` whose pattern is `^payloads(/…)+$` (review round 3 F1) | `every_definition_that_holds_a_byte_form_is_one_the_lint_marks` (+2 more) |
| lint-9 | `lint.rs`: `judges_at_its_root` accepting a root `minLength` (review round 3 F2) | `a_file_byte_input_judged_by_a_contract_schema_of_definitions_only_is_red` |
| lint-9 | `lint.rs`: a root `oneOf` accepted when any branch, not every branch, is an object (review round 3 F2) | `the_contract_schemas_of_documents_judge_an_object_at_their_root` |
| lint-9 | `lint.rs`: an object root accepted without its `additionalProperties` (review round 3 F2) | `the_contract_schemas_of_documents_judge_an_object_at_their_root` |
| lint-9 | `lint.rs`: a carried file at any role taken for the pinned `applied` role (review round 4 F2) | `a_file_byte_input_in_a_role_with_no_pinned_schema_is_red` |
| lint-9 | `lint.rs`: the pinned schema accepted once loaded, whatever its root judges (review round 4 F2) | `a_pinned_schema_that_judges_no_object_is_red` |
| lint-9 | `lint.rs`: the schema `clear` names for a pinned role no longer compared with the pinned one (review round 4 F2) | `an_applied_record_judged_by_another_contract_schema_is_red` |

### The two endpoint hosts of the allow-list (#63), edited by hand

Each mutation is an edit of the shipped `xtask/public-hosts.txt`, restored byte for byte after its run. The tests read the file through `include_str!` and start no program, touch no path and read no home directory, so none runs under `sandbox:run` (record 0007, section 6, rule 7, last sentence). The tests are the unit tests of `xtask/src/public.rs`.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| allow-list | `public-hosts.txt`: the entry `example` removed | `the_shipped_allow_list_allows_the_two_endpoint_hosts_and_no_neighbour` |
| allow-list | `public-hosts.txt`: the entry `llm.example.1` removed | `the_shipped_allow_list_allows_the_two_endpoint_hosts_and_no_neighbour` |
| allow-list | `public-hosts.txt`: `test` added as an exact entry | `the_shipped_allow_list_stays_narrow` (+1 more) |
| allow-list | `public-hosts.txt`: the digits entry widened to `*.example.1`, its sibling `api.example.1` allowed | `the_shipped_allow_list_allows_the_two_endpoint_hosts_and_no_neighbour` |

### The corpora, their mapping and the shapes of a failed verification (#55), run inside the sandbox

The 21 rows of the first table ran on the code as it stands, each inside `task -x sandbox:run`, on one copy of the workspace per row (`crates`, `conformance`, `xtask`, the manifests), its crates.io packages read from the vendored directory: one exact text replacement matched exactly once, the named test run alone, and the panic's line read in the copy: each starts an `assert!` or `assert_eq!`. They start the real `openssl`, so none runs outside the sandbox. The tests are `tests/corpora.rs` (the built binary over a copy of `corpora/`, files hard-linked, and doubles of `openssl` in front of the real one) and the unit tests of `crypto.rs` and `crypto/corpora.rs`.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| agreement | `corpora.rs`: a disagreement counted as an agreement and not listed | `a_signature_made_with_a_context_is_expected_refused` |
| agreement | `corpora.rs`: an outcome that is neither the exact success nor an exact failure counted as an agreement | `a_tool_error_is_not_a_refusal` |
| mapping | `corpora.rs`: the check of the class sequence skipped | `a_signature_made_with_a_context_is_expected_refused` |
| mapping | `corpora.rs`: a pinned count compared with `>` only | `a_moved_count_is_a_finding` |
| mapping | `corpora.rs`: the finding for a source the mapping lacks skipped | `a_whole_source_removed_with_its_files_is_a_finding` |
| mapping | `corpora.rs`: the selector `context-not-empty` made false | `the_corpora_agree_case_by_case_and_the_member_says_what_it_judged` |
| mapping | `corpora.rs`: a case outside pure mode read from `preHash` alone, `internal` ignored | `the_corpora_agree_case_by_case_and_the_member_says_what_it_judged` |
| mapping | `corpora.rs`: `acceptable`, or any word, read as a valid result | `a_result_that_is_neither_valid_nor_invalid_is_no_case` |
| identity | `corpora.rs`: the SHA-384 of a copied file not compared | `one_changed_byte_of_a_copied_file_is_red` |
| identity | `corpora.rs`: the files under `corpora/` that the pins do not name not reported | `a_file_the_inventory_does_not_name_is_a_finding` |
| identity | `corpora.rs`: the pinned files that `corpora/` lacks not reported | `a_whole_source_removed_with_its_files_is_a_finding` |
| identity | `corpora.rs`: the commit of a source record not compared with its pin | `a_source_record_is_held_to_its_schema_and_to_its_pin` |
| controls | `corpora.rs`: the key's own valid case taken as verified whatever it gave | `a_key_whose_own_valid_case_does_not_verify_judges_nothing_under_it` |
| controls | `corpora.rs`: the negative control of the `dgst` form not read | `the_dgst_form_needs_its_own_controls` |
| key load | `corpora.rs`: any outcome taken for the failure to load a key | `a_key_whose_own_valid_case_does_not_verify_judges_nothing_under_it` |
| key load | `crypto.rs`: `is_key_load_failure` accepts three lines or more | `a_failure_to_load_a_key_is_the_three_lines_measured_and_no_other` |
| command form | `corpora.rs`: an empty message sent to `pkeyutl -rawin` | `the_corpora_agree_case_by_case_and_the_member_says_what_it_judged` |
| classifier | `crypto.rs`: the range shape of ES384 unanchored at its start | `a_failed_es384_verification_has_three_measured_shapes_and_no_other` |
| classifier | `crypto.rs`: the range shape of ES384 changed to another text | `the_corpora_agree_case_by_case_and_the_member_says_what_it_judged` |
| classifier | `crypto.rs`: `classify_dgst` accepts more error lines than measured | `dgst_verify_is_read_by_its_own_exact_classifier` |
| conversion | `crypto.rs`: R and S swapped when the DER of an ES384 signature is built | `the_corpora_agree_case_by_case_and_the_member_says_what_it_judged` |

A second round (exact streams, physical keys, one entry per identity) added 11 rows, run as the first table's, each in `task -x sandbox:run` on a fresh copy of the workspace:

| rule | mutation applied | test that went red |
| --- | --- | --- |
| exact stream | `crypto.rs`: `exact_lines` reads the standard error with `str::lines`, which strips a carriage return | `a_stream_with_carriage_returns_or_no_final_newline_is_no_exact_outcome` |
| exact stream | the same, through the load probe of the four cases | `a_failure_to_load_a_key_with_carriage_returns_is_no_failure_to_load` |
| exact stream | the same, through the `dgst` form of the empty messages | `a_dgst_failure_with_carriage_returns_is_no_exact_failure` |
| exact stream | `crypto.rs`: the ES384 failure line of `classify` ends in `\r?\n` | `a_stream_with_carriage_returns_or_no_final_newline_is_no_exact_outcome` |
| keys | `corpora.rs`: a key interned by its group, not by its raw bytes | `the_corpora_agree_case_by_case_and_the_member_says_what_it_judged` |
| keys | `corpora.rs`: the own valid case placed after the other cases of its key | `the_own_valid_case_of_a_key_leads_whatever_the_order_of_the_files` |
| keys | `corpora.rs`: the own valid case chosen by file order, not by (source, tcId) | `the_own_valid_case_of_a_key_leads_whatever_the_order_of_the_files` |
| identity | `corpora.rs`: a second entry of a source of the mapping not reported | `a_second_entry_of_a_source_or_of_a_file_is_a_finding` |
| identity | `corpora.rs`: the number of sources not held to the pins | `a_second_entry_of_a_source_or_of_a_file_is_a_finding` |
| identity | `corpora.rs`: a second entry of a file of a source record not reported | `a_second_entry_of_a_source_or_of_a_file_is_a_finding` |
| identity | `corpora.rs`: the number of files of a source record not held to the pin | `a_second_entry_of_a_source_or_of_a_file_is_a_finding` |

A third round made `the_outcomes_are_the_committed_measure` read every section of `conformance/gen/openssl-outcomes.txt`: each verification gets the class its row of the table names from `classify`, `classify_dgst` or `is_key_load_failure`, a command or a verification the test does not know fails, and a row without a section fails. These 11 rows start no program (a unit test over the committed file), so none runs under `sandbox:run`; each edit, by hand, was restored byte for byte. Data rows edit `conformance/gen/openssl-outcomes.txt`, classifier rows `crypto.rs`:

| rule | mutation applied | test that went red |
| --- | --- | --- |
| committed outcomes | the success line of the empty-message `dgst -verify` of ML-DSA-87 written `Verified OK!` | `the_outcomes_are_the_committed_measure` |
| committed outcomes | the failed ML-DSA-87 `dgst -verify` loses its second error line | `the_outcomes_are_the_committed_measure` |
| committed outcomes | the ES384 range failure written with the code `0800009D` | `the_outcomes_are_the_committed_measure` |
| committed outcomes | the point-at-infinity failure loses its second error line | `the_outcomes_are_the_committed_measure` |
| committed outcomes | the load failure of a 2 591-byte key written with the code `1608010D` | `the_outcomes_are_the_committed_measure` |
| committed outcomes | a section of a command no list names appended | `the_outcomes_are_the_committed_measure` |
| committed outcomes | a `dgst -verify` section outside the table appended | `the_outcomes_are_the_committed_measure` |
| classifier | the range shape of ES384 narrowed to the code `0800009Z` | `the_outcomes_are_the_committed_measure` |
| classifier | the point-at-infinity shape narrowed to the code `0800006Z` | `the_outcomes_are_the_committed_measure` |
| classifier | the second error line of a failed `dgst -verify` of ML-DSA-87 narrowed to the code `0300008C` | `the_outcomes_are_the_committed_measure` |
| classifier | `is_key_load_failure` expects `pkeyutl: Error loading keys` as its last line | `the_outcomes_are_the_committed_measure` |

Two rows edit the measure, restored byte for byte, each run by `task -x envelope:measure`, which runs in the sandbox itself: the line number of the point-at-infinity error in `conformance/gen/openssl-outcomes.txt` changed (exit 1, "the outcomes differ from conformance/gen/openssl-outcomes.txt"), and `scripts/measure-envelope.sh` expecting `0800009D` in place of `0800009C` for the class `failed-range` (exit 1, "class failed-range" of the three range steps).

Five rows edit the shipped `xtask/public-hosts.txt`, restored byte for byte; the test reads the file through `include_str!` and starts no program, so none runs under `sandbox:run`:

| rule | mutation applied | test that went red |
| --- | --- | --- |
| allow-list | the entry `eprint.iacr.org` removed | `the_shipped_allow_list_allows_the_two_corpus_hosts_and_no_neighbour` |
| allow-list | the entry `www.apache.org` removed | `the_shipped_allow_list_allows_the_two_corpus_hosts_and_no_neighbour` |
| allow-list | `eprint.iacr.org` widened to `*.iacr.org` | `the_shipped_allow_list_allows_the_two_corpus_hosts_and_no_neighbour` |
| allow-list | `www.apache.org` replaced by `apache.org` | `the_shipped_allow_list_allows_the_two_corpus_hosts_and_no_neighbour` |
| allow-list | `www.apache.org` widened to `*.apache.org` | `the_shipped_allow_list_allows_the_two_corpus_hosts_and_no_neighbour` |

Not mutated, so unguarded as far as this table says: the check that a key's `SubjectPublicKeyInfo` wraps its raw form (`is_wrapped_as`), the schemas of the source record and of the mapping beyond their `additionalProperties`, and the counts of the summary line.

### The emitters of the descriptor codes and the list form of a share (#128), edited by hand

Each mutation is an edit of the contract crate's `code.rs`, of the published registry, of the coverage schema, of a coverage shard or of a branch of the coverage lint, restored byte for byte after its run (the file's bytes compared with those saved before): none starts a program, touches a path or reads a home directory, so none runs under `sandbox:run` (record 0007, section 6, rule 7, last sentence). Tests are the unit tests of the contract crate and `tests/lint.rs` of the conformance crate.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| registry | `code.rs`: `Binary` removed from the emitters of `document_too_large` | `each_code_names_a_set_of_emitters_and_only_the_descriptor_codes_have_more_than_one` |
| registry | `code.rs`: `Binary` removed from the emitters of `applied_record_invalid` | `each_code_names_a_set_of_emitters_and_only_the_descriptor_codes_have_more_than_one` |
| registry | `code.rs`: `0002#5.7` removed from the rules of `document_too_large` | `the_codes_of_answer_b1_are_named_and_none_waits` |
| lint-6 | `errors.json`: `binary` removed from the emitters of `document_too_large` | `the_repository_tree_passes` |
| lint-6 | `errors.json`: `binary` removed from the emitters of `applied_record_invalid` | `the_repository_tree_passes` |
| lint-6 | `errors.json`: `0002#5.7` removed from the rules of `document_too_large` | `the_repository_tree_passes` |
| lint-10 | `coverage.rs`: the vectors of a share item left unjudged | `a_share_whose_vector_is_gone_is_red` (+2 more) |
| lint-10 | `coverage.rs`: no item of a share judged | `a_share_that_names_no_guard_of_the_gate_is_red` (+3 more) |
| lint-10 | `coverage.rs`: a blocked vector accepted by the check a disposition and a share item share | `a_share_whose_vector_is_blocked_is_red` (+1 more) |
| lint-10 | `coverage.rs`: a vector that does not name its subject accepted by the shared check | `a_share_whose_vector_does_not_name_the_row_is_red` (+1 more) |
| lint-10 | `coverage.rs`: a share's vector reported as the disposition's | `a_share_whose_vector_is_gone_is_red` (+2 more) |
| lint-10 | `coverage.rs`: a vector item of a share counted as coverage by vectors | `a_share_of_two_parts_one_of_vectors_that_name_the_row_passes_and_claims_no_whole` |
| lint-10 | `coverage.schema.json`: `minItems` dropped from `share` | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `type` dropped from `share` | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `by` no longer required in a vector item | `a_share_of_vectors_that_names_no_ticket_is_red` |
| lint-10 | `0001/45.json`: the share of `0001-V03` left in the single form | `the_repository_tree_passes` |
| lint-10 | `coverage.rs`: a share on a line with no disposition accepted | `a_share_on_a_line_with_no_disposition_is_red` |
| lint-10 | `coverage.rs`: a share on a row the annex gives to a later lot accepted | `a_share_on_a_row_the_annex_gives_to_a_later_lot_is_red` |
| lint-10 | `coverage.rs`: a share beside a `vectors` disposition accepted, only the guard disposition refused | `a_share_beside_vectors_that_claim_the_whole_row_is_red` |
| lint-10 | `coverage.rs`: only the first item of a share judged | `every_item_of_a_share_is_judged_whatever_its_place` (+3 more) |
| lint-10 | `coverage.rs`: the vectors of a share item judged only when it comes last | `every_item_of_a_share_is_judged_whatever_its_place` |
| lint-10 | `coverage.rs`: the vectors of a share judged on a line only, never on a pair or a rule | `a_share_of_vectors_on_a_pair_or_a_rule_is_judged` |
| lint-10 | `coverage.schema.json`: `minItems` dropped from a vector item's `vectors`, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `minItems` dropped from a guard item's `guard`, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `type` dropped from the guard branch of an item, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `by` no longer required in a guard item, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `uniqueItems` dropped from `share`, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `uniqueItems` dropped from a vector item's `vectors`, the index written again | `a_share_that_repeats_a_vector_is_red` |
| lint-10 | `coverage.schema.json`: `uniqueItems` dropped from a guard item's `guard`, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.rs`: the later lot's share refusal applied whatever lot the row's `not-data` names | `a_later_lot_row_with_another_disposition_and_a_share_answers_the_mismatch_alone` |
| lint-10 | `coverage.rs`: the later lot's share refusal applied whatever the row's disposition | `a_later_lot_row_with_another_disposition_and_a_share_answers_the_mismatch_alone` |
| lint-10 | `coverage.schema.json`: `guard` no longer required in a guard item, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `vectors` no longer required in a vector item, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `type` dropped from the items of a guard item's `guard`, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `type` dropped from a guard item's `guard`, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `type` dropped from a vector item's `vectors`, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: `items` dropped from a vector item's `vectors`, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: a guard item's `by` no longer held to the ticket grammar, the index written again | `a_share_of_no_part_or_in_the_single_form_is_red` |
| lint-10 | `coverage.schema.json`: a vector item's `by` no longer held to the ticket grammar, the index written again | `a_share_of_vectors_whose_ticket_is_malformed_is_red` |
| lint-10 | `coverage.rs`: the guards of a share judged only in its last item | `every_item_of_a_share_is_judged_whatever_its_place` |
| lint-10 | `coverage.rs`: the guards of a share judged on a line only, never on a pair or a rule | `a_share_of_vectors_on_a_pair_or_a_rule_is_judged` |
| lint-10 | `coverage.rs`: a share beside a guard or vectors disposition refused on a line only | `a_share_of_vectors_on_a_pair_or_a_rule_is_judged` |

### The repeated byte form of a boundary vector (#132), edited by hand

Each mutation is an edit of `lint.rs`, `registries.rs` or `vector.schema.json`, restored byte for byte after its run (the file's bytes compared with those saved before), and each mutant compiled: none starts a program, touches a path or reads a home directory, so none runs under `sandbox:run` (record 0007, section 6, rule 7, last sentence). Tests are `tests/lint.rs` and `tests/schemas.rs` of the conformance crate.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-1 | `lint.rs`: a `repeat` accepted away from the place its `bound` measures | `a_repeat_away_from_the_place_a_bound_measures_is_red` |
| lint-1 | `lint.rs`: the ceiling of a `repeat` doubled | `a_repeat_above_its_ceiling_is_red` |
| lint-1 | `lint.rs`: a `repeat` of exactly the ceiling refused | `a_repeat_above_its_ceiling_is_red` |
| lint-1 | `lint.rs`: the parts of a `repeat` not held to canonical base64url | `a_repeat_whose_part_is_not_canonical_or_beside_another_form_is_red` |
| lint-1 | `lint.rs`: `repeat` dropped from the byte forms, so a second form beside it passes | `a_repeat_whose_part_is_not_canonical_or_beside_another_form_is_red` |
| lint-1 | `lint.rs`: the rules of a `repeat` never called | `a_repeat_away_from_the_place_a_bound_measures_is_red` (+2 more) |
| lint-12 | `registries.rs`: a `repeat` holds no bytes to measure | `a_repeat_at_the_place_its_bound_measures_is_measured_from_its_parts` (+2 more) |
| lint-12 | `lint.rs`: the head of a `repeat` not counted | `a_repeat_at_the_place_its_bound_measures_is_measured_from_its_parts` (+1 more) |
| lint-12 | `lint.rs`: the tail of a `repeat` not counted | `a_repeat_at_the_place_its_bound_measures_is_measured_from_its_parts` (+1 more) |
| lint-12 | `lint.rs`: the unit added to the count instead of repeated | `a_repeat_at_the_place_its_bound_measures_is_measured_from_its_parts` (+2 more) |
| lint-1 | `vector.schema.json`: `minLength` dropped from `unit` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `minimum` dropped from `count` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `count` no longer required | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `unit` no longer required | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: the `additionalProperties` of `repeat` set to `{}` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: the repeated branch dropped from `bytes` | `a_repeat_at_the_place_its_bound_measures_is_measured_from_its_parts` (+2 more) |
| lint-1 | `lint.rs`: the repeated definition dropped from `BYTES_DEFINITIONS` | `every_definition_that_holds_a_byte_form_is_one_the_lint_marks` |
| lint-1 | `lint.rs`: the ceiling moved one byte up | `a_repeat_above_its_ceiling_is_red` |
| lint-1 | `lint.rs`: a `repeat` accepted in an expectation | `a_repeat_in_a_step_expectation_is_red` (+1 more) |
| lint-1 | `lint.rs`: the vector's own expectation no longer one | `a_repeat_in_a_vector_expectation_is_red_once` |
| lint-1 | `lint.rs`: a step's expectation no longer one | `a_repeat_in_a_step_expectation_is_red` |
| lint-1 | `lint.rs`: the judgment goes on past a repeat in an expectation | `a_repeat_in_a_vector_expectation_is_red_once` |
| lint-1 | `lint.rs`: every place under a step counted as an expectation | `a_repeat_at_the_bound_of_a_step_input_passes` |
| lint-1 | `vector.schema.json`: `pattern` dropped from `head` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `pattern` dropped from `tail` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `type` dropped from `unit` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `type` dropped from `tail` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `repeat` no longer required in `$defs/repeated`, so `{}` is a byte input | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: the outer `additionalProperties` of `$defs/repeated` set to `{}` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `pattern` dropped from `unit` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `type` dropped from `head` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `type` dropped from `count` | `a_repeat_outside_its_schema_is_red` |
| lint-1 | `vector.schema.json`: `type` dropped from the object of `repeat` | `a_repeat_outside_its_schema_is_red` |

### The twin changes of an entry and of an array item (#126), run inside the sandbox

The rows ran on the code as it stands, each inside `task -x sandbox:run`, on one copy of the workspace (the tracked and untracked files, no `.git`, no `target`) under the scratch, its crates.io packages read from a vendored directory (`cargo vendor --offline`, made outside the sandbox) and one cargo target directory shared by the rows; one exact text replacement per row, the file restored after it, and the whole `--test lint` target run (290 tests): a row names the first test that went red on its own `assert!` or `assert_eq!`, and its "+N more" counts within that target. The driver is `target/lot1-run/126/mutate.py`, the mutants `mutants.json` beside it. An unmutated copy passed the 290 tests. Rows B2 to B8 mutate `items_differ_by_one` and the item arms of `compare_twin` of `relational.rs`, which read clear files: they ran in the sandbox too. The miniatures are `entry_twins`, `twins_of_envelopes`, `item_twins` and `list_twins` of `tests/lint.rs`.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `recipes.rs`: entry-removed: the entry not removed from the expected list | `an_entry_removed_in_the_recipe_of_another_file_is_red` (+4 more) |
| lint-4 | `recipes.rs`: entry-repeated: the copy not inserted in the expected list | `an_entry_repeated_after_another_one_passes_in_its_place` (+2 more) |
| lint-4 | `recipes.rs`: entry key: the declaration no longer held | `a_signer_removed_that_leaves_another_declaration_in_the_rest_is_red` (+2 more) |
| lint-4 | `recipes.rs`: entry key: the signature no longer held | `an_entry_removed_that_leaves_another_signature_or_protected_segment_in_the_rest_is_red` |
| lint-4 | `recipes.rs`: entry key: the protected segment no longer held | `an_entry_removed_that_leaves_another_signature_or_protected_segment_in_the_rest_is_red` |
| lint-4 | `recipes.rs`: entry ops: every array of entries taken for the changed one | `an_entry_removed_of_a_nested_envelope_is_judged_at_its_own_array` (+1 more) |
| lint-4 | `recipes.rs`: entry ops and signer: the changed file no longer held to the negative's recipe | `an_entry_removed_in_the_recipe_of_another_file_is_red` |
| lint-4 | `recipes.rs`: entry ops and signer: signatures made again accepted | `an_entry_removed_that_declares_signatures_made_again_is_red` |
| lint-4 | `recipes.rs`: entry ops and signer: the slots outside the entries no longer compared | `a_signer_removed_that_changes_the_payload_is_red` (+1 more) |
| lint-4 | `recipes.rs`: entry ops and signer: the entries no longer compared with the expected list | `a_signer_removed_that_leaves_another_declaration_in_the_rest_is_red` (+8 more) |
| lint-4 | `recipes.rs`: signer removed: a signer the twin does not hold accepted | `a_signer_removed_that_the_twin_does_not_hold_is_red` |
| lint-4 | `relational.rs`: items: the arrays that hold the item taken for no part of the change | `an_item_added_at_a_place_beyond_the_array_is_red` (+7 more) |
| lint-4 | `relational.rs`: items: more than one item of difference accepted | `an_item_change_that_is_not_the_one_difference_is_red` (+1 more) |
| lint-4 | `relational.rs`: items: the rest of the array no longer compared | `an_item_change_that_is_not_the_one_difference_is_red` |
| lint-4 | `relational.rs`: items: the item's own place no longer skipped | `an_item_added_to_a_table_array_passes_where_it_is_inserted` (+3 more) |
| lint-4 | `relational.rs`: items: the place of the item no longer held inside the array | `an_item_added_at_a_place_beyond_the_array_is_red` |
| lint-4 | `relational.rs`: item-removed: the item looked for on the vector's side | `an_item_of_a_clear_file_added_or_removed_passes_and_a_second_item_is_red` (+2 more) |
| lint-4 | `relational.rs`: item-removed: a declared value accepted | `an_item_removed_that_declares_a_value_is_red` |
| lint-4 | `relational.rs`: item-added: looked for on the twin's side | `an_item_added_to_a_table_array_passes_where_it_is_inserted` (+3 more) |
| lint-1 | `vector.schema.json`: entry-repeated off the closed list | `an_entry_repeated_at_another_entry_than_the_copy_is_red` (+2 more) |
| lint-1 | `vector.schema.json`: item-added off the closed list | `an_item_added_at_a_place_beyond_the_array_is_red` (+5 more) |

The rows of the twin rule that this change touches ran again on the new code, in the same copy (`mutants-existing.json`): the rows of `relational.rs` "a difference outside the change and its dependents no longer reported" (E1), "a member removed taken for the difference whatever the two sides hold" (E2), "the value a change declares no longer compared with the vector" (E3), "`signer-removed` judged by the clear-file share" (E4), and the row of `recipes.rs` "a slot of the twin's recipe that differs taken as equal" (E5) are still red, on the tests they name or on more:

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `relational.rs`: a difference outside the change and its dependents no longer reported | `a_dependent_neither_recomputable_nor_declared_is_red` (+6 more) |
| lint-4 | `relational.rs`: a member removed taken for the difference whatever the two sides hold | `a_declared_change_that_is_not_the_difference_is_red` |
| lint-4 | `relational.rs`: the value a change declares no longer compared with the vector | `a_declared_value_the_vector_does_not_hold_is_red` (+1 more) |
| lint-4 | `relational.rs`: signer-removed judged by the clear-file share | `a_change_of_the_recipe_share_between_vectors_that_assemble_no_recipe_is_red` |
| lint-4 | `recipes.rs`: a slot of the twin's recipe that differs taken as equal | `a_twin_whose_second_segment_differs_is_red` (+2 more) |

Not mutated, so unguarded as far as this table says: the routing of `entry-removed` and `entry-repeated` by their word in `relational.rs` (the change names a file under `recipes/`, which routes it all the same: an equivalent mutant), the clause `!left.iter().any(...)` of the `signer-removed` expectation (covered by the comparison that follows it: an equivalent mutant), the comparison of the declaration of a slot in `compare` (`let same_declared = declared(x) == declared(y)`) and the `remade` condition of the dependents' allowance, which the tests of the kept signatures, in the next table, now reach, and the counts of the summary line.

### The kept signature, the held-key exemption and the table keys (#126), run inside the sandbox

The rows ran on the code as it stands, each inside `task -x sandbox:run`, on **one fresh copy of the workspace per row**: the copy is made from a pristine copy no command ever ran in (the tracked and untracked files, no `.git`, no `target`), the one exact text replacement is made from outside before any command runs in it, and the whole `--test lint` target is run (310 tests for the first rows, 313 once the three tests of the last rows were added, 315 for the last three rows of the first table); the copy is then moved aside, never edited again. The crates.io packages are read from a vendored directory (`cargo vendor --offline`, made outside the sandbox) and one cargo target directory is shared by the rows. A row names the first test that went red on its own `assert!` or `assert_eq!`, and its "+N more" counts within that target. The driver is `target/lot1-run/126/mutate2.py`, the mutants `mutants2.json` and `mutants-existing2.json` beside it. An unmutated copy passed all of them. The rows that mutate `relational.rs` read clear files and the manifest: they ran in the sandbox too. The miniatures are `kept_twins`, `table_vectors` and the helpers of the tests above them in `tests/lint.rs`.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `recipes.rs`: kept signature: the declaration beyond expect no longer compared | `a_kept_signature_declared_for_another_signer_than_its_twins_is_no_dependent` |
| lint-4 | `recipes.rs`: kept signature: no longer required to be declared fails | `a_kept_signature_declared_otherwise_than_fails_is_no_dependent_and_no_exemption` |
| lint-4 | `recipes.rs`: kept signature: the twin no longer required to declare verifies or fails | `a_kept_signature_whose_twin_declares_neither_verifies_nor_fails_is_no_dependent` |
| lint-4 | `recipes.rs`: kept signature: signatures-remade declared with it accepted | `a_kept_signature_is_no_remade_one` |
| lint-4 | `recipes.rs`: kept signature: a header that differs in two members exempts the first | `a_header_that_differs_in_two_members_exempts_neither` |
| lint-4 | `recipes.rs`: kept signature: every signature of the twin taken for a dependent | `a_signer_removed_passes_when_the_rest_is_the_twins` (+5 more) |
| lint-4 | `recipes.rs`: replaced signature: the declaration beyond expect no longer compared | `a_signature_replaced_by_one_of_its_length_goes_from_verifies_to_fails_and_nothing_else` |
| lint-4 | `recipes.rs`: replaced signature: another length accepted for fails | `a_signature_replaced_by_one_of_its_length_goes_from_verifies_to_fails_and_nothing_else` |
| lint-4 | `recipes.rs`: replaced signature: any string expectation accepted | `a_signature_replaced_by_one_of_its_length_goes_from_verifies_to_fails_and_nothing_else` |
| lint-4 | `recipes.rs`: replaced signature: not-judged accepted whatever the twin declares | `a_replaced_signature_is_a_not_judged_case_only_of_a_twin_that_verifies` |
| lint-8 | `recipes.rs`: held-key exemption: another vector that assembles the recipe accepted | `another_vector_that_assembles_the_recipe_of_a_kept_signature_is_red` |
| lint-8 | `recipes.rs`: held-key exemption: the sibling no longer allowed | `the_sibling_of_the_negative_may_assemble_the_recipe_of_a_kept_signature` |
| lint-8 | `recipes.rs`: held-key exemption: the typ check dropped | `a_header_that_differs_in_two_members_exempts_neither` (+4 more) |
| lint-8 | `recipes.rs`: held-key exemption: the kid check dropped | `a_header_that_differs_in_two_members_exempts_neither` (+1 more) |
| lint-8 | `recipes.rs`: held-key exemption: the alg check dropped | `a_header_of_another_algorithm_than_its_key_is_red` |
| lint-8 | `recipes.rs`: held-key exemption: a member that is absent no longer waived | `a_kept_signature_whose_header_lacks_the_member_its_twin_changes_is_exempt_too` |
| lint-8 | `relational.rs`: held-key exemption: a twin pair that is not clean still declares its kept signatures | `an_unclean_twin_pair_exempts_nothing` |
| lint-4 | `relational.rs`: table keys: the place of the change no longer exempt | `a_signer_added_to_a_table_may_hold_what_the_twin_changes_alone` (+1 more) |
| lint-4 | `relational.rs`: table keys: the whole table exempt when the twin changes any place of it | `a_mistyped_key_of_a_table_is_red_in_every_vector_that_holds_it` (+2 more) |
| lint-4 | `relational.rs`: table keys: the key string no longer compared with the manifest | `a_key_of_another_signer_in_a_table_is_red` (+4 more) |
| lint-4 | `relational.rs`: table keys: the role of the signer no longer held | `a_signer_of_another_role_or_of_no_manifest_entry_is_red` (+1 more) |
| lint-4 | `relational.rs`: table keys: a signer of no manifest entry accepted | `a_signer_of_another_role_or_of_no_manifest_entry_is_red` |
| lint-4 | `relational.rs`: table keys: a manifest that cannot be read no longer a finding | `a_table_whose_keys_cannot_be_judged_for_want_of_the_manifest_is_red` |
| lint-4 | `relational.rs`: table keys: the organisation of the first signer of a delegation table no longer kept | `the_signers_of_one_delegation_table_belong_to_one_organisation` |
| lint-4 | `relational.rs`: table keys: a signer of another organisation than the first's accepted | `the_signers_of_one_delegation_table_belong_to_one_organisation` |

The rows of the held-key rule and of the recipe share of lint rule 4 that this change touches (the rows of the `typ` and of the `kid` check dropped above are those of the header rule, red on `a_key_that_signs_outside_its_signer_and_role_is_red`) ran again on the new code, and the two mutants of the previous table that no test reached (the declaration of a slot, the remade allowance) now have theirs:

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `recipes.rs`: a slot of the twin's recipe that differs taken as equal | `a_twin_whose_second_segment_differs_is_red` (+4 more) |
| lint-4 | `recipes.rs`: the declaration of a slot no longer compared | `a_slot_that_no_change_touches_keeps_its_declaration` |
| lint-4 | `recipes.rs`: the dependents of a changed slot allowed to differ without signatures-remade | `a_signature_remade_is_a_dependent_only_when_the_twin_declares_it` |
| lint-8 | `recipes.rs`: a key held for a negative accepted in a recipe that vector does not assemble | `a_key_held_for_a_negative_signs_for_that_vector_alone` (+1 more) |

Not mutated, or mutants that no test can see, so unguarded as far as this table says: the clause that the entry be declared `fails` in the exemption of `entry_rules` and the choice of the entry by its place are defences of depth, since a kept signature reaches the set only through a twin pair that rule 4 found clean, which already requires `fails` and a dependent entry; the exemption of all three members when one is exempt cannot be told from the exemption of one, since the other members of a header that differs from a valid twin's in exactly one are the twin's and pass; the comparison of the file in the exemption of a table key (the pointers of an input, `/input`, and of a payload, `/roles` and `/signers`, never meet).

### The twin and the sibling of a free-shape recipe, the reject fixture of an operation (#126), run inside the sandbox

The rows ran on the code as it stands, each inside `task -x sandbox:run`, on one fresh copy of the workspace per row, as the previous table (copy of a pristine tree no command ran in, the replacement made from outside before any command runs in it, the whole `--test lint` target run, one shared cargo target directory, the packages read from the vendored directory). The driver is `target/lot1-run/126/mutate2.py`, the mutants `mutants4.json` and `mutants-existing4.json` beside it. Two mutants of the first run survived (the place of an operation as part of its identity, a fixture the schema accepts) and have their test since: their rows ran again on the code with it. The miniatures are `operation_twins`, `bundle_twins`, `profile_siblings` and `bound` of `tests/lint.rs`.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `recipes.rs`: twin of a free-shape recipe: the place of an operation no longer part of its identity | `the_same_operation_at_another_place_from_the_top_is_not_the_same_operation` |
| lint-4 | `recipes.rs`: twin of a free-shape recipe: the members of an operation no longer part of its identity | `operations_that_differ_in_their_members_or_their_fixture_are_not_the_same_operation` |
| lint-4 | `recipes.rs`: twin of a free-shape recipe: the fixture of an operation no longer part of its identity | `operations_that_differ_in_their_members_or_their_fixture_are_not_the_same_operation` |
| lint-4 | `recipes.rs`: operation as the change: another word accepted | `a_change_that_is_not_the_operation_of_a_free_shape_twin_is_red` |
| lint-4 | `recipes.rs`: operation as the change: another file accepted | `a_change_that_is_not_the_operation_of_a_free_shape_twin_is_red` |
| lint-4 | `recipes.rs`: operation as the change: another place accepted | `a_change_that_is_not_the_operation_of_a_free_shape_twin_is_red` (+1 more) |
| lint-4 | `recipes.rs`: operation as the change: signatures made again accepted | `an_operation_makes_no_signature_again` |
| lint-4 | `recipes.rs`: operation as the change: a slot-form on a slot of the twin's segment accepted | `a_slot_form_is_the_change_of_the_slot_it_names_and_its_dependents_are_kept_signatures` |
| lint-4 | `recipes.rs`: operation as the change: the slots beside a slot-form no longer compared | `a_slot_form_is_the_change_of_the_slot_it_names_and_its_dependents_are_kept_signatures` |
| lint-4 | `recipes.rs`: operation as the change: the slots beside the operation no longer compared | `a_second_slot_that_differs_under_an_operation_is_red` |
| lint-4 | `recipes.rs`: operation as the change: bytes appended taken for a place | `bytes_appended_name_no_place_for_a_twin_change` |
| lint-4 | `recipes.rs`: change of the entries: an operation that names an entry of the moved array accepted | `a_change_of_the_entries_beside_an_operation_that_names_one_is_refused` |
| lint-8 | `recipes.rs`: reject fixture: any keyword of the schema accepted | `a_free_shape_recipe_names_the_reject_fixture_of_its_operation` |
| lint-8 | `recipes.rs`: reject fixture: the kind of object a member is added to no longer compared | `a_free_shape_recipe_names_the_reject_fixture_of_its_operation` |
| lint-8 | `recipes.rs`: reject fixture: the kind of object a member is removed from no longer compared | `a_free_shape_recipe_names_the_reject_fixture_of_its_operation` |
| lint-8 | `recipes.rs`: reject fixture: the slot of another form no longer compared | `a_free_shape_recipe_names_the_reject_fixture_of_its_operation` |
| lint-8 | `recipes.rs`: reject fixture: a fixture the schema accepts accepted | `a_reject_fixture_that_the_schema_accepts_is_no_reject_fixture` |
| lint-8 | `recipes.rs`: reject fixture: an array too short no longer a refusal of a member removed | `a_free_shape_recipe_names_the_reject_fixture_of_its_operation` |
| lint-7 | `recipes.rs`: sibling of a free-shape recipe: the entry an operation names no longer taken in its new place | `an_operation_at_the_same_position_in_the_other_order_is_red_in_the_recipe_and_in_the_bundle_over_it` (+1 more) |
| lint-7 | `recipes.rs`: sibling of a free-shape recipe: the graph of operations no longer compared | `an_operation_at_the_same_position_in_the_other_order_is_red_in_the_recipe_and_in_the_bundle_over_it` (+2 more) |
| lint-7 | `recipes.rs`: sibling of a free-shape recipe: the entry counted from the wrong end | `an_operation_at_the_same_position_in_the_other_order_is_red_in_the_recipe_and_in_the_bundle_over_it` (+1 more) |
| lint-7 | `recipes.rs`: entries the same in every order: a sibling asked of them | `a_recipe_whose_entries_are_the_same_in_every_order_has_no_sibling` |
| lint-7 | `recipes.rs`: entries the same in every order: a sibling they name accepted | `a_recipe_whose_entries_are_the_same_in_every_order_has_no_sibling` |
| lint-7 | `recipes.rs`: entries the same in every order: every recipe taken for such a one | `a_declared_signing_input_other_than_the_templates_is_red` (+26 more) |
| lint-7 | `recipes.rs`: entries the same in every order: a vector that assembles them asked a sibling | `a_vector_that_assembles_entries_the_same_in_every_order_names_no_sibling` |
| lint-4 | `recipes.rs`: change of an operation: a missing value accepted | `the_change_of_an_operation_holds_a_value_if_and_only_if_the_operation_does` |
| lint-4 | `recipes.rs`: change of an operation: a value the operation does not hold accepted | `the_change_of_an_operation_holds_a_value_if_and_only_if_the_operation_does` |
| lint-4 | `recipes.rs`: change of an operation: the value no longer compared with the operation's | `a_change_that_is_not_the_operation_of_a_free_shape_twin_is_red` |
| lint-1 | `vector.schema.json`: change op: member-repeated off the closed list | `the_twin_of_a_member_repeated_is_the_operation_at_its_place` (+2 more) |
| lint-4 | `recipes.rs`: operations of a twin: the one more taken for equal | `a_change_that_is_not_the_operation_of_a_free_shape_twin_is_red` (+9 more) |
| lint-4 | `recipes.rs`: operations of a twin: the operations the negative lacks no longer counted | `operations_that_differ_in_their_members_or_their_fixture_are_not_the_same_operation` (+1 more) |
| lint-4 | `recipes.rs`: operations of a twin: every set taken for equal | `a_change_that_is_not_the_operation_of_a_free_shape_twin_is_red` (+12 more) |
| lint-8 | `recipes.rs`: reject fixture: a nested container taken for the container | `a_member_added_to_a_nested_container_is_bound_to_a_refusal_at_that_container` |

The two rows of the earlier tables that the new code replaces are these: "a twin pair that holds a free-shape recipe refused until #56 defines its change" and "a sibling pair of free-shape recipes refused" are the rows D1 to D3 (the operations of a twin) and S2, which mutate the boundary of what is now accepted; their two tests were rewritten as `the_twin_of_a_free_shape_recipe_is_its_operation` and `the_sibling_of_a_free_shape_recipe_names_the_same_entry_in_its_new_place`. The existing rows of rule 7 and of the operation and its fixture ran again on the new code:

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-7 | `recipes.rs`: a recipe of two entries or more accepted without permutation_of | `a_recipe_without_its_sibling_or_with_one_in_the_same_order_is_red` (+1 more) |
| lint-7 | `recipes.rs`: a sibling's entries compared in the same order, not the reverse | `the_recipes_of_the_repository_pass_and_the_lint_says_what_it_judged` (+21 more) |
| lint-8 | `recipes.rs`: an operation without its fixture, or a fixture without its operation, accepted | `an_operation_without_its_fixture_is_red` |

The rows V1 to V4, D1 to D3 and N1 ran on the code of the fixes that followed the first review of this group, D1 to D3 in place of the two rows G1 and G2 whose code the multiset difference replaced: the change of an operation holds a value if and only if the operation does, `member-repeated` is a word of the closed list, the sets of operations are compared by one multiset difference (two equal sets in another order cannot be built: the recipes reached are listed in the order of the skeleton, and an operation of one place stays at that place, so the shortcut of the order added no path), and a member added to a nested container is bound to a refusal at that container (the bundle's `profile`). The rows G3 to G8 ran again on that code. A copy keeps the times of its files, so a row that edits no Rust source may reuse the build of the row before it from the shared cargo target directory: V4, the one such row of the tables of #126 run on fresh copies, ran again with every source of the copy touched first, and its line gives that run; a row that edits a Rust source rebuilds the whole crate.

Not mutated, so unguarded as far as this table says: a reject fixture of a member repeated or of bytes appended, which no schema keyword shows and which the name of the fixture alone binds, and the form of a slot (the fixture is bound to the slot the operation names, not to which deformation it holds).

### The malformed root of a bundle (#126), run inside the sandbox

The rows ran on the code as it stands, each inside `task -x sandbox:run`, on one fresh copy of the workspace per row, as the tables above (the driver `target/lot1-run/126/mutate2.py`, the mutants `mutants6.json` and `mutants-existing6.json`); each mutant was read before it ran. The miniatures are `root_bundle` and `root_twins` of `tests/lint.rs`. The first mutant of the capitals (all but the last character, which the fingerprint of the first test root writes with a digit) was equivalent on that data and was replaced by one that capitalises the first half only. The rule that `derivation` is the twin's holds by the schema, whose `derivation` is a constant: the twin comparison holds `parts` and `derivation` in one comparison, and its row is the one that drops it.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `recipes.rs`: malformed root: the form ignored, the literal compared with the fingerprint as it is | `a_malformed_root_is_red_when_the_form_the_operation_and_the_literal_do_not_agree` (+1 more) |
| lint-8 | `recipes.rs`: malformed root: the fingerprint comparison kept for a slot a slot-form names, whatever its form | `a_malformed_root_is_red_when_the_form_the_operation_and_the_literal_do_not_agree` (+1 more) |
| lint-8 | `recipes.rs`: malformed root: a form accepted where no slot-form operation names the slot | `a_malformed_root_is_red_when_the_form_the_operation_and_the_literal_do_not_agree` |
| lint-8 | `recipes.rs`: malformed root: a slot-form at the root slot accepted without a form | `a_malformed_root_is_red_when_the_form_the_operation_and_the_literal_do_not_agree` |
| lint-8 | `recipes.rs`: malformed root: non-hex replaces the first character | `the_three_forms_of_a_malformed_root_are_computed_from_the_fingerprint` |
| lint-8 | `recipes.rs`: malformed root: one-short drops the first character | `the_three_forms_of_a_malformed_root_are_computed_from_the_fingerprint` |
| lint-8 | `recipes.rs`: malformed root: uppercase writes only the first half of the fingerprint in capitals | `the_three_forms_of_a_malformed_root_are_computed_from_the_fingerprint` |
| lint-4 | `recipes.rs`: twin of a malformed root: the parts and the derivation no longer compared with the twin's | `a_malformed_root_whose_parts_are_not_the_twins_is_red` |
| lint-4 | `recipes.rs`: twin of a malformed root: the form of the negative's slot, and its absence from the twin's, no longer required | `a_malformed_root_without_its_form_has_no_twin_that_differs_by_it` |

The rows of the root literal and of the form of a segment, which this change touches, ran again on the new code:

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `recipes.rs`: a root literal no longer compared with the fingerprint of its root payload | `a_root_literal_off_its_fingerprint_is_red` |
| lint-8 | `recipes.rs`: a segment of another form accepted without a slot-form operation | `a_segment_of_another_form_is_red_unless_an_operation_names_it` |
| lint-8 | `recipes.rs`: a slot-form operation on a segment of the slot's own form accepted | `a_malformed_root_is_red_when_the_form_the_operation_and_the_literal_do_not_agree` |

Not mutated, so unguarded as far as this table says: a `form` on a slot that is no root, which the schema of the recipe refuses (the test sees the refusal, no code of the lint is in the way), and the push of the root preimage for a slot a `slot-form` names without a form (its finding is the missing form's).

### The invalid half and the variants of the generator (#126), run inside the sandbox

The lint rows ran on the code as it stands, each inside `task -x sandbox:run`, on one fresh copy of the workspace per row (the driver `target/lot1-run/126/mutate2.py`, the mutants `mutants7.json`); each mutant was read before it ran. The invalid half needs no new twin operation: it is the `segment-replaced` at a signature slot of the earlier tables, whose guards the rows C7 to C10 are, with the row of the segment the twin holds. The new tests are `an_invalid_half_is_the_signature_replaced_by_another_of_its_length_and_nothing_else` (the declaration of another algorithm, `fails` over the bytes of the twin's signature) and the ones of the table of the kept signature.

The generator has no test harness in the tree: it is proved by its output. Each generator row ran on one fresh copy, the mutant written into the copy from outside before any command ran in it, inside `task -x sandbox:run` (`target/lot1-run/126/runvariants.py`, `variants.sh`, `rungm.py`): the generator over a scratch plan of seven variants of `org-b/profile` (the three kinds, both algorithms, two offsets of an input and of a signature), its output copied over the copy's `conformance/`, then `conformance:index`, `conformance:check` and `conformance:crypto` on that copy, and `check_variants.py`, which reads the tree the run left and refuses a variant that is not what its kind says (a signature of another length; a flipped signature that does not differ from the valid one at its offset alone; an input variant that holds the valid signature, or the same signature at two offsets; a recipe that does not declare its one entry `fails`). Unmutated, the run writes 117 files, `conformance:check` and `conformance:crypto` exit 0 (seven triples failed exactly), and the checker is satisfied; with `variants` empty, as shipped, the output equals the tree byte for byte. No row writes outside its copy: the generator writes under the scratch only.

| rule | mutation applied | what went red |
| --- | --- | --- |
| lint-4 | `recipes.rs`: the declaration of the replaced signature slot no longer compared | `a_signature_replaced_by_one_of_its_length_goes_from_verifies_to_fails_and_nothing_else` (+1 more) |
| lint-4 | `recipes.rs`: a replaced signature of another length accepted for `fails` | `a_signature_replaced_by_one_of_its_length_goes_from_verifies_to_fails_and_nothing_else` |
| lint-4 | `recipes.rs`: any string expectation accepted at a replaced signature slot | `a_signature_replaced_by_one_of_its_length_goes_from_verifies_to_fails_and_nothing_else` |
| lint-4 | `recipes.rs`: `not-judged` accepted whatever the twin declares | `a_replaced_signature_is_a_not_judged_case_only_of_a_twin_that_verifies` |
| lint-4 | `recipes.rs`: a signature slot named whose segment is the twin's accepted | `an_invalid_half_is_the_signature_replaced_by_another_of_its_length_and_nothing_else` |
| generator | `generate.py`: a variant signed over the unchanged input (the byte not flipped) | `conformance:crypto` exit 1: three entries declared `fails` verify; `check_variants.py`: the valid signature |
| generator | `generate.py`: the byte offset of a signature variant ignored | `check_variants.py`: three flipped signatures differ at byte 0, not at their offset |
| generator | `generate.py`: the byte offset of an input variant ignored | `check_variants.py`: two offsets, one signature |
| generator | `generate.py`: the length refusal of `sign_variant` dropped, a variant one byte short | `conformance:crypto` exit 1, and `check_variants.py`: another length |
| generator | `generate.py`: a variant one byte short, the refusal in place | the generator exits 1: "variant `ml-dsa-flipped`: a ML-DSA-87 signature of 4626 bytes: a signature of another length is no invalid half" |
| generator | `generate.py`: the context of a `context-string` variant kept empty | `conformance:crypto` exit 1, and `check_variants.py`: the valid signature |
| generator | `generate.py`: the length check of `sign` removed and the ES384 signature left in DER | `conformance:crypto` exit 1 (the rows of the generator in the table of #54, run again on the refactored `sign`) |
| generator | `generate.py`: ML-DSA-87 signed under the context `equipage` by `sign` | `conformance:check` and `conformance:crypto` exit 1 (as the same row of that table) |

Not mutated, so unguarded as far as this table says: the checks of the shape of `variants` in `check_plan` (a name, an envelope of the plan, one of its signers, the members of a kind), which no row sends a plan to, and the refusal of a context for ES384. The offsets are seen by `check_variants.py`, a harness of the rows and not a file of the tree.

### A literal replaced (#126), run inside the sandbox

The rows ran on the code as it stands, each inside `task -x sandbox:run`, on one fresh copy of the workspace per row with every source of the copy touched (the driver `target/lot1-run/126/mutate2.py`, the mutants `mutants8.json`); each mutant was read before it ran. The replacement of the literal is also seen by the unit test of `assembled.rs` (`each_operation_edits_the_tree_at_its_place`, `an_operation_at_no_place_of_its_kind_is_refused`), which these rows do not run: the lint test `the_literal_replaced_is_what_the_recipe_assembles` sees it by the length of the bundle the recipe assembles. The keyword that binds the fixture to the operation is `const` or `enum`: the bundle schema refuses another value of its literal by `const` at the one place the operation names, so a widening of the keywords is seen only on a miniature whose schema refuses that place by another keyword (`a_fixture_refused_by_another_keyword_at_the_literal_is_no_reject_fixture_of_it`).

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `recipes.rs`: literal replaced: any member of the template accepted as its target | `a_literal_replaced_names_nothing_but_a_member_the_template_fixes_as_a_literal` (+1 more) |
| lint-8 | `assembled.rs`: literal replaced: the replacement not applied, the literal of the template kept | `the_literal_replaced_is_what_the_recipe_assembles` |
| lint-4 | `vector.schema.json`: literal replaced: off the closed list of change.op | `the_repository_tree_passes` (+1 more) |
| lint-8 | `recipes.rs`: literal replaced: the keyword that refuses its fixture widened | `a_fixture_refused_by_another_keyword_at_the_literal_is_no_reject_fixture_of_it` |
| lint-8 | `recipe.schema.json`: literal replaced: the operation not read as an operation of the recipe schema | `a_fixture_refused_by_another_keyword_at_the_literal_is_no_reject_fixture_of_it` (+8 more) |

The rows of the binding of a reject fixture to its operation, which the new keyword touches, ran again on the new code and are still red: F1 (`a_fixture_refused_by_another_keyword_at_the_literal_is_no_reject_fixture_of_it`, +1), F2 (`a_free_shape_recipe_names_the_reject_fixture_of_its_operation`, +1), F3, F4 and F6 (the same test), F5 (`a_reject_fixture_that_the_schema_accepts_is_no_reject_fixture`).

### The fixes of the first two review rounds (#126), run inside the sandbox

The rows ran on the code as it stands, each inside `task -x sandbox:run`, on one fresh copy of the workspace per row with every source of the copy touched (the driver `target/lot1-run/126/mutate2.py`, the mutants `mutants9.json`); each mutant was read before it ran. The fixes: a `slot-form` slot holds the twin's value under its form (one helper, `value_of_form`, used by the clear-twin check of a waived slot and by the twin branch: white space, line breaks and a trailing `=` removed, `+` and `/` read as `-` and `_`, unused bits free); a valid twin declares `verifies` where a signature is kept, and a twin that is itself a negative may declare `fails`; a literal replaced by the template's own literal is refused; the value of a member added and of a literal replaced is exactly one JSON value; the fixture of a literal replaced holds the operation's value at the member. The row that required the twin of a kept signature to declare `verifies` or `fails` (C3 of the table of the kept signature) is replaced by M5 and M6. `slot-form` on a segment of the slot's own form, which the earlier tables refuse, was confirmed by its row (E3 of the table of the malformed root).

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `recipes.rs`: slot-form: the value the segment holds no longer compared with the twin's | `a_signature_slot_of_another_form_holds_the_twins_signature` (+1 more) |
| lint-8 | `recipes.rs`: value of a segment: white space and line breaks no longer removed | `each_form_of_a_segment_holds_the_value_of_the_twins_with_the_same_clear_file` |
| lint-8 | `recipes.rs`: value of a segment: `+` and `/` no longer read as `-` and `_` | `each_form_of_a_segment_holds_the_value_of_the_twins_with_the_same_clear_file` |
| lint-8 | `recipes.rs`: value of a segment: non-zero unused bits no longer allowed | `each_form_of_a_segment_holds_the_value_of_the_twins_with_the_same_clear_file` |
| lint-8 | `recipes.rs`: value of a segment: the padding no longer removed | `a_signature_slot_of_another_form_holds_the_twins_signature` (+3 more) |
| lint-8 | `recipes.rs`: value of a segment: the normalisation reduced to the padding (no white space, no line break, no standard alphabet, no unused bits) | `each_form_of_a_segment_holds_the_value_of_the_twins_with_the_same_clear_file` |
| lint-8 | `recipes.rs`: slot of another form: a segment that holds no value no longer a finding | `a_segment_that_holds_no_value_the_lint_can_read_is_red` |
| lint-4 | `recipes.rs`: slot-form: only a payload slot compared by its value | `a_signature_slot_of_another_form_holds_the_twins_signature` |
| lint-4 | `recipes.rs`: kept signature: the twin of a valid vector may declare `fails` | `a_valid_twin_declares_verifies_where_a_signature_is_kept` |
| lint-4 | `recipes.rs`: kept signature: a negative twin may declare `verifies` only | `a_negative_twin_may_hold_the_kept_signature_it_already_fails` |
| lint-8 | `recipes.rs`: held-key exemption: the owners of a kept signature restricted to one | `an_order_vector_and_its_negative_twin_own_one_kept_signature` |
| lint-8 | `recipes.rs`: literal replaced: the value of the template's own literal accepted | `a_literal_replaced_by_itself_changes_nothing_and_is_refused` |
| lint-8 | `recipes.rs`: value of an operation: not read as one JSON value for a member added | `the_value_of_an_operation_is_exactly_one_json_value` |
| lint-8 | `recipes.rs`: value of an operation: not read as one JSON value for a literal replaced | `the_value_of_an_operation_is_exactly_one_json_value` |
| lint-8 | `recipes.rs`: fixture of a literal replaced: the value it holds at the member no longer compared | `the_fixture_of_a_literal_replaced_holds_the_operations_value_at_the_member` |

M7 (the owners of a kept signature restricted to one) is red because the order vector and its negative twin assemble one recipe and each owns the kept signature through its own clean twin comparison: the union of the owners is what lets both pass. The twin side of a kept signature declared `fails` is reached only by an order vector whose faults both change a signed input (`a_negative_twin_may_hold_the_kept_signature_it_already_fails`).

The rows A2 to A5 of the table of the literal replaced ran again on the code of these fixes and are still red (A1, whose arm now reads the literal it targets, is covered by `a_literal_replaced_names_nothing_but_a_member_the_template_fixes_as_a_literal` and the rows M8 and M9).

### The fixes of the third and fourth review rounds (#126), run inside the sandbox

The rows ran on the code as it stands, each inside `task -x sandbox:run`, on one fresh copy of the workspace per row with every source of the copy touched (the driver `target/lot1-run/126/mutate2.py`, the mutants `mutants10.json` and `mutants11.json`); each mutant was read before it ran. Third round: a member added that the object holds already is refused (`assembled.rs`); the reject fixture of a member added fails for the member of the operation's name, that of a member removed for the member the recipe removes (`Failure` gains the `subject` of a `required` and of an `additionalProperties` failure), and that of an entry removed holds as many items as the recipe's array after the removal; the entries under the place of a member removed no longer count for the sibling (`remaining_entries`). Fourth round: a member set of an array on both sides is refused, in the clear share and in the clear payload of a recipe, the item words are judged in that payload with the helper of the clear share (moved to `value.rs`), and an item added at the place the twin changes establishes no organisation of a delegation table. The sibling count (H2) and the count of a vector's input (H3) first survived: the first was seen by a recipe whose entries remain one, the second by the number of entries a finding names. Two further rows are the harness of the generator (below).

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `assembled.rs`: member added: a member the object holds already accepted | `a_member_added_that_the_object_holds_is_a_member_repeated_and_is_refused` |
| lint-8 | `recipes.rs`: reject fixture of a member added: the name of the member no longer compared | `a_free_shape_recipe_names_the_reject_fixture_of_its_operation` (+1 more) |
| lint-8 | `recipes.rs`: reject fixture of a member removed: the member the fixture lacks no longer compared | `a_free_shape_recipe_names_the_reject_fixture_of_its_operation` |
| lint-8 | `recipes.rs`: reject fixture of an entry removed: the count of items no longer compared | `the_entry_removed_leaves_as_many_items_as_the_fixture_that_empties_the_array` |
| lint-8 | `schema.rs`: failure of a schema: the member of an additionalProperties failure not kept | `a_container_fixture_of_its_class_passes_and_another_is_red` (+3 more) |
| lint-7 | `recipes.rs`: entries that remain: the operations that remove no longer read (every entry counts) | `the_entries_of_a_removed_nested_container_ask_no_sibling` |
| lint-7 | `recipes.rs`: entries that remain: the sibling count taken from all the entries | `the_sibling_count_is_that_of_the_entries_that_remain` |
| lint-7 | `recipes.rs`: entries that remain: the count of a vector's input taken from all the entries | `the_vector_that_assembles_a_recipe_counts_the_entries_that_remain` |
| lint-7 | `recipes.rs`: entries that remain: the equality of the entries of an envelope taken from all of them | `the_entries_of_a_removed_nested_container_ask_no_sibling` |
| lint-4 | `relational.rs`: member set of an array (clear file): the array on both sides accepted | `an_array_changes_by_its_items_and_never_by_a_member_set_of_the_whole_array` |
| lint-4 | `recipes.rs`: member set of an array (clear payload of a recipe): the array on both sides accepted | `an_item_of_a_clear_payload_of_a_recipe_is_added_or_removed_by_the_item_words` |
| lint-4 | `relational.rs`: delegation table: the signer at the place the twin changes establishes the organisation | `a_signer_added_at_the_start_of_a_delegation_table_establishes_no_organisation` |
| lint-4 | `recipes.rs`: item added in a clear payload of a recipe: a moved item accepted | `an_item_of_a_clear_payload_of_a_recipe_is_added_or_removed_by_the_item_words` |
| lint-4 | `recipes.rs`: item added in a clear payload of a recipe: the word refused as before | `an_item_of_a_clear_payload_of_a_recipe_is_added_or_removed_by_the_item_words` |
| lint-4 | `recipes.rs`: item removed in a clear payload of a recipe: the word refused as before | `an_item_of_a_clear_payload_of_a_recipe_is_added_or_removed_by_the_item_words` |
| generator | `generate.py`: the offset of a signature variant read with `isinstance(..., int)`, which holds for `true` | the generator over a plan whose variant has `"offset": true`: refused by name ("an `offset` inside the signature") with the check as it is; with `isinstance`, 99 files written and the gate green on `true` taken for 1 |
| generator | `generate.py`: the offset of an input variant read with `isinstance(..., int)` | the same, for `input-byte-flipped`: refused by name ("a `target`, payload or protected, and an `offset`") with the check as it is; accepted with `isinstance` |

The two generator rows ran in the harness of the table of the variants (`runvariants.py`, a scratch plan, a fresh copy under the sandbox): the generator has no test of its own in the tree. Not mutated, so unguarded as far as this table says: the message of the finding of an entry removed whose count differs, which the test names by its fixture alone.

### The fixes of the fifth review round (#126), run inside the sandbox

The rows ran on the code as it stands, each inside `task -x sandbox:run`, on one fresh copy of the workspace per row with every source of the copy touched (the driver `target/lot1-run/126/mutate2.py`, the mutants `mutants12.json`); each mutant was read before it ran. The comparison of two clear documents for a declared change is one function, `clear_change` (`relational.rs`): whether the change is real for its word, the array rule, a member set above several places, the value rule, and the places that differ outside the scope of the change. The clear share keeps its derived and dependent places, a clear payload of a recipe allows none; `without`, which the recipe branch used and which copied the decoding of pointer tokens, is gone, the decoding being that of `Json::pointer` and `child`. A vector names a clear file once. The entry maps of a sibling pair are built from `remaining_entries`. O2 survived the first run: a clear file changed with another difference in it had no test; it has one. O2b is the same place for the vector's own input. The row that only the last changed pair is judged is the row O4: with a file named once, only one pair of a vector is the changed one. The `~` and `/` of a token are read by `unescape_token`, whose two branches are the rows O6a and O6b.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `recipes.rs`: clear payload of a recipe: the places outside the change no longer a second difference | `the_clear_payload_of_a_recipe_holds_no_other_difference_than_the_change` |
| lint-4 | `relational.rs`: clear file of a vector: the places outside the change no longer carried to the dependents | `a_clear_file_changed_holds_no_other_difference_than_the_change` |
| lint-4 | `relational.rs`: vector input: the places outside the change no longer carried to the dependents | `a_dependent_neither_recomputable_nor_declared_is_red` (+2 more) |
| lint-4 | `relational.rs`: clear change: the value declared no longer compared with the value at the place | `a_declared_value_the_vector_does_not_hold_is_red` (+2 more) |
| lint-4 | `relational.rs`: clear change: a value declared with an item removed accepted | `an_item_removed_that_declares_a_value_is_red` (+1 more) |
| lint-4 | `relational.rs`: clear files of a vector: one file named twice accepted | `a_clear_file_is_named_once_by_a_vector` |
| lint-4 | `relational.rs`: clear change: a member set of an array on both sides accepted | `an_array_changes_by_its_items_and_never_by_a_member_set_of_the_whole_array` (+1 more) |
| lint-4 | `relational.rs`: clear change: a member set above several places accepted | `a_member_set_above_two_changed_members_is_red` |
| lint-4 | `value.rs`: pointer token: `~1` no longer decoded as `/` | `the_members_of_a_clear_payload_are_named_by_their_pointer_tokens_decoded` |
| lint-4 | `value.rs`: pointer token: `~0` no longer decoded as `~` | `the_members_of_a_clear_payload_are_named_by_their_pointer_tokens_decoded` |
| lint-7 | `recipes.rs`: sibling: the entries of both recipes taken from all the entries, the removed ones too | `siblings_that_share_a_recipe_whose_signatures_are_removed_hold_the_entries_that_remain` |

The two other uses of the entries of a `Built` in the sibling code are right as they are: `reindexed` counts the entries of each envelope BEFORE the operations, because the pointer of an operation names the entry of the structure the operation acts on (removing the entries first would move the index it names); and `outside`, the slots beside the entries of the two recipes, takes the envelopes of all the entries, so that the slots of a removed array of entries, which stay in `Built`, are no slot outside the entries (the two recipes of a pair hold them in their own order).
### The command surface, the test surface, the operation `cli.surface` and its vectors (#52), edited by hand

Each mutation is an edit of the contract crate (a registry list, a vocabulary word, a wire type), of a contract or operation schema, of the published registry, of a shard or vector under `conformance/`, or of a branch of the lint or of the reader, restored byte for byte after its run (the file's bytes compared with those saved before; after a mutation under `conformance/`, `task conformance:index` ran again before the test was read): none starts a program, touches a path or reads a home directory, so none runs under `sandbox:run` (record 0007, section 6, rule 7, last sentence). Tests are the unit tests of the contract crate and `tests/schemas.rs`, `tests/wire.rs` and `tests/lint.rs` of the conformance crate.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| registry | `id.rs`: `document_too_large` removed from the codes of the row `equipage.cli/1` | `the_codes_of_the_command_surface_are_the_codes_the_binary_emits` |
| registry | `limits.rs`: the descriptor's bound written 262 145 | `the_descriptor_of_the_applied_record_is_bounded_at_262_144_bytes` |
| schema | `cli.schema.json`: `applied_verdict` dropped from the required members of the status document | `each_document_of_an_answer_is_the_answer_plus_its_envelope` |
| vocab | `vocab.rs`: the word `checked` of `CliOutcome` spelt `check` | `the_outcomes_of_the_documents_are_the_words_of_cli_outcome` |
| schema | `cli.schema.json`: `test` added to the kinds of the release root | `the_release_version_announces_pilot_or_production_and_the_test_version_test` (+1 more) |
| schema | `cli.schema.json`: the option `--json` of `version` renamed `--root` | `the_release_grammar_names_no_input_a_release_build_refuses` |
| schema | `cli-test.schema.json`: the time option renamed `--time` | `the_test_grammar_is_the_release_grammar_after_the_time_option` |
| wire | `reader.rs`: `raw_member` reads the span into a `serde_json::Value` and writes it again | `the_applied_record_of_an_apply_document_comes_out_as_its_exact_bytes` |
| wire | `cli.rs`: the refusal document keeps no detail, its code's shape unread | `a_refusal_document_refuses_a_detail_its_code_does_not_name` |
| wire | `cli.rs`: a fixed word (`schema`, `outcome`, `root`) accepts any word | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `cli.rs`: `present` removed from `StatusDocument.applied` | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `cli.rs`: the member `entry` dropped from `AdmitDocument` | `a_document_less_its_envelope_is_its_answer_member_for_member` (+2 more) |
| lint-9 | `lint.rs`: an argument list accepted in a vector of any operation | `an_argument_list_in_a_vector_of_another_operation_is_red` |
| lint-9 | `lint.rs`: a descriptor number written twice accepted | `a_descriptor_number_written_twice_is_red` |
| lint-9 | `lint.rs`: the root fingerprint of a version expectation left uncompared with its build | `a_version_expectation_off_the_fingerprint_of_its_build_is_red` |
| lint-9 | `lint.rs`: the floor of a version expectation left uncompared with its build | `a_version_expectation_off_the_floor_of_its_build_is_red` |
| schema | `cli.surface/input.schema.json`: a descriptor holding bytes accepted from number 1 | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: a closed descriptor accepted from number 2 | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: `closed` accepted false | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: the root of a version expectation any string | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| lint-9 | `vectors/cli.surface/version/test-root-2.json`: the floor of the expectation one day later, the index written again | `the_repository_tree_passes` |
| lint-5 | `mutations/cli.surface/surface.json`: the entry of `refused/key` reddening nothing, the index written again | `the_repository_tree_passes` |
| lint-10 | `0002/61.json`: the share of `0002-V18` naming `refused/root` in place of `descriptor/empty`, the index written again | `the_repository_tree_passes` |
| lint-10 | `0001/52.json`: the share of `0001-V04` removed, its `not-data` left alone, the index written again | `the_repository_tree_passes` |
| lint-10 | `0001/52.json`: `descriptor/empty` added to the vectors of (`usage_invalid`, null), the index written again | `the_repository_tree_passes` |
| lint-10 | `tests/lint.rs`: the miniature copies the shards unchanged, their vectors with them | `the_miniature_as_built_passes_and_names_what_it_judged` |
| schema | `cli.schema.json`: the detail word of a refusal back to `^[a-z0-9#_-]+$` | `every_detail_word_pattern_admits_every_word_of_the_detail_vocabularies` (+2 more) |
| schema | `host-operations.schema.json`: the detail word of a publication's refusal back to `^[a-z0-9#_-]+$` | `every_detail_word_pattern_admits_every_word_of_the_detail_vocabularies` |
| schema | `verify/table/expect.schema.json`: the detail word back to `^[a-z0-9#_-]+$` | `every_detail_word_pattern_admits_every_word_of_the_detail_vocabularies` |
| schema | `cli.schema.json`: the consent entry admitted again as the detail of a refusal | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` (+1 more) |
| schema | `cli.schema.json`: `release` admitted again as the document of a refusal | `the_document_of_a_refusal_of_the_surface_is_every_kind_but_release` (+2 more) |
| schema | `cli.surface/expect.schema.json`: `release` admitted again as the document of a refusal | `the_document_of_a_refusal_of_the_surface_is_every_kind_but_release` (+1 more) |
| schema | `cli.schema.json`: the operand of `org import` written `<path>` | `the_release_grammar_is_pinned_whole` |
| schema | `cli.schema.json`: `resolve` given `--applied-record-fd`, optional | `the_release_grammar_is_pinned_whole` |
| schema | `cli.schema.json`: the descriptor of `org admit` optional | `the_release_grammar_is_pinned_whole` |
| schema | `cli.schema.json`: the descriptor of `org apply` before the six options of the position | `the_release_grammar_is_pinned_whole` |
| schema | `cli.schema.json`: the value of `--delegation-version` a digest | `the_release_grammar_is_pinned_whole` |
| schema | `cli.schema.json`: `version` given the operand `<org-id>` | `the_release_grammar_is_pinned_whole` |
| schema | `cli.schema.json`: the descriptor value of `org status` a path | `the_release_grammar_is_pinned_whole` |
| schema | `cli-test.schema.json`: the time option required | `the_test_grammar_is_the_release_grammar_after_the_time_option` |
| schema | `cli.schema.json`: the code of a refusal any string | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` (+1 more) |
| schema | `cli.schema.json`: the signer of a refusal any string | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` (+1 more) |
| schema | `cli.schema.json`: `bundle` dropped from the documents of a refusal | `the_document_of_a_refusal_of_the_surface_is_every_kind_but_release` |
| schema | `cli.schema.json`: `root_fingerprint` of the release version optional | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` (+1 more) |
| schema | `cli.schema.json`: `root` of the release version optional | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` (+1 more) |
| schema | `cli-test.schema.json`: `root_fingerprint` optional | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` (+1 more) |
| schema | `cli-test.schema.json`: `root` optional | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` (+1 more) |
| schema | `cli.schema.json`: `signer` of a refusal optional | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` (+1 more) |
| wire | `refusal.rs`: a refusal member written twice read again, the last kept | `a_refusal_document_with_any_member_written_twice_fails` (+1 more) |
| wire | `cli.rs`: `schema` or `outcome` of a refusal document written twice read again | `a_refusal_document_with_any_member_written_twice_fails` |
| wire | `refusal.rs`: a missing `signer` read as null | `a_refusal_document_missing_any_member_fails_and_names_it` (+2 more) |
| wire | `refusal.rs`: a missing `document` read as null | `a_refusal_document_missing_any_member_fails_and_names_it` (+2 more) |
| wire | `cli.rs`: a missing `schema` of a refusal document read as `equipage.cli/1` | `a_refusal_document_missing_any_member_fails_and_names_it` (+1 more) |
| wire | `cli.rs`: a missing `outcome` of a refusal document read as `refused` | `a_refusal_document_missing_any_member_fails_and_names_it` |
| wire | `cli.rs`: `present` removed from `StatusDocument.generation` | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `cli.rs`: `present` removed from `StatusDocument.validity` | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `cli.rs`: `present` removed from `StatusDocument.applied_verdict` | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `cli.rs`: `present` removed from `AdmitDocument.applied_verdict` | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `cli.rs`: `present` removed from `AdmitDocument.applied` | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `cli.rs`: the root `test` accepted in a release version document | `each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says` |
| wire | `cli.rs`: `ImportDocument.outcome` any word of `cli_outcome` | `each_document_type_refuses_the_outcome_of_another` |
| registry | `id.rs` and `contracts.json`: `state_conflict` added to the codes of the row `equipage.cli/1`, both alike | `the_codes_of_the_command_surface_are_the_codes_the_binary_emits` |
| wire | `reader.rs`: `raw_member` reads a backslash in a string as no escape | `the_span_of_a_member_is_exact_whatever_its_spelling` |
| wire | `reader.rs`: `raw_member` skips spaces and line feeds alone between tokens | `the_span_of_a_member_is_exact_whatever_its_spelling` |
| wire | `reader.rs`: `raw_member` ends a scalar at a delimiter alone, not at whitespace | `the_span_of_a_member_is_exact_whatever_its_spelling` |
| wire | `reader.rs`: `raw_member` compares a member name as written, its escapes unread | `the_span_of_a_member_is_exact_whatever_its_spelling` |
| wire | `reader.rs`: `raw_member` reads a document it never parsed as a clear payload | `the_span_of_a_member_is_exact_whatever_its_spelling` |
| lint-9 | `lint.rs`: the checks of the command surface run on the vector's own operation alone, its steps unread (equivalent of the reviewer's LM2 on the code driven by `parts`) | `an_argument_list_in_a_step_of_another_operation_is_red` (+1 more) |
| lint-9 | `lint.rs`: the operation of a step taken from the vector's (equivalent of LM3) | `an_argument_list_in_a_step_of_another_operation_is_red` |
| lint-9 | `lint.rs`: an empty argument list tolerated in another operation (LM12) | `an_empty_argument_list_in_a_vector_of_another_operation_is_red` |
| lint-9 | `lint.rs`: a descriptor written twice flagged at position 1 alone (LM15) | `a_descriptor_number_written_again_after_another_is_red` |
| lint-9 | `lint.rs`: the version check on the vector's own expectation alone, a step's unread | `a_version_expectation_of_a_step_off_the_fingerprint_of_its_build_is_red` |
| lint-9 | `lint.rs`: a record carried as `b64u` at `applied` accepted with no file of `clear` holding it | `a_record_carried_as_b64u_that_no_clear_file_holds_is_red` |
| lint-9 | `lint.rs`: any JSON value at `applied` taken for a record, not one object alone | `bytes_at_applied_that_are_no_json_object_need_no_clear_file` |
| lint-9 | `descriptor/record-bytes.json` and `order/root-with-record-bytes.json`: the `bundle_sha384` of the record in their `b64u` changed alike, the index written again | `the_repository_tree_passes` |
| schema | `cli.surface/input.schema.json`: `arguments` of any type (I2) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: an argument of any type (I3) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: the space refused in an argument (I4) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: the tilde refused in an argument (I5) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: `stdin` of any shape, its byte form dropped (I7) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: `descriptors` of any type (I8) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: a descriptor holding bytes accepted from number 2 (I9) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: the number of a descriptor holding bytes of any type (I10) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: the number of a descriptor holding bytes optional (I11) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: the number of a closed descriptor optional (I12) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: the number of a closed descriptor of any type (I13) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/input.schema.json`: the byte form of `applied` dropped (I14) | `a_descriptor_file_named_with_another_schema_is_red` (+2 more) |
| schema | `cli.surface/expect.schema.json`: `signer` of a refusal optional (E2) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: `document` of a refusal optional (E3) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: `code` of a refusal optional (E4) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: the code of a refusal any string (E5) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: `root` dropped from the documents of a refusal (E6) | `the_document_of_a_refusal_of_the_surface_is_every_kind_but_release` (+1 more) |
| schema | `cli.surface/expect.schema.json`: the signer of a refusal any string (E7) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: the detail word of a refusal any string (E8) | `every_detail_word_pattern_admits_every_word_of_the_detail_vocabularies` (+1 more) |
| schema | `cli.surface/expect.schema.json`: `published` dropped from the answers (E9) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: `checked` dropped from the answers (E10) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: `applied` dropped from the answers (E11) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: `root_fingerprint` of the version expectation optional (E13) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: the fingerprint of the version expectation any string (E14) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: the floor of the version expectation any string (E15) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| schema | `cli.surface/expect.schema.json`: the outcome of a refusal any string (E16) | `the_input_and_expectation_of_cli_surface_hold_their_shape` |
| lint-5 | `mutations/cli.surface/surface.json`: `version/test-root-2` left out of the `reddens` of `M-cli-version-refused`, the index written again | `the_repository_tree_passes` |
| lint-5 | `vectors/cli.surface/descriptor/closed-unnamed.json`: `M-cli-org-status-refused` left out of its `mutations`, the index written again | `the_repository_tree_passes` |
| lint-10 | `0007/52.json`: `0007#3.5` claimed whole by its guards again, the index written again | `the_shards_give_each_row_pair_and_rule_its_disposition_as_pinned` |
| lint-10 | `0001/52.json`: `0001#3.2` claimed whole by its vectors again, the index written again | `the_shards_give_each_row_pair_and_rule_its_disposition_as_pinned` |
| lint-4 | `relational.rs`: `option-added` applies nothing | `an_option_added_with_its_value_passes_as_one_field` (+1 more) |
| lint-4 | `relational.rs`: `option-removed` applies nothing | `an_option_removed_with_its_value_passes_as_one_field` |
| lint-4 | `relational.rs`: `option-set` applies nothing | `an_option_set_to_a_unit_of_another_length_passes_as_one_field` |
| lint-4 | `relational.rs`: `option-moved` applies nothing | `an_option_moved_with_its_value_passes_as_one_field` |
| lint-4 | `relational.rs`: the argument list of a step no place of an operation of a command line | `an_option_added_in_a_step_of_cli_surface_passes_as_one_field` |
| lint-4 | `relational.rs`: the negative's argument list compared with the twin's changed one by its length alone | `an_option_declared_at_another_index_is_red` |
| lint-4 | `relational.rs`: the unit `option-removed` and `option-moved` name taken as the twin's whatever it holds | `an_option_removed_that_the_twin_does_not_hold_there_is_red` |
| lint-4 | `relational.rs`: a unit of more than two tokens accepted | `a_unit_of_three_tokens_is_red` |
| lint-4 | `relational.rs`: a unit of no token accepted (the lint then panics on its first token) | `a_unit_of_three_tokens_is_red` |
| lint-4 | `relational.rs`: a first token without `--` accepted | `a_unit_whose_first_token_is_no_option_is_red` (+1 more) |
| lint-4 | `relational.rs`: a second token beginning with `--` accepted | `a_unit_of_two_options_is_red` |
| lint-4 | `relational.rs`: an operation of a command line accepted at any array | `an_option_change_outside_the_arguments_of_cli_surface_is_red` |
| lint-4 | `relational.rs`: the lengths of the two argument lists left uncompared | `two_differences_under_one_option_change_are_red` |
| lint-4 | `relational.rs`: the old unit of `option-set` not judged as a unit | `an_option_set_over_a_token_that_is_no_option_is_red` |
| lint-4 | `relational.rs`: an operation of a command line that leaves the argument list unchanged accepted | `an_option_moved_to_its_own_place_is_red` |
| lint-4 | `relational.rs`: an `option-added` of one token followed by a value accepted | `an_option_added_alone_in_front_of_an_operand_is_red` |
| lint-4 | `relational.rs`: an `option-added` put between an option and its value accepted | `a_unit_put_between_an_option_and_its_value_is_red` |
| lint-4 | `relational.rs`: an `option-removed` of one token whose value follows in the twin accepted | `an_option_removed_without_the_value_that_follows_it_is_red` |
| lint-4 | `relational.rs`: an `option-removed` taken from between an option and its value accepted | `a_unit_taken_from_between_an_option_and_its_value_is_red` |
| lint-4 | `relational.rs`: the old unit of `option-set` of one token whose value follows accepted | `an_option_set_that_leaves_the_old_value_behind_is_red` |
| lint-4 | `relational.rs`: the new unit of `option-set` of one token followed by a value accepted | `an_option_set_whose_new_unit_takes_a_value_is_red` |
| lint-4 | `relational.rs`: an `option-moved` of one token off the value that follows it in the twin accepted | `an_option_moved_off_the_value_that_follows_it_is_red` |
| lint-4 | `relational.rs`: an `option-moved` of one token put in front of a value accepted | `an_option_moved_in_front_of_a_value_is_red` |
| lint-4 | `relational.rs`: an `option-moved` taken from between an option and its value accepted | `a_unit_moved_from_or_to_between_an_option_and_its_value_is_red` |
| lint-4 | `relational.rs`: an `option-moved` put between an option and its value accepted | `a_unit_moved_from_or_to_between_an_option_and_its_value_is_red` |
| lint-4 | `relational.rs`: a one-token unit always whole, whatever follows it | `an_option_removed_without_the_value_that_follows_it_is_red` (+5 more) |
| lint-4 | `relational.rs`: `--` alone accepted as the first token of a unit | `a_double_dash_taken_for_an_option_is_red` |
| lint-4 | `relational.rs`: `--` taken for an option whose value follows | `an_item_change_of_a_lone_token_or_of_a_value_passes` |
| lint-4 | `relational.rs`: an `item-removed` of an option whose value follows accepted | `an_item_removed_that_is_an_option_with_its_value_is_red` |
| lint-4 | `relational.rs`: an `item-added` of an option whose value follows accepted | `an_item_added_that_is_an_option_with_its_value_is_red` |
| lint-4 | `relational.rs`: a `member-set` over an option whose value follows in the twin accepted | `an_item_set_over_or_to_an_option_with_its_value_is_red` |
| lint-4 | `relational.rs`: a `member-set` to an option whose value follows in the negative accepted | `an_item_set_over_or_to_an_option_with_its_value_is_red` |
| lint-4 | `relational.rs`: the unit `option-moved` names at `from` taken as the twin's whatever it holds | `an_option_moved_whose_value_changes_on_the_way_is_red` |
| lint-4 | `relational.rs`: no place outside the argument list counted beside an operation of a command line | `an_option_change_beside_a_difference_outside_the_arguments_is_red` |
| lint-4 | `relational.rs`: an index written with a leading zero accepted | `an_option_index_written_with_a_leading_zero_is_red` |
| lint-4 | `relational.rs`: a first token beginning with one dash accepted | `a_unit_whose_first_token_has_one_dash_is_red` |
| lint-4 | `relational.rs`: a second token beginning with one dash refused (stricter) | `a_value_that_is_one_dash_passes` |
| lint-9 | `lint.rs`: a record carried as `b64u` compared with its clear file by length | `a_record_carried_as_b64u_one_byte_off_its_clear_file_is_red` |
| lint-9 | `lint.rs`: a record carried as `repeat` at `applied` skipped | `a_record_carried_as_repeat_is_red_until_136_answers` |
| schema | `host-operations.schema.json`: a later detail member that refuses `x5t#S256`, by a pattern in a branch, by a pattern written directly or by a `$ref` in a branch | `every_detail_word_pattern_admits_every_word_of_the_detail_vocabularies` |
| lint-5 | `mutations/cli.surface/surface.json`: the entry of `grammar/operand-in-verb-position` reddening the id it held before its rename, the index written again | `the_repository_tree_passes` |

### The recipe material of an expected tree (#121), edited by hand

Each mutation is one exact text replacement in `recipes.rs` or `lint.rs` of the conformance crate, restored byte for byte after its run (the file's bytes compared with those saved before), and each mutant compiled: none starts a program, touches a path or reads a home directory, so none runs under `sandbox:run` (record 0007, section 6, rule 7, last sentence). Each row ran the six tests of the expected tree in `tests/lint.rs` (filters `expected_tree`, `expect_tree`); a row names every test that went red, each on its own `assert_eq!` (the run's exit code in `red`, or the finding lines). Mutant M1 is the code as it stood before this change: the permutation processing read the recipe of an expected tree as an input.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-7 | `recipes.rs`: `assembled_inputs` keeps a place in an expectation (M1) | `a_recipe_of_two_entries_in_an_expected_tree_asks_for_no_sibling`; run again over the whole of `tests/lint.rs` after the first review round, also `an_expected_tree_gives_a_container_vector_no_fixture_class`, `a_recipe_in_an_expected_tree_routes_no_twin` and `a_held_key_in_the_expected_tree_of_its_negative_alone_is_red` |
| lint-7 | `lint.rs`: a step's expectation no longer one in `in_expectation` (M2) | `a_recipe_of_two_entries_in_an_expected_tree_asks_for_no_sibling` (step form) |
| lint-8 | `recipes.rs`: a recipe that does not exist not reported in an expectation (M3) | `an_expected_tree_that_names_no_recipe_is_red` |
| lint-8 | `recipes.rs`: a recipe that does not exist not reported under a step (M4) | `an_expected_tree_that_names_no_recipe_is_red` (step form) |
| lint-8 | `recipes.rs`: the length not compared in an expectation (M5) | `an_expected_tree_off_its_recipe_length_is_red` |
| lint-8 | `recipes.rs`: the digest not compared in an expectation (M6) | `an_expected_tree_off_its_recipe_digest_is_red` |
| lint-8 | `recipes.rs`: `vector_assemblies` reads `assembled_inputs`, the inputs alone (M7) | `an_expected_tree_that_names_no_recipe_is_red`, `an_expected_tree_off_its_recipe_length_is_red`, `an_expected_tree_off_its_recipe_digest_is_red` |

The first review round of #121 ran each mutant below over the whole of `tests/lint.rs`, same protocol (one exact replacement, compiled, restored byte for byte, none under `sandbox:run` for the same reason). Lint rule 7 compares the places of an expected tree too, where the sibling expects the sibling recipe; the fixture class, the routing of a twin and the held-for vector of a key read the inputs alone; a bound never lies in an expectation. Mutant A3 is the comparison as it stood before the round, both sides on the inputs.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-7 | `relational.rs`: rule 7 reads the vector's own places from `assembled_inputs` (A1) | `siblings_that_expect_the_same_recipe_in_their_tree_are_red`, `siblings_that_expect_the_sibling_recipe_in_their_tree_differ_in_expect_until_59` |
| lint-7 | `relational.rs`: rule 7 reads the sibling's places from `assembled_inputs` (A2) | `siblings_that_expect_the_same_recipe_in_their_tree_are_red`, `siblings_that_expect_the_sibling_recipe_in_their_tree_differ_in_expect_until_59` |
| lint-7 | `relational.rs`: both sides from `assembled_inputs`, two replacements (A3) | `siblings_that_expect_the_same_recipe_in_their_tree_are_red` |
| lint-7 | `recipes.rs`: `assembled_inputs` keeps `/input/` alone (N1) | `a_recipe_of_two_entries_in_a_step_input_or_a_starting_tree_asks_for_a_sibling` |
| lint-7 | `recipes.rs`: `assembled_inputs` drops `/tree/` (N1b) | `a_recipe_of_two_entries_in_a_step_input_or_a_starting_tree_asks_for_a_sibling` (tree form) |
| lint-7 | `recipes.rs`: `assembled_inputs` drops `/steps/` (N1c) | `a_recipe_of_two_entries_in_a_step_input_or_a_starting_tree_asks_for_a_sibling` (step form) |
| lint-3 | `lint.rs`: the fixture class reads `assemblies` (B1) | `an_expected_tree_gives_a_container_vector_no_fixture_class` |
| lint-4 | `relational.rs`: the routing of a twin reads `assemblies` (B2) | `a_recipe_in_an_expected_tree_routes_no_twin` |
| lint-8 | `recipes.rs`: the held-for vector of a key reaches it through `assembled` (B3) | `a_held_key_in_the_expected_tree_of_its_negative_alone_is_red` |
| lint-8 | `recipes.rs`: another vector reaches a held key through `inputs` (B4) | `a_held_key_in_the_expected_tree_of_another_vector_is_red` |
| lint-9 | `lint.rs`: a bound in an expectation not refused (C1) | `a_bound_in_an_expectation_is_red`, `a_repeat_in_a_step_expectation_is_red` |
| summary | `main.rs`: the count of `vector_assemblies` named `assembled input(s)` again (D1) | `the_miniature_as_built_passes_and_names_what_it_judged`, `siblings_that_assemble_two_recipes_in_the_other_order_pass`, `the_recipes_of_the_repository_pass_and_the_lint_says_what_it_judged` |

The second review round of #121 ran each mutant below over the whole of `tests/lint.rs`, same protocol (one exact replacement, compiled, restored byte for byte, none under `sandbox:run` for the same reason). Lint rule 7 reports places that differ, an expected tree's too, as a finding, never a lookup that panics; the held-for negative and its sibling reach a held key through their inputs alone, any other vector through any place; a bound lies under the vector's input or a step's input alone. Mutant C2 is the name test an earlier round used, `/expect` anywhere in the pointer.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-7 | `relational.rs`: the comparison of the two place sets disabled (R1) | `siblings_whose_expected_trees_assemble_at_other_places_are_red` |
| lint-8 | `recipes.rs`: the sibling of the held-for negative reaches a held key through any place, its negative alone through its inputs (H3) | `a_held_key_in_the_expected_trees_of_its_negative_and_its_sibling_alone_is_red` |
| lint-8 | `recipes.rs`: another vector voids the exemption of a kept signature through its inputs alone (K1) | `a_kept_signature_recipe_in_the_expected_tree_of_another_vector_is_red` |
| lint-8 | `lint.rs`: the kind of every vector read as `negative` (L2) | `a_key_held_for_a_positive_vector_is_red` |
| lint-9 | `lint.rs`: a bound anywhere under `/steps/` accepted (G1) | `a_bound_at_a_step_member_that_is_no_input_is_red`, `a_bound_in_an_expectation_is_red`, `a_repeat_in_a_step_expectation_is_red` |
| lint-9 | `lint.rs`: a bound whose pointer contains `/expect` refused (C2) | `a_bound_at_an_input_member_named_expect_passes` |
| lint-3 | `lint.rs`: the fixture class reads `assemblies` (F1) | `a_container_vector_whose_recipe_is_in_its_expected_tree_alone_is_of_no_class`, `an_expected_tree_gives_a_container_vector_no_fixture_class` |

### A record carried with JSON whitespace around it (#136), edited by hand

Each mutation is one exact text replacement in `lint.rs` of the conformance crate, restored byte for byte after its run (the file's bytes compared with those saved before), and each mutant compiled: none starts a program, touches a path or reads a home directory, so none runs under `sandbox:run` (record 0007, section 6, rule 7, last sentence). Each row ran the five tests of a carried record in `tests/lint.rs` (filter `carried_as`); a row names every test that went red, each on its own assertion (the finding lines, with the case named). Lint rule 9 judges a record carried as `repeat` as one carried as `b64u`: its bytes and those of the file `clear` names, the JSON whitespace of RFC 8259 around each set aside, are the same (0002 rule 5.7 as #136 amends it).

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-9 | `lint.rs`: `without_json_whitespace_around` returns its bytes whole (M1) | `a_record_carried_as_repeat_names_its_clear_file_with_its_whitespace_set_aside` (`record-padded-after`), `a_record_carried_as_b64u_names_its_clear_file_with_its_whitespace_set_aside` (`record-crlf-after`) |
| lint-9 | `lint.rs`: the leading whitespace kept, the trailing set aside (M2) | `a_record_carried_as_repeat_names_its_clear_file_with_its_whitespace_set_aside` (`record-padded-before`), `a_record_carried_as_b64u_names_its_clear_file_with_its_whitespace_set_aside` (`record-tab-space-before`) |
| lint-9 | `lint.rs`: the space alone read as JSON whitespace (M3) | `a_record_carried_as_repeat_names_its_clear_file_with_its_whitespace_set_aside` (`record-padded-after-lf`), `a_record_carried_as_b64u_names_its_clear_file_with_its_whitespace_set_aside` (`record-crlf-after`) |
| lint-9 | `lint.rs`: a `repeat` at a carrier role read as no record (M4) | `a_record_carried_as_repeat_one_byte_off_its_clear_file_is_red` |
| lint-9 | `lint.rs`: the file `clear` names compared with its whitespace kept (M5) | `a_record_carried_as_repeat_names_its_clear_file_with_its_whitespace_set_aside` (`record-padded-after`), `a_record_carried_as_b64u_names_its_clear_file_with_its_whitespace_set_aside` (`record-crlf-after`), `a_record_carried_as_b64u_one_byte_off_its_clear_file_is_red` (`record-same-bytes`) |

### The first review round of #136, edited by hand

The first review round found that lint rule 3 never judged the clear file a carried `b64u` or `repeat` record names at the `bytes` layer, and that three conditions of the carried-record check had no witness. The check moved into one helper, `Judged::carried_records`, which lint rules 3 and 9 both read. Same protocol as the section above: one exact replacement in `lint.rs`, compiled, restored byte for byte, none under `sandbox:run`. Each row ran the seven tests of a carried record in `tests/lint.rs` (filter `carried`). Mutants M1 to M5 of the section above ran again on the helper, each red as before, now also on `the_clear_file_of_a_carried_record_is_read_with_its_whitespace_set_aside` (M1, M2, M3, M5) and `the_clear_file_of_a_carried_record_is_judged_at_every_layer` (M1, M4, M5).

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-3 | `lint.rs`: the files a carried record names left out of the files lint rule 3 judges at the `bytes` layer (M6) | `the_clear_file_of_a_carried_record_is_judged_at_every_layer` (`record-failing-b64u-bytes`, the first case of the loop) |
| lint-9 | `lint.rs`: the head of a `repeat` read as its whole record (M7) | `a_record_carried_as_repeat_one_byte_off_its_clear_file_is_red` (`record-off-padded-before`, the record as the tail) |
| lint-9 | `lint.rs`: the clear file read with its trailing whitespace set aside, its leading whitespace kept (M8) | `the_clear_file_of_a_carried_record_is_read_with_its_whitespace_set_aside` (`file-padded-before`) |

### The bounded review round of #136, edited by hand

The bounded round found that lint rule 3 accepted, since the first round, a negative whose carried record names a clear file failing at its declared `fails_at`, as it accepts a `file` input, and that no test witnessed it. Same protocol as the sections above, filter `carried` (eight tests).

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-3 | `lint.rs`: a file a carried record names no longer read as carried when lint rule 3 decides whether it may fail (M9) | `the_clear_file_of_a_carried_record_fails_at_its_place_in_a_negative` (`record-negative-b64u-semantic`), `the_clear_file_of_a_carried_record_is_judged_at_every_layer` |
| lint-3 | `lint.rs`: a carried record's clear file may fail in a negative at every layer but `bytes` (M10, round 3 of #136) | `the_clear_file_of_a_carried_record_fails_at_its_place_in_a_negative` (`record-negative-b64u-bytes`) |
| lint-3 | `lint.rs`: a carried record's clear file may fail in a negative alone, not in an order vector (M11, round 3 of #136) | `the_clear_file_of_a_carried_record_fails_at_its_place_in_a_negative` (`record-order-b64u-semantic`) |

### The template of a generation file (#142), run inside the sandbox

The rows ran on the code as it stands, inside `task -x sandbox:run`, on one copy of the workspace (`Cargo.toml`, `Cargo.lock`, `Taskfile.yml`, `xtask`, `.github`, `crates`, `conformance`, `docs`) under the scratch, its crates.io packages read from a vendored directory (`cargo vendor --locked --versioned-dirs target/vendor`, made outside the sandbox) and one cargo target directory shared by the rows; one exact text replacement in `recipes.rs` of the conformance crate per row, the file restored after it and its bytes compared with those saved before, each mutant compiled, and the whole `--test lint` target run (480 tests): a row names the test that went red on its own assertion, and its "+N more" counts within that target. The driver is `target/lot1-run/142/mutate.py`, the mutants `mutants-c5.json` beside it. An unmutated copy passed the 480 tests. The miniature is `with_generation` of `tests/lint.rs`: the recipe miniature with the generation of `org-a` over its bundle and the sibling over the sibling bundle.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `recipes.rs`: the digest of an encoded bundle taken over the text of its nested recipe, not over the bytes it assembles (M5) | `a_bundle_sha384_off_the_nested_bytes_is_red` (+7 more) |
| lint-8 | `recipes.rs`: the encoded member written from the text of the nested recipe, not from its assembled bytes (M5b) | `a_generation_nests_its_bundle_bytes_and_their_digest` (+8 more) |
| lint-8 | `recipes.rs`: the own source of every trust digest read from the delegation payload (M6) | `a_trust_digest_off_its_source_is_red` (+7 more) |
| lint-8 | `recipes.rs`: a payload source that is the own payload no longer refused (M7) | `a_payload_source_that_equals_the_own_is_red` |
| lint-8 | `recipes.rs`: the bound of a text slot's bytes as written no longer checked, `maxLength` alone left (M8) | `a_writer_of_65_bytes_in_33_scalars_is_red` |
| lint-8 | `recipes.rs`: a text slot written as it stands, with no JSON escape (M9) | `a_writer_with_a_quote_is_escaped` |
| lint-8 | `recipes.rs`: a trust digest without `source` read as `own` (M10) | `a_trust_digest_without_source_is_red` |
| lint-8 | `recipes.rs`: the view a generation recipe writes no longer validated against the schema of its template (M10v) | `a_generation_view_outside_its_schema_is_red` |

### The content of a tree entry by its form, and its key (#142), run inside the sandbox

Same protocol as the section above, the mutants `mutants-c6.json`: one exact text replacement in `trees.rs`, `recipes.rs` or `lint.rs` of the conformance crate, or in `conformance/format/vector.schema.json`, which the miniatures copy from the workspace; the whole `--test lint` target run (490 tests), the row M31 the library's unit tests (filter `trees`). The miniatures are `tree_vector` (a lone vector of the miniature with an environment and a starting tree) and `expected_generation` (the generation of `org-a` in an expected tree) of `tests/lint.rs`.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-1 | `vector.schema.json`: `b64u` admitted as the content of a tree entry (M1) | `b64u_in_a_tree_entry_of_an_ignored_name_is_red` (+1 more) |
| lint-8 | `recipes.rs`: a recipe other than `golden/envelope` may pin its bytes (M2) | `a_pinned_generation_recipe_is_red` |
| lint-1 | `trees.rs`: only the recipe a tree names is held to no operation and no pin, not every recipe it reaches (M3) | `a_pinned_envelope_nested_in_a_tree_is_red` |
| lint-1 | `trees.rs`: a seed accepted at any key, not at a generation or orphan key alone (M4) | `a_file_at_a_lock_key_is_red` |
| lint-1 | `trees.rs`: an entry under a variable whose value is not `scratch` accepted | `an_entry_under_a_variable_that_is_not_scratch_is_red` |
| lint-1 | `trees.rs`: an entry below a file of the same root accepted | `an_entry_below_a_file_is_red` |
| lint-1 | `trees.rs`: a recipe of another template than `generation/1` accepted in a tree | `a_recipe_of_another_template_in_a_tree_is_red` |
| lint-9 | `lint.rs`: a seed at a generation key given no pinned schema, the generation file's | `a_file_byte_input_in_a_role_with_no_pinned_schema_is_red` |
| lint-1 | `trees.rs`: two entries of one key accepted (M32) | `two_entries_of_one_key_are_red` |
| lint-1 | `trees.rs`: the base of the `HOME` route ignored (M31) | `trees::tests::the_base_follows_the_environment` |

### The mutants of #121 run again, and their witnesses on the tree path (#142), run inside the sandbox

#142 makes a tree hold a generation recipe alone, so the tests of #121 that held a recipe of the miniature, the golden envelope or a `repeat` in an expected tree now hold it in `held`, a byte place of the miniature's expectation that the same code judges. Every mutant of the two #121 sections above ran again on the code of #142, reconstructed from the rows and commit messages of #121 (the mutants `mutants-121*.json` beside the driver), same protocol as the sections of #142 above: one exact replacement, compiled, restored byte for byte, the whole `--test lint` target run (500 tests). Each went red; beside its #121 witness on `held`, a new test holds a `generation/1` recipe in an expected tree at the generation key of `org-a` (`generation_tree` of `tests/lint.rs`), so the tree path keeps its own witness.

| rule | mutation applied | test that went red on the tree path (besides the #121 witness) |
| --- | --- | --- |
| lint-7 | `recipes.rs`: `assembled_inputs` keeps a place in an expectation (M1 of #121) | `a_generation_in_an_expected_tree_is_held_to_its_bytes_and_asks_for_no_sibling` (+4 more on the tree path) |
| lint-7 | `lint.rs`: a step's expectation no longer one in `in_expectation` (M2) | `a_generation_in_an_expected_tree_is_held_to_its_bytes_and_asks_for_no_sibling` (step form) |
| lint-8 | `recipes.rs`: a recipe that does not exist not reported in an expectation (M3), under a step (M4) | `an_expected_tree_that_names_no_generation_recipe_is_red` |
| lint-8 | `recipes.rs`: the length (M5), the digest (M6) not compared in an expectation | `an_expected_tree_off_its_generation_length_or_digest_is_red` |
| lint-8 | `recipes.rs`: `vector_assemblies` reads `assembled_inputs` (M7) | `an_expected_tree_that_names_no_generation_recipe_is_red`, `an_expected_tree_off_its_generation_length_or_digest_is_red` |
| lint-7 | `relational.rs`: rule 7 reads the vector's (A1), the sibling's (A2), both (A3) places from `assembled_inputs` | `siblings_that_expect_the_same_generation_in_their_tree_are_red` (+1 or 2 more) |
| lint-7 | `relational.rs`: the comparison of the two place sets disabled (R1) | `siblings_whose_expected_trees_hold_a_generation_and_an_empty_file_are_red` |
| lint-7 | `recipes.rs`: `assembled_inputs` keeps `/input/` alone (N1), drops `/tree/` (N1b), drops `/steps/` (N1c) | `a_recipe_of_two_entries_in_a_step_input_or_a_starting_tree_asks_for_a_sibling` (its starting tree holds a generation recipe) |
| lint-8 | `recipes.rs`: the held-for vector reaches a key through every place (B3) | `a_held_key_in_the_expected_generation_tree_of_its_negative_alone_is_red` (+1 more) |
| lint-8 | `recipes.rs`: another vector reaches a held key through its inputs alone (B4) | `a_held_key_in_the_expected_generation_tree_of_another_vector_is_red` |
| lint-8 | `recipes.rs`: the held-for sibling reaches a key through any place (H3) | `a_held_key_in_the_expected_generation_trees_of_its_negative_and_its_sibling_alone_is_red` |
| lint-9 | `lint.rs`: a bound in an expectation not refused (C1), a bound anywhere under `/steps/` accepted (G1) | `a_bound_at_an_expected_tree_is_red` |
| lint-3 | `lint.rs`: the fixture class reads `assemblies` (B1, F1 of #121) | on `held` alone: `an_expected_tree_gives_a_container_vector_no_fixture_class`, `a_container_vector_whose_recipe_is_in_its_expected_tree_alone_is_of_no_class`. A tree holds no free-shape recipe since #142, so no tree carries a fixture class |
| lint-4 | `relational.rs`: the routing of a twin reads `assemblies` (B2) | on `held` alone: `a_recipe_in_an_expected_tree_routes_no_twin`. Its recipe wraps the clear file the twin changes, an endpoint payload no generation reaches |
| lint-8 | `recipes.rs`: another vector voids a kept exemption through its inputs alone (K1) | on `held` alone: `a_kept_signature_recipe_in_the_expected_tree_of_another_vector_is_red`. Its recipe is an envelope declared `fails`, which no tree holds since #142 |
| lint-8, lint-9, summary | `lint.rs`: every kind read as `negative` (L2); a bound whose pointer holds `/expect` refused (C2); `main.rs`: "assembled input(s)" (D1) | as in #121, no tree involved: `a_key_held_for_a_positive_vector_is_red`; `a_bound_at_an_input_member_named_expect_passes`; the three summary pins |

### A bundle digest derived from the bytes a recipe assembles (#142), run inside the sandbox

Same protocol as the sections of #142 above, the mutants `mutants-c7.json`, one exact replacement in `relational.rs`, the whole `--test lint` target run (505 tests). The miniature is `with_read` of `tests/lint.rs`: a vector of `state/read` whose expected tree holds the generation of `org-a`.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `relational.rs`: the part `assembled` read as the text of the nested recipe (M19) | `a_bundle_digest_over_the_recipe_text_is_red` (+1 more) |
| lint-8 | `relational.rs`: a part that resolves to another template than `bundle/1` accepted (M20) | `an_assembled_part_off_a_bundle_is_red` |
| lint-8 | `relational.rs`: the carriers of `bundle-sha384` not enforced (M21) | `a_read_that_types_its_digest_is_red` |
| lint-8 | `relational.rs`: a carrier enforced where it holds no string (M22) | `a_refusal_needs_no_digest` (+5 more) |

### A twin under another build (#142), run inside the sandbox

Same protocol as the sections of #142 above, the mutants `mutants-c11.json`, one exact replacement in `relational.rs`, the whole `--test lint` target run (509 tests). The miniature is `with_build_twin` of `tests/lint.rs`: the second test root in `build.json`, and `semantic` the negative of `accepted` under it.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-4 | `relational.rs`: the floors of the two entries not compared (M34) | `a_twin_under_another_build_of_another_floor_is_red` |
| lint-4 | `relational.rs`: the fingerprints of the two entries not compared | `a_twin_under_the_same_root_is_red` |
| lint-4 | `relational.rs`: the rest of the two vectors not compared | `a_twin_under_another_build_that_differs_elsewhere_is_red` |
| lint-4 | `relational.rs`: a change of `/build` refused as no place of the input, as before the answer | `a_twin_under_another_build_of_the_same_floor_passes` (+3 more) |

### A strict-file generation, hand-written or with one declared fault (#142), run inside the sandbox

Same protocol as the sections of #142 above, the mutants `mutants-c8.json`, one exact replacement in `seeds.rs` or `recipes.rs`, compiled, restored byte for byte, the tests named run on the copy (`--test lint`, or `--lib` for the two unit tests of `seeds.rs`). The miniature is `with_seeds` of `tests/lint.rs`: `gen` and `gen-reversed` hold the generation of `org-a` and its sibling in their starting trees, and each negative a seed at the same key, through `bundle-withheld`; `strict_file_rows` writes one negative per row (A to L and the lone surrogate), `with_recipe_member_set` row M.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `seeds.rs`: `x-unknown` accepted whatever its value (M11) | `a_seed_leaf_outside_its_closed_source_is_red` |
| lint-8 | `seeds.rs`: a member name off the generation file not refused (M11b) | `a_seed_leaf_outside_its_closed_source_is_red` |
| lint-8 | `seeds.rs`: the canonical form not compared (M12) | `a_seed_not_in_canonical_form_is_red` |
| lint-8 | `seeds.rs`: any string accepted as `bundle` (M13) | `a_placeholder_outside_p_is_red` |
| lint-4 | `seeds.rs`: `bundle_sha384` not held to the placeholder its K form stands for (M14) | `a_k_form_off_its_placeholder_is_red` |
| lint-8 | `recipes.rs` `value_of_form`: `=` kept (M14a, the padded form) | `every_strict_file_row_is_a_seed_beside_its_assembled_twin` (`k-form-0`), `each_k_form_reads_leniently_as_its_placeholder` |
| lint-8 | `recipes.rs` `value_of_form`: a space kept (M14b) | `every_strict_file_row_is_a_seed_beside_its_assembled_twin` (`k-form-1`) |
| lint-8 | `recipes.rs` `value_of_form`: a line break kept (M14c) | `every_strict_file_row_is_a_seed_beside_its_assembled_twin` (`k-form-2`) |
| lint-8 | `recipes.rs` `value_of_form`: `+` not read as `-` (M14d) | `every_strict_file_row_is_a_seed_beside_its_assembled_twin` (`k-form-3`) |
| lint-8 | `recipes.rs` `value_of_form`: unused bits refused (M14e) | `every_strict_file_row_is_a_seed_beside_its_assembled_twin` (`k-form-4`) |
| lint-4 | `seeds.rs`: the finding of a twin whose entry is no assembled generation dropped (M15) | `bundle_withheld_on_a_non_generation_entry_is_red` |
| lint-4 | `seeds.rs`: the inserted bytes of an edit not compared with its class's (M16) | `an_edit_whose_bytes_are_not_its_class_is_red` |
| lint-4 | `seeds.rs`: the differences outside the declared change ignored (M17) | `a_view_that_differs_twice_from_its_twin_is_red` |
| lint-4 | `recipes.rs`: a recipe member set accepted at any member of a slot (M18) | `a_recipe_member_set_off_an_integer_or_a_source_is_red` |
| lint-4 | `recipes.rs`: a recipe member set at an integer read as one at a text slot | `a_trust_refused_after_authentication_is_a_recipe_member_set` |
| lint-4 | `seeds.rs`: `trailing-null` inserting nothing | `every_class_inserts_within_the_seed_and_removes_nothing` |

### Files left in place, and the stored bundle of two siblings in the other order (#142), run inside the sandbox

Same protocol as the section above, the mutants `mutants-c9.json` and `mutants-c9b.json`, one exact replacement in `trees.rs`, `relational.rs`, `recipes.rs` or `lint.rs`, the tests named run on the copy (`--test lint`, or `--lib` for the unit tests of `trees.rs`). The miniatures: `tree_operation` (a generation in the starting and the expected tree), `with_read` (`read` and `read-reversed`, siblings that each leave their own generation in place), `profile_siblings`-like recipes for the descriptor. M28 is not run: every step of stage 1 preserves, so the chain it guarded is #144's. M29 is witnessed on the miniature's operation, not on an import: the guard reads no outcome.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-9 | `trees.rs`: an expected entry other than the one before accepted (M29) | `an_expectation_that_rewrites_or_drops_an_entry_is_red` |
| lint-9 | `trees.rs`: the finding of an expected entry with none before dropped | `an_expected_generation_the_tree_before_does_not_hold_is_red` |
| lint-9 | `trees.rs`: an entry of the tree before missing from the expectation accepted | `an_expectation_that_rewrites_or_drops_an_entry_is_red` |
| lint-9 | `lint.rs`: the carry rules not called | `an_expected_generation_the_tree_before_does_not_hold_is_red` |
| lint-9 | `trees.rs`: `admit` taken as an empty tree (M30) | `a_read_after_admit_uses_the_tree_before_admit` |
| lint-9 | `trees.rs`: a tree-less step other than `admit` accepted | `a_step_after_another_tree_less_step_is_red` |
| lint-9 | `trees.rs`: a publication not refused (M33) | `a_publication_is_red_until_144` |
| lint-9 | `trees.rs`: `bind` in a state sequence not refused | `a_publication_is_red_until_144` |
| lint-9 | `trees.rs`: `state_io` read at step 7 | `a_publication_is_red_until_144` |
| lint-7 | `relational.rs`: the count of inputs in the other order dropped (M23) | `reciprocal_siblings_with_no_input_in_the_other_order_are_red` |
| lint-7 | `relational.rs`: the provenance of a carrier not compared (M24) | `a_hint_derived_from_another_place_than_the_tree_before_is_red` |
| lint-7 | `relational.rs`: the input's organisation ignored in the target (M25) | `a_hint_derived_from_another_organisations_generation_is_red` |
| lint-7 | `relational.rs`: the entries' type, mode and link target not compared (M26) | `siblings_whose_generations_differ_in_mode_are_red` |
| lint-7 | `recipes.rs`: the operation's members dropped from the descriptor (M27) | `siblings_whose_operations_differ_in_a_member_are_red` |
| lint-7 | `relational.rs`: a carrier no longer set apart | `a_bundle_digest_derived_from_a_nested_bundle_passes` |
| lint-7 | `relational.rs`: a generation left in place no longer set apart | `a_generation_left_in_place_is_held_to_its_bytes_beside_its_sibling` |

### The first review round of #142, edited by hand

The first review round found that lint rule 8 demanded the derivation of a stored bundle's digest at the vector's own expectation alone. Written in the expectation of a step, the digest was demanded by nothing, recomputed by nothing, and its provenance accepted: two siblings in a step, each expecting the other's stored bundle, passed. Same protocol as the sections above: one exact replacement in `relational.rs`, compiled, restored byte for byte, none under `sandbox:run`. Each row ran the eleven tests that the filters `in_a_step`, `a_digest_derived_at_a_step`, `read_that_types` and `a_refusal_needs_no_digest` select in `tests/lint.rs`.

| rule | mutation applied | test that went red |
| --- | --- | --- |
| lint-8 | `relational.rs`: `derived_values` visits the vector's part alone, not the steps (D1-a) | `a_read_in_a_step_that_types_its_digest_is_red`, `siblings_in_a_step_that_expect_each_others_digest_are_red`, `a_read_in_a_step_is_derived_at_the_place_of_the_step` |
| lint-8 | `relational.rs`: the carrier read in the vector's own expectation, not in the part's (D1-b) | `a_read_in_a_step_that_types_its_digest_is_red`, `siblings_in_a_step_that_expect_each_others_digest_are_red`, `a_read_in_a_step_is_derived_at_the_place_of_the_step` |
| lint-8 | `relational.rs`: the place of a declared derivation written without the prefix of the step (D1-c) | `a_read_in_a_step_that_types_its_digest_is_red`, `siblings_in_a_step_that_expect_each_others_digest_are_red`, `a_read_in_a_step_is_derived_at_the_place_of_the_step`, `a_read_in_a_step_with_its_digest_derived_passes`, `a_digest_derived_at_a_step_is_recomputed_over_the_assembled_bytes` |
| lint-8 | `relational.rs`: the literal of a declared derivation read in the vector's own expectation alone (D1-d) | `a_read_in_a_step_with_its_digest_derived_passes`, `a_digest_derived_at_a_step_is_recomputed_over_the_assembled_bytes` |
| lint-7 | `relational.rs`: the tree before a step read as the vector's starting tree (D2-a) | `an_admit_after_a_read_targets_the_tree_the_read_leaves`, `an_admit_after_a_read_derived_from_the_starting_tree_is_red` |
| lint-7 | `relational.rs`: the organisation of an admit's record read as the stored one, whatever the record names (D2-b) | `an_admit_whose_record_is_of_another_organisation_is_red` |
| lint-7 | `relational.rs`: the incoming bundle of an import not read for its organisation (D2-c) | `an_unchanged_import_targets_the_organisation_of_its_bundle`, `an_unchanged_import_derived_from_another_organisations_generation_is_red` |
| lint-7 | `relational.rs`: an input organisation outside the identifier grammar accepted (D2-d) | `a_read_whose_organisation_is_no_identifier_and_holds_a_digest_is_red` |
| lint-7 | `relational.rs`: the organisation of the target ignored, the root of the build alone (D2-e) | `an_admit_whose_record_is_of_another_organisation_is_red`, `an_unchanged_import_targets_the_organisation_of_its_bundle`, `an_unchanged_import_derived_from_another_organisations_generation_is_red` |
| lint-7 | `relational.rs`: the delegation payload read as the text of its segment, undecoded (D2-f) | `an_unchanged_import_targets_the_organisation_of_its_bundle`, `an_unchanged_import_derived_from_another_organisations_generation_is_red` |
| lint-9 | `lint.rs`: a record carried as `repeat` read as no record, in the helper `carried_bytes` (#136's M4 run again after the helper moved, D2-g) | `a_record_carried_as_repeat_one_byte_off_its_clear_file_is_red`, `the_clear_file_of_a_carried_record_fails_at_its_place_in_a_negative`, `the_clear_file_of_a_carried_record_is_judged_at_every_layer` |
| lint-9 | `trees.rs`: `admit` taken as an empty tree (#142's M30 run again on `tree_before`, D2-h) | `a_read_after_admit_uses_the_tree_before_admit` |

The same review round found two more defects. An `admit` that carries a refreshed record was always red under lint rule 7: the tree before the operation was looked up only among the operations that expect a tree, and `admit` projects none. And the target of a carrier fell back to "the one generation of the build's root" when the input named no organisation, which refused a faithful `admit` or `unchanged` import on a tree holding two generations and accepted a refreshed record derived from another organisation's. The rows D2-a to D2-f ran the filters `an_admit`, `an_unchanged`, `a_read_whose_organisation`, `in_a_step` and `read_that_types` of `tests/lint.rs`; D2-g ran `carried`; D2-h ran the unit test of `trees.rs` (`--lib -- a_read_after_admit`).

### #142, one change beside the withheld bundle

Each row ran in the sandbox on a workspace copy and compiled. The test failed on its own assertion and the driver restored the source byte for byte.

| Rule | Mutation in `seeds.rs` | Test in `tests/lint.rs` |
| --- | --- | --- |
| lint-4 | Accept a K form beside another change (C-absent) | `a_k_form_beside_another_change_is_red` |
| lint-4 | Require a placeholder only beside a member change (C-edit) | `a_k_form_beside_another_change_is_red` (BOM) |
| lint-4 | Require a placeholder only beside an edit (C-member) | `a_k_form_beside_another_change_is_red` (organisation) |
| lint-4 | Judge only string digests beside another change (C-digest) | `a_non_string_digest_beside_an_edit_is_red` |

### #142, a change inside a stored bundle

In the sandbox, removing the bundle digest dependent from `recipes.rs`
compiled and made `a_nested_signature_change_recomputes_the_stored_bundle_digest`
fail on the second difference at `/bundle_sha384` in both orders (row N).
The driver restored the source byte for byte.

### #142, sibling keys, step continuity and segment roles

Each mutant compiled in the sandbox, failed on the named assertions and
was restored byte for byte.

| Rule | Mutation | Test in `tests/lint.rs` |
| --- | --- | --- |
| lint-7 | `relational.rs`: match assemblies by position instead of tree and key | `a_sibling_may_reorder_the_expected_tree`, `reordering_a_tree_is_not_reversing_its_signatures` |
| lint-9 | `trees.rs`: check only steps consumed by a tree or a carrier | `a_missing_tree_before_a_refused_admit_is_red` |
| lint-4 | `recipes.rs`: allow any slot with different bytes as a segment | `a_generation_writer_is_not_a_segment` |

The sandboxed unit test `trees::tests::a_state_sequence_needs_continuity_even_with_an_implicit_empty_tree` rejects two compiled mutants of `carry_rules`: ignoring the declared layer (implicit state tree), and treating any declared layer as state (semantic control). Both restores were byte-identical.

### #144, declared publication effects and digest sources

Each row changed one production expression in a vendored workspace copy
under `task -x sandbox:run`. The named integration test failed on an
assertion, not a build error. Each source was restored byte for byte;
all 23 selected tests passed together on the restored copy.

| Mutation | Test in `tests/lint.rs` |
| --- | --- |
| Judge step 3 as unchanged | `publication_effects_follow_the_reached_step_standalone_and_in_a_sequence` |
| Let an orphan survive step 7 | `publication_rejects_an_effect_outside_the_reached_step` |
| Accept a new directory other than 0700 | `publication_requires_exact_creation_modes_and_an_empty_lock` |
| Ignore edits to the lock and the foreign key | `publication_preserves_the_permanent_lock_and_the_other_scratch_root` |
| Skip the uncertainty comparison | `publication_uncertainty_is_exclusive_to_the_visible_failed_flush` |
| Accept an output as the published source | `publication_carrier_names_the_incoming_assembly_even_when_the_output_nests_it` |
| Ignore the incoming recipe name | `publication_replaces_the_old_order_and_unchanged_keeps_it` |
| Skip the position comparison | `publication_requires_the_generation_at_its_target_and_the_declared_position` |
| Accept borrowed trust digests | `publication_checks_the_new_generation_even_without_a_success_carrier` |
| Count an output as a reversed input | `publication_rejects_an_output_only_reversal_and_different_sibling_metadata` |
| Accept a 64-byte delegated identifier | `publication_targets_the_delegation_identifier_even_before_a_generation_exists` |
| Drop the import arm of state/tree | `publication_state_tree_discriminates_writer_and_reader` |
| Substitute the older equal generation for the carried one | `publication_after_a_failed_flush_is_visible_to_admit_read_and_unchanged` |
| Ignore changed generation content on preservation | `publication_does_not_exempt_a_later_rewrite_of_the_writer` |
| Allow nesting on a direct source | `publication_checks_a_direct_carrier_without_a_sibling_declaration` |
| Skip component type and mode checks | `publication_rejects_traversal_through_links_even_when_the_links_are_preserved` |
| Allow nonempty lock creation | `publication_distinguishes_the_lock_content_from_the_generation` |
| Omit the nested fixture from sibling comparison | `publication_siblings_compare_nested_operands_and_fixtures_at_the_generation` |
| Ignore the authenticated versions | `publication_indirect_writers_project_the_import_separately` |
| Allow a missing indirect projection | `publication_indirect_step_eight_is_visible_without_an_import_success` |
| Accept any source for resolve | `publication_resolve_and_read_use_the_visible_generation` |
| Allow a stored source without nesting | `an_assembled_part_off_a_bundle_is_red` |
| Ignore the authenticated organisation | `publication_binary_verification_between_reads_carries_its_own_tree` |
| Accept new files other than 0600 | `publication_requires_exact_creation_modes_and_an_empty_lock` |
| Ignore the newly assembled organisation | `publication_checks_the_new_generation_even_without_a_success_carrier` |
| Ignore the newly assembled root | `publication_checks_the_new_generation_even_without_a_success_carrier` |
| Ignore the projected binding | `publication_indirect_writers_project_the_import_separately` |
| Omit the nested value operand from sibling comparison | `publication_siblings_compare_nested_operands_and_fixtures_at_the_generation` |
| Refuse the sibling exception for paired publications | `publication_effects_follow_the_reached_step_standalone_and_in_a_sequence` |

### #144, first review

The seven tests below failed on assertions against the pre-review production
sources in an isolated `xtask sandbox` copy. With the corrections in the
same copy the seven passed. The full workspace gate then ran on the worktree.

| Pre-review behaviour | Test in `tests/lint.rs` |
| --- | --- |
| Permit a partial directory chain without the lock after a lock timeout | `publication_late_refusals_require_the_chain_and_lock` |
| Check the modes of directories above the state base | `publication_ignores_permissions_above_the_base_only` |
| Treat a set, empty reserved variable as compatible with a CLI publication | `publication_projection_cli_reserved_empty` |
| Ignore a different authenticated profile version after the rename | `publication_projection_verify_step8_version` |
| Allow a successful binding and an identity mismatch on the same import | `publication_projection_bound_and_identity_mismatch` |
| Compare preserved descriptor members in insertion order | `publication_sibling_reordered_descriptor` |
| Allow another input time on a permutation sibling | `publication_sibling_different_time` |

### Stored verification refusals

In the sandbox, restoring the partial-chain rule for stored verification
errors turns both `publication_stored_refusal_after_authentication_requires_lock`
and `publication_stored_refusal_after_binding_requires_lock` red. Requiring
the lock for every such error instead turns only
`publication_stored_refusal_direct_import_can_fail_before_lock` red.
Ignoring the pre-lock read below the snapshot floor turns
`publication_stored_refusal_below_floor_can_precede_lock` red on both sibling
paths (missing lock).


### Corpus storage and reconciliation (#145)

The sandbox runs each production mutation against a separate assertion,
then restores the source and reruns the control.

| Mutation | Test in `scripts/test_segments.py` |
| --- | --- |
| Share identical bytes across roles | `test_equal_bytes_share_only_within_a_role` |
| Ignore a different byte sequence at an occupied address | `test_conflicting_output_is_not_reused` |
| Emit another ownership version | `test_generation_matches_the_owned_tree` |
| Put a variant signature in the protected namespace | `test_variant_uses_the_shared_namespace` |

| Mutation in `scripts/corpus.py` | Test in `scripts/test_corpus.py` |
| --- | --- |
| Omit the canonical inventory check | `test_inventory` |
| Accept a hard link | `test_links_and_collisions` |
| Skip the old byte comparison | `test_stale` |
| Leave an old-only path in place | `test_shrink` |
| Refuse the last byte of the budget; accept one byte more; leave the files the run does not own out of the total | `test_the_budget_counts_every_file_and_admits_its_last_byte` |
| Skip rollback after a failed verification | `test_verification_failure` |
| Replace the index after the inventory; restore nothing on recovery | `test_interruption` |
| Reuse one directory for every recovery | `test_an_interrupted_recovery_resumes` |
| Trip on a file already put back | `test_recovery_after_the_old_files_were_put_back` |
| Take a foreign file for a candidate | `test_recovery_names_a_foreign_file_and_finishes_once_it_is_out` |
| Take a file still pending for a published one | `test_late_collision_is_not_rolled_back_as_our_file` |
| Compare files the run does not change | `test_recovery_leaves_an_unchanged_file_to_its_editor` |
| Retire a payload or a root the plan still names | `test_retired_inputs_are_not_sources_for_the_next_run` |
| Try the newest plan alone; accept an uncommitted inventory; drop the refusals; report the first alone; report those of another inventory | `test_the_old_plan_is_the_newest_committed_one_that_made_the_outputs` |
| Lint the tree to replace; keep a tree without the inventory check, the lint or the oracle | `test_only_the_applied_tree_is_linted` |
| Compare the old plan; skip the delta, the new plan or the index | `test_only_the_reviewed_result_is_applied` |
| Accept an empty application unjudged | `test_an_empty_application_is_judged_too` |
| Stop the search at the first other inventory; skip its plans; prune a merged side; follow first parents alone | `test_any_committed_plan_of_the_live_outputs_is_found` |
| Let an unreadable or an absent old plan end the search | `test_an_unreadable_old_plan_does_not_end_the_search` |
| Read `git log` in place of `git rev-list` | `test_the_search_reads_no_signature_output` |
| Accept changes over an uncommitted inventory; refuse an empty run over one | `test_changes_need_a_committed_inventory` |
| Ignore the marker of an unfinished application | `test_nothing_runs_over_an_unfinished_application` |
| Apply over a plan edited since staging | `test_a_plan_edited_after_staging_is_refused` |
| Move a file edited during the application | `test_an_edit_during_the_application_stops_it` |
| Accept an unowned file among the generated segments | `test_a_generated_directory_holds_only_owned_segments` |
| Lock every check alone; let a writer share the lock | `test_checks_run_together_and_never_beside_a_writer` |
| Require a nested recipe to be planned; ignore its name | `test_a_planned_bundle_may_nest_a_hand_written_recipe` |
| Start one `dgst` per file; leave its standard input open | `test_one_dgst_hashes_an_inventory_with_its_input_closed` |

| Mutation in `recipes.rs` | Test in `tests/lint.rs` |
| --- | --- |
| Encode the clear bytes twice | `a_clear_payload_is_encoded_once_without_parsing_or_trimming`, `a_changed_clear_payload_changes_the_pinned_envelope` |
| Drop the prefix or the inventory check separately | `a_clear_payload_must_name_a_present_file_under_payloads` |
| Permit a segment without an operation, ignore its pointer or ignore its verb separately | `an_explicit_payload_segment_requires_the_exact_slot_form_operation` |
| Ignore the role | `a_generated_segment_belongs_to_its_role` |
| Ignore the digest of the stored bytes | `a_protected_segment_off_its_header_literal_is_red` |
| Skip the clear twin comparison on malformed input | `a_malformed_segment_must_still_hold_its_clear_payload` |
| Accept padding without an operation | `a_segment_of_another_form_is_red_unless_an_operation_names_it` |
| Permit canonical encoding under `slot-form` | `a_slot_form_is_the_change_of_the_slot_it_names_and_its_dependents_are_kept_signatures` |
| Count a malformed payload segment as an orphan | `a_nested_malformed_payload_and_its_sibling_pass_the_whole_lint` |
| Read the operation from the top recipe | `a_nested_malformed_payload_is_a_twin_change_named_from_the_top` |
| Check the digest of protected segments alone | `a_generated_signature_is_named_by_its_digest` |
| Ignore the role of a segment a payload names | `a_payload_witness_is_no_generated_segment` |
| Accept a `slot-form` without its segment | `a_slot_form_at_a_payload_without_its_segment_is_red` |

The gate reader removes each member, including `conformance:ownership`,
and replaces the inventory command with `true` in its input copy.

### The extract of the ACVP files (#152)

In the sandbox, each on its own test, then restored and green.

| Mutation in `scripts/extract_acvp.py` | Test in `scripts/test_extract_acvp.py` |
| --- | --- |
| Keep another parameter set; keep the groups whose `externalMu` is true; drop the groups where it is false | `test_only_whole_groups_leave` |
| Filter one file alone | `test_only_whole_groups_leave` |
| Skip the proof that a file comes back whole | `test_a_layout_that_does_not_come_back_is_refused` |
| Accept two files of other groups | `test_files_of_other_groups_are_refused` |
| Accept an extract with no group | `test_an_empty_extract_is_refused` |
| Skip the pinned digest of the prompt, or of the results | `test_only_the_pinned_files_are_read` |

| Mutation in `crypto/corpora.rs` | Test in `tests/corpora.rs` |
| --- | --- |
| Accept a group of another parameter set; accept one whose `externalMu` is true | `a_group_the_extract_left_out_is_refused_when_it_comes_back` |
| Ignore the upstream length, its digest, the groups, the date or the change of the source record; accept an entry with no `extract` | `what_an_extract_says_of_itself_is_held_to_the_pin` |

### Two forms of the state vectors (#153)

In the sandbox, each on its own test of `tests/lint.rs`, then restored and
green.

| Mutation | Test |
| --- | --- |
| `recipes.rs`: want a reject fixture for white space too | `json_white_space_after_an_incoming_bundle_is_an_accepted_layout` |
| `recipes.rs`: take any suffix, or Unicode white space, for JSON white space; accept a fixture beside it | `only_json_white_space_goes_without_a_reject_fixture` |
| `trees.rs`: let a tree reach a recipe that holds an operation | `a_stored_generation_never_holds_a_padded_bundle` |
| `recipes.rs`: refuse the trust digest of the changed document | `the_digests_of_a_changed_stored_document_follow_it` |
| `recipes.rs`: let a trust digest whose source is not `own` follow | `a_trust_digest_of_another_document_does_not_follow` |
| `recipes.rs`: let the trust digest follow undeclared | `the_followed_digests_are_declared` |
| `relational.rs`: refuse the previewed position | `the_digests_of_a_changed_stored_document_follow_it` |
| `relational.rs`: accept any previewed position | `a_digest_of_a_stored_document_that_does_not_follow_it_is_red` |
| `relational.rs`: take the changed recipe for the one the apply reads | `the_position_of_a_changed_orphan_does_not_follow` |
| `relational.rs`: follow a generation that does not come from the changed input | `the_position_of_a_document_the_change_does_not_name_does_not_follow` |
| `relational.rs`: follow a trust digest whose source is not `own` | `the_position_of_a_trust_digest_of_another_payload_does_not_follow` |
| `relational.rs`: read the starting tree for every step; leave the publications of earlier steps out | `the_previewed_position_follows_the_generation_an_earlier_step_published` |
| `recipes.rs`: give a padded container the exemptions of a broken one | `a_padded_container_keeps_the_rules_of_a_standard_one` |

### The forms of the continuity vectors, the answered points and the budget (#157)

In the sandbox, each alone on a copy of the workspace, on the test named,
then restored.

| Mutation in `equipage-conformance` | Test |
| --- | --- |
| `seeds.rs`: insert `.0` one byte before the end of the digits; insert `.0` for `exponent` | `every_strict_file_row_is_a_seed_beside_its_assembled_twin` |
| `seeds.rs`: respell a `state_format` of any type | `a_spelling_of_the_format_needs_digits` |
| `seeds.rs`: read no document, or no `trust`, by position; look for `bundle` in the array itself; compare the array with the view of the recipe, its bundle not withheld | `every_strict_file_row_is_a_seed_beside_its_assembled_twin` |
| `seeds.rs`: name the values of a longer array; accept any array for the document, or for `trust` | `a_positional_seed_off_its_values_is_red` |
| `seeds.rs`: take `trust` for canonical in any order inside an array | `a_positional_seed_keeps_trust_in_the_template_s_order` |
| `relational.rs`: count the name of the seed as a second difference of an order vector | `an_order_vector_between_two_seeds_passes` |
| `relational.rs`: rename the seed of a negative too | `a_negative_between_two_seeds_is_red` |
| `lint.rs`: hold the seed of an order vector to its one `fails_at`; `seeds.rs`: compare each change with that of its own twin | `an_order_vector_between_two_seeds_passes` |
| `lint.rs`: do not compare the seed with the places its twins declare | the three `the_seed_of_an_order_vector_…` |
| `lint.rs`: accept a place more; accept a place less; accept any `fails_at` | `the_seed_of_an_order_vector_with_a_third_fault_is_red`, `…_with_one_fault_is_red`, `…_that_fails_off_its_declared_place_is_red` |
| `lint.rs`: leave a vector whose seed is red among the clean ones | `the_seed_of_an_order_vector_with_a_third_fault_is_red` |
| `relational.rs`: do not ask that the vector hold the fault of the other twin | `an_order_vector_of_seeds_that_takes_the_faults_away_is_red` |
| `seeds.rs`: ask it of order vectors that hold no seed | `the_two_twins_of_an_order_vector_are_each_judged_against_it` |
| `recipes.rs`: assemble without the spaces, or with tabs; `trees.rs`: hold an expected tree to the place of the `bound`; `lint.rs`: accept no `bound` at a tree; `relational.rs`: refuse the two dependents | `a_generation_padded_to_its_bound_beside_one_space_more_passes` |
| `trees.rs`: accept a `padding` at any entry | `a_padding_off_the_measured_entry_is_red` |
| `trees.rs`: measure an entry without `padding` | `a_bound_at_a_generation_without_padding_is_red` |
| `trees.rs`: measure an entry of an expected tree | `a_bound_at_a_padded_generation_of_an_expected_tree_is_red` |
| `relational.rs`: accept two orders of two counts | `two_orders_padded_by_other_counts_are_red` |
| `relational.rs`: accept the dependents undeclared | `a_twin_of_a_padded_generation_changes_the_count_alone` |
| `relational.rs`: accept them after another change; after a `padding` added | `a_padding_beside_another_change_is_red`, `a_padding_added_to_a_twin_without_one_is_red` |
| `trees/effects.rs`: accept a `padding` in a new generation | `a_new_generation_with_a_padding_is_red` |
| `vector.schema.json`: raise the ceiling of a `padding` by one | `the_ceiling_of_a_padding_is_the_one_of_a_repeat` |
| `trees/effects.rs`: create no directory of the path of the base; judge the base before it is created; refuse a file at `.local` at step 2 | `publication_creates_the_missing_path_of_the_base` |
| `trees/effects.rs`: leave `.local`, or `.local/state`, out of what step 2 creates; accept a file at `.local` at every step | `publication_rejects_a_base_created_otherwise` |
| `trees/effects.rs`: take a `.local` that exists for a new one | `publication_creates_the_path_of_the_base_with_mode_0700_and_keeps_what_exists` |
| `relational.rs`: do not compare the file beside the seed of an order vector in `clear` with the seed its twin holds | `an_order_vector_judged_against_a_file_its_twin_does_not_hold_is_red` |
| `relational.rs`: accept a change in a clear file under an input that names its files and is the twin's | `a_change_in_a_file_no_input_holds_is_red` |
| `relational.rs`: refuse it under an input of literals too | `the_miniature_as_built_passes_and_names_what_it_judged` |
| `relational.rs`, what names a file: no `assemble`; no `file`; nothing inside a list; a member that is no string | `an_input_names_a_recipe_or_the_file_of_an_output` |
| `relational.rs`: judge a change of the whole document between two seeds | `an_order_vector_of_a_seed_written_whole_by_position_is_red` |
| `trees.rs`: measure a `padding` at an orphan and at a foreign file | `a_padding_at_a_file_no_reader_opens_is_red` |
| `seeds.rs`: do not compare the `edit` a change declares with the one the seed holds | `a_declared_edit_the_seed_does_not_hold_is_red` |
| `relational.rs`: judge a change of a seed that stands in an orphan; `seeds.rs`: find that seed by its file alone, or by its entry alone; take an orphan for a file a reader opens | `a_change_of_a_seed_in_an_orphan_is_red` |
| `trees/effects.rs`: accept `state_dir_untrusted` under a base not created; under a base whose parent alone is; with a directory created below the base | `publication_rejects_a_base_created_otherwise` |
| `trees/effects.rs`: ask for the base after a `state_io` at step 2 too | `publication_creates_the_missing_path_of_the_base` |
| `relational.rs`: accept two orders of two counts in the starting tree | `two_orders_of_a_replaced_generation_padded_by_other_counts_are_red` |
| `recipes.rs`: take two counts of one recipe, or two recipes of one count, for one file | `a_generation_padded_to_its_bound_beside_one_space_more_passes` |
| `coverage.rs`: refuse a table that says no point is open; accept one that lists a point too; read the words anywhere in the line | `a_subsection_whose_points_are_answered_says_so` |
| `coverage.rs`: accept a table that holds no point and does not say so | `the_open_points_and_the_rules_are_read_from_the_record_text` |

The three mutants of `scripts/corpus.py` are in
[its table](#corpus-storage-and-reconciliation-145).

### A record its schema refuses, and the entry of an admission (#137)

In the sandbox, each alone on a copy of the workspace, on the test named,
then restored.

| Mutation in `equipage-conformance` | Test |
| --- | --- |
| `relational.rs`: count the names of the two records two twins carry as a second difference | `a_twin_by_a_record_its_schema_refuses_passes` |
| `relational.rs`: pair two records that both validate | `a_twin_by_a_record_that_validates_is_the_change_of_its_name` |
| `relational.rs`: take a file at any member for a carried record; look for none inside a list | `a_record_is_carried_at_its_role_wherever_the_input_holds_it` |
| `lint.rs`: do not judge the entry of an admission; compare it by its resource alone; look for it under any resource of the record | `an_admission_answers_the_entry_of_its_resource` |
| `seeds.rs`: do not ask an order vector for the fault of the other twin when that fault is in a record; ask it when the other twin hands another whole record | `an_order_vector_of_two_records_with_one_fault_is_red`, `an_order_vector_of_another_record_and_a_refused_one_passes` |
| `admit/expect.schema.json`: an admission without its entry | `the_expectations_of_admit_and_of_the_reads_hold_their_forms` |

### The forms of the `verify` vectors (#162)

In the sandbox, each alone on a copy of the workspace, on the test named,
then restored.

| Mutation in `equipage-conformance` | Test |
| --- | --- |
| `assembled.rs`: replace the container itself by a value | `an_operation_at_no_place_of_its_kind_is_refused` |
| `assembled.rs`: write nothing for a value replaced; `recipe.schema.json`: do not name the operation; `recipes.rs`: bind its fixture to `type` alone | `the_twin_of_a_value_replaced_is_the_operation_with_the_value_it_gives` |
| `recipes.rs`: accept a string in a slot; an object in the place of an object; a filled array in the place of the entries; the container itself; a value that is no JSON; refuse the empty array; bind the fixture to `minItems` alone | `a_value_replaced_is_of_another_type_than_its_place_holds` |
| `recipes.rs`: accept a literal of the skeleton | `a_nested_container_is_replaced_by_a_value_that_is_no_object_and_a_literal_is_not` |
| `recipes.rs`: accept a fixture that holds another value; bind the fixture to nothing | `the_reject_fixture_of_a_value_replaced_holds_that_value_where_the_schema_refuses_it` |
| `recipes.rs`: count the entries under a value replaced | `the_entries_under_a_value_replaced_ask_no_sibling` |
| `recipes.rs`, the fixture of a member repeated or of bytes appended: accept one with no fault; one with one fault of any kind; one with the fault beside another; one that is no container without it; judge neither | `the_fixture_of_a_member_repeated_or_of_bytes_appended_is_refused_by_the_reader_for_it` |
| `reader.rs`, a fixture read past its fault: keep the last value of a member written twice; do not note its name; do not note the bytes after the value; read any white space as JSON's | `a_fixture_is_read_past_a_member_written_twice_and_bytes_after_the_value` |
| `recipes.rs`: accept a reject fixture refused at two places | `a_reject_fixture_is_refused_at_one_place` |
| `recipes.rs`: ask no least number of an empty array of entries | `an_empty_array_of_entries_is_red_beside_any_operation` |
| `recipes.rs`: bind the fixture of an entry replaced to its index; to any place | `an_entry_replaced_keeps_its_fixture_in_the_other_order` |
| `recipes.rs`: read the index of an entry with a leading zero | `the_place_of_an_entry_is_a_canonical_index` |
| `recipes.rs`: read a raw control character as a form | `a_raw_control_character_in_a_segment_is_no_form_of_it` |
| `recipes.rs`: do not read the escape of a line break | `each_form_of_a_segment_holds_the_value_of_the_twins_with_the_same_clear_file` |
| `recipes.rs`: do not compare the bytes appended with those the change gives | `bytes_appended_to_the_top_recipe_are_the_change_of_a_twin` |
| `recipes.rs`: accept bytes appended inside a nested container; accept white space alone | `bytes_appended_inside_a_nested_container_or_white_space_alone_are_no_change` |
| `recipes.rs`, an entry added: accept a place beyond the array on either side; `fails`; a key, or a protected segment, no entry of the twin holds; a copy; `relational.rs`: do not route it to the recipes; `vector.schema.json`: do not name it | `an_entry_added_is_another_valid_signature_under_a_key_of_the_twin` |
| `relational.rs`: judge a table by the role of the vector whatever the change; by that of the twin under any change | `the_signers_of_a_table_whose_role_is_the_change_are_those_of_the_twins_role` |
| `verify/table/expect.schema.json`: accept the name of a signer | `a_table_refusal_names_no_signer` |
| `crypto.rs`: judge no segment of another form | `a_signature_segment_an_operation_names_is_judged_by_the_value_it_holds` |
| `crypto.rs`: judge it when no operation names it | `a_signature_segment_of_another_form_no_operation_names_is_not_judged` |

| Mutation in `gen/generate.py` | Test in `scripts/test_segments.py` |
| --- | --- |
| Another order of the curve; the first signature again; write it over the first; put it before every entry | `test_a_second_signature_is_an_entry_more_that_verifies` |
| Take an ML-DSA-87 signature | `test_a_second_signature_is_asked_of_es384_alone` |

### The list of the organisations (#173)

Each alone on a copy of the workspace, on the test target named, then
restored: a comparison of values in memory, or a schema the tests read.

| Mutation in `equipage-conformance` | Test |
| --- | --- |
| `relational.rs`: read the generation of the operation's target for every entry of a list | `a_list_that_crosses_the_generations_of_two_organisations_is_red`, `a_list_that_derives_the_digest_of_each_organisation_passes` |
| `relational.rs`: follow the first entry of a list alone | `a_list_that_crosses_the_generations_of_two_organisations_is_red`, `a_list_that_types_the_digest_of_one_entry_is_red`, `a_list_entry_with_no_generation_in_the_tree_is_red` |
| `relational.rs`: accept a digest typed in an entry | `a_list_that_types_the_digest_of_one_entry_is_red` |
| `relational.rs`: count the digest of an entry as a difference between two siblings | `a_list_that_derives_the_digest_of_each_organisation_passes` |
| `relational.rs`: accept a refused entry in a positive | `a_positive_list_with_a_refused_entry_is_red` |
| `relational.rs`: do not compare the order of the entries; accept an organisation twice | `a_list_out_of_order_or_with_an_organisation_twice_is_red` |

| Mutation in `equipage-contract` | Test |
| --- | --- |
| `list.rs`: `present` removed from `refusal`; from `generation`; from `matrix_servers` | `a_required_nullable_member_of_an_answer_is_never_read_from_its_absence` |
| `list-answer.schema.json`: a null name in the form that was read; a name in the withdrawn form; a generation in the refused form; `refusal` no longer required; the refusal opened | `every_fixture_gets_the_verdict_its_table_states` |
| `cli.schema.json`: an operand after `org list` | `the_release_grammar_is_pinned_whole` |

| Mutation in `conformance/format` | Test |
| --- | --- |
| `state/list/input.schema.json` opened | `the_input_of_a_list_is_the_time_alone` |
| `state/list/expect.schema.json`: the refusal of a publication accepted | `the_object_of_state_io_is_the_refusal_of_a_publication_alone` |
| `host-operations.schema.json`: a list without the tree it leaves | `every_state_expectation_gives_the_tree_it_leaves_refusals_included` |

### The values an answer derives (#188)

Each alone on a copy of the workspace, on the tests of `tests/lint.rs` whose
names follow, then restored: a comparison of values in memory. The copy with no
mutation passes.

| Mutation in `equipage-conformance` | Test |
| --- | --- |
| `lint.rs`: the check not run | `a_read_that_misstates_the_position_it_read_is_red` (+10 more) |
| `answers.rs`: the versions not compared; one document judged as another | `a_read_that_misstates_the_position_it_read_is_red` (+8 more) |
| `answers.rs`: the digests not compared | `a_read_that_misstates_the_position_it_read_is_red` (+5 more) |
| `answers.rs`: a published import judged by the generation before it | `an_import_answers_the_position_of_the_bundle_it_published`, `a_publication_through_another_operation_answers_its_position` |
| `answers.rs`: the publications of `bind`, `cli.surface` and `verify/bundle` not judged | `a_publication_through_another_operation_answers_its_position` |
| `answers.rs`: a generation another operation published not found again by the read that follows | `a_read_after_a_publication_answers_the_position_that_was_published` |
| `answers.rs`: every entry of a list judged by one generation | `each_entry_of_a_list_answers_its_own_position` |
| `answers.rs`: a finding without the place of its step | `a_step_that_misstates_the_position_it_read_is_red_at_its_place` |
| `answers.rs`: the view not judged beyond its position; its pair not judged; the zero byte of the slug left out; a slug of 19 characters | `a_view_that_misstates_what_it_derives_is_red` |
| `answers.rs`: a refreshed record not judged, or judged by the generation read; its position taken for refreshed; its binding not | `a_verdict_answers_the_record_it_was_handed_but_what_it_refreshes` |
| `answers.rs`: each of the eight places of a root left out; no root judged | `a_record_answered_holds_the_root_of_the_build`, `an_entry_admitted_without_a_verdict_holds_the_root_of_the_build`, `a_view_that_misstates_what_it_derives_is_red` |

### The bytes around a change in a clear file (#134)

Each alone on a copy of the workspace, on the tests whose names follow, then
restored: a comparison of values in memory. The copy with no mutation passes.
The names under `spans::tests` are the unit tests of `spans.rs`, the others
those of `tests/lint.rs`.

| Mutation in `equipage-conformance` | Test |
| --- | --- |
| `relational.rs`: no byte compared once the members tell the change | `a_clear_file_changed_holds_no_other_byte_than_the_change`, `a_recomputed_dependent_in_a_clear_file_is_compared_by_what_stands_around_it` |
| `relational.rs`: the changed file alone compared; the dependents of a file not told; the change looked for in every file | `a_recomputed_dependent_in_a_clear_file_is_compared_by_what_stands_around_it` |
| `recipes.rs`: no byte compared once the members tell the change | `the_clear_payload_of_a_recipe_holds_no_other_byte_than_the_change` |
| `spans.rs`: an entry that begins at its value; the comma after a unit not tried; the comma before it not tried; one side alone cut | `spans::tests::a_member_or_an_item_more_leaves_the_other_file_whole_wherever_it_stands` and the two tests of a change in `tests/lint.rs` |
| `spans.rs`: the white space before the comma of an entry that stays taken with the unit; the white space between a unit and the comma after it | `spans::tests::a_unit_takes_one_comma_and_the_white_space_after_it_alone` |
| `spans.rs`: a unit alone that leaves its white space; a string that ends at an escaped quote | `spans::tests::a_member_or_an_item_more_leaves_the_other_file_whole_wherever_it_stands` |
| `spans.rs`: a value moved past other bytes; the cuts in the order given | `spans::tests::a_value_set_and_a_dependent_are_compared_by_what_stands_around_them` |
| `spans.rs`: what follows the last cut left out | `spans::tests::a_value_set_and_a_dependent_are_compared_by_what_stands_around_them` (+4 more) |
