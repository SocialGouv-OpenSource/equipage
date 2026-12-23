//! The projection check of the project board.
//!
//! Membership of an epic is held twice, on purpose: sub-issues are the
//! authority, the single-select field `Epic` of the board is the projection.
//! [`check`] compares the two over an in-memory [`Board`] and returns at most
//! one [`Finding`] per item; it is a pure function.
//!
//! The shell around it is thin: [`sync`] reads the board through a [`Gh`],
//! the only code that starts `gh`, in two calls, and with `--apply` writes
//! the epic above on the divergent and unset items, one call per item.
//! The crate parses no JSON: each call asks `gh` to project its answer to
//! tab-separated lines with `--jq`, and those lines are read here.
//!
//! A [`Gh`] is handed a [`Request`], never arguments: the three requests
//! are the only calls that can reach the forge, and the only write among
//! them sets the value of one item. The definition of a field, its options
//! above all, is never sent anywhere.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::Write;
use std::process::{Command, Stdio};
use std::str::FromStr;

use crate::tree::one_line;

/// The organisation that owns the board.
pub const OWNER: &str = "SocialGouv-OpenSource";
/// The only repository whose issues the board holds.
pub const REPOSITORY: &str = "SocialGouv-OpenSource/equipage";
/// The number of the board among the projects of [`OWNER`].
pub const PROJECT_NUMBER: u32 = 2;
/// The single-select field that projects the parent.
pub const EPIC_FIELD: &str = "Epic";
/// The label that makes an issue an epic.
pub const EPIC_LABEL: &str = "epic";
/// The host every call names, whatever `GH_HOST` says.
pub const HOST: &str = "github.com";
/// How many ancestors an issue may have: the forge documents "up to eight
/// levels of nested sub-issues".
pub const MAX_ANCESTORS: usize = 8;
/// How many items, and how many labels of an item, one page asks for: the
/// most the API accepts.
pub const PAGE_SIZE: usize = 100;

pub const EXIT_CONSISTENT: u8 = 0;
pub const EXIT_FINDINGS: u8 = 1;

/// Whether an issue is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Open,
    Closed,
}

/// One item of the board: an issue and its `Epic` value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// The identifier of the item on the board: what a write names.
    pub id: String,
    /// The number of the issue.
    pub number: u64,
    pub labels: Vec<String>,
    /// The number of the parent issue, when the issue is a sub-issue.
    pub parent: Option<u64>,
    /// The name of the option the field `Epic` holds, when it holds one.
    pub epic: Option<String>,
    pub state: State,
}

impl Item {
    pub fn is_epic(&self) -> bool {
        self.labels.iter().any(|label| label == EPIC_LABEL)
    }
}

/// One option of the field `Epic`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicOption {
    pub id: String,
    pub name: String,
}

/// The board as one run reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    pub project_id: String,
    pub field_id: String,
    pub options: Vec<EpicOption>,
    pub items: Vec<Item>,
}

/// The closed set of things the check reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// The field differs from the nearest ancestor epic.
    Divergent,
    /// The field is empty and an ancestor epic gives its value.
    Unset,
    /// The field is empty and no ancestor epic gives a value.
    NoEpic,
    /// The field holds a value no ancestor epic backs, on an open item.
    Orphan,
    /// An epic whose own value is missing, names no option, or is shared.
    Unmapped,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Divergent,
        Kind::Unset,
        Kind::NoEpic,
        Kind::Orphan,
        Kind::Unmapped,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Divergent => "DIVERGENT",
            Kind::Unset => "UNSET",
            Kind::NoEpic => "NO EPIC",
            Kind::Orphan => "ORPHAN",
            Kind::Unmapped => "UNMAPPED",
        }
    }
}

/// What the check says of one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub number: u64,
    pub kind: Kind,
    pub detail: String,
    /// The value the nearest ancestor epic gives: what `--apply` writes.
    /// Only a divergent or an unset item has one.
    pub fix: Option<String>,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:<9} #{}: {}",
            self.kind.label(),
            self.number,
            one_line(&self.detail)
        )
    }
}

/// The verdict on a whole board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// At most one finding per item, by issue number.
    pub findings: Vec<Finding>,
    pub items: usize,
    pub epics: usize,
    /// Closed items that keep a value no ancestor epic backs: the expected
    /// state of finished work, not a finding.
    pub field_only: usize,
}

impl Report {
    pub fn count(&self, kind: Kind) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.kind == kind)
            .count()
    }
}

/// The parents of an item that are on the board, nearest first, and the
/// number at which the chain leaves the board when it does.
struct Chain<'a> {
    ancestors: Vec<&'a Item>,
    off_board: Option<u64>,
}

/// Walks the parents of `item`. A cycle, or more ancestors than the forge
/// allows, is an error: neither is a board the check can judge.
fn chain<'a>(item: &Item, by_number: &HashMap<u64, &'a Item>) -> Result<Chain<'a>, String> {
    let mut ancestors: Vec<&Item> = Vec::new();
    let mut next = item.parent;
    while let Some(number) = next {
        if number == item.number || ancestors.iter().any(|seen| seen.number == number) {
            let mut path = format!("#{}", item.number);
            for seen in &ancestors {
                path.push_str(&format!(" -> #{}", seen.number));
            }
            return Err(format!(
                "the parents form a cycle: {path} -> #{number}; no epic can be resolved through it"
            ));
        }
        let Some(parent) = by_number.get(&number) else {
            return Ok(Chain {
                ancestors,
                off_board: Some(number),
            });
        };
        if ancestors.len() == MAX_ANCESTORS {
            return Err(format!(
                "#{} has more than {MAX_ANCESTORS} ancestors, deeper than the forge allows sub-issues to nest",
                item.number
            ));
        }
        ancestors.push(parent);
        next = parent.parent;
    }
    Ok(Chain {
        ancestors,
        off_board: None,
    })
}

/// Compares the field `Epic` of every item with the sub-issue hierarchy.
///
/// An epic owns one option and carries it as its own value. Every other
/// item must carry the value of its nearest ancestor epic, found up the
/// chain of parents; the field of an ordinary parent is never an authority.
pub fn check(board: &Board) -> Result<Report, String> {
    let mut by_number: HashMap<u64, &Item> = HashMap::new();
    for item in &board.items {
        if by_number.insert(item.number, item).is_some() {
            return Err(format!("#{} is listed twice on the board", item.number));
        }
    }
    let mut names: HashSet<&str> = HashSet::new();
    for option in &board.options {
        if !names.insert(option.name.as_str()) {
            return Err(format!(
                "two options of the field `{EPIC_FIELD}` are named '{}': a value would name either",
                one_line(&option.name)
            ));
        }
    }
    let mut items: Vec<&Item> = board.items.iter().collect();
    items.sort_by_key(|item| item.number);

    // Which epics claim each value: an option shared by two epics names
    // neither.
    let mut owners: HashMap<&str, Vec<u64>> = HashMap::new();
    for item in items.iter().filter(|item| item.is_epic()) {
        if let Some(value) = &item.epic {
            owners.entry(value.as_str()).or_default().push(item.number);
        }
    }
    // The value an epic gives its descendants, or why it gives none.
    let own_value = |epic: &Item| -> Result<String, String> {
        let Some(value) = &epic.epic else {
            return Err(format!(
                "the epic carries no `{EPIC_FIELD}` value of its own"
            ));
        };
        if !names.contains(value.as_str()) {
            return Err(format!(
                "the epic's own value '{value}' names no option of the field `{EPIC_FIELD}`"
            ));
        }
        let other = owners[value.as_str()]
            .iter()
            .find(|&&number| number != epic.number);
        match other {
            Some(other) => Err(format!(
                "the epic shares the option '{value}' with the epic #{other}: an epic owns its option"
            )),
            None => Ok(value.clone()),
        }
    };

    let mut findings = Vec::new();
    let (mut epics, mut field_only) = (0, 0);
    for item in items {
        let chain = chain(item, &by_number)?;
        let finding = |kind, detail: String, fix| Finding {
            number: item.number,
            kind,
            detail,
            fix,
        };
        if item.is_epic() {
            epics += 1;
            if let Err(why) = own_value(item) {
                findings.push(finding(Kind::Unmapped, why, None));
            }
            continue;
        }
        let epic = chain.ancestors.iter().find(|ancestor| ancestor.is_epic());
        let unbacked = match (epic, chain.off_board, chain.ancestors.last()) {
            (Some(epic), _, _) => match own_value(epic) {
                Ok(expected) => {
                    match &item.epic {
                        Some(value) if *value == expected => {}
                        Some(value) => findings.push(finding(
                            Kind::Divergent,
                            format!(
                                "the field says '{value}', the epic #{} says '{expected}'",
                                epic.number
                            ),
                            Some(expected),
                        )),
                        None => findings.push(finding(
                            Kind::Unset,
                            format!(
                                "no `{EPIC_FIELD}` value, the epic #{} says '{expected}'",
                                epic.number
                            ),
                            Some(expected),
                        )),
                    }
                    continue;
                }
                // The epic is reported once, as unmapped: a value below it
                // cannot be judged until it is mapped.
                Err(_) if item.epic.is_some() => continue,
                Err(_) => format!("its ancestor epic #{} is unmapped", epic.number),
            },
            (None, Some(number), _) => format!("its parents leave the board at #{number}"),
            (None, None, Some(root)) => format!(
                "its parents end at #{}, which is no epic and has no parent",
                root.number
            ),
            (None, None, None) => "it has no parent".to_string(),
        };
        match (&item.epic, item.state) {
            (None, _) => findings.push(finding(
                Kind::NoEpic,
                format!("no `{EPIC_FIELD}` value and no epic above gives one: {unbacked}"),
                None,
            )),
            (Some(value), State::Open) => findings.push(finding(
                Kind::Orphan,
                format!("the field says '{value}' and no epic above backs it: {unbacked}"),
                None,
            )),
            (Some(_), State::Closed) => field_only += 1,
        }
    }
    Ok(Report {
        findings,
        items: board.items.len(),
        epics,
        field_only,
    })
}

/// One write of `--apply`: the value of the field `Epic` of one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    pub number: u64,
    pub item_id: String,
    pub option_id: String,
    pub value: String,
}

/// The writes that bring the projection back to the hierarchy: one per
/// divergent or unset item, the epic above winning. No other kind has a
/// value to write.
pub fn plan(board: &Board, report: &Report) -> Result<Vec<Fix>, String> {
    let mut fixes = Vec::new();
    for finding in &report.findings {
        let Some(value) = &finding.fix else {
            continue;
        };
        let item = board
            .items
            .iter()
            .find(|item| item.number == finding.number)
            .ok_or_else(|| format!("#{} is not on the board", finding.number))?;
        let option = board
            .options
            .iter()
            .find(|option| option.name == *value)
            .ok_or_else(|| format!("no option of the field `{EPIC_FIELD}` is named '{value}'"))?;
        fixes.push(Fix {
            number: finding.number,
            item_id: item.id.clone(),
            option_id: option.id.clone(),
            value: value.clone(),
        });
    }
    Ok(fixes)
}

/// What one run of `gh` gave back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The exit code, `None` when a signal ended the process.
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// The closed set of calls the check sends: two reads and one write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request<'a> {
    /// The project, its field `Epic` and the options of that field.
    Head,
    /// Every item of the board, page after page.
    Items,
    /// The value of the field `Epic` of one item.
    SetValue { board: &'a Board, fix: &'a Fix },
}

impl Request<'_> {
    /// The arguments of `gh` for this request: the only arguments a [`Gh`]
    /// is ever given to run.
    pub fn args(&self) -> Vec<String> {
        match self {
            Request::Head => head_args(),
            Request::Items => items_args(),
            Request::SetValue { board, fix } => fix_args(board, fix),
        }
    }

    /// What the request asks for, as an error names it.
    fn what(&self) -> String {
        match self {
            Request::Head => format!("read the project and its field `{EPIC_FIELD}`"),
            Request::Items => "list the items of the board".to_string(),
            Request::SetValue { fix, .. } => {
                format!("write the `{EPIC_FIELD}` of #{}", fix.number)
            }
        }
    }
}

/// The seam to the forge: one run of `gh` for one request.
pub trait Gh {
    /// An error is a `gh` that could not run at all; a `gh` that ran and
    /// failed is an [`Answer`] with its code.
    fn run(&mut self, request: &Request) -> Result<Answer, String>;
}

/// The `gh` found on the `PATH`, with the caller's credentials.
pub struct RealGh;

impl Gh for RealGh {
    fn run(&mut self, request: &Request) -> Result<Answer, String> {
        let output = Command::new("gh")
            .args(request.args())
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("cannot start gh: {error}"))?;
        let stdout = String::from_utf8(output.stdout)
            .map_err(|_| "gh printed bytes that are not UTF-8".to_string())?;
        Ok(Answer {
            code: output.status.code(),
            stdout,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// Sends one request, once: nothing is ever tried a second time. A `gh`
/// that did not succeed is an error that says what was asked and what `gh`
/// said. The words "rate limit" choose the sentence and nothing else: what
/// the run does after a failure never depends on what `gh` printed.
fn call(gh: &mut dyn Gh, request: &Request) -> Result<String, String> {
    let answer = gh.run(request)?;
    if answer.code == Some(0) {
        return Ok(answer.stdout);
    }
    let what = request.what();
    let code = answer
        .code
        .map_or_else(|| "ended by a signal".to_string(), |c| format!("exit {c}"));
    let said = match answer.stderr.trim() {
        "" => "gh printed nothing on standard error",
        text => text,
    };
    if answer.stderr.to_lowercase().contains("rate limit") {
        Err(format!(
            "the API answered with a rate limit when asked to {what} ({code}): {said}; nothing is retried: run again once the limit is reset"
        ))
    } else {
        Err(format!("gh failed to {what} ({code}): {said}"))
    }
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

/// The arguments every request starts with, and the variables that name
/// the board.
fn graphql(query: &str) -> Vec<String> {
    let mut args = strings(&["api", "graphql", "--hostname", HOST, "-f"]);
    args.push(format!("query={query}"));
    args
}

fn board_variables(args: &mut Vec<String>) {
    args.extend(strings(&["-f", &format!("org={OWNER}")]));
    args.extend(strings(&["-F", &format!("number={PROJECT_NUMBER}")]));
}

/// The first read: the project, its field `Epic` and the options of that
/// field, as `project`, `field` and `option` lines.
fn head_args() -> Vec<String> {
    let query = format!(
        "query($org:String!,$number:Int!){{organization(login:$org){{projectV2(number:$number){{id field(name:\"{EPIC_FIELD}\"){{... on ProjectV2SingleSelectField{{id options{{id name}}}}}}}}}}}}"
    );
    let mut args = graphql(&query);
    board_variables(&mut args);
    args.extend(strings(&[
        "--jq",
        ".data.organization.projectV2 | ([\"project\", .id] | @tsv), ([\"field\", .field.id] | @tsv), (.field.options // [] | .[] | [\"option\", .id, .name] | @tsv)",
    ]));
    args
}

/// The second read: every item, page after page in one run of `gh`. Each
/// page prints a `page` line (the total the API counts, whether a page
/// follows), then one `item` line per item, each followed by its `label`
/// lines. The item line says how many labels the issue has, so a label
/// list cut at [`PAGE_SIZE`] is seen. An item that is no issue has a title
/// instead, the one thing the board shows of a draft.
fn items_args() -> Vec<String> {
    let query = format!(
        "query($org:String!,$number:Int!,$endCursor:String){{organization(login:$org){{projectV2(number:$number){{items(first:{PAGE_SIZE},after:$endCursor){{totalCount pageInfo{{hasNextPage endCursor}} nodes{{id type content{{... on Issue{{number state repository{{nameWithOwner}} labels(first:{PAGE_SIZE}){{totalCount nodes{{name}}}} parent{{number repository{{nameWithOwner}}}}}} ... on DraftIssue{{title}} ... on PullRequest{{title number repository{{nameWithOwner}}}}}} fieldValueByName(name:\"{EPIC_FIELD}\"){{... on ProjectV2ItemFieldSingleSelectValue{{name}}}}}}}}}}}}}}"
    );
    let mut args = graphql(&query);
    board_variables(&mut args);
    args.extend(strings(&[
        "--paginate",
        "--jq",
        ".data.organization.projectV2.items | ([\"page\", .totalCount, .pageInfo.hasNextPage] | @tsv), (.nodes[] | ([\"item\", .id, .type, .content.repository.nameWithOwner, .content.number, .content.state, .content.labels.totalCount, .content.parent.repository.nameWithOwner, .content.parent.number, .fieldValueByName.name, .content.title] | @tsv), (.content.labels.nodes[]? | [\"label\", .name] | @tsv))",
    ]));
    args
}

/// The one write: the value of the field `Epic` of one item. Every variable
/// is bound as a string: an option identifier made of digits stays one.
fn fix_args(board: &Board, fix: &Fix) -> Vec<String> {
    let mut args = graphql(
        "mutation($project:ID!,$item:ID!,$field:ID!,$option:String!){updateProjectV2ItemFieldValue(input:{projectId:$project,itemId:$item,fieldId:$field,value:{singleSelectOptionId:$option}}){projectV2Item{id}}}",
    );
    for (name, value) in [
        ("project", &board.project_id),
        ("item", &fix.item_id),
        ("field", &board.field_id),
        ("option", &fix.option_id),
    ] {
        args.extend(strings(&["-f", &format!("{name}={value}")]));
    }
    args.extend(strings(&[
        "--jq",
        ".data.updateProjectV2ItemFieldValue.projectV2Item.id",
    ]));
    args
}

/// Splits one projected line into its fields, undoing the escapes of
/// `@tsv`: `\t`, `\n`, `\r` and `\\`.
fn fields(line: &str) -> Result<Vec<String>, String> {
    line.split('\t')
        .map(|field| {
            let mut text = String::with_capacity(field.len());
            let mut chars = field.chars();
            while let Some(c) = chars.next() {
                if c != '\\' {
                    text.push(c);
                    continue;
                }
                text.push(match chars.next() {
                    Some('t') => '\t',
                    Some('n') => '\n',
                    Some('r') => '\r',
                    Some('\\') => '\\',
                    _ => {
                        return Err(format!(
                            "gh printed a line with an unknown escape: `{line}`"
                        ));
                    }
                });
            }
            Ok(text)
        })
        .collect()
}

fn unexpected(line: &str) -> String {
    format!("gh printed a line the check does not know: `{line}`")
}

/// A number or a count as the projection prints one: digits that read back
/// the same, so neither a sign nor a leading zero makes a number.
fn number<T: FromStr + ToString>(text: &str, line: &str) -> Result<T, String> {
    text.parse::<T>()
        .ok()
        .filter(|value| value.to_string() == text)
        .ok_or_else(|| unexpected(line))
}

/// The lines of what one call printed. A projection ends every line with a
/// line feed and prints no carriage return, `@tsv` escaping the one a value
/// holds: a text that stops inside a line is a cut answer, and a carriage
/// return is a character the check does not know.
fn lines(text: &str) -> Result<Vec<&str>, String> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let Some(whole) = text.strip_suffix('\n') else {
        let last = text.rsplit_once('\n').map_or(text, |(_, last)| last);
        return Err(format!(
            "gh printed a last line that does not end with a line feed: `{last}`; nothing is read from a cut answer"
        ));
    };
    whole
        .split('\n')
        .map(|line| {
            if line.contains('\r') {
                Err(unexpected(line))
            } else {
                Ok(line)
            }
        })
        .collect()
}

/// The project, the field and its options, read from the first call, in
/// the order the projection prints them: the project, then the field, then
/// its options.
fn parse_head(text: &str) -> Result<(String, String, Vec<EpicOption>), String> {
    let (mut project, mut field, mut options) = (None, None, Vec::new());
    for line in lines(text)? {
        let parts = fields(line)?;
        let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
        match parts[..] {
            ["project", id] if project.is_none() => project = Some(id.to_string()),
            ["field", id] if project.is_some() && field.is_none() => field = Some(id.to_string()),
            ["option", id, name] if field.is_some() && !id.is_empty() && !name.is_empty() => {
                options.push(EpicOption {
                    id: id.to_string(),
                    name: name.to_string(),
                });
            }
            _ => return Err(unexpected(line)),
        }
    }
    let project = project.filter(|id| !id.is_empty()).ok_or_else(|| {
        format!("gh named no project {PROJECT_NUMBER} of {OWNER}: the board cannot be read")
    })?;
    let field = field.filter(|id| !id.is_empty()).ok_or_else(|| {
        format!(
            "project {PROJECT_NUMBER} of {OWNER} has no single-select field named `{EPIC_FIELD}`"
        )
    })?;
    Ok((project, field, options))
}

/// One `item` line: an issue of [`REPOSITORY`] and the number of labels it
/// says it has, or an error naming what the board holds instead.
fn parse_item(parts: &[&str], line: &str) -> Result<(Item, usize), String> {
    let &[
        id,
        kind,
        repository,
        issue,
        state,
        labels,
        parent_repository,
        parent,
        epic,
        title,
    ] = parts
    else {
        return Err(unexpected(line));
    };
    if id.is_empty() {
        return Err(unexpected(line));
    }
    if kind != "ISSUE" {
        // The board shows a title and never the identifier of an item: the
        // error names whatever lets someone find it there.
        let mut found = kind.to_string();
        if !issue.is_empty() {
            found.push_str(&format!(" #{issue}"));
        }
        if !repository.is_empty() {
            found.push_str(&format!(" of {repository}"));
        }
        if !title.is_empty() {
            found.push_str(&format!(" titled '{title}'"));
        }
        return Err(format!(
            "the item {id} of the board is a {found}, not an issue: the board holds issues only"
        ));
    }
    if !title.is_empty() {
        return Err(unexpected(line));
    }
    let issue: u64 = number(issue, line)?;
    if repository != REPOSITORY {
        return Err(format!(
            "the item {id} is the issue #{issue} of {repository}: the board holds the issues of {REPOSITORY} only"
        ));
    }
    let state = match state {
        "OPEN" => State::Open,
        "CLOSED" => State::Closed,
        _ => return Err(unexpected(line)),
    };
    let parent = match (parent_repository, parent) {
        ("", "") => None,
        (REPOSITORY, parent) => Some(number(parent, line)?),
        (other, parent) => {
            return Err(format!(
                "#{issue} has its parent #{parent} in {other}: parents are resolved inside {REPOSITORY} only"
            ));
        }
    };
    let item = Item {
        id: id.to_string(),
        number: issue,
        labels: Vec::new(),
        parent,
        epic: (!epic.is_empty()).then(|| epic.to_string()),
        state,
    };
    Ok((item, number(labels, line)?))
}

/// Ends the reading of an item: it has as many labels as it says, or the
/// check cannot tell whether it is an epic.
fn close(open: Option<(Item, usize)>, items: &mut Vec<Item>) -> Result<(), String> {
    let Some((item, labels)) = open else {
        return Ok(());
    };
    if item.labels.len() != labels {
        return Err(format!(
            "#{} has {labels} label(s), {} were read: the check cannot tell whether it is an epic",
            item.number,
            item.labels.len()
        ));
    }
    items.push(item);
    Ok(())
}

/// Every item, read from the second call. Nothing may be cut: the listing
/// starts with a page, every page but the last says another follows, the
/// last says none does, the items read are as many as the API counts,
/// every item has as many labels as it says, and every label has a name.
fn parse_items(text: &str) -> Result<Vec<Item>, String> {
    let mut items: Vec<Item> = Vec::new();
    // The item whose label lines are being read. The next item ends it, and
    // so does a page: a label line never reaches an item of the page before.
    let mut open: Option<(Item, usize)> = None;
    // The total the API counts and whether the page read last says another
    // follows.
    let mut page: Option<(usize, bool)> = None;
    for line in lines(text)? {
        let parts = fields(line)?;
        let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
        match (parts[0], &parts[1..]) {
            ("page", &[total, more]) => {
                close(open.take(), &mut items)?;
                let total: usize = number(total, line)?;
                let more = match more {
                    "true" => true,
                    "false" => false,
                    _ => return Err(unexpected(line)),
                };
                match page {
                    Some((_, false)) => {
                        return Err(
                            "gh printed a page after the one that said it was the last".to_string()
                        );
                    }
                    Some((before, true)) if before != total => {
                        return Err(format!(
                            "the board changed while it was read: {before} item(s), then {total}; run again"
                        ));
                    }
                    _ => page = Some((total, more)),
                }
            }
            ("item", rest) if page.is_some() => {
                close(open.take(), &mut items)?;
                open = Some(parse_item(rest, line)?);
            }
            ("label", &[name]) if !name.is_empty() => match &mut open {
                Some((item, _)) => item.labels.push(name.to_string()),
                None => return Err(unexpected(line)),
            },
            _ => return Err(unexpected(line)),
        }
    }
    close(open.take(), &mut items)?;
    let Some((total, more)) = page else {
        return Err("gh printed no page of items: the board was not read".to_string());
    };
    if more {
        return Err(format!(
            "the listing stops at a page that says another follows: {} of {total} item(s) read",
            items.len()
        ));
    }
    if items.len() != total {
        return Err(format!(
            "the listing holds {} item(s), the API counts {total}: nothing is judged on a cut listing",
            items.len()
        ));
    }
    Ok(items)
}

/// Reads the board in two calls.
fn read(gh: &mut dyn Gh) -> Result<Board, String> {
    let head = call(gh, &Request::Head)?;
    let (project_id, field_id, options) = parse_head(&head)?;
    let listing = call(gh, &Request::Items)?;
    let items = parse_items(&listing)?;
    if items.is_empty() {
        return Err(format!(
            "project {PROJECT_NUMBER} of {OWNER} lists no item: nothing would be judged"
        ));
    }
    Ok(Board {
        project_id,
        field_id,
        options,
        items,
    })
}

fn output_error(error: std::io::Error) -> String {
    format!("cannot write the report: {error}")
}

/// Reads the board, reports what the field `Epic` and the hierarchy
/// disagree on, and with `apply` writes the epic above on the divergent
/// and unset items.
///
/// The exit code is 0 when the board is consistent and 1 when a finding
/// remains or a fix was written: a run that wrote proves nothing, the next
/// run is the proof. Every error is the caller's exit 2, and stays on one
/// line whatever the forge or `gh` put in it. An error that comes once the
/// writes have started says which of them the forge confirmed.
pub fn sync(
    apply: bool,
    gh: &mut dyn Gh,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<u8, String> {
    sync_board(apply, gh, stdout, stderr).map_err(|message| one_line(&message))
}

fn sync_board(
    apply: bool,
    gh: &mut dyn Gh,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<u8, String> {
    let board = read(gh)?;
    let report = check(&board)?;
    let scope = format!(
        "{} item(s) read on project {PROJECT_NUMBER} of {OWNER}, {} epic(s), {} closed item(s) keeping a value without an epic above",
        report.items, report.epics, report.field_only
    );
    if report.findings.is_empty() {
        writeln!(stdout, "board is consistent: {scope}").map_err(output_error)?;
        return Ok(EXIT_CONSISTENT);
    }
    for finding in &report.findings {
        writeln!(stdout, "{finding}").map_err(output_error)?;
    }
    let counts: Vec<String> = Kind::ALL
        .iter()
        .map(|&kind| format!("{} {}", report.count(kind), kind.label()))
        .collect();
    writeln!(
        stderr,
        "board-sync: {} finding(s): {} ({scope})",
        report.findings.len(),
        counts.join(", ")
    )
    .map_err(output_error)?;

    let fixes = plan(&board, &report)?;
    if !apply {
        if !fixes.is_empty() {
            writeln!(
                stderr,
                "board-sync: --apply writes the epic above on the {} divergent or unset item(s); the other kinds need a hand",
                fixes.len()
            )
            .map_err(output_error)?;
        }
        return Ok(EXIT_FINDINGS);
    }
    if fixes.is_empty() {
        writeln!(
            stderr,
            "board-sync: nothing to write: no finding is divergent or unset, the others need a hand"
        )
        .map_err(output_error)?;
        return Ok(EXIT_FINDINGS);
    }

    // Whatever stops the run from here on, its error carries the ledger of
    // the writes the forge confirmed: a write is never hidden by the error
    // that follows it.
    let mut written: Vec<u64> = Vec::new();
    write_fixes(&board, &fixes, gh, stdout, stderr, &mut written)
        .map_err(|why| with_ledger(&why, &written, fixes.len()))?;
    Ok(EXIT_FINDINGS)
}

/// What an error says after its cause once the writes have started: that
/// no other write is sent, how many writes of the plan the forge confirmed
/// before it, and on which issues.
fn with_ledger(why: &str, written: &[u64], planned: usize) -> String {
    let mut message = format!(
        "{why}; no other write is sent: {} of {planned} fix(es) written before it",
        written.len()
    );
    if !written.is_empty() {
        let issues: Vec<String> = written.iter().map(|number| format!("#{number}")).collect();
        message.push_str(&format!(": the `{EPIC_FIELD}` of {}", issues.join(", ")));
    }
    message
}

/// Sends the writes of the plan in order, one call each, and adds to
/// `written` the issue of each write the forge confirmed. It ends at the
/// first error, and a line of the report that cannot be printed is one: a
/// run nobody can read sends no other write.
fn write_fixes(
    board: &Board,
    fixes: &[Fix],
    gh: &mut dyn Gh,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    written: &mut Vec<u64>,
) -> Result<(), String> {
    for fix in fixes {
        let request = Request::SetValue { board, fix };
        let confirmed = match call(gh, &request) {
            Ok(answer) if answer.trim() == fix.item_id => Ok(()),
            Ok(answer) => Err(format!(
                "gh did not answer with the item written when asked to {}: `{}`",
                request.what(),
                answer.trim()
            )),
            Err(message) => Err(message),
        };
        // The first write the forge does not confirm stops the run, whatever
        // `gh` said or printed: the forge may be refusing every call, and no
        // other write is sent to find out.
        confirmed?;
        written.push(fix.number);
        writeln!(
            stdout,
            "fixed #{} -> '{}'",
            fix.number,
            one_line(&fix.value)
        )
        .map_err(output_error)?;
    }
    writeln!(
        stderr,
        "board-sync: {} fix(es) written; run again without --apply: that run is the proof",
        written.len()
    )
    .map_err(output_error)
}
