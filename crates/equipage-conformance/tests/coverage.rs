//! The counts of the traceability annex of record 0007 and of the coverage
//! shards of the repository, pinned (#48). The annex is read by the lint's
//! own parser, the shards by the lint's reader; the lint holds the two to
//! each other, these tests hold both to the numbers the annex states.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use equipage_conformance::coverage::{AnnexLine, annex_lines};
use equipage_conformance::reader::{Role, read_file};
use equipage_conformance::value::Json;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn annex_text() -> String {
    fs::read_to_string(repository().join("docs/adr/0007-annex-traceability.md"))
        .expect("the traceability annex")
}

fn lines() -> Vec<AnnexLine> {
    annex_lines(&annex_text()).expect("the annex reads")
}

fn count(lines: &[AnnexLine], kind: char, test: impl Fn(&AnnexLine) -> bool) -> usize {
    lines
        .iter()
        .filter(|line| line.kind == kind && test(line))
        .count()
}

#[test]
fn the_annex_holds_339_lines_as_its_counts_state() {
    let lines = lines();
    let text = annex_text();
    assert_eq!(lines.len(), 339);
    assert_eq!(count(&lines, 'D', |_| true), 131);
    assert_eq!(count(&lines, 'C', |_| true), 90);
    assert_eq!(count(&lines, 'V', |_| true), 118);
    assert!(
        text.contains("| Total | 131 | 90 | 118 | 339 |"),
        "the totals the annex states"
    );
}

#[test]
fn the_dispositions_of_the_annex_point_at_tickets_as_its_counts_state() {
    let lines = lines();
    let ticket = |line: &AnnexLine| line.ticket.starts_with('#');
    let later = |line: &AnnexLine| line.ticket.starts_with("not lot 1: ");
    assert_eq!(count(&lines, 'D', ticket), 119);
    assert_eq!(count(&lines, 'D', later), 12);
    assert_eq!(count(&lines, 'V', ticket), 80);
    assert_eq!(count(&lines, 'V', later), 38);
    assert_eq!(count(&lines, 'C', |line| line.ticket == "#47"), 90);
    let witness = |prefix: &'static str| {
        move |line: &AnnexLine| {
            line.witness
                .as_deref()
                .is_some_and(|witness| witness.starts_with(prefix))
        }
    };
    assert_eq!(count(&lines, 'C', witness("#")), 80);
    assert_eq!(count(&lines, 'C', witness("host-data: #")), 1);
    assert_eq!(count(&lines, 'C', witness("waiver: ")), 9);
    assert!(
        annex_text().contains("| Total | 119 | 12 | 80 | 38 | 90 | 0 | 80 | 1 | 9 | 0 |"),
        "the totals by disposition the annex states"
    );
}

/// Each disposition kind of the shards, counted per family: the
/// Verification rows, the (code, detail) pairs and the cited rules.
fn dispositions() -> BTreeMap<(&'static str, String), usize> {
    let base = repository().join("conformance/records/coverage");
    let mut found = BTreeMap::new();
    let mut shards = 0;
    for record in fs::read_dir(&base).expect("the coverage shards") {
        let record = record.expect("a record directory").path();
        for shard in fs::read_dir(&record).expect("the shards of a record") {
            let shard = shard.expect("a shard").path();
            let document = read_file(&shard, Role::Registry).expect("a shard reads");
            shards += 1;
            for (family, member) in [("row", "lines"), ("pair", "pairs"), ("rule", "rules")] {
                let entries = document
                    .get(member)
                    .and_then(Json::as_array)
                    .expect("an array of entries");
                for entry in entries {
                    if entry.get("share").is_some() {
                        *found.entry((family, "share".to_string())).or_insert(0) += 1;
                    }
                    let Some(Json::Object(members)) = entry.get("disposition") else {
                        continue;
                    };
                    let kind = members.first().expect("a disposition kind").0.clone();
                    *found.entry((family, kind)).or_insert(0) += 1;
                }
            }
        }
    }
    assert_eq!(shards, 71, "the shards of the repository");
    found
}

#[test]
fn the_shards_give_each_row_pair_and_rule_its_disposition_as_pinned() {
    let found = dispositions();
    let pinned: BTreeMap<(&str, String), usize> = [
        (("row", "guard"), 7),
        (("row", "vectors"), 31),
        (("row", "planned"), 16),
        (("row", "not-data"), 62),
        (("row", "host-data"), 2),
        (("pair", "planned"), 53),
        (("pair", "vectors"), 54),
        (("pair", "host-data"), 1),
        (("pair", "waiver"), 13),
        (("rule", "guard"), 20),
        (("rule", "vectors"), 35),
        (("rule", "planned"), 24),
        (("rule", "host-data"), 2),
        (("rule", "not-data"), 8),
        (("rule", "waiver"), 8),
        (("row", "share"), 27),
        (("pair", "share"), 4),
        (("rule", "share"), 15),
    ]
    .into_iter()
    .map(|((family, kind), number)| ((family, kind.to_string()), number))
    .collect();
    assert_eq!(found, pinned);
    let total = |family: &str| -> usize {
        found
            .iter()
            .filter(|((name, kind), _)| *name == family && kind != "share")
            .map(|(_, number)| number)
            .sum()
    };
    assert_eq!(total("row"), 118);
    assert_eq!(total("pair"), 121);
    assert_eq!(total("rule"), 97);
}

#[test]
fn record_0007_lists_its_open_points_and_every_cited_rule_resolves() {
    use equipage_conformance::coverage::{Defined, open_points, record_rules};
    let dir = repository().join("docs/adr");
    let mut rules = BTreeMap::new();
    let mut seven = String::new();
    for entry in fs::read_dir(&dir).expect("the records") {
        let name = entry
            .expect("a record")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.len() > 5
            && name.as_bytes()[..4].iter().all(u8::is_ascii_digit)
            && !name.contains("annex")
        {
            let text = fs::read_to_string(dir.join(&name)).expect("a record");
            if name.starts_with("0007-") {
                seven = text.clone();
            }
            rules.insert(name[..4].to_string(), record_rules(&text));
        }
    }
    let points: Vec<String> = open_points(&seven)
        .expect("the gates of record 0007")
        .into_iter()
        .collect();
    assert_eq!(points, ["E3", "W1"]);
    for rule in Defined::from_crate().rules {
        let (record, number) = rule.split_once('#').expect("a cited rule");
        assert!(
            rules[record].contains(number),
            "`{rule}` is no rule of its record"
        );
    }
}

/// The grammar of a decision identifier is written twice, for two readers:
/// the `decision` definition of the vector schema, which validates a
/// vector's `blocked` and a shard's `open`, and the lint's `DECISION`,
/// which reads the points of record 0007 and the `x-provisional` marks.
#[test]
fn the_decision_grammar_of_the_vector_schema_is_the_lint_s() {
    let schema = read_file(
        &repository().join("conformance/format/vector.schema.json"),
        Role::Schema,
    )
    .expect("the vector schema reads");
    let pattern = schema
        .get("$defs")
        .and_then(|defs| defs.get("decision"))
        .and_then(|decision| decision.get("pattern"))
        .and_then(Json::as_str)
        .expect("the pattern of `decision`");
    assert_eq!(pattern, equipage_conformance::schema::DECISION);
}
