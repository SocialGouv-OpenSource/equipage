# Mutations seen red

A test that has never failed proves nothing. Each row below is one change
made to a copy of this crate that disables or weakens a rule the way a
careless edit would: a comparison flipped, a check skipped, an exact match
turned into a substring test, one reading of a file dropped. With the change
in place, the named test failed on one of its own `assert!` or `assert_eq!`
lines.

## What the table is, and what it is not

It is a list of 458 mutations seen red, in three tables.

- The first holds the 166 rows of the board check, run on the sources as
  they stand: `board.rs`, its command in `cli.rs`, its task in
  `Taskfile.yml`.
- The second holds the 107 rows run on the sources before the board check:
  the rows that change the code edited last before it, run again, and the
  rows written with that edit. Their "+N more" counts among the 265 tests
  of that state: the 59 tests of the board check are not in it.
- The third holds the 185 rows run on an earlier state of the sources. The
  code they change has not been edited since. Their "+N more" counts among
  the 250 tests of that state: the 74 tests added since are not in it.

No row describes code that has changed since the row was run: the board
check adds a command to `cli.rs` and a task to `Taskfile.yml`, and edits no
line a row of the other two tables changes. Most rows change the production
code under `src/`; the rows of the rule `allow-list` that name
`public-hosts.txt` change the shipped allow-list, and the rows of the rules
`gate` and `board task` change `Taskfile.yml` or the CI workflow, which
`tests/gate.rs` and `tests/board.rs` read. No row changes a test.

It is not a coverage claim. A change that is not in the table may leave
every test green. These did and stay unguarded, the first on the sources as
they stand, the next three on the sources before the board check, the
others on the earlier state:

- `cli.rs`: `board-sync` left out of the usage text.
- `git.rs`: the push remote of the first branch listed, not of the branch itself.
- `git.rs`: an error writing the revisions to git ignored.
- `denylist.rs`: a line joined after a hyphen that follows any character, not only a letter or a digit.
- `cli.rs`: the tree listed by the name `HEAD` instead of the commit resolved once.
- `denylist.rs`: one character removed from the invisible list.
- `denylist.rs`: one character removed from the hyphen-like list.
- `markdown.rs`: one tag removed from the block-level list.
- `markdown.rs`: an ordered list marker of any length.
- `markdown.rs`: a tab always worth four columns.
- `tree.rs`: UTF-16 recognised from half of the units instead of a quarter.
- `tree.rs`: UTF-16 recognised when one parity merely outnumbers the other.

Of the 324 tests of the crate, 301 failed under at least one row, as its
named test or among its "+N more". The campaign says nothing of the other
23, which no row turned red:

- `a_blob_header_must_answer_the_request`
- `a_clean_report_prints_nothing_on_standard_output_and_exits_0`
- `a_clean_tree_and_clean_texts_pass`
- `a_footnote_definition_is_not_a_link`
- `a_link_in_prose_is_found_with_its_line`
- `a_malformed_allow_list_entry_is_an_error_naming_its_line`
- `a_truncated_or_malformed_listing_is_an_error`
- `a_violation_prints_path_line_rule_and_detail`
- `a_violation_stays_on_one_line_when_the_path_holds_a_newline`
- `allow_list_comments_and_blank_lines_are_not_entries`
- `brackets_followed_by_parentheses_are_not_always_a_link`
- `bytes_that_are_not_utf8_are_read_around`
- `destinations_accept_titles_angle_brackets_and_nested_parentheses`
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
- No command of this repository reruns the campaign: the script that drove
  it is not part of the tree. A row is redone by hand, as below.

## Redo a row by hand

After touching the code a row names, from the top level of the repository:

```sh
run=target/mutation-by-hand
mkdir -p "$run/copy/.github/workflows" "$run/home" "$run/tmp"
cp -R Cargo.toml Cargo.lock Taskfile.yml xtask "$run/copy/"
cp .github/workflows/ci.yml "$run/copy/.github/workflows/"
# Make the change the row describes in the file under $run/copy, then:
devbox run -- env HOME="$PWD/$run/home" TMPDIR="$PWD/$run/tmp" \
  CARGO_TARGET_DIR="$PWD/$run/cargo" \
  cargo test --manifest-path "$run/copy/Cargo.toml" -p xtask <name of the test>
```

See the test fail on its own assertion, not on a compile error. Nothing is
restored afterwards: the copy is thrown away with `target/`, and the real
sources never held the change. A row that no longer goes red is a missing
test: write the test, then run the row again.

## The table

### The board check, run on the sources as they stand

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

### Run on the sources before the board check

| rule | mutation applied | test that went red |
| --- | --- | --- |
| P1 | `public.rs`: two slashes in running text judged whatever follows them (the reviewed defect) | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: two slashes in running text never judged | `p1_a_scheme_relative_url_is_judged_after_an_opening` (+1 more) |
| P1 | `public.rs`: after an opening, `//` judged only before an address | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: scheme-relative `//host` never judged | `p1_a_scheme_relative_url_is_judged_after_an_opening` (+1 more) |
| P1 | `public.rs`: `//` judged wherever it stands | `p1_a_scheme_relative_url_is_judged_after_an_opening` (+13 more) |
| P1 | `public.rs`: in running text, any text after the colon read as a port | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, a colon without a port accepted | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, a version number read as a host | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, an IPv4 literal not read | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, an IPv6 literal not read | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, anything between brackets read as an IPv6 literal | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, a single label read as a host | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, an empty label accepted in a name | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, the punctuation after a host kept in it | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, the punctuation after a port kept in it | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, a closing bracket or quotation mark kept in the host | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: in running text, an underscore or a hyphen refused in a label | `p1_two_slashes_in_running_text_are_judged_only_before_an_address` |
| P1 | `public.rs`: trailing punctuation kept in the host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` (+2 more) |
| P1 | `public.rs`: port kept in the host | `p1_the_host_is_read_before_the_port_the_path_the_query_and_the_fragment` (+4 more) |
| P1 | `public.rs`: IPv6 literal handling dropped | `p1_an_ip_literal_is_refused_unless_listed` (+3 more) |
| P1 | `public.rs`: slash no longer ends the host | `p1_the_host_is_read_before_the_port_the_path_the_query_and_the_fragment` (+35 more) |
| P1 | `public.rs`: backslash no longer ends the host | `p1_a_slash_or_a_backslash_ends_the_host_before_an_at_sign` (+2 more) |
| P1 | `public.rs`: a backslash after the scheme not read as a slash | `p1_two_slashes_or_backslashes_in_any_mix_start_an_authority` (+1 more) |
| P1 | `public.rs`: an escaped slash counted as two separators | `p1_two_slashes_or_backslashes_in_any_mix_start_an_authority` (+1 more) |
| P1 | `public.rs`: a web scheme needs two slashes | `p1_a_web_scheme_is_read_after_any_number_of_slashes` |
| P1 | `public.rs`: every scheme read after any number of slashes | `p1_a_web_scheme_is_read_after_any_number_of_slashes` (+2 more) |
| P1 | `public.rs`: `.` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` (+2 more) |
| P1 | `public.rs`: `,` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` (+1 more) |
| P1 | `public.rs`: `;` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `!` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `*` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `_` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `]` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `}` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: `\|` removed from the punctuation that follows a host | `p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host` |
| P1 | `public.rs`: only eight network schemes judged (the reviewed defect) | `p1_every_scheme_is_judged` (+4 more) |
| P1 | `public.rs`: a drive letter read as a scheme | `p1_a_drive_letter_is_not_a_scheme` (+1 more) |
| P1 | `public.rs`: scheme compared with regard to case | `p1_a_web_scheme_is_read_after_any_number_of_slashes` |
| P1 | `public.rs`: only the first URL of a line judged | `p1_every_url_of_a_line_is_judged` |
| P1 | `public.rs`: a quotation mark ends the authority before `@` is looked for (the reviewed defect) | `p1_an_at_sign_after_a_quotation_mark_makes_the_host_ambiguous` |
| P1 | `public.rs`: an ambiguous host read as its first reading | `p1_an_at_sign_after_a_quotation_mark_makes_the_host_ambiguous` |
| P1 | `public.rs`: an empty authority reported as a host | `p1_only_an_empty_authority_names_no_host` (+3 more) |
| P1 | `public.rs`: reported host keeps its case | `hosts_and_addresses_are_reported_in_lower_case` (+2 more) |
| P1 | `public.rs`: host check skipped | `p1_a_url_whose_host_is_not_listed_is_reported_with_its_line` (+26 more) |
| P1 | `public.rs`: user information taken for the host | `p1_a_url_with_user_information_is_judged_on_its_real_host` (+1 more) |
| P1 | `public.rs`: host read after the first `@` instead of the last | `p1_a_url_with_user_information_is_judged_on_its_real_host` |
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
| command line | `cli.rs`: an I/O error exits 0 | `the_public_guard_without_its_allow_list_is_an_error` (+12 more) |
| command line | `cli.rs`: a usage error exits 0 | `a_usage_error_exits_2_with_the_usage_on_standard_error` (+1 more) |
| command line | `cli.rs`: violations exit 0 | `a_report_prints_violations_then_a_count_and_exits_1` (+20 more) |

### Run on an earlier state of the sources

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
| A2 | `agents_tree.rs`: exact line match turned into a substring test | `a2_an_import_that_is_not_the_whole_line_is_reported` |
| A2 | `agents_tree.rs`: masking of code and comments dropped | `a2_an_import_inside_a_fenced_code_block_is_reported` (+2 more) |
| A2 | `agents_tree.rs`: code spans no longer masked | `a2_an_import_inside_a_code_span_is_reported` |
| A2 | `agents_tree.rs`: import check skipped | `a2_a_claude_md_without_the_import_is_reported` (+4 more) |
| A2 | `markdown.rs`: HTML comment handling dropped | `a2_an_import_inside_an_html_comment_is_reported` (+7 more) |
| A2 | `markdown.rs`: fence handling dropped (no line opens a fence) | `a2_an_import_inside_a_fenced_code_block_is_reported` (+13 more) |
| A3 | `markdown.rs`: a link in indented code or raw HTML navigable (the reviewed defect) | `a3_a_link_in_an_indented_code_block_does_not_count` (+2 more) |
| A3 | `markdown.rs`: a link text judged on white space alone (the reviewed defect) | `a3_a_link_whose_text_shows_nothing_does_not_count` |
| A3 | `markdown.rs`: raw HTML blocks not recognised | `a3_a_link_in_a_raw_html_block_does_not_count` (+2 more) |
| A3 | `markdown.rs`: indented code blocks not recognised | `a3_a_link_in_an_indented_code_block_does_not_count` (+2 more) |
| A3 | `markdown.rs`: an indented line always code, even inside a paragraph | `a3_a_link_in_an_indented_code_block_does_not_count` (+1 more) |
| A3 | `markdown.rs`: a reference counts whatever its text shows | `a3_a_link_whose_text_shows_nothing_does_not_count` (+1 more) |
| A3 | `markdown.rs`: a comment opened at the start of a line and never closed leaves the rest navigable | `a3_a_link_in_a_raw_html_block_does_not_count` (+2 more) |
| A3 | `markdown.rs`: an inline tag alone on its line opens a block inside a paragraph | `a3_a_link_in_a_raw_html_block_does_not_count` (+1 more) |
| A3 | `markdown.rs`: a raw HTML block no longer ends at a blank line | `a3_a_link_in_a_raw_html_block_does_not_count` (+2 more) |
| A3 | `markdown.rs`: indentation counted from the margin inside a list item | `a3_a_link_in_an_indented_code_block_does_not_count` (+3 more) |
| A3 | `markdown.rs`: an indented line after a heading read as its continuation | `each_line_is_placed_in_its_containers` (+1 more) |
| A3 | `agents_tree.rs`: a deeper index looked for in its parent's index, not in the root index (the reviewer's surviving mutation) | `a3_an_index_two_levels_deep_is_linked_from_the_root_index` (+1 more) |
| A3 | `agents_tree.rs`: index check skipped | `a3_a_page_missing_from_the_index_of_its_directory_is_reported` (+12 more) |
| A3 | `agents_tree.rs`: a link from the root index counts for any page | `a3_a_link_from_another_index_does_not_count` (+32 more) |
| A3 | `agents_tree.rs`: images, empty texts and unused definitions count as links | `a3_a_link_nobody_can_follow_does_not_count` (+3 more) |
| A3 | `agents_tree.rs`: root-relative links count | `a3_a_link_to_a_page_of_the_same_name_elsewhere_does_not_count` |
| A3 | `agents_tree.rs`: sub-directory indexes no longer checked | `a3_a_sub_directory_index_missing_from_the_root_index_is_reported` (+1 more) |
| A3 | `agents_tree.rs`: a page whose directory has no index passes | `a3_a_page_whose_directory_has_no_index_is_reported` |
| A3 | `agents_tree.rs`: a link written as a directory counts | `a3_a_link_nobody_can_follow_does_not_count` |
| A3 | `markdown.rs`: closing tag of a verbatim block matched with regard to case | `a3_a_link_in_a_raw_html_block_does_not_count` |
| A3 | `markdown.rs`: the letters of a character reference read as link text | `a_link_text_shows_something_when_a_letter_or_a_digit_is_left` (+1 more) |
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
| A6 | `agents_tree.rs`: A6 not checked (the reviewed defect) | `a6_an_import_besides_the_one_line_of_claude_md_is_reported_at_its_line` (+2 more) |
| A6 | `agents_tree.rs`: AGENTS.md not checked for imports | `a6_any_import_in_agents_md_is_reported` |
| A6 | `agents_tree.rs`: every `@AGENTS.md` line accepted, in both files | `a6_an_import_besides_the_one_line_of_claude_md_is_reported_at_its_line` (+1 more) |
| A6 | `agents_tree.rs`: imports searched in code and comments too | `a6_an_at_sign_that_imports_nothing_is_accepted` |
| A6 | `agents_tree.rs`: an e-mail address read as an import | `a6_an_at_sign_that_imports_nothing_is_accepted` |
| L1 | `markdown.rs`: a destination on the next line not read (the reviewed defect) | `a_definition_whose_destination_is_on_the_next_line_is_read` (+1 more) |
| L1 | `markdown.rs`: a definition searched at the start of the line, not of its content | `a_definition_in_a_list_item_or_a_block_quote_is_read` (+2 more) |
| L1 | `markdown.rs`: a definition read at any indentation | `a_definition_in_a_list_item_or_a_block_quote_is_read` |
| L1 | `markdown.rs`: an inline destination after a line break not read | `an_inline_destination_may_start_after_one_line_break` (+1 more) |
| L1 | `markdown.rs`: an unclosed comment hides the rest of the page (the reviewed defect) | `a_comment_that_never_closes_hides_nothing` (+2 more) |
| L1 | `markdown.rs`: a fence opens at any indentation (the reviewed defect) | `a_fence_opens_only_at_an_indentation_of_three_or_less_in_its_container` (+1 more) |
| L1 | `markdown.rs`: `%2F` decoded to a separator (the reviewed defect) | `an_escaped_slash_separates_nothing` (+1 more) |
| L1 | `links.rs`: the content of a symbolic link read for links (the reviewer's surviving mutation) | `l1_a_symbolic_link_named_like_markdown_is_not_read_for_links` |
| L1 | `links.rs`: missing target accepted | `l1_a_link_to_a_file_that_is_not_listed_is_reported` (+14 more) |
| L1 | `tree.rs`: directory test turned into a prefix test | `l1_a_link_to_a_directory_without_a_listed_file_is_reported` (+2 more) |
| L1 | `links.rs`: trailing slash accepted on a file | `l1_a_trailing_slash_is_satisfied_by_a_directory_only` |
| L1 | `links.rs`: link leaving the repository accepted | `l1_a_link_leaving_the_repository_is_reported` |
| L1 | `links.rs`: empty target accepted | `l1_an_empty_target_is_reported` |
| L1 | `markdown.rs`: links resolved from the top level instead of the file's directory | `l1_a_target_is_resolved_from_the_directory_of_its_file` (+50 more) |
| L1 | `markdown.rs`: fenced blocks no longer masked for link extraction | `a_link_inside_a_backtick_fence_is_ignored` (+13 more) |
| L1 | `markdown.rs`: code spans no longer masked | `l1_a_broken_link_inside_code_or_a_comment_is_ignored` (+6 more) |
| L1 | `markdown.rs`: external links read as paths | `l1_an_external_link_and_a_mailto_are_not_checked` (+2 more) |
| L1 | `markdown.rs`: percent-decoding dropped | `l1_a_path_with_a_space_is_reached_by_escape_or_angle_brackets` (+3 more) |
| L1 | `markdown.rs`: reference definitions no longer checked | `l1_a_broken_reference_definition_is_reported_at_its_line` (+7 more) |
| L1 | `links.rs`: every file read as markdown | `l1_only_markdown_files_are_read_for_links` |
| L1 | `links.rs`: link check skipped | `l1_a_link_to_a_file_that_is_not_listed_is_reported` (+23 more) |
| L1 | `markdown.rs`: a leading slash read from the directory of the file | `l1_a_leading_slash_is_read_from_the_top_level` (+1 more) |
| L1 | `markdown.rs`: query string kept in the path | `resolve_decodes_percent_escapes_and_drops_the_query` |
| L2 | `links.rs`: a fragment checked against the content of a symbolic link (the reviewer's surviving mutation) | `l2_a_fragment_on_a_symbolic_link_is_not_checked` |
| L2 | `links.rs`: fragment check skipped | `l2_a_fragment_matching_no_heading_of_the_target_is_reported` (+6 more) |
| L2 | `links.rs`: exact anchor match turned into a substring test | `l2_a_fragment_is_matched_whole_and_in_lower_case` |
| L2 | `links.rs`: fragment matched against the linking page | `l2_a_fragment_is_matched_against_the_target_not_the_linking_page` (+6 more) |
| L2 | `markdown.rs`: duplicate headings no longer suffixed | `l2_duplicate_headings_are_reached_by_their_suffix` (+2 more) |
| L2 | `markdown.rs`: anchors no longer lower-cased | `l2_a_fragment_is_matched_whole_and_in_lower_case` (+19 more) |
| L2 | `markdown.rs`: punctuation kept in anchors | `l2_a_heading_with_inline_code_and_punctuation_is_reached_by_its_text` (+3 more) |
| L2 | `markdown.rs`: heading markup no longer removed | `a_heading_with_inline_code_or_punctuation_keeps_only_its_text` |
| L2 | `markdown.rs`: headings inside fenced blocks become anchors | `l2_a_heading_inside_a_fence_is_not_a_target` (+1 more) |
| L2 | `links.rs`: fragment checked on any file type | `l2_a_fragment_on_a_file_that_is_not_markdown_is_not_checked` |
| L2 | `links.rs`: bare fragments no longer checked | `l2_a_bare_fragment_matching_no_heading_of_the_page_is_reported` (+3 more) |
| L2 | `markdown.rs`: spaces dropped instead of hyphenated | `slug_follows_the_published_rule` (+9 more) |
| L2 | `markdown.rs`: fragment no longer percent-decoded | `resolve_decodes_percent_escapes_and_drops_the_query` |
| L2 | `markdown.rs`: explicit HTML anchors no longer offered | `an_explicit_html_anchor_is_offered` |
| P1 | `public.rs`: documentation address ranges not allowed by the rule | `p1_an_address_of_a_documentation_range_is_allowed_by_the_rule_itself` (+1 more) |
| P1 | `public.rs`: first documentation range widened to a /16 | `p1_an_address_of_a_documentation_range_is_allowed_by_the_rule_itself` |
| P1 | `public.rs`: IPv6 documentation range widened to a /16 | `p1_an_address_of_a_documentation_range_is_allowed_by_the_rule_itself` |
| P1 | `public.rs`: exact host match turned into a suffix test | `p1_a_host_that_only_ends_with_an_allowed_host_is_refused` (+3 more) |
| P1 | `public.rs`: exact host match turned into a prefix test | `p1_a_host_that_only_starts_with_an_allowed_host_is_refused` (+1 more) |
| P1 | `public.rs`: `*.suffix` allows the suffix itself and any host ending with it | `p1_a_wildcard_allows_sub_domains_and_not_the_suffix_itself` (+1 more) |
| P1 | `public.rs`: host no longer lower-cased before comparison | `the_allow_list_itself_compares_without_regard_to_case` |
| P1 | `public.rs`: allow-list entries no longer lower-cased | `the_allow_list_itself_compares_without_regard_to_case` (+1 more) |
| P1 | `public.rs`: exemption widened to any file of that name | `p1_p3_the_allow_list_file_is_exempt_from_hosts_and_mail_only` |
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
| public | `public.rs`: a file holding a NUL byte skipped (the reviewed defect) | `a_file_holding_a_nul_byte_is_scanned_like_any_other` (+2 more) |
| public | `tree.rs`: a NUL byte no longer a line break | `a_nul_byte_is_a_line_break_in_every_reading` (+2 more) |
| public | `tree.rs`: UTF-16 never decoded | `a_utf16_file_is_decoded_before_the_three_rules` (+6 more) |
| public | `tree.rs`: little-endian UTF-16 recognised by its byte-order mark only | `utf16_without_a_byte_order_mark_is_recognised_by_its_nul_pattern` (+2 more) |
| public | `tree.rs`: big-endian UTF-16 recognised by its byte-order mark only | `utf16_without_a_byte_order_mark_is_recognised_by_its_nul_pattern` (+1 more) |
| public | `tree.rs`: big-endian byte-order mark not recognised | `utf16_with_a_byte_order_mark_has_a_decoded_reading` |
| public | `tree.rs`: a file guessed UTF-16 loses its UTF-8 reading | `a_wrong_guess_of_utf16_never_removes_the_utf8_reading` (+3 more) |
| public | `public.rs`: a finding reported once per occurrence instead of once per line | `a_finding_repeated_on_a_line_is_reported_once` |
| public | `tree.rs`: any file holding a NUL byte at an odd offset read as UTF-16 | `a_file_with_few_or_scattered_nul_bytes_is_not_utf16` (+1 more) |
| allow-list | `public.rs`: a wildcard over a top-level domain accepted (the reviewed defect) | `a_wildcard_over_a_whole_top_level_domain_is_refused_by_line` (+1 more) |
| allow-list | `public.rs`: reserved names refused as wildcard suffix | `a_wildcard_over_a_whole_top_level_domain_is_refused_by_line` (+36 more) |
| allow-list | `public-hosts.txt`: `*.test` removed | `the_shipped_allow_list_accepts_every_reserved_fixture_name` |
| allow-list | `public-hosts.txt`: `*.example.org` removed (the reviewed defect) | `the_shipped_allow_list_accepts_every_reserved_fixture_name` |
| allow-list | `public-hosts.txt`: `mail:@*.test` removed | `the_shipped_allow_list_accepts_every_reserved_fixture_name` |
| allow-list | `public-hosts.txt`: one host cited by the copied skill removed | `the_shipped_allow_list_accepts_the_hosts_its_tree_cites` |
| allow-list | `public-hosts.txt`: one address widened to its whole domain | `the_shipped_allow_list_stays_narrow` |
| deny-list | `denylist.rs`: leading byte-order mark kept in the first entry | `a_leading_byte_order_mark_is_not_part_of_the_first_entry` (+1 more) |
| deny-list | `denylist.rs`: an entry with a control or invisible character accepted | `an_entry_holding_a_control_or_invisible_character_is_refused_by_line` (+1 more) |
| deny-list | `cli.rs`: missing deny-list replaced by a default | `publish_check_never_passes_without_a_usable_deny_list` |
| deny-list | `cli.rs`: public rules not applied to the committed files | `publish_check_reads_the_commit_not_the_working_tree` (+3 more) |
| deny-list | `denylist.rs`: empty deny-list accepted | `an_empty_deny_list_is_an_error_not_a_pass` (+1 more) |
| deny-list | `denylist.rs`: report prints the entry | `the_deny_list_never_prints_its_entries` (+24 more) |
| deny-list | `denylist.rs`: ambiguous trailing comment accepted as part of the entry | `a_trailing_comment_is_refused_without_printing_the_entry` |
| deny-list | `denylist.rs`: file names not scanned | `an_entry_in_a_file_name_is_reported` (+2 more) |
| deny-list | `denylist.rs`: texts about to be posted not scanned | `an_entry_in_a_text_about_to_be_posted_is_reported` (+1 more) |
| publish-check | `cli.rs`: a posted text gets the deny-list only (the reviewed defect) | `publish_check_applies_the_three_rules_and_the_deny_list_to_each_text` (+1 more) |
| publish-check | `cli.rs`: a posted text not matched against the deny-list | `publish_check_applies_the_three_rules_and_the_deny_list_to_each_text` |
| publish-check | `cli.rs`: identities not judged (the reviewed defect) | `publish_check_applies_the_deny_list_alone_to_the_identities_of_a_commit` |
| publish-check | `cli.rs`: identities also judged by the public rules | `publish_check_applies_the_deny_list_alone_to_the_identities_of_a_commit` |
| publish-check | `cli.rs`: public rule on the commit message narrowed to P1 (the reviewer's surviving mutation) | `publish_check_applies_the_three_rules_and_the_deny_list_to_a_commit_message` |
| publish-check | `cli.rs`: deny-list not applied to the commit message | `publish_check_applies_the_three_rules_and_the_deny_list_to_a_commit_message` |
| publish-check | `cli.rs`: a submodule noted again for every commit that holds it | `publish_check_notes_a_submodule_and_reads_the_rest` |
| loader | `git.rs`: merge-conflict de-duplication removed (the reviewer's surviving mutation) | `a_path_in_a_merge_conflict_is_listed_once` |
| loader | `git.rs`: submodule skip removed (the reviewer's surviving mutation) | `publish_check_notes_a_submodule_and_reads_the_rest` |
| loader | `git.rs`: git children inherit `GIT_DIR` and its kin (the reviewed defect) | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: --untracked ignored | `an_untracked_file_is_judged_only_with_the_flag_and_an_ignored_one_never` (+3 more) |
| loader | `git.rs`: untracked files always listed | `an_untracked_file_is_judged_only_with_the_flag_and_an_ignored_one_never` (+1 more) |
| loader | `git.rs`: ignored files listed | `an_untracked_file_is_judged_only_with_the_flag_and_an_ignored_one_never` |
| loader | `git.rs`: `-z` dropped from the tracked listing | `a_path_with_a_space_or_a_letter_outside_ascii_is_listed_whole` (+12 more) |
| loader | `git.rs`: top level replaced by the current directory | `every_guard_passes_on_a_clean_tree_from_a_sub_directory` (+1 more) |
| loader | `git.rs`: commit listing no longer recursive | `publish_check_reads_the_commit_not_the_working_tree` (+12 more) |
| loader | `git.rs`: git children inherit `GIT_DIR` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: git children inherit `GIT_WORK_TREE` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: git children inherit `GIT_INDEX_FILE` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: git children inherit `GIT_OBJECT_DIRECTORY` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| loader | `git.rs`: git children inherit `GIT_COMMON_DIR` | `a_repository_named_by_the_environment_is_not_the_one_judged` |
| command line | `cli.rs`: report write error ignored (the reviewer's surviving mutation) | `a_report_that_cannot_be_written_is_an_error_not_a_verdict` |
| command line | `main.rs`: a non-UTF-8 argument exits 0 (the reviewer's surviving mutation) | `an_argument_that_is_not_utf8_is_a_usage_error` |
| command line | `cli.rs`: an empty listing reported as a pass (the reviewed defect) | `a_listing_without_any_file_is_an_error_not_a_pass` |
| command line | `cli.rs`: the scope line does not name the repository (the reviewed defect) | `every_guard_passes_on_a_clean_tree_from_a_sub_directory` (+8 more) |
| command line | `git.rs`: the scope line names the repository by its absolute path | `every_guard_passes_on_a_clean_tree_from_a_sub_directory` (+12 more) |
| command line | `cli.rs`: any single argument accepted as --untracked | `an_unknown_or_incomplete_argument_is_an_error` (+1 more) |
| markdown scanner | `markdown.rs`: a shorter fence closes a longer one | `a_fence_closes_only_on_a_fence_at_least_as_long` |
| markdown scanner | `markdown.rs`: fence on the first line of a list item missed | `a_fence_under_a_list_item_or_a_quote_is_a_fence` (+5 more) |
| markdown scanner | `markdown.rs`: fence inside a block quote missed | `a_fence_under_a_list_item_or_a_quote_is_a_fence` (+4 more) |
| markdown scanner | `markdown.rs`: a lone backtick hides prose up to the end of the page | `a_lone_backtick_does_not_hide_the_links_after_it` (+3 more) |
| markdown scanner | `markdown.rs`: an escaped backtick opens a code span | `an_escaped_backtick_opens_no_code_span` |
| markdown scanner | `markdown.rs`: images navigable | `an_image_or_an_empty_text_is_a_link_nobody_can_follow` (+1 more) |
| markdown scanner | `markdown.rs`: unused reference definitions navigable | `a_reference_definition_is_a_link_navigable_when_its_label_is_used` (+3 more) |
| markdown scanner | `markdown.rs`: a fence closed by the other fence character | `a_tilde_fence_is_not_closed_by_backticks` |
| gate | `Taskfile.yml`: one member removed from `check` | `check_runs_its_six_members_in_order` (+2 more) |
| gate | `Taskfile.yml`: two members of `check` swapped | `check_runs_its_six_members_in_order` (+2 more) |
| gate | `ci.yml`: the gate run outside devbox | `ci_runs_the_gate_through_devbox` (+1 more) |
