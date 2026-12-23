//! The projection check of the board, without the forge.
//!
//! The pure core is judged on boards built in memory. The shell is driven
//! through a fake [`Gh`] that keeps a board, prints it the way the real
//! projections do, records every call and applies the writes it receives.
//! The last tests run the built binary and the task against stand-in
//! programs in a scratch directory under the temporary directory cargo
//! gives integration tests. No test reaches the network; none deletes
//! anything.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::board::{self, Answer, Board, EpicOption, Fix, Gh, Item, Kind, Report, Request, State};

const LOT_A: &str = "🧱 Lot A";
const LOT_B: &str = "Lot B";
const SPARE: &str = "Spare lot";
const LOT_A_ID: &str = "0a1b2c3d";
/// An option identifier made of digits only: the forge gives such ones.
const LOT_B_ID: &str = "20481024";
const SPARE_ID: &str = "4e5f6a7b";
const PROJECT_ID: &str = "PVT_project";
const FIELD_ID: &str = "PVTSSF_field";
const REPOSITORY: &str = "SocialGouv-OpenSource/equipage";

// ------------------------------------------------------------ fixtures

fn ticket(number: u64) -> Item {
    Item {
        id: format!("PVTI_item{number}"),
        number,
        labels: Vec::new(),
        parent: None,
        epic: None,
        state: State::Open,
    }
}

trait Build {
    fn under(self, parent: u64) -> Self;
    fn with(self, value: &str) -> Self;
    fn labelled(self, label: &str) -> Self;
    fn closed(self) -> Self;
}

impl Build for Item {
    fn under(mut self, parent: u64) -> Self {
        self.parent = Some(parent);
        self
    }

    fn with(mut self, value: &str) -> Self {
        self.epic = Some(value.to_string());
        self
    }

    fn labelled(mut self, label: &str) -> Self {
        self.labels.push(label.to_string());
        self
    }

    fn closed(mut self) -> Self {
        self.state = State::Closed;
        self
    }
}

/// An epic that carries `value` as its own.
fn epic(number: u64, value: &str) -> Item {
    ticket(number).labelled("epic").with(value)
}

fn option(id: &str, name: &str) -> EpicOption {
    EpicOption {
        id: id.to_string(),
        name: name.to_string(),
    }
}

fn board_of(items: Vec<Item>) -> Board {
    Board {
        project_id: PROJECT_ID.to_string(),
        field_id: FIELD_ID.to_string(),
        options: vec![
            option(LOT_A_ID, LOT_A),
            option(LOT_B_ID, LOT_B),
            option(SPARE_ID, SPARE),
        ],
        items,
    }
}

fn judged(items: Vec<Item>) -> Report {
    board::check(&board_of(items)).expect("a board the check can judge")
}

fn kinds(report: &Report) -> Vec<(u64, Kind)> {
    report
        .findings
        .iter()
        .map(|finding| (finding.number, finding.kind))
        .collect()
}

fn detail(report: &Report, number: u64) -> &str {
    &report
        .findings
        .iter()
        .find(|finding| finding.number == number)
        .unwrap_or_else(|| panic!("no finding on #{number}"))
        .detail
}

fn fix(report: &Report, number: u64) -> Option<&str> {
    report
        .findings
        .iter()
        .find(|finding| finding.number == number)
        .unwrap_or_else(|| panic!("no finding on #{number}"))
        .fix
        .as_deref()
}

/// A board on which the field and the hierarchy agree everywhere: two
/// epics, an epic below an epic, a chain of two levels, a closed item
/// below its epic and a closed item that kept its value without a parent.
fn clean_items() -> Vec<Item> {
    vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        epic(3, SPARE).under(1),
        ticket(10).under(1).with(LOT_A).labelled("gate"),
        ticket(11).under(10).with(LOT_A),
        ticket(12).under(2).with(LOT_B).closed(),
        ticket(13).with(LOT_A).closed(),
        ticket(14).under(3).with(SPARE),
    ]
}

/// One item of each kind of finding, below the two epics.
fn one_of_each_kind() -> Vec<Item> {
    vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(3).labelled("epic"),
        ticket(10).under(1).with(LOT_B),
        ticket(11).under(1),
        ticket(12),
        ticket(13).with(LOT_A),
    ]
}

// ---------------------------------------------------------- the pure core

#[test]
fn a_clean_board_has_no_finding() {
    let report = judged(clean_items());
    assert_eq!(kinds(&report), Vec::new());
    assert_eq!(
        (report.items, report.epics, report.field_only),
        (8, 3, 1),
        "items, epics, closed items keeping a value"
    );
}

#[test]
fn a_value_that_differs_from_the_epic_above_is_divergent() {
    let agreeing = vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1).with(LOT_A),
    ];
    assert_eq!(kinds(&judged(agreeing)), Vec::new());
    let report = judged(vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1).with(LOT_B),
    ]);
    assert_eq!(kinds(&report), vec![(10, Kind::Divergent)]);
    assert_eq!(fix(&report, 10), Some(LOT_A));
    assert_eq!(
        detail(&report, 10),
        "the field says 'Lot B', the epic #1 says '🧱 Lot A'"
    );
}

#[test]
fn an_empty_field_below_an_epic_is_unset() {
    let report = judged(vec![epic(1, LOT_A), ticket(10).under(1)]);
    assert_eq!(kinds(&report), vec![(10, Kind::Unset)]);
    assert_eq!(fix(&report, 10), Some(LOT_A));
    assert_eq!(
        detail(&report, 10),
        "no `Epic` value, the epic #1 says '🧱 Lot A'"
    );
}

#[test]
fn a_closed_item_below_an_epic_is_judged_like_an_open_one() {
    let agreeing = vec![epic(1, LOT_A), ticket(10).under(1).with(LOT_A).closed()];
    assert_eq!(kinds(&judged(agreeing)), Vec::new());
    let report = judged(vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1).closed(),
        ticket(11).under(1).with(LOT_B).closed(),
    ]);
    assert_eq!(
        kinds(&report),
        vec![(10, Kind::Unset), (11, Kind::Divergent)]
    );
    assert_eq!(fix(&report, 10), Some(LOT_A));
    assert_eq!(fix(&report, 11), Some(LOT_A));
    assert_eq!(report.field_only, 0);
}

#[test]
fn a_closed_epic_is_still_the_epic_of_its_items() {
    let lot = || {
        vec![
            epic(1, LOT_A).closed(),
            epic(2, LOT_B),
            ticket(10).under(1).with(LOT_A),
            ticket(11).under(1).with(LOT_A).closed(),
        ]
    };
    let report = judged(lot());
    assert_eq!(kinds(&report), Vec::new());
    assert_eq!((report.epics, report.field_only), (2, 0));

    let mut items = lot();
    items.push(ticket(12).under(1).with(LOT_B));
    let report = judged(items);
    assert_eq!(kinds(&report), vec![(12, Kind::Divergent)]);
    assert_eq!(fix(&report, 12), Some(LOT_A));
    assert_eq!(
        detail(&report, 12),
        "the field says 'Lot B', the epic #1 says '🧱 Lot A'"
    );
}

#[test]
fn an_empty_field_with_no_epic_above_is_no_epic_open_or_closed() {
    let report = judged(vec![epic(1, LOT_A), ticket(10), ticket(11).closed()]);
    assert_eq!(kinds(&report), vec![(10, Kind::NoEpic), (11, Kind::NoEpic)]);
    assert_eq!(fix(&report, 10), None);
    assert_eq!(
        detail(&report, 10),
        "no `Epic` value and no epic above gives one: it has no parent"
    );
    assert_eq!(report.field_only, 0);
}

#[test]
fn a_value_without_a_parent_on_an_open_item_is_orphan() {
    let report = judged(vec![epic(1, LOT_A), ticket(10).with(LOT_A)]);
    assert_eq!(kinds(&report), vec![(10, Kind::Orphan)]);
    assert_eq!(fix(&report, 10), None);
    assert_eq!(
        detail(&report, 10),
        "the field says '🧱 Lot A' and no epic above backs it: it has no parent"
    );
    assert_eq!(report.field_only, 0);
}

#[test]
fn a_closed_item_keeps_its_value_without_a_parent() {
    let report = judged(vec![epic(1, LOT_A), ticket(10).with(LOT_A).closed()]);
    assert_eq!(kinds(&report), Vec::new());
    assert_eq!(report.field_only, 1);
}

#[test]
fn an_epic_without_a_value_of_its_own_is_unmapped() {
    assert_eq!(kinds(&judged(vec![epic(1, LOT_A)])), Vec::new());
    let report = judged(vec![ticket(1).labelled("epic")]);
    assert_eq!(kinds(&report), vec![(1, Kind::Unmapped)]);
    assert_eq!(
        detail(&report, 1),
        "the epic carries no `Epic` value of its own"
    );
    assert_eq!(fix(&report, 1), None);
    assert_eq!(report.epics, 1);
}

#[test]
fn an_epic_whose_value_names_no_option_is_unmapped() {
    let report = judged(vec![epic(1, "Gone lot")]);
    assert_eq!(kinds(&report), vec![(1, Kind::Unmapped)]);
    assert_eq!(
        detail(&report, 1),
        "the epic's own value 'Gone lot' names no option of the field `Epic`"
    );
}

#[test]
fn two_epics_sharing_an_option_are_both_unmapped() {
    for items in [
        vec![epic(1, LOT_A), epic(2, LOT_A)],
        vec![epic(2, LOT_A), epic(1, LOT_A)],
    ] {
        let report = judged(items);
        assert_eq!(
            kinds(&report),
            vec![(1, Kind::Unmapped), (2, Kind::Unmapped)]
        );
        assert_eq!(
            detail(&report, 1),
            "the epic shares the option '🧱 Lot A' with the epic #2: an epic owns its option"
        );
        assert_eq!(
            detail(&report, 2),
            "the epic shares the option '🧱 Lot A' with the epic #1: an epic owns its option"
        );
    }
}

#[test]
fn an_item_below_an_unmapped_epic_is_given_no_value() {
    let unmapped: [Vec<Item>; 3] = [
        vec![ticket(1).labelled("epic")],
        vec![epic(1, "Gone lot")],
        vec![epic(1, LOT_A), epic(2, LOT_A)],
    ];
    for epics in unmapped {
        let mut items = epics;
        let epic_findings = items.len();
        items.push(ticket(10).under(1).with(LOT_B));
        items.push(ticket(11).under(1));
        let report = judged(items);
        assert_eq!(
            kinds(&report)[epic_findings..],
            [(11, Kind::NoEpic)],
            "{report:?}"
        );
        assert_eq!(
            detail(&report, 11),
            "no `Epic` value and no epic above gives one: its ancestor epic #1 is unmapped"
        );
        assert!(
            report.findings.iter().all(|finding| finding.fix.is_none()),
            "{report:?}"
        );
    }
}

#[test]
fn the_epic_is_found_through_two_levels_and_not_in_the_field_of_the_parent() {
    let report = judged(vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1).with(LOT_B),
        ticket(11).under(10).with(LOT_B),
        ticket(12).under(10),
        ticket(13).under(10).with(LOT_A),
    ]);
    assert_eq!(
        kinds(&report),
        vec![
            (10, Kind::Divergent),
            (11, Kind::Divergent),
            (12, Kind::Unset)
        ]
    );
    assert_eq!(fix(&report, 11), Some(LOT_A));
    assert_eq!(
        detail(&report, 11),
        "the field says 'Lot B', the epic #1 says '🧱 Lot A'"
    );
    assert_eq!(fix(&report, 12), Some(LOT_A));
}

#[test]
fn the_nearest_epic_wins_over_an_epic_above_it() {
    let report = judged(vec![
        epic(1, LOT_A),
        epic(3, SPARE).under(1),
        ticket(10).under(3).with(SPARE),
        ticket(11).under(3).with(LOT_A),
    ]);
    assert_eq!(kinds(&report), vec![(11, Kind::Divergent)]);
    assert_eq!(fix(&report, 11), Some(SPARE));
}

#[test]
fn only_the_label_epic_makes_an_epic() {
    let report = judged(vec![
        epic(1, LOT_A),
        ticket(2)
            .labelled("epic:candidate")
            .labelled("Epic")
            .labelled("not-an-epic")
            .with(LOT_B),
    ]);
    assert_eq!(kinds(&report), vec![(2, Kind::Orphan)]);
    assert_eq!(report.epics, 1);
}

#[test]
fn parents_that_reach_no_epic_back_no_value() {
    let report = judged(vec![
        epic(1, LOT_A),
        ticket(10).under(99).with(LOT_A),
        ticket(11).under(99),
        ticket(20).with(LOT_A).closed(),
        ticket(21).under(20).with(LOT_A),
        ticket(22).under(20).with(LOT_A).closed(),
        ticket(23).under(21),
    ]);
    assert_eq!(
        kinds(&report),
        vec![
            (10, Kind::Orphan),
            (11, Kind::NoEpic),
            (21, Kind::Orphan),
            (23, Kind::NoEpic)
        ]
    );
    assert_eq!(
        detail(&report, 10),
        "the field says '🧱 Lot A' and no epic above backs it: its parents leave the board at #99"
    );
    assert_eq!(
        detail(&report, 11),
        "no `Epic` value and no epic above gives one: its parents leave the board at #99"
    );
    assert_eq!(
        detail(&report, 21),
        "the field says '🧱 Lot A' and no epic above backs it: its parents end at #20, which is no epic and has no parent"
    );
    assert_eq!(
        detail(&report, 23),
        "no `Epic` value and no epic above gives one: its parents end at #20, which is no epic and has no parent"
    );
    assert_eq!(report.field_only, 2, "#20 and #22");
}

#[test]
fn a_cycle_of_parents_is_an_error() {
    for (items, cycle) in [
        (vec![ticket(10).under(10)], "#10 -> #10"),
        (
            vec![ticket(10).under(11), ticket(11).under(10)],
            "#10 -> #11 -> #10",
        ),
        (
            vec![ticket(11).under(10), ticket(10).under(11)],
            "#10 -> #11 -> #10",
        ),
        (
            vec![
                epic(21, LOT_A).under(22),
                epic(22, LOT_B).under(21),
                ticket(30).under(21).with(LOT_A),
            ],
            "#21 -> #22 -> #21",
        ),
        (
            vec![
                ticket(5).under(11),
                ticket(10).under(11),
                ticket(11).under(10),
            ],
            "#5 -> #11 -> #10 -> #11",
        ),
    ] {
        assert_eq!(
            board::check(&board_of(items)),
            Err(format!(
                "the parents form a cycle: {cycle}; no epic can be resolved through it"
            ))
        );
    }
}

/// An epic and a chain of tickets below it, each the sub-issue of the one
/// before: the last ticket has `ancestors` ancestors.
fn chain_of(ancestors: u64) -> Vec<Item> {
    let mut items = vec![epic(1, LOT_A)];
    for number in 2..=ancestors + 1 {
        items.push(ticket(number).under(number - 1).with(LOT_A));
    }
    items
}

#[test]
fn eight_ancestors_are_resolved_and_a_ninth_is_an_error() {
    assert_eq!(
        board::check(&board_of(chain_of(8))).map(|report| (kinds(&report), report.items)),
        Ok((Vec::new(), 9))
    );
    assert_eq!(
        board::check(&board_of(chain_of(9))),
        Err(
            "#10 has more than 8 ancestors, deeper than the forge allows sub-issues to nest"
                .to_string()
        )
    );
}

#[test]
fn an_issue_or_an_option_listed_twice_is_an_error() {
    assert_eq!(
        board::check(&board_of(vec![epic(1, LOT_A), ticket(1)])),
        Err("#1 is listed twice on the board".to_string())
    );
    let mut board = board_of(vec![epic(1, LOT_A)]);
    board.options.push(option("ffff0000", LOT_B));
    assert_eq!(
        board::check(&board),
        Err(
            "two options of the field `Epic` are named 'Lot B': a value would name either"
                .to_string()
        )
    );
}

#[test]
fn a_plan_names_the_item_and_the_option_of_each_fix_or_is_an_error() {
    let board = board_of(one_of_each_kind());
    let report = board::check(&board).expect("a board the check can judge");
    let fix = |number: u64| Fix {
        number,
        item_id: format!("PVTI_item{number}"),
        option_id: LOT_A_ID.to_string(),
        value: LOT_A.to_string(),
    };
    assert_eq!(board::plan(&board, &report), Ok(vec![fix(10), fix(11)]));

    // The report of another board: a fix names an item, then an option,
    // this board does not hold.
    let mut without_the_item = board.clone();
    without_the_item.items.retain(|item| item.number != 10);
    assert_eq!(
        board::plan(&without_the_item, &report),
        Err("#10 is not on the board".to_string())
    );
    let mut without_the_option = board.clone();
    without_the_option
        .options
        .retain(|option| option.name != LOT_A);
    assert_eq!(
        board::plan(&without_the_option, &report),
        Err("no option of the field `Epic` is named '🧱 Lot A'".to_string())
    );
}

// ------------------------------------------------------------- the fake

/// The escapes `@tsv` applies to a string.
fn tsv(field: &str) -> String {
    field
        .replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// The lines the first projection prints for `board`.
fn head_lines(board: &Board) -> String {
    let mut text = format!("project\t{}\nfield\t{}\n", board.project_id, board.field_id);
    for option in &board.options {
        text.push_str(&format!("option\t{}\t{}\n", option.id, tsv(&option.name)));
    }
    text
}

/// The lines the second projection prints for one item: an issue, whose
/// title is not asked for.
fn item_lines(item: &Item) -> String {
    let state = match item.state {
        State::Open => "OPEN",
        State::Closed => "CLOSED",
    };
    let (parent_repository, parent) = match item.parent {
        Some(number) => (REPOSITORY, number.to_string()),
        None => ("", String::new()),
    };
    let mut text = format!(
        "item\t{}\tISSUE\t{REPOSITORY}\t{}\t{state}\t{}\t{parent_repository}\t{parent}\t{}\t\n",
        item.id,
        item.number,
        item.labels.len(),
        tsv(item.epic.as_deref().unwrap_or(""))
    );
    for label in &item.labels {
        text.push_str(&format!("label\t{}\n", tsv(label)));
    }
    text
}

/// The lines the second projection prints for `items`, `page_size` items a
/// page: what one run of `gh --paginate` prints, page after page.
fn listing_lines(items: &[Item], page_size: usize) -> String {
    let total = items.len();
    if total == 0 {
        return "page\t0\tfalse\n".to_string();
    }
    let pages: Vec<&[Item]> = items.chunks(page_size).collect();
    let mut text = String::new();
    for (index, page) in pages.iter().enumerate() {
        let more = index + 1 < pages.len();
        text.push_str(&format!("page\t{total}\t{more}\n"));
        for item in *page {
            text.push_str(&item_lines(item));
        }
    }
    text
}

fn printed(stdout: impl Into<String>) -> Answer {
    Answer {
        code: Some(0),
        stdout: stdout.into(),
        stderr: String::new(),
    }
}

fn failed(stderr: &str) -> Answer {
    Answer {
        code: Some(1),
        stdout: String::new(),
        stderr: stderr.to_string(),
    }
}

/// The value of the GraphQL variable `name` of a call, and the flag that
/// binds it.
fn variable<'a>(call: &'a [String], name: &str) -> Option<(&'a str, &'a str)> {
    let prefix = format!("{name}=");
    call.windows(2).find_map(|pair| {
        let value = pair[1].strip_prefix(&prefix)?;
        matches!(pair[0].as_str(), "-f" | "-F").then_some((pair[0].as_str(), value))
    })
}

fn query(call: &[String]) -> &str {
    variable(call, "query").expect("a query").1
}

fn is_write(call: &[String]) -> bool {
    query(call).starts_with("mutation")
}

/// A forge in memory. It answers the two reads from the board it keeps,
/// and a write changes that board, so a second run sees what the first
/// one wrote.
struct Fake {
    board: Board,
    page_size: usize,
    calls: Vec<Vec<String>>,
    /// An answer that replaces the first read.
    head: Option<Answer>,
    /// An answer that replaces the second read.
    listing: Option<Answer>,
    /// An answer that replaces the write of an item, by item identifier;
    /// that write changes nothing.
    writes: HashMap<String, Answer>,
    /// What every write gives back instead of being applied: an answer, or
    /// the message of a `gh` that cannot start.
    every_write: Option<Result<Answer, String>>,
    /// What a call that cannot start says.
    cannot_start: Option<String>,
}

impl Fake {
    fn holding(items: Vec<Item>) -> Self {
        Self {
            board: board_of(items),
            page_size: 100,
            calls: Vec::new(),
            head: None,
            listing: None,
            writes: HashMap::new(),
            every_write: None,
            cannot_start: None,
        }
    }

    fn written(&self) -> Vec<&Vec<String>> {
        self.calls.iter().filter(|call| is_write(call)).collect()
    }
}

impl Gh for Fake {
    /// The fake answers what the arguments ask for, as `gh` does: it reads
    /// nothing else of the request.
    fn run(&mut self, request: &Request) -> Result<Answer, String> {
        // The fake names every request: one more would not build here.
        match request {
            Request::Head | Request::Items | Request::SetValue { .. } => {}
        }
        let args = &request.args()[..];
        self.calls.push(args.to_vec());
        if let Some(message) = &self.cannot_start {
            return Err(message.clone());
        }
        if is_write(args) {
            if let Some(result) = &self.every_write {
                return result.clone();
            }
            let item = variable(args, "item").expect("an item").1.to_string();
            if let Some(answer) = self.writes.get(&item) {
                return Ok(answer.clone());
            }
            let option = variable(args, "option").expect("an option").1;
            let name = self
                .board
                .options
                .iter()
                .find(|known| known.id == option)
                .expect("the identifier of an option of the field")
                .name
                .clone();
            let target = self
                .board
                .items
                .iter_mut()
                .find(|known| known.id == item)
                .expect("an item of the board");
            target.epic = Some(name);
            return Ok(printed(format!("{item}\n")));
        }
        if query(args).contains("items(first:") {
            return Ok(self
                .listing
                .clone()
                .unwrap_or_else(|| printed(listing_lines(&self.board.items, self.page_size))));
        }
        Ok(self
            .head
            .clone()
            .unwrap_or_else(|| printed(head_lines(&self.board))))
    }
}

/// What one run of the command gave back.
#[derive(Debug)]
struct Outcome {
    result: Result<u8, String>,
    stdout: String,
    stderr: String,
}

fn sync(fake: &mut Fake, apply: bool) -> Outcome {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = board::sync(apply, fake, &mut out, &mut err);
    Outcome {
        result,
        stdout: String::from_utf8(out).expect("UTF-8"),
        stderr: String::from_utf8(err).expect("UTF-8"),
    }
}

/// The error of a run, the caller's exit 2; a run that gave an exit code
/// instead says so, and no assertion on a message then holds.
fn error(outcome: &Outcome) -> String {
    match &outcome.result {
        Err(message) => message.clone(),
        Ok(code) => format!("no error: exit {code}"),
    }
}

// ------------------------------------------------------------ the shell

#[test]
fn a_clean_board_is_read_in_two_calls_and_exits_0_with_its_count() {
    let mut fake = Fake::holding(clean_items());
    let outcome = sync(&mut fake, false);
    assert_eq!(outcome.result, Ok(0));
    assert_eq!(
        outcome.stdout,
        "board is consistent: 8 item(s) read on project 2 of SocialGouv-OpenSource, 3 epic(s), 1 closed item(s) keeping a value without an epic above\n"
    );
    assert_eq!(outcome.stderr, "");
    assert_eq!(fake.calls.len(), 2, "{:?}", fake.calls);
    assert!(fake.written().is_empty());
}

#[test]
fn every_call_names_the_host_and_the_board() {
    let mut fake = Fake::holding(one_of_each_kind());
    sync(&mut fake, true);
    assert_eq!(fake.calls.len(), 4);
    for call in &fake.calls {
        assert_eq!(
            call[..4],
            ["api", "graphql", "--hostname", "github.com"],
            "{call:?}"
        );
    }
    for call in &fake.calls[..2] {
        assert_eq!(
            variable(call, "org"),
            Some(("-f", "SocialGouv-OpenSource")),
            "{call:?}"
        );
        assert_eq!(variable(call, "number"), Some(("-F", "2")), "{call:?}");
    }
}

/// The first read, as the check asks for it.
const HEAD_QUERY: &str = "query($org:String!,$number:Int!){organization(login:$org){projectV2(number:$number){id field(name:\"Epic\"){... on ProjectV2SingleSelectField{id options{id name}}}}}}";
const HEAD_FILTER: &str = ".data.organization.projectV2 | ([\"project\", .id] | @tsv), ([\"field\", .field.id] | @tsv), (.field.options // [] | .[] | [\"option\", .id, .name] | @tsv)";
/// The second read: the cursor `gh --paginate` fills, pages of a hundred,
/// the two counts that show a cut, and the title of what is no issue.
const LISTING_QUERY: &str = "query($org:String!,$number:Int!,$endCursor:String){organization(login:$org){projectV2(number:$number){items(first:100,after:$endCursor){totalCount pageInfo{hasNextPage endCursor} nodes{id type content{... on Issue{number state repository{nameWithOwner} labels(first:100){totalCount nodes{name}} parent{number repository{nameWithOwner}}} ... on DraftIssue{title} ... on PullRequest{title number repository{nameWithOwner}}} fieldValueByName(name:\"Epic\"){... on ProjectV2ItemFieldSingleSelectValue{name}}}}}}}";
const LISTING_FILTER: &str = ".data.organization.projectV2.items | ([\"page\", .totalCount, .pageInfo.hasNextPage] | @tsv), (.nodes[] | ([\"item\", .id, .type, .content.repository.nameWithOwner, .content.number, .content.state, .content.labels.totalCount, .content.parent.repository.nameWithOwner, .content.parent.number, .fieldValueByName.name, .content.title] | @tsv), (.content.labels.nodes[]? | [\"label\", .name] | @tsv))";

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

#[test]
fn the_two_reads_are_these_calls_and_the_listing_alone_is_paginated() {
    let mut fake = Fake::holding(clean_items());
    sync(&mut fake, false);
    assert_eq!(fake.calls.len(), 2);
    assert_eq!(
        fake.calls[0],
        words(&[
            "api",
            "graphql",
            "--hostname",
            "github.com",
            "-f",
            &format!("query={HEAD_QUERY}"),
            "-f",
            "org=SocialGouv-OpenSource",
            "-F",
            "number=2",
            "--jq",
            HEAD_FILTER,
        ])
    );
    assert_eq!(
        fake.calls[1],
        words(&[
            "api",
            "graphql",
            "--hostname",
            "github.com",
            "-f",
            &format!("query={LISTING_QUERY}"),
            "-f",
            "org=SocialGouv-OpenSource",
            "-F",
            "number=2",
            "--paginate",
            "--jq",
            LISTING_FILTER,
        ])
    );
}

#[test]
fn each_kind_is_printed_and_the_run_exits_1_without_a_write() {
    let mut fake = Fake::holding(one_of_each_kind());
    let outcome = sync(&mut fake, false);
    assert_eq!(outcome.result, Ok(1));
    assert_eq!(
        outcome.stdout,
        "\
UNMAPPED  #3: the epic carries no `Epic` value of its own
DIVERGENT #10: the field says 'Lot B', the epic #1 says '🧱 Lot A'
UNSET     #11: no `Epic` value, the epic #1 says '🧱 Lot A'
NO EPIC   #12: no `Epic` value and no epic above gives one: it has no parent
ORPHAN    #13: the field says '🧱 Lot A' and no epic above backs it: it has no parent
"
    );
    assert_eq!(
        outcome.stderr,
        "\
board-sync: 5 finding(s): 1 DIVERGENT, 1 UNSET, 1 NO EPIC, 1 ORPHAN, 1 UNMAPPED (7 item(s) read on project 2 of SocialGouv-OpenSource, 3 epic(s), 0 closed item(s) keeping a value without an epic above)
board-sync: --apply writes the epic above on the 2 divergent or unset item(s); the other kinds need a hand
"
    );
    assert_eq!(fake.calls.len(), 2);
    assert!(fake.written().is_empty());
}

#[test]
fn apply_writes_the_epic_above_on_each_divergent_or_unset_item_in_one_call_each() {
    let mut items = one_of_each_kind();
    items.push(ticket(14).under(2).with(LOT_A));
    let mut fake = Fake::holding(items);
    let outcome = sync(&mut fake, true);
    assert_eq!(outcome.result, Ok(1), "{outcome:?}");
    let expected: Vec<Vec<String>> = [
        ("PVTI_item10", LOT_A_ID),
        ("PVTI_item11", LOT_A_ID),
        ("PVTI_item14", LOT_B_ID),
    ]
    .iter()
    .map(|(item, option)| {
        [
            "api",
            "graphql",
            "--hostname",
            "github.com",
            "-f",
            "query=mutation($project:ID!,$item:ID!,$field:ID!,$option:String!){updateProjectV2ItemFieldValue(input:{projectId:$project,itemId:$item,fieldId:$field,value:{singleSelectOptionId:$option}}){projectV2Item{id}}}",
            "-f",
            "project=PVT_project",
            "-f",
            &format!("item={item}"),
            "-f",
            "field=PVTSSF_field",
            "-f",
            &format!("option={option}"),
            "--jq",
            ".data.updateProjectV2ItemFieldValue.projectV2Item.id",
        ]
        .iter()
        .map(|word| word.to_string())
        .collect()
    })
    .collect();
    assert_eq!(fake.calls[2..], expected[..]);
    assert_eq!(fake.calls.len(), 5, "two reads, one write per item to fix");
    assert!(
        outcome
            .stdout
            .ends_with("fixed #10 -> '🧱 Lot A'\nfixed #11 -> '🧱 Lot A'\nfixed #14 -> 'Lot B'\n"),
        "{}",
        outcome.stdout
    );
    assert!(
        outcome.stderr.ends_with(
            "board-sync: 3 fix(es) written; run again without --apply: that run is the proof\n"
        ),
        "{}",
        outcome.stderr
    );
}

#[test]
fn the_run_after_an_apply_is_the_proof() {
    let mut fake = Fake::holding(vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1).with(LOT_B),
        ticket(11).under(10),
        ticket(12).under(2).with(LOT_A).closed(),
    ]);
    assert_eq!(sync(&mut fake, true).result, Ok(1));
    assert_eq!(fake.written().len(), 3);
    let second = sync(&mut fake, false);
    assert_eq!(second.result, Ok(0), "{second:?}");
    assert!(
        second
            .stdout
            .starts_with("board is consistent: 5 item(s) read"),
        "{}",
        second.stdout
    );
    assert_eq!(fake.written().len(), 3, "the second run writes nothing");

    let mut fake = Fake::holding(one_of_each_kind());
    assert_eq!(sync(&mut fake, true).result, Ok(1));
    let second = sync(&mut fake, true);
    assert_eq!(second.result, Ok(1));
    assert_eq!(
        second.stdout,
        "\
UNMAPPED  #3: the epic carries no `Epic` value of its own
NO EPIC   #12: no `Epic` value and no epic above gives one: it has no parent
ORPHAN    #13: the field says '🧱 Lot A' and no epic above backs it: it has no parent
"
    );
    assert!(
        second.stderr.ends_with(
            "board-sync: nothing to write: no finding is divergent or unset, the others need a hand\n"
        ),
        "{}",
        second.stderr
    );
    assert_eq!(
        fake.written().len(),
        2,
        "nothing is written for a kind that needs a hand"
    );
}

#[test]
fn a_board_over_several_pages_is_read_whole() {
    let mut fake = Fake::holding(vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1).with(LOT_A),
        ticket(11)
            .under(2)
            .with(LOT_B)
            .labelled("gate")
            .labelled("design"),
        ticket(12).under(1).with(LOT_B),
    ]);
    fake.page_size = 2;
    let listing = listing_lines(&fake.board.items, 2);
    assert_eq!(listing.matches("page\t5\t").count(), 3, "{listing}");
    let outcome = sync(&mut fake, false);
    assert_eq!(outcome.result, Ok(1));
    assert_eq!(
        outcome.stdout,
        "DIVERGENT #12: the field says 'Lot B', the epic #1 says '🧱 Lot A'\n"
    );
    assert!(
        outcome.stderr.contains("(5 item(s) read"),
        "{}",
        outcome.stderr
    );
    assert_eq!(fake.calls.len(), 2, "gh follows the pages inside one call");
}

/// Five items over three pages of two, as the second projection prints
/// them.
fn three_pages() -> (Vec<Item>, Vec<String>) {
    let items = vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1).with(LOT_A),
        ticket(11).under(2).with(LOT_B),
        ticket(12).under(1).with(LOT_A),
    ];
    let lines = listing_lines(&items, 2)
        .lines()
        .map(|line| line.to_string())
        .collect();
    (items, lines)
}

fn listed(lines: &[String]) -> Outcome {
    let (items, _) = three_pages();
    let mut fake = Fake::holding(items);
    fake.listing = Some(printed(
        lines
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
    ));
    let outcome = sync(&mut fake, true);
    assert!(fake.written().is_empty());
    outcome
}

#[test]
fn a_listing_cut_at_a_page_boundary_is_an_error() {
    let (_, lines) = three_pages();
    assert_eq!(
        lines[0], "page\t5\ttrue",
        "the listing opens with its first page"
    );
    assert_eq!(lines[5], "page\t5\ttrue");
    assert_eq!(lines[8], "page\t5\tfalse");
    assert_eq!(listed(&lines).result, Ok(0), "the whole listing passes");

    // The last page is missing: the one before it said another follows.
    assert_eq!(
        error(&listed(&lines[..8])),
        "the listing stops at a page that says another follows: 4 of 5 item(s) read"
    );
    // Every item is there, and the last page still says another follows.
    let mut unfinished = lines.clone();
    unfinished[8] = "page\t5\ttrue".to_string();
    assert_eq!(
        error(&listed(&unfinished)),
        "the listing stops at a page that says another follows: 5 of 5 item(s) read"
    );
    // The pages are all there and one item of the second is not.
    let mut short = lines.clone();
    short.remove(7);
    assert_eq!(
        error(&listed(&short)),
        "the listing holds 4 item(s), the API counts 5: nothing is judged on a cut listing"
    );
    // The first page is missing: its items belong to no page.
    assert_eq!(
        error(&listed(&lines[1..])),
        format!(
            "gh printed a line the check does not know: `{}`",
            lines[1].replace('\t', "\\t")
        )
    );
    // A page comes after the one that said it was the last.
    let mut after_the_last = lines.clone();
    after_the_last.push("page\t5\tfalse".to_string());
    assert_eq!(
        error(&listed(&after_the_last)),
        "gh printed a page after the one that said it was the last"
    );
    // The API counts another total from one page to the next.
    let mut moved = lines.clone();
    moved[5] = "page\t6\ttrue".to_string();
    assert_eq!(
        error(&listed(&moved)),
        "the board changed while it was read: 5 item(s), then 6; run again"
    );
    // Nothing at all.
    assert_eq!(
        error(&listed(&[])),
        "gh printed no page of items: the board was not read"
    );
    // A page line the check cannot read says nothing of what follows it.
    for (at, line) in [
        (8, "page\t5\tmaybe"),
        (8, "page\tfive\tfalse"),
        (8, "page\t5"),
        (0, "page\t5\tTrue"),
    ] {
        let mut unreadable = lines.clone();
        unreadable[at] = line.to_string();
        assert_eq!(
            error(&listed(&unreadable)),
            format!(
                "gh printed a line the check does not know: `{}`",
                line.replace('\t', "\\t")
            ),
            "{line:?}"
        );
    }
    // A label before the first item belongs to no item.
    let mut stray = lines.clone();
    stray.insert(1, "label\tepic".to_string());
    assert_eq!(
        error(&listed(&stray)),
        "gh printed a line the check does not know: `label\\tepic`"
    );
}

#[test]
fn a_label_line_belongs_to_the_item_of_its_own_page() {
    let (_, lines) = three_pages();
    assert_eq!(
        lines[3..6],
        [
            "item\tPVTI_item2\tISSUE\tSocialGouv-OpenSource/equipage\t2\tOPEN\t1\t\t\tLot B\t",
            "label\tepic",
            "page\t5\ttrue"
        ]
    );
    assert_eq!(listed(&lines).result, Ok(0), "the whole listing passes");
    // The label of #2 comes after the page line: the page ended #2
    // without it.
    let mut late = lines.clone();
    late.swap(4, 5);
    assert_eq!(
        error(&listed(&late)),
        "#2 has 1 label(s), 0 were read: the check cannot tell whether it is an epic"
    );
    // A label opens the second page: it belongs to no item, and #2 has
    // its own.
    let mut stray = lines.clone();
    stray.insert(6, "label\tgate".to_string());
    assert_eq!(
        error(&listed(&stray)),
        "gh printed a line the check does not know: `label\\tgate`"
    );
}

#[test]
fn the_last_item_of_the_listing_has_as_many_labels_as_it_says() {
    let (_, lines) = three_pages();
    assert_eq!(
        lines[9],
        "item\tPVTI_item12\tISSUE\tSocialGouv-OpenSource/equipage\t12\tOPEN\t0\tSocialGouv-OpenSource/equipage\t1\t🧱 Lot A\t"
    );
    let mut cut = lines.clone();
    cut[9] = lines[9].replacen("\tOPEN\t0\t", "\tOPEN\t1\t", 1);
    assert_eq!(
        error(&listed(&cut)),
        "#12 has 1 label(s), 0 were read: the check cannot tell whether it is an epic"
    );
    cut.push("label\tgate".to_string());
    assert_eq!(listed(&cut).result, Ok(0), "the label is read");
}

/// The line of #10 on the clean board, field by field: the identifier of
/// the item, its type, the repository, the number and the state of the
/// issue, its count of labels, the repository and the number of its parent,
/// its `Epic` value, and the title only an item that is no issue has.
const ITEM_10: [&str; 10] = [
    "PVTI_item10",
    "ISSUE",
    REPOSITORY,
    "10",
    "OPEN",
    "1",
    REPOSITORY,
    "1",
    LOT_A,
    "",
];

fn item_line(fields: [&str; 10]) -> String {
    format!("item\t{}\n", fields.join("\t"))
}

/// The line of #10 with one field replaced.
fn item_10_with(at: usize, value: &'static str) -> String {
    let mut fields = ITEM_10;
    fields[at] = value;
    item_line(fields)
}

/// What `gh printed a line the check does not know` says of `line`.
fn unknown(line: &str) -> String {
    format!(
        "gh printed a line the check does not know: `{}`",
        line.trim_end_matches('\n').replace('\t', "\\t")
    )
}

/// The listing of the clean board with the line of #10 replaced.
fn with_item_10(line: &str) -> Outcome {
    let mut fake = Fake::holding(clean_items());
    let listing = listing_lines(&fake.board.items, 100);
    let original = &item_line(ITEM_10);
    assert_eq!(listing.matches(original).count(), 1, "{listing}");
    fake.listing = Some(printed(listing.replacen(original, line, 1)));
    let outcome = sync(&mut fake, true);
    assert_eq!(fake.calls.len(), 2, "nothing is written on an error");
    outcome
}

#[test]
fn an_item_the_check_cannot_judge_is_an_error() {
    assert_eq!(with_item_10(&item_line(ITEM_10)).result, Ok(0));

    assert_eq!(
        error(&with_item_10(&item_10_with(2, "org-a/other"))),
        "the item PVTI_item10 is the issue #10 of org-a/other: the board holds the issues of SocialGouv-OpenSource/equipage only"
    );
    assert_eq!(
        error(&with_item_10(&item_10_with(6, "org-a/other"))),
        "#10 has its parent #1 in org-a/other: parents are resolved inside SocialGouv-OpenSource/equipage only"
    );
    assert_eq!(
        error(&with_item_10(&item_10_with(5, "2"))),
        "#10 has 2 label(s), 1 were read: the check cannot tell whether it is an epic"
    );
    for line in [
        item_10_with(0, ""),
        item_10_with(3, "ten"),
        item_10_with(4, "MERGED"),
        item_10_with(5, "one"),
        item_10_with(7, "one"),
        item_10_with(7, ""),
        // An issue is found by its number: the projection gives it no title.
        item_10_with(9, "A title"),
        item_line(ITEM_10).replacen("item\t", "node\t", 1),
        item_line(ITEM_10).replacen("\tOPEN", "", 1),
    ] {
        assert_eq!(error(&with_item_10(&line)), unknown(&line), "{line:?}");
    }
    assert_eq!(
        error(&with_item_10(&format!("{}label\n", item_line(ITEM_10)))),
        unknown("label")
    );
    assert_eq!(
        error(&with_item_10(&item_10_with(8, "Lot \\x"))),
        format!(
            "gh printed a line with an unknown escape: `{}`",
            item_10_with(8, "Lot \\x")
                .trim_end_matches('\n')
                .replace('\t', "\\t")
        )
    );
}

#[test]
fn an_item_that_is_no_issue_is_an_error_that_names_what_finds_it() {
    // A draft has no issue behind it: only its title is projected.
    let draft = |title: &'static str| {
        item_line([
            "PVTI_item10",
            "DRAFT_ISSUE",
            "",
            "",
            "",
            "",
            "",
            "",
            LOT_A,
            title,
        ])
    };
    assert_eq!(
        error(&with_item_10(&draft("A sketch of a lot"))),
        "the item PVTI_item10 of the board is a DRAFT_ISSUE titled 'A sketch of a lot', not an issue: the board holds issues only"
    );
    // A title is the forge's text: its tab and its line break stay on the
    // one line of the error.
    assert_eq!(
        error(&with_item_10(&draft("A sketch\\tof\\na lot"))),
        "the item PVTI_item10 of the board is a DRAFT_ISSUE titled 'A sketch\\tof\\na lot', not an issue: the board holds issues only"
    );
    let pull_request = item_line([
        "PVTI_item10",
        "PULL_REQUEST",
        REPOSITORY,
        "7",
        "",
        "",
        "",
        "",
        "",
        "A change",
    ]);
    assert_eq!(
        error(&with_item_10(&pull_request)),
        "the item PVTI_item10 of the board is a PULL_REQUEST #7 of SocialGouv-OpenSource/equipage titled 'A change', not an issue: the board holds issues only"
    );
    // The forge hides what the caller may not see: nothing but the item.
    let redacted = item_line(["PVTI_item10", "REDACTED", "", "", "", "", "", "", "", ""]);
    assert_eq!(
        error(&with_item_10(&redacted)),
        "the item PVTI_item10 of the board is a REDACTED, not an issue: the board holds issues only"
    );
}

#[test]
fn a_number_with_a_sign_or_a_leading_zero_is_no_number() {
    // The number of the issue, its count of labels, the number of its
    // parent: each reads `10`, `1` and `1` on the line that passes.
    assert_eq!(with_item_10(&item_line(ITEM_10)).result, Ok(0));
    for (at, value) in [
        (3, "+10"),
        (3, "010"),
        (5, "+1"),
        (5, "01"),
        (7, "+1"),
        (7, "01"),
    ] {
        let line = item_10_with(at, value);
        assert_eq!(error(&with_item_10(&line)), unknown(&line), "{line:?}");
    }
    // The count of a page line.
    let (_, lines) = three_pages();
    assert_eq!(lines[8], "page\t5\tfalse");
    for line in ["page\t+5\tfalse", "page\t05\tfalse"] {
        let mut signed = lines.clone();
        signed[8] = line.to_string();
        assert_eq!(error(&listed(&signed)), unknown(line), "{line:?}");
    }
}

#[test]
fn a_board_without_an_item_is_an_error_not_a_pass() {
    let mut fake = Fake::holding(Vec::new());
    assert_eq!(listing_lines(&fake.board.items, 100), "page\t0\tfalse\n");
    let outcome = sync(&mut fake, false);
    assert_eq!(
        error(&outcome),
        "project 2 of SocialGouv-OpenSource lists no item: nothing would be judged"
    );
    assert_eq!(outcome.stdout, "");
}

#[test]
fn a_board_without_its_project_or_its_epic_field_is_an_error() {
    let read = |head: &str| {
        let mut fake = Fake::holding(clean_items());
        fake.head = Some(printed(head));
        let outcome = sync(&mut fake, false);
        assert_eq!(fake.calls.len(), 1, "the listing is not asked for");
        outcome
    };
    let whole = head_lines(&board_of(Vec::new()));
    assert_eq!(
        whole,
        "project\tPVT_project\nfield\tPVTSSF_field\noption\t0a1b2c3d\t🧱 Lot A\noption\t20481024\tLot B\noption\t4e5f6a7b\tSpare lot\n"
    );
    // What the projection prints when the field is missing, or is not a
    // single select: no identifier, no option.
    assert_eq!(
        error(&read("project\tPVT_project\nfield\t\n")),
        "project 2 of SocialGouv-OpenSource has no single-select field named `Epic`"
    );
    assert_eq!(
        error(&read("project\tPVT_project\n")),
        "project 2 of SocialGouv-OpenSource has no single-select field named `Epic`"
    );
    assert_eq!(
        error(&read("project\t\nfield\t\n")),
        "gh named no project 2 of SocialGouv-OpenSource: the board cannot be read"
    );
    assert_eq!(
        error(&read("")),
        "gh named no project 2 of SocialGouv-OpenSource: the board cannot be read"
    );
    for unknown in [
        whole.replacen("option\t20481024\tLot B\n", "option\t20481024\t\n", 1),
        whole.replacen("option\t20481024\tLot B\n", "option\t\tLot B\n", 1),
        format!("{whole}project\tPVT_other\n"),
        format!("{whole}field\tPVTSSF_other\n"),
        format!("{whole}view\tboard\n"),
    ] {
        let message = error(&read(&unknown));
        assert!(
            message.starts_with("gh printed a line the check does not know: `"),
            "{unknown:?}: {message}"
        );
    }
}

#[test]
fn an_escaped_name_is_read_back_as_the_forge_holds_it() {
    let name = "Lot C \\ D\tE\nF\rG";
    let mut fake = Fake::holding(vec![
        epic(1, name),
        ticket(10).under(1).with(name),
        ticket(11).under(1),
    ]);
    fake.board.options.push(option("9a8b7c6d", name));
    assert!(
        head_lines(&fake.board).ends_with("option\t9a8b7c6d\tLot C \\\\ D\\tE\\nF\\rG\n"),
        "the projection escapes the backslash, the tab and the line breaks"
    );
    let outcome = sync(&mut fake, true);
    assert_eq!(outcome.result, Ok(1));
    assert_eq!(
        outcome.stdout,
        "UNSET     #11: no `Epic` value, the epic #1 says 'Lot C \\ D\\tE\\nF\\rG'\nfixed #11 -> 'Lot C \\ D\\tE\\nF\\rG'\n"
    );
    assert_eq!(
        variable(fake.written()[0], "option"),
        Some(("-f", "9a8b7c6d"))
    );
}

// ------------------------------------- the lines of an answer, as printed

/// The first read answered with `head`: the listing is not asked for when
/// the head cannot be read.
fn with_head(head: &str) -> (Outcome, usize) {
    let mut fake = Fake::holding(clean_items());
    fake.head = Some(printed(head));
    let outcome = sync(&mut fake, true);
    (outcome, fake.calls.len())
}

/// The second read answered with `listing`, on a board of `items`.
fn with_listing(items: Vec<Item>, listing: &str) -> Outcome {
    let mut fake = Fake::holding(items);
    fake.listing = Some(printed(listing));
    let outcome = sync(&mut fake, true);
    assert_eq!(fake.calls.len(), 2, "nothing is written on an error");
    outcome
}

#[test]
fn an_answer_that_stops_inside_a_line_is_cut_and_nothing_is_read_from_it() {
    let head = head_lines(&board_of(Vec::new()));
    assert!(head.ends_with("option\t4e5f6a7b\tSpare lot\n"), "{head}");
    assert_eq!(with_head(&head).0.result, Ok(0), "the whole head passes");
    // The answer stops inside the name of the last option, then at its
    // end: an option named `Spare` is no option of the field.
    for (cut, last) in [
        (" lot\n", "option\\t4e5f6a7b\\tSpare"),
        ("\n", "option\\t4e5f6a7b\\tSpare lot"),
    ] {
        let (outcome, calls) = with_head(head.strip_suffix(cut).expect("the end of the head"));
        assert_eq!(
            error(&outcome),
            format!(
                "gh printed a last line that does not end with a line feed: `{last}`; nothing is read from a cut answer"
            )
        );
        assert_eq!(calls, 1, "the listing is not asked for");
    }
    let (outcome, _) = with_head("project\tPVT_project");
    assert_eq!(
        error(&outcome),
        "gh printed a last line that does not end with a line feed: `project\\tPVT_project`; nothing is read from a cut answer"
    );

    // #20 carries a value no epic backs. Cut inside the name of its label,
    // the listing would make it an epic that owns that value.
    let items = || {
        vec![
            epic(1, LOT_A),
            ticket(20).labelled("epic-candidate").with(LOT_B),
        ]
    };
    let listing = listing_lines(&items(), 100);
    assert!(listing.ends_with("label\tepic-candidate\n"), "{listing}");
    let whole = with_listing(items(), &listing);
    assert_eq!(whole.result, Ok(1), "{whole:?}");
    assert_eq!(
        whole.stdout,
        "ORPHAN    #20: the field says 'Lot B' and no epic above backs it: it has no parent\n"
    );
    for (cut, last) in [
        ("-candidate\n", "label\\tepic"),
        ("\n", "label\\tepic-candidate"),
    ] {
        let outcome = with_listing(
            items(),
            listing.strip_suffix(cut).expect("the end of the listing"),
        );
        assert_eq!(
            error(&outcome),
            format!(
                "gh printed a last line that does not end with a line feed: `{last}`; nothing is read from a cut answer"
            )
        );
        assert_eq!(outcome.stdout, "");
    }
}

#[test]
fn a_carriage_return_is_no_part_of_a_line_end() {
    // The projections end a line with a line feed alone.
    let head = head_lines(&board_of(Vec::new()));
    let (outcome, calls) = with_head(&head.replace('\n', "\r\n"));
    assert_eq!(
        error(&outcome),
        "gh printed a line the check does not know: `project\\tPVT_project\\r`"
    );
    assert_eq!(calls, 1, "the listing is not asked for");
    // One carriage return, at the end of the last option.
    let (outcome, _) = with_head(&head.replacen("Spare lot\n", "Spare lot\r\n", 1));
    assert_eq!(
        error(&outcome),
        "gh printed a line the check does not know: `option\\t4e5f6a7b\\tSpare lot\\r`"
    );

    let listing = listing_lines(&clean_items(), 100);
    assert_eq!(
        with_listing(clean_items(), &listing).result,
        Ok(0),
        "the whole listing passes"
    );
    let outcome = with_listing(clean_items(), &listing.replace('\n', "\r\n"));
    assert_eq!(
        error(&outcome),
        "gh printed a line the check does not know: `page\\t8\\tfalse\\r`"
    );
    // One carriage return, after the label that makes #1 an epic: read as
    // a part of the name, it would make #1 a ticket.
    assert_eq!(listing.matches("label\tepic\n").count(), 3, "{listing}");
    let outcome = with_listing(
        clean_items(),
        &listing.replacen("label\tepic\n", "label\tepic\r\n", 1),
    );
    assert_eq!(
        error(&outcome),
        "gh printed a line the check does not know: `label\\tepic\\r`"
    );
}

#[test]
fn a_label_without_a_name_is_an_error() {
    // #10 says it has one label, and the one label line it has names none.
    let listing = listing_lines(&clean_items(), 100);
    let labelled = format!("{}label\tgate\n", item_line(ITEM_10));
    assert_eq!(listing.matches(&labelled).count(), 1, "{listing}");
    let nameless = format!("{}label\t\n", item_line(ITEM_10));
    let outcome = with_listing(clean_items(), &listing.replacen(&labelled, &nameless, 1));
    assert_eq!(error(&outcome), unknown("label\t"));
}

#[test]
fn the_head_is_read_in_the_order_the_projection_prints_it() {
    let project = "project\tPVT_project\n";
    let field = "field\tPVTSSF_field\n";
    let options =
        "option\t0a1b2c3d\t🧱 Lot A\noption\t20481024\tLot B\noption\t4e5f6a7b\tSpare lot\n";
    assert_eq!(
        format!("{project}{field}{options}"),
        head_lines(&board_of(Vec::new()))
    );
    assert_eq!(
        with_head(&format!("{project}{field}{options}")).0.result,
        Ok(0)
    );
    for (head, line) in [
        // The options come first, then between the project and the field.
        (
            format!("{options}{project}{field}"),
            "option\t0a1b2c3d\t🧱 Lot A",
        ),
        (
            format!("{project}{options}{field}"),
            "option\t0a1b2c3d\t🧱 Lot A",
        ),
        // The field comes before the project.
        (format!("{field}{project}{options}"), "field\tPVTSSF_field"),
    ] {
        let (outcome, calls) = with_head(&head);
        assert_eq!(error(&outcome), unknown(line), "{head:?}");
        assert_eq!(calls, 1, "the listing is not asked for");
    }
}

const PRIMARY_LIMIT: &str = "gh: API rate limit exceeded for user ID 1.\n";
const SECONDARY_LIMIT: &str = "gh: You have exceeded a secondary rate limit. Please wait a few minutes before you try again. (HTTP 403)\n";
/// The words alone make the answer a rate limit, whatever their capitals.
const CAPITAL_LIMIT: &str = "gh: Rate Limit reached (HTTP 429)\n";
const NOT_FOUND: &str = "gh: Could not resolve to a ProjectV2 with the number 2.\n";

#[test]
fn a_rate_limit_answer_is_named_as_such_and_never_asked_again() {
    let mut fake = Fake::holding(clean_items());
    fake.listing = Some(failed(PRIMARY_LIMIT));
    let outcome = sync(&mut fake, false);
    assert_eq!(
        error(&outcome),
        "the API answered with a rate limit when asked to list the items of the board (exit 1): gh: API rate limit exceeded for user ID 1.; nothing is retried: run again once the limit is reset"
    );
    assert_eq!(fake.calls.len(), 2, "one call for each read, no second try");
    assert_eq!(outcome.stdout, "");

    let mut fake = Fake::holding(clean_items());
    fake.head = Some(failed(SECONDARY_LIMIT));
    let outcome = sync(&mut fake, false);
    assert!(
        error(&outcome).starts_with(
            "the API answered with a rate limit when asked to read the project and its field `Epic` (exit 1): gh: You have exceeded a secondary rate limit."
        ),
        "{outcome:?}"
    );
    assert_eq!(fake.calls.len(), 1);

    let mut fake = Fake::holding(clean_items());
    fake.head = Some(failed(CAPITAL_LIMIT));
    let outcome = sync(&mut fake, false);
    assert!(
        error(&outcome).starts_with("the API answered with a rate limit when asked to read"),
        "{outcome:?}"
    );
}

#[test]
fn another_failure_of_gh_is_an_error_that_says_what_gh_said() {
    let mut fake = Fake::holding(clean_items());
    fake.head = Some(failed(NOT_FOUND));
    let outcome = sync(&mut fake, false);
    assert_eq!(
        error(&outcome),
        "gh failed to read the project and its field `Epic` (exit 1): gh: Could not resolve to a ProjectV2 with the number 2."
    );
    assert_eq!(fake.calls.len(), 1);

    let mut fake = Fake::holding(clean_items());
    fake.listing = Some(Answer {
        code: None,
        stdout: listing_lines(&fake.board.items, 100),
        stderr: String::new(),
    });
    assert_eq!(
        error(&sync(&mut fake, false)),
        "gh failed to list the items of the board (ended by a signal): gh printed nothing on standard error"
    );
    assert_eq!(fake.calls.len(), 2, "one call for each read, no second try");

    let mut fake = Fake::holding(clean_items());
    fake.head = Some(failed("gh: first line\ngh: second line\n"));
    assert_eq!(
        error(&sync(&mut fake, false)),
        "gh failed to read the project and its field `Epic` (exit 1): gh: first line\\ngh: second line"
    );

    let mut fake = Fake::holding(clean_items());
    fake.cannot_start = Some("cannot start gh: not found".to_string());
    assert_eq!(error(&sync(&mut fake, false)), "cannot start gh: not found");
    assert_eq!(fake.calls.len(), 1);
}

/// Three items to fix below one epic: #10, #11 and #12.
fn three_to_fix() -> Fake {
    Fake::holding(vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1),
        ticket(11).under(1).with(LOT_B),
        ticket(12).under(1),
    ])
}

/// What a `gh` that fails may say without the words "rate limit": a bare
/// status, another wording of a limit, refused credentials, no network, the
/// refusal of one item, nothing. The check reads none of these words.
const SAID_BY_A_FAILED_GH: [&str; 6] = [
    "gh: HTTP 429\n",
    "gh: You have triggered an abuse detection mechanism. Please wait a few minutes before you try again. (HTTP 403)\n",
    "gh: HTTP 401: Bad credentials\n",
    "error connecting to the forge: no such host\n",
    "gh: Could not resolve to a node with the global id of 'PVTI_item10'\n",
    "",
];

#[test]
fn a_gh_that_fails_during_apply_stops_the_writes_whatever_it_says() {
    // Without a failure, the three writes are sent.
    let mut fake = three_to_fix();
    assert_eq!(sync(&mut fake, true).result, Ok(1));
    assert_eq!(fake.written().len(), 3);

    for said in SAID_BY_A_FAILED_GH {
        let mut fake = three_to_fix();
        fake.every_write = Some(Ok(failed(said)));
        let outcome = sync(&mut fake, true);
        assert_eq!(fake.written().len(), 1, "{said:?}: {outcome:?}");
        let printed = match said.trim() {
            "" => "gh printed nothing on standard error",
            text => text,
        };
        assert_eq!(
            error(&outcome),
            format!(
                "gh failed to write the `Epic` of #10 (exit 1): {printed}; no other write is sent: 0 of 3 fix(es) written before it"
            )
        );
        assert!(!outcome.stdout.contains("fixed"), "{}", outcome.stdout);
    }

    // The words "rate limit" change the sentence and nothing else.
    let mut fake = three_to_fix();
    fake.every_write = Some(Ok(failed(PRIMARY_LIMIT)));
    let outcome = sync(&mut fake, true);
    assert_eq!(fake.written().len(), 1, "{outcome:?}");
    assert_eq!(
        error(&outcome),
        "the API answered with a rate limit when asked to write the `Epic` of #10 (exit 1): gh: API rate limit exceeded for user ID 1.; nothing is retried: run again once the limit is reset; no other write is sent: 0 of 3 fix(es) written before it"
    );

    // A `gh` ended by a signal, then one that cannot start.
    let mut fake = three_to_fix();
    fake.every_write = Some(Ok(Answer {
        code: None,
        stdout: "PVTI_item10\n".to_string(),
        stderr: String::new(),
    }));
    let outcome = sync(&mut fake, true);
    assert_eq!(fake.written().len(), 1, "{outcome:?}");
    assert_eq!(
        error(&outcome),
        "gh failed to write the `Epic` of #10 (ended by a signal): gh printed nothing on standard error; no other write is sent: 0 of 3 fix(es) written before it"
    );
    let mut fake = three_to_fix();
    fake.every_write = Some(Err("cannot start gh: not found".to_string()));
    let outcome = sync(&mut fake, true);
    assert_eq!(fake.written().len(), 1, "{outcome:?}");
    assert_eq!(
        error(&outcome),
        "cannot start gh: not found; no other write is sent: 0 of 3 fix(es) written before it"
    );

    // The failure of the second write: the first one stays written and is
    // counted, the third is not sent.
    let mut fake = three_to_fix();
    fake.writes
        .insert("PVTI_item11".to_string(), failed("gh: HTTP 502\n"));
    let outcome = sync(&mut fake, true);
    assert_eq!(fake.written().len(), 2, "{outcome:?}");
    assert_eq!(
        error(&outcome),
        "gh failed to write the `Epic` of #11 (exit 1): gh: HTTP 502; no other write is sent: 1 of 3 fix(es) written before it: the `Epic` of #10"
    );
    assert!(
        outcome.stdout.ends_with("fixed #10 -> '🧱 Lot A'\n"),
        "{}",
        outcome.stdout
    );
}

#[test]
fn a_write_that_does_not_answer_with_its_item_stops_the_writes() {
    // What a `gh` that succeeded may print instead of the item: the null
    // of an answer without it, nothing, another item, an item whose
    // identifier starts with the one written, a text that holds it.
    for (answer, printed_back) in [
        ("null\n", "null"),
        ("", ""),
        ("PVTI_item12\n", "PVTI_item12"),
        ("PVTI_item110\n", "PVTI_item110"),
        ("ok PVTI_item11\n", "ok PVTI_item11"),
    ] {
        let mut fake = three_to_fix();
        fake.writes
            .insert("PVTI_item11".to_string(), printed(answer));
        let outcome = sync(&mut fake, true);
        assert_eq!(
            error(&outcome),
            format!(
                "gh did not answer with the item written when asked to write the `Epic` of #11: `{printed_back}`; no other write is sent: 1 of 3 fix(es) written before it: the `Epic` of #10"
            )
        );
        assert_eq!(
            fake.written().len(),
            2,
            "{answer:?}: #10, then #11 once; #12 is not sent"
        );
        assert!(
            outcome.stdout.ends_with(
                "#12: no `Epic` value, the epic #1 says '🧱 Lot A'\nfixed #10 -> '🧱 Lot A'\n"
            ),
            "{}",
            outcome.stdout
        );
    }
}

/// A standard output that is closed: every write fails.
struct Closed;

impl std::io::Write for Closed {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("closed"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_report_that_cannot_be_printed_is_an_error_and_nothing_is_written() {
    for items in [clean_items(), one_of_each_kind()] {
        let mut fake = Fake::holding(items);
        let mut err = Vec::new();
        assert_eq!(
            board::sync(true, &mut fake, &mut Closed, &mut err),
            Err("cannot write the report: closed".to_string())
        );
        assert_eq!(fake.calls.len(), 2, "the two reads and no write");
    }
}

/// An output whose reader leaves: it takes every line until one starts with
/// `from`, and fails from that line on.
struct ClosedFrom {
    from: &'static str,
    taken: String,
    closed: bool,
}

impl ClosedFrom {
    fn line(from: &'static str) -> Self {
        Self {
            from,
            taken: String::new(),
            closed: false,
        }
    }
}

impl std::io::Write for ClosedFrom {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let text = std::str::from_utf8(bytes).expect("UTF-8");
        let start = self.taken.rfind('\n').map_or(0, |at| at + 1);
        let pending = format!("{}{text}", &self.taken[start..]);
        if pending.split('\n').any(|line| line.starts_with(self.from)) {
            self.closed = true;
        }
        if self.closed {
            return Err(std::io::Error::other("closed"));
        }
        self.taken.push_str(text);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn an_error_after_a_write_names_the_writes_confirmed_and_sends_no_other() {
    // The reader of standard output leaves once the findings are printed:
    // the write of #10 is confirmed, and its line cannot be printed.
    let mut fake = three_to_fix();
    let mut out = ClosedFrom::line("fixed");
    let mut err = Vec::new();
    let result = board::sync(true, &mut fake, &mut out, &mut err);
    assert_eq!(
        fake.written().len(),
        1,
        "no write follows a report that cannot be printed: {result:?}"
    );
    assert_eq!(
        variable(fake.written()[0], "item"),
        Some(("-f", "PVTI_item10"))
    );
    assert_eq!(
        result,
        Err("cannot write the report: closed; no other write is sent: 1 of 3 fix(es) written before it: the `Epic` of #10".to_string())
    );
    assert_eq!(out.taken.lines().count(), 3, "the findings: {}", out.taken);
    assert!(!out.taken.contains("fixed"), "{}", out.taken);

    // The last line of the run cannot be printed: the three writes it
    // would have counted are named.
    let mut fake = three_to_fix();
    let mut out = Vec::new();
    let mut err = ClosedFrom::line("board-sync: 3 fix(es) written");
    let result = board::sync(true, &mut fake, &mut out, &mut err);
    assert_eq!(
        result,
        Err("cannot write the report: closed; no other write is sent: 3 of 3 fix(es) written before it: the `Epic` of #10, #11, #12".to_string())
    );
    assert_eq!(fake.written().len(), 3);
    assert!(
        err.taken.starts_with("board-sync: 3 finding(s): "),
        "{}",
        err.taken
    );
}

// ------------------------------------------- what the sources may send

fn source_files() -> Vec<(String, String)> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for entry in fs::read_dir(&directory).expect("the sources of the crate") {
        let path = entry.expect("an entry").path();
        let name = path
            .file_name()
            .expect("a file name")
            .to_string_lossy()
            .into_owned();
        assert!(path.is_file(), "{name}: the sources are one flat directory");
        files.push((name, fs::read_to_string(&path).expect("UTF-8 source")));
    }
    assert!(files.iter().any(|(name, _)| name == "board.rs"));
    files
}

/// Every name of the project API a text holds: the words that hold
/// `ProjectV2` and start with a small letter, as a field or a mutation of
/// the API does.
fn project_api_names(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| word.contains("ProjectV2") || word.contains("projectV2"))
        .filter(|word| word.starts_with(|c: char| c.is_ascii_lowercase()))
        .collect()
}

#[test]
fn the_only_write_the_sources_hold_sets_the_value_of_an_item() {
    let allowed = [
        "projectV2",
        "projectV2Item",
        "updateProjectV2ItemFieldValue",
    ];
    // The word that opens a write of the API, with or without variables
    // or a name of its own.
    let opens_a_write = "mutation";
    let mut writes = 0;
    for (name, text) in source_files() {
        for word in project_api_names(&text) {
            assert!(
                allowed.contains(&word),
                "{name} names `{word}` of the project API: the only write is the value of an item"
            );
        }
        writes += text.matches(opens_a_write).count();
    }
    assert_eq!(
        writes, 1,
        "the sources say `{opens_a_write}` once, in the one write, and nowhere else"
    );
    // The reader sees the write that redefines a field, the one that
    // clears a value on every item when an option is sent without its id.
    let redefinition = ["update", "ProjectV2", "Field"].concat();
    assert_eq!(
        project_api_names(&format!(
            "{opens_a_write}{{{redefinition}(input:$input){{id}}}}"
        )),
        [redefinition.as_str()]
    );
    assert!(!allowed.contains(&redefinition.as_str()));
}

#[test]
fn gh_is_started_at_one_place_of_the_sources() {
    // A `Gh` runs a `Request` and nothing else, so what reaches the forge
    // is one of the three calls, as long as no other code starts `gh`.
    //
    // The scan reads the text of the files of `src/`, comments apart. A
    // program is started through the module `process` of the standard
    // library and its type `Command`, under those names or under another:
    // the lines that name either are all listed here, so another name
    // needs a line this test does not know. Nothing but `src/` is read, so
    // no source brings in the code of a file kept elsewhere. `deps.rs`
    // starts the `cargo` that prints the dependency listings. `sandbox.rs`
    // starts the `perl` that starts bubblewrap; `sandbox_probe.rs` runs
    // inside the sandbox, where it starts the shell of its access check,
    // `perl` for the calls the standard library cannot make, and the
    // command its caller names, with no network.
    let word = |line: &str, word: &str| {
        line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .any(|found| found == word)
    };
    let (mut started, mut process, mut command) = (Vec::new(), Vec::new(), Vec::new());
    let mut literal = 0;
    for (name, text) in source_files() {
        for after in text.split("Command::new(").skip(1) {
            let program = after.split(')').next().expect("a first part");
            started.push(format!("{name}: {program}"));
        }
        literal += text.matches("\"gh\"").count();
        for brought_in in ["include!(", "#[path"] {
            assert!(
                !text.contains(brought_in),
                "{name} holds `{brought_in}`: code kept outside `src/` is not scanned"
            );
        }
        for line in text.lines().map(str::trim) {
            if line.starts_with("//") {
                continue;
            }
            if word(line, "process") {
                process.push(format!("{name}: {line}"));
            }
            // `cli.rs` has a type of that name of its own: to reach the
            // one that starts a program it has to name `process`.
            if word(line, "Command") && name != "cli.rs" {
                command.push(format!("{name}: {line}"));
            }
        }
    }
    started.sort();
    process.sort();
    command.sort();
    assert_eq!(
        started,
        [
            "board.rs: \"gh\"",
            "deps.rs: \"cargo\"",
            "git.rs: \"git\"",
            "sandbox.rs: &plan.perl",
            "sandbox_probe.rs: SHELL",
            "sandbox_probe.rs: perl",
            "sandbox_probe.rs: program",
        ]
    );
    assert_eq!(literal, 1, "the sources name the program once");
    assert_eq!(
        process,
        [
            "board.rs: use std::process::{Command, Stdio};",
            "deps.rs: use std::process::{Command, Stdio};",
            "git.rs: use std::process::{Command, Stdio};",
            "main.rs: use std::process::ExitCode;",
            "sandbox.rs: Ok(format!(\"{}-{nanos}\", std::process::id()))",
            "sandbox.rs: use std::os::unix::process::ExitStatusExt;",
            "sandbox.rs: use std::process::{Command, Stdio};",
            "sandbox_probe.rs: use std::os::unix::process::CommandExt;",
            "sandbox_probe.rs: use std::process::{Command, Stdio};",
        ]
    );
    assert_eq!(
        command,
        [
            "board.rs: let output = Command::new(\"gh\")",
            "board.rs: use std::process::{Command, Stdio};",
            "deps.rs: let output = Command::new(\"cargo\")",
            "deps.rs: use std::process::{Command, Stdio};",
            "git.rs: fn git(dir: &Path) -> Command {",
            "git.rs: let mut command = Command::new(\"git\");",
            "git.rs: use std::process::{Command, Stdio};",
            "sandbox.rs: let mut child = Command::new(&plan.perl)",
            "sandbox.rs: use std::process::{Command, Stdio};",
            "sandbox_probe.rs: let error = Command::new(program)",
            "sandbox_probe.rs: let output = Command::new(perl)",
            "sandbox_probe.rs: let status = Command::new(SHELL)",
            "sandbox_probe.rs: use std::process::{Command, Stdio};",
        ]
    );
}

// -------------------------------------------------- the binary, the task

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A fresh directory of this test, never removed.
fn scratch(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after the epoch")
        .as_nanos();
    let unique = format!(
        "board-{name}-{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    );
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(unique);
    fs::create_dir_all(base.parent().expect("a parent")).expect("target tmp dir");
    fs::create_dir(&base).expect("a scratch directory that does not exist yet");
    for part in ["bin", "home", "work"] {
        fs::create_dir(base.join(part)).expect("a directory of the scratch");
    }
    base.canonicalize().expect("scratch path")
}

/// Held while a stand-in is written and while a child is started, by every
/// test of this file. The kernel refuses to start a program that any process
/// holds open for writing ("Text file busy"), and a child forked by another
/// test while a stand-in is being written keeps a copy of that descriptor
/// until its own exec.
static PROGRAMS: Mutex<()> = Mutex::new(());

fn programs() -> MutexGuard<'static, ()> {
    // The lock guards no data: a test that failed while holding it leaves
    // nothing for the next one to repair.
    PROGRAMS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Starts `command` with its two outputs captured. `spawn` reports a
/// program that could not be started, so it returns after the exec of the
/// child: no child of this process is left between its fork and its exec
/// once the lock is released.
fn start(command: &mut Command, stdin: Stdio) -> Child {
    let _held = programs();
    command
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts")
}

/// Runs `command` to its end, nothing on its standard input.
fn run(command: &mut Command) -> Output {
    start(command, Stdio::null())
        .wait_with_output()
        .expect("the program ends")
}

/// Writes a stand-in program made of shell built-ins only. It appends its
/// arguments, one call a line, to `<program>.calls`.
fn stand_in(base: &Path, program: &str, body: &str) -> PathBuf {
    let path = base.join("bin").join(program);
    let script = format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$0.calls\"\n{body}");
    let _held = programs();
    fs::write(&path, script).expect("stand-in written");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("stand-in executable");
    path
}

/// The calls a stand-in recorded, one a line.
fn recorded(program: &Path) -> Vec<String> {
    let calls = PathBuf::from(format!("{}.calls", program.display()));
    if !calls.exists() {
        return Vec::new();
    }
    fs::read_to_string(calls)
        .expect("recorded calls")
        .lines()
        .map(|line| line.to_string())
        .collect()
}

/// A shell command that prints `text`, line by line, with built-ins only.
fn print_lines(text: &str) -> String {
    assert!(!text.contains('\''), "no quote in a fixture line");
    text.lines()
        .map(|line| format!("  printf '%s\\n' '{line}'\n"))
        .collect()
}

/// Runs the built binary with nothing on its `PATH` but the stand-ins.
fn xtask(base: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let output = run(Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(base.join("work"))
        .env_clear()
        .env("PATH", base.join("bin"))
        .env("HOME", base.join("home")));
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("UTF-8"),
        String::from_utf8(output.stderr).expect("UTF-8"),
    )
}

/// A stand-in `gh` that prints the two projections of `items`.
fn gh_printing(base: &Path, items: &[Item]) -> PathBuf {
    let body = format!(
        "case \"$*\" in\n*mutation*)\n  exit 1 ;;\n*--paginate*)\n{}  ;;\n*)\n{}  ;;\nesac\n",
        print_lines(&listing_lines(items, 100)),
        print_lines(&head_lines(&board_of(Vec::new())))
    );
    stand_in(base, "gh", &body)
}

#[test]
fn the_binary_reads_the_board_through_the_gh_on_its_path() {
    let base = scratch("clean");
    let gh = gh_printing(&base, &clean_items());
    let (code, stdout, stderr) = xtask(&base, &["board-sync"]);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        stdout,
        "board is consistent: 8 item(s) read on project 2 of SocialGouv-OpenSource, 3 epic(s), 1 closed item(s) keeping a value without an epic above\n"
    );
    let calls = recorded(&gh);
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(calls[0].starts_with("api graphql --hostname github.com -f query=query("));
    assert!(calls[1].contains(" --paginate --jq "), "{}", calls[1]);

    let base = scratch("findings");
    let gh = gh_printing(&base, &one_of_each_kind());
    let (code, stdout, stderr) = xtask(&base, &["board-sync"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert_eq!(stdout.lines().count(), 5, "{stdout}");
    assert_eq!(recorded(&gh).len(), 2);
}

#[test]
fn the_binary_exits_2_on_a_rate_limit_after_one_call() {
    let base = scratch("limit");
    let gh = stand_in(
        &base,
        "gh",
        "printf '%s\\n' 'gh: API rate limit exceeded for user ID 1.' >&2\nexit 1\n",
    );
    let (code, stdout, stderr) = xtask(&base, &["board-sync", "--apply"]);
    assert_eq!(code, Some(2), "{stderr}");
    assert_eq!(stdout, "");
    assert_eq!(
        stderr,
        "xtask: error: the API answered with a rate limit when asked to read the project and its field `Epic` (exit 1): gh: API rate limit exceeded for user ID 1.; nothing is retried: run again once the limit is reset\n"
    );
    assert_eq!(recorded(&gh).len(), 1);
}

#[test]
fn the_binary_stops_at_the_first_write_gh_fails() {
    let base = scratch("stop");
    let items = vec![
        epic(1, LOT_A),
        ticket(10).under(1),
        ticket(11).under(1),
        ticket(12).under(1),
    ];
    let body = format!(
        "case \"$*\" in\n*mutation*)\n  printf '%s\\n' 'gh: HTTP 429' >&2\n  exit 1 ;;\n*--paginate*)\n{}  ;;\n*)\n{}  ;;\nesac\n",
        print_lines(&listing_lines(&items, 100)),
        print_lines(&head_lines(&board_of(Vec::new())))
    );
    let gh = stand_in(&base, "gh", &body);
    let (code, stdout, stderr) = xtask(&base, &["board-sync", "--apply"]);
    assert_eq!(code, Some(2), "{stderr}");
    assert_eq!(
        stdout.lines().count(),
        3,
        "three findings, no fix: {stdout}"
    );
    assert!(
        stderr.ends_with(
            "xtask: error: gh failed to write the `Epic` of #10 (exit 1): gh: HTTP 429; no other write is sent: 0 of 3 fix(es) written before it\n"
        ),
        "{stderr}"
    );
    let calls = recorded(&gh);
    assert_eq!(calls.len(), 3, "two reads and one write: {calls:?}");
}

#[test]
fn the_binary_exits_2_when_gh_cannot_start_or_an_argument_is_unknown() {
    let base = scratch("absent");
    let (code, stdout, stderr) = xtask(&base, &["board-sync"]);
    assert_eq!(code, Some(2), "{stderr}");
    assert_eq!(stdout, "");
    assert!(
        stderr.starts_with("xtask: error: cannot start gh: "),
        "{stderr}"
    );

    let gh = gh_printing(&base, &clean_items());
    let (code, _, stderr) = xtask(&base, &["board-sync", "--aply"]);
    assert_eq!(code, Some(2), "{stderr}");
    assert!(
        stderr.starts_with("xtask: error: board-sync accepts only `--apply`, got `--aply`\n"),
        "{stderr}"
    );
    assert!(recorded(&gh).is_empty(), "no call on a usage error");
}

#[test]
fn the_binary_exits_2_when_gh_prints_bytes_that_are_not_utf8() {
    let base = scratch("bytes");
    let gh = stand_in(&base, "gh", "printf 'project\\t\\377\\n'\n");
    let (code, stdout, stderr) = xtask(&base, &["board-sync"]);
    assert_eq!(code, Some(2), "{stderr}");
    assert_eq!(stdout, "");
    assert_eq!(
        stderr,
        "xtask: error: gh printed bytes that are not UTF-8\n"
    );
    assert_eq!(recorded(&gh).len(), 1);
}

#[test]
fn the_gh_the_binary_starts_reads_nothing_from_standard_input() {
    let base = scratch("stdin");
    let body = format!(
        "if read -r line; then\n  printf '%s\\n' \"gh read: $line\" >&2\n  exit 9\nfi\ncase \"$*\" in\n*--paginate*)\n{}  ;;\n*)\n{}  ;;\nesac\n",
        print_lines(&listing_lines(&clean_items(), 100)),
        print_lines(&head_lines(&board_of(Vec::new())))
    );
    let gh = stand_in(&base, "gh", &body);
    let mut child = start(
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("board-sync")
            .current_dir(base.join("work"))
            .env_clear()
            .env("PATH", base.join("bin"))
            .env("HOME", base.join("home")),
        Stdio::piped(),
    );
    // A command that ends before the line is written read nothing either:
    // the write may then fail, and the exit code below is the verdict.
    let _ = child
        .stdin
        .take()
        .expect("a piped standard input")
        .write_all(b"a line for nobody\n");
    let output = child.wait_with_output().expect("xtask ends");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(recorded(&gh).len(), 2);
}

#[test]
fn the_binary_writes_only_with_apply() {
    let base = scratch("apply");
    let items = vec![
        epic(1, LOT_A),
        epic(2, LOT_B),
        ticket(10).under(1).with(LOT_B),
    ];
    let body = format!(
        "case \"$*\" in\n*mutation*item=PVTI_item10*)\n  printf '%s\\n' 'PVTI_item10' ;;\n*mutation*)\n  exit 1 ;;\n*--paginate*)\n{}  ;;\n*)\n{}  ;;\nesac\n",
        print_lines(&listing_lines(&items, 100)),
        print_lines(&head_lines(&board_of(Vec::new())))
    );
    let gh = stand_in(&base, "gh", &body);
    let (code, stdout, stderr) = xtask(&base, &["board-sync"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert_eq!(
        stdout,
        "DIVERGENT #10: the field says 'Lot B', the epic #1 says '🧱 Lot A'\n"
    );
    assert_eq!(recorded(&gh).len(), 2, "two reads and no write");

    let (code, stdout, stderr) = xtask(&base, &["board-sync", "--apply"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stdout.ends_with("fixed #10 -> '🧱 Lot A'\n"), "{stdout}");
    let calls = recorded(&gh);
    assert_eq!(calls.len(), 5, "two reads, then two reads and one write");
    assert!(
        calls[4].contains("query=mutation(") && calls[4].contains(" -f option=0a1b2c3d "),
        "{}",
        calls[4]
    );
}

// ------------------------------------ the projections, through a real jq

/// What the forge answers to the first read: the field `Epic` with two
/// options, the name of the second holding a backslash and a tab.
const HEAD_ANSWER: &str = r#"{"data":{"organization":{"projectV2":{"id":"PVT_project","field":{"id":"PVTSSF_field","options":[{"id":"0a1b2c3d","name":"🧱 Lot A"},{"id":"9a8b7c6d","name":"Lot C \\ D\tE"}]}}}}}"#;
/// The first read on a board that has no field `Epic`, then on one whose
/// field `Epic` is no single select: the fragment selects nothing.
const HEAD_WITHOUT_FIELD: &str =
    r#"{"data":{"organization":{"projectV2":{"id":"PVT_project","field":null}}}}"#;
const HEAD_WITH_A_TEXT_FIELD: &str =
    r#"{"data":{"organization":{"projectV2":{"id":"PVT_project","field":{}}}}}"#;
/// What the forge answers to the second read, in two pages: two epics, a
/// ticket with two labels below the first, a ticket without a value below
/// the second, a closed ticket that kept its value without a parent.
const FIRST_PAGE: &str = r#"{"data":{"organization":{"projectV2":{"items":{"totalCount":5,"pageInfo":{"hasNextPage":true,"endCursor":"Mw"},"nodes":[
{"id":"PVTI_item1","type":"ISSUE","content":{"number":1,"state":"OPEN","repository":{"nameWithOwner":"SocialGouv-OpenSource/equipage"},"labels":{"totalCount":1,"nodes":[{"name":"epic"}]},"parent":null},"fieldValueByName":{"name":"🧱 Lot A"}},
{"id":"PVTI_item2","type":"ISSUE","content":{"number":2,"state":"OPEN","repository":{"nameWithOwner":"SocialGouv-OpenSource/equipage"},"labels":{"totalCount":1,"nodes":[{"name":"epic"}]},"parent":null},"fieldValueByName":{"name":"Lot C \\ D\tE"}},
{"id":"PVTI_item10","type":"ISSUE","content":{"number":10,"state":"OPEN","repository":{"nameWithOwner":"SocialGouv-OpenSource/equipage"},"labels":{"totalCount":2,"nodes":[{"name":"gate"},{"name":"design"}]},"parent":{"number":1,"repository":{"nameWithOwner":"SocialGouv-OpenSource/equipage"}}},"fieldValueByName":{"name":"🧱 Lot A"}}
]}}}}}"#;
const LAST_PAGE: &str = r#"{"data":{"organization":{"projectV2":{"items":{"totalCount":5,"pageInfo":{"hasNextPage":false,"endCursor":"NQ"},"nodes":[
{"id":"PVTI_item11","type":"ISSUE","content":{"number":11,"state":"OPEN","repository":{"nameWithOwner":"SocialGouv-OpenSource/equipage"},"labels":{"totalCount":0,"nodes":[]},"parent":{"number":2,"repository":{"nameWithOwner":"SocialGouv-OpenSource/equipage"}}},"fieldValueByName":null},
{"id":"PVTI_item12","type":"ISSUE","content":{"number":12,"state":"CLOSED","repository":{"nameWithOwner":"SocialGouv-OpenSource/equipage"},"labels":{"totalCount":0,"nodes":[]},"parent":null},"fieldValueByName":{"name":"🧱 Lot A"}}
]}}}}}"#;
/// What is no issue: a draft, of which only the title is selected, here
/// with a tab in it; a pull request, with its title, its number and its
/// repository; an item the forge hides from the caller.
const NO_ISSUE_PAGE: &str = r#"{"data":{"organization":{"projectV2":{"items":{"totalCount":3,"pageInfo":{"hasNextPage":false,"endCursor":"Mw"},"nodes":[
{"id":"PVTI_draft","type":"DRAFT_ISSUE","content":{"title":"A sketch\tof a lot"},"fieldValueByName":{"name":"🧱 Lot A"}},
{"id":"PVTI_pull","type":"PULL_REQUEST","content":{"title":"A change","number":7,"repository":{"nameWithOwner":"SocialGouv-OpenSource/equipage"}},"fieldValueByName":null},
{"id":"PVTI_hidden","type":"REDACTED","content":null,"fieldValueByName":null}
]}}}}}"#;

/// The filter a call hands to `gh --jq`.
fn filter(call: &[String]) -> &str {
    let at = call
        .iter()
        .position(|word| word == "--jq")
        .expect("a call that projects its answer");
    &call[at + 1]
}

/// What `jq -r` prints for `filter` on each answer in turn: `gh --jq`
/// prints strings raw, and with `--paginate` applies the filter to each
/// page.
fn projected(base: &Path, name: &str, filter: &str, answers: &[&str]) -> String {
    let mut text = String::new();
    for (index, answer) in answers.iter().enumerate() {
        let file = base.join("work").join(format!("{name}-{index}.json"));
        fs::write(&file, answer).expect("answer written");
        let output = run(Command::new(tool("jq"))
            .arg("-r")
            .arg(filter)
            .arg(&file)
            .current_dir(base.join("work"))
            .env_clear()
            .env("HOME", base.join("home")));
        assert!(
            output.status.success(),
            "jq refused the filter on {name}-{index}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        text.push_str(&String::from_utf8(output.stdout).expect("UTF-8"));
    }
    text
}

#[test]
fn the_projections_print_the_lines_the_check_reads() {
    let mut asked = Fake::holding(clean_items());
    sync(&mut asked, false);
    let (head_filter, listing_filter) = (filter(&asked.calls[0]), filter(&asked.calls[1]));
    let base = scratch("jq");

    let head = projected(&base, "head", head_filter, &[HEAD_ANSWER]);
    assert_eq!(
        head,
        "project\tPVT_project\nfield\tPVTSSF_field\noption\t0a1b2c3d\t🧱 Lot A\noption\t9a8b7c6d\tLot C \\\\ D\\tE\n"
    );
    let listing = projected(&base, "page", listing_filter, &[FIRST_PAGE, LAST_PAGE]);
    assert_eq!(
        listing,
        "\
page\t5\ttrue
item\tPVTI_item1\tISSUE\tSocialGouv-OpenSource/equipage\t1\tOPEN\t1\t\t\t🧱 Lot A\t
label\tepic
item\tPVTI_item2\tISSUE\tSocialGouv-OpenSource/equipage\t2\tOPEN\t1\t\t\tLot C \\\\ D\\tE\t
label\tepic
item\tPVTI_item10\tISSUE\tSocialGouv-OpenSource/equipage\t10\tOPEN\t2\tSocialGouv-OpenSource/equipage\t1\t🧱 Lot A\t
label\tgate
label\tdesign
page\t5\tfalse
item\tPVTI_item11\tISSUE\tSocialGouv-OpenSource/equipage\t11\tOPEN\t0\tSocialGouv-OpenSource/equipage\t2\t\t
item\tPVTI_item12\tISSUE\tSocialGouv-OpenSource/equipage\t12\tCLOSED\t0\t\t\t🧱 Lot A\t
"
    );

    // The check reads those very lines.
    let mut fake = Fake::holding(Vec::new());
    fake.head = Some(printed(head));
    fake.listing = Some(printed(listing));
    let outcome = sync(&mut fake, false);
    assert_eq!(outcome.result, Ok(1), "{outcome:?}");
    assert_eq!(
        outcome.stdout,
        "UNSET     #11: no `Epic` value, the epic #2 says 'Lot C \\ D\\tE'\n"
    );
    assert!(
        outcome.stderr.contains(
            "(5 item(s) read on project 2 of SocialGouv-OpenSource, 2 epic(s), 1 closed item(s) keeping a value without an epic above)"
        ),
        "{}",
        outcome.stderr
    );

    // What the forge answers when there is nothing to select.
    for (name, answer) in [
        ("no-field", HEAD_WITHOUT_FIELD),
        ("text-field", HEAD_WITH_A_TEXT_FIELD),
    ] {
        assert_eq!(
            projected(&base, name, head_filter, &[answer]),
            "project\tPVT_project\nfield\t\n",
            "{name}"
        );
    }
    let no_issue = projected(&base, "no-issue", listing_filter, &[NO_ISSUE_PAGE]);
    assert_eq!(
        no_issue,
        "\
page\t3\tfalse
item\tPVTI_draft\tDRAFT_ISSUE\t\t\t\t\t\t\t🧱 Lot A\tA sketch\\tof a lot
item\tPVTI_pull\tPULL_REQUEST\tSocialGouv-OpenSource/equipage\t7\t\t\t\t\t\tA change
item\tPVTI_hidden\tREDACTED\t\t\t\t\t\t\t\t
"
    );
    // The check reads those very lines, and stops at the first.
    let mut fake = Fake::holding(Vec::new());
    fake.listing = Some(printed(no_issue));
    assert_eq!(
        error(&sync(&mut fake, false)),
        "the item PVTI_draft of the board is a DRAFT_ISSUE titled 'A sketch\\tof a lot', not an issue: the board holds issues only"
    );
}

/// A tool the tests themselves run under: devbox puts it on the `PATH`.
fn tool(name: &str) -> PathBuf {
    let path = std::env::var_os("PATH").expect("PATH");
    std::env::split_paths(&path)
        .map(|directory| directory.join(name))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("`{name}` on the PATH: the tests run through `devbox run --`"))
}

/// Runs the task `board:epics:sync` of the repository's Taskfile, copied
/// into the scratch, with a stand-in `cargo` that records what the task
/// would run. Returns whether the task succeeded and what it printed.
fn board_task(base: &Path, arguments: &[&str], exported: &[(&str, &str)]) -> (bool, String) {
    let taskfile = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Taskfile.yml");
    let copy = base.join("work").join("Taskfile.yml");
    fs::copy(taskfile, &copy).expect("the Taskfile copied into the scratch");
    let output = run(Command::new(tool("task"))
        .arg("--taskfile")
        .arg(&copy)
        .arg("board:epics:sync")
        .args(arguments)
        .current_dir(base.join("work"))
        .env_clear()
        .env("PATH", base.join("bin"))
        .env("HOME", base.join("home"))
        .envs(exported.iter().copied()));
    (
        output.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

#[test]
fn the_task_adds_apply_only_for_apply_1_on_its_command_line() {
    let base = scratch("task");
    let cargo = stand_in(&base, "cargo", "");
    let (passed, said) = board_task(&base, &[], &[]);
    assert!(passed, "{said}");
    let (passed, said) = board_task(&base, &["APPLY=1"], &[]);
    assert!(passed, "{said}");
    assert_eq!(
        recorded(&cargo),
        [
            "run -q -p xtask -- board-sync",
            "run -q -p xtask -- board-sync --apply"
        ]
    );

    for value in [
        "APPLY=2",
        "APPLY=0",
        "APPLY=true",
        "APPLY=--apply",
        "APPLY=1 ",
    ] {
        let (passed, said) = board_task(&base, &[value], &[]);
        assert!(!passed, "{value}");
        assert!(
            said.contains("APPLY accepts only 1 (or unset)"),
            "{value}: {said}"
        );
    }
    for arguments in [&[][..], &["APPLY=1"]] {
        let (passed, said) = board_task(&base, arguments, &[("APPLY", "1")]);
        assert!(!passed, "{arguments:?}");
        assert!(
            said.contains("APPLY is exported in the environment"),
            "{arguments:?}: {said}"
        );
    }
    assert_eq!(recorded(&cargo).len(), 2, "a refused run starts nothing");
}

#[test]
fn the_task_is_not_a_member_of_the_gate() {
    let taskfile =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../Taskfile.yml"))
            .expect("the Taskfile");
    assert_eq!(taskfile.matches("\n  board:epics:sync:\n").count(), 1);
    assert_eq!(
        taskfile.matches("board:epics:sync").count(),
        1,
        "the task is defined and no other task calls it"
    );
    assert_eq!(
        taskfile.matches("board-sync").count(),
        1,
        "one command runs the check, in its own task"
    );
}
