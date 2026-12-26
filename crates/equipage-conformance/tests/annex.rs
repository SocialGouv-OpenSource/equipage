//! The registry against the code entries of the traceability annex of
//! record 0007: each of the 89 entries points at the codes it names, or, for
//! one that names none, at a refusal that waits for an owner's answer (none
//! does since answer B1); and each code and each pending refusal lists
//! exactly the entries that point at it, with the witness the annex gives. The annex is read as text, one
//! table row per entry; a row of another shape is an error, never a skip.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use equipage_contract::code::{ErrorCode, PENDING, Witness};
use equipage_contract::detail::DetailShape;

/// One code entry of the annex: its identifier, the backquoted names of
/// its code column, its registry column and its witness column.
struct Row {
    id: String,
    code: String,
    names: Vec<String>,
    registry: String,
    witness: String,
}

fn annex() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/adr/0007-annex-traceability.md");
    fs::read_to_string(path).expect("the traceability annex")
}

/// Every row whose first cell is `<record>-C<nn>`.
fn code_rows(text: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let Some(id) = cells.get(1) else { continue };
        let is_code_entry = id.len() == 8
            && id.as_bytes()[..4].iter().all(u8::is_ascii_digit)
            && &id[4..6] == "-C"
            && id.as_bytes()[6..].iter().all(u8::is_ascii_digit);
        if !is_code_entry {
            continue;
        }
        assert_eq!(cells.len(), 8, "{id}: a code row has six cells: {line}");
        let names = cells[3]
            .split('`')
            .skip(1)
            .step_by(2)
            .map(str::to_string)
            .collect();
        rows.push(Row {
            id: id.to_string(),
            code: cells[3].to_string(),
            names,
            registry: cells[4].to_string(),
            witness: cells[5].to_string(),
        });
    }
    rows
}

/// The codes a row names: each backquoted name is a code, or a word of the
/// detail of a code the same cell names (`state_conflict`, reason
/// `behind`).
fn codes_of(row: &Row) -> Vec<ErrorCode> {
    let codes: Vec<ErrorCode> = row
        .names
        .iter()
        .filter_map(|name| ErrorCode::parse(name))
        .collect();
    for name in &row.names {
        let is_detail = codes.iter().any(|code| {
            matches!(
                code.entry().detail,
                Some(DetailShape::Word(vocabulary))
                    if vocabulary.entry().words.contains(&name.as_str())
            )
        });
        assert!(
            ErrorCode::parse(name).is_some() || is_detail,
            "{}: `{name}` is no code of the registry",
            row.id
        );
    }
    codes
}

#[test]
fn every_code_entry_of_the_annex_points_at_the_registry_and_back() {
    let rows = code_rows(&annex());
    assert_eq!(rows.len(), 89, "the annex counts 89 code entries");
    let mut named: BTreeMap<ErrorCode, Vec<&Row>> = BTreeMap::new();
    let mut unnamed = BTreeSet::new();
    for row in &rows {
        let codes = codes_of(row);
        if codes.is_empty() {
            assert_eq!(row.registry, "owner decision B1", "{}", row.id);
            assert_eq!(row.witness, "waits for a name", "{}", row.id);
            unnamed.insert(row.id.clone());
        } else {
            assert_eq!(row.registry, "#47", "{}", row.id);
        }
        for code in codes {
            named.entry(code).or_default().push(row);
        }
    }
    assert_eq!(rows.len() - unnamed.len(), 89, "every entry names a code");
    assert!(
        unnamed.is_empty(),
        "entries that wait for a name: {unnamed:?}"
    );

    for code in ErrorCode::ALL {
        let entry = code.entry();
        let rows = named.remove(code).unwrap_or_default();
        let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(entry.entries, ids.as_slice(), "{}", code.as_str());
        assert!(!rows.is_empty(), "{} is named by no entry", code.as_str());
        let (kind, listed) = match entry.witness {
            Witness::Vector(numbers) | Witness::HostData(numbers) | Witness::Waiver(numbers) => {
                (entry.witness.word(), numbers)
            }
        };
        let mut witnessed = BTreeSet::new();
        for row in &rows {
            let (row_kind, values) = witness_of(row);
            assert_eq!(
                row_kind,
                kind,
                "{}: the witness of {} is `{}`",
                code.as_str(),
                row.id,
                row.witness
            );
            witnessed.extend(values);
        }
        assert_eq!(
            listed.iter().copied().collect::<BTreeSet<u16>>(),
            witnessed,
            "{}: the tickets or lots of its entries",
            code.as_str()
        );
    }
    assert!(named.is_empty(), "codes the registry does not hold");

    for pending in PENDING {
        let waiting: BTreeSet<&str> = rows
            .iter()
            .filter(|row| unnamed.contains(&row.id) && pending_of(row) == pending.name)
            .map(|row| row.id.as_str())
            .collect();
        let listed: BTreeSet<&str> = pending.entries.iter().copied().collect();
        assert_eq!(
            listed, waiting,
            "the entries that wait for `{}`",
            pending.name
        );
        assert_eq!(
            listed.len(),
            pending.entries.len(),
            "{} lists an entry twice",
            pending.name
        );
    }
}

/// The kind and the values of one row's witness, read whole: `#56, #59`
/// (vector tickets), `host-data: #58`, `waiver: lot 4` or `waiver: lots 4
/// and 5`. Any other text is an error, never a skip.
fn witness_of(row: &Row) -> (&'static str, Vec<u16>) {
    let text = row.witness.as_str();
    let tickets = |list: &str| -> Option<Vec<u16>> {
        list.split(", ")
            .map(|item| item.strip_prefix('#').and_then(|n| n.parse().ok()))
            .collect()
    };
    let parsed = if let Some(rest) = text.strip_prefix("host-data: ") {
        tickets(rest)
            .filter(|t| t.len() == 1)
            .map(|t| ("host-data", t))
    } else if let Some(rest) = text.strip_prefix("waiver: lots ") {
        rest.split_once(" and ")
            .and_then(|(a, b)| Some(vec![a.parse().ok()?, b.parse().ok()?]))
            .map(|lots| ("waiver", lots))
    } else if let Some(rest) = text.strip_prefix("waiver: lot ") {
        rest.parse().ok().map(|lot| ("waiver", vec![lot]))
    } else {
        tickets(text).map(|t| ("vector", t))
    };
    parsed.unwrap_or_else(|| panic!("{}: a witness of no known shape: `{text}`", row.id))
}

/// The refusal waiting for B1 an unnamed row describes, from the words of
/// its code cell: a usage refusal or error, or a binding mismatch. A row
/// that matches neither or both is an error.
fn pending_of(row: &Row) -> &'static str {
    let usage = row.code.contains("usage");
    let binding = row.code.contains("binding mismatch");
    match (usage, binding) {
        (true, false) => "usage",
        (false, true) => "key-binding-mismatch",
        _ => panic!(
            "{}: `{}` names no single refusal waiting for B1",
            row.id, row.code
        ),
    }
}

#[test]
fn the_registry_holds_64_strings_as_the_annex_counts() {
    let text = annex();
    assert!(
        text.contains("The 89 code entries hold 64 distinct named strings"),
        "the count the annex states"
    );
    assert_eq!(ErrorCode::ALL.len(), 64);
}

/// Whether the text of record `record` names the contract `contract`: a
/// versioned identifier, written anywhere in it, or, for a format named by a member
/// and its value, that member and that value in backquotes.
fn record_names(record: &str, contract: &str) -> bool {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/adr");
    let file = fs::read_dir(&dir)
        .expect("the decision records")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .find(|name| name.starts_with(&format!("{record}-")) && !name.contains("annex"))
        .unwrap_or_else(|| panic!("no decision record {record}"));
    let text = fs::read_to_string(dir.join(file)).expect("a decision record");
    match contract.split_once(' ') {
        None => text.contains(contract),
        Some((member, value)) => {
            text.contains(&format!("`{member}`"))
                && (text.contains(&format!("`{value}`"))
                    || text.contains(&format!("| `{member}` | integer | `{value}` |")))
        }
    }
}

#[test]
fn the_record_each_contract_names_defines_it() {
    use equipage_contract::id::CONTRACTS;
    for row in CONTRACTS {
        assert!(
            record_names(row.record, row.contract),
            "`{}` names record {}, whose text does not name it",
            row.contract,
            row.record
        );
    }
}
