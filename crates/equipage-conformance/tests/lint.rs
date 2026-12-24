//! The lint as the gate runs it: the built binary, the real `openssl`, on
//! miniatures of the repository.
//!
//! Each test builds one miniature of its own, uniquely named, under the
//! temporary directory cargo gives integration tests
//! (`CARGO_TARGET_TMPDIR`): the format schemas of the repository, copied
//! as they are, and a small set of data that passes. It breaks the
//! miniature in exactly one way and reads the findings. The binary runs
//! with an emptied environment, the `PATH` that holds `openssl`, and a
//! scratch home and temporary directory. Nothing is ever deleted.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The format schemas of the repository, which every miniature holds.
const FORMAT_SCHEMAS: [&str; 8] = [
    "vector.schema.json",
    "derivations.schema.json",
    "mutations.schema.json",
    "scalar-table.schema.json",
    "bindings.schema.json",
    "reductions.schema.json",
    "index.schema.json",
    "efforts.schema.json",
];

/// The published registry of the repository, which every miniature holds
/// as it is (lint rule 6).
const REGISTRY_FILES: [&str; 3] = ["errors.json", "constants.json", "contracts.json"];
const REGISTRY_DIR: &str = "crates/equipage-contract/registry";

const INPUT_SCHEMA: &str = r#"{
  "$id": "urn:mini:operation:endpoint.canonical:input",
  "$comment": "0007#3.1 The input of endpoint.canonical in the miniature.",
  "type": "object",
  "additionalProperties": false,
  "required": ["endpoint"],
  "properties": {
    "endpoint": { "$comment": "0003#19 The endpoint as written.", "type": "string" },
    "time": { "$comment": "0007#3.2 A time.", "type": "string" },
    "key": { "$comment": "0007#3.2 Bytes.", "$ref": "urn:equipage:conformance:vector:1#/$defs/bytes" }
  }
}
"#;

const EXPECT_SCHEMA: &str = r#"{
  "$id": "urn:mini:operation:endpoint.canonical:expect",
  "$comment": "0007#3.1 The projection of endpoint.canonical in the miniature.",
  "type": "object",
  "additionalProperties": false,
  "required": ["outcome"],
  "properties": {
    "outcome": { "$comment": "0007#3.2 Accepted or refused.", "enum": ["accepted", "refused"] },
    "canonical": { "$comment": "0003#19 The canonical form.", "type": "string", "x-provisional": "B1" }
  }
}
"#;

const CONTRACT_SCHEMA: &str = r#"{
  "$id": "urn:mini:contract:endpoint",
  "$comment": "0003#19 An endpoint document of the miniature.",
  "type": "object",
  "additionalProperties": false,
  "required": ["endpoint"],
  "properties": {
    "endpoint": { "$comment": "0003#19 The endpoint.", "type": "string", "pattern": "^[a-z]+\\.example$" }
  },
  "$defs": {
    "port": { "type": "integer", "minimum": 1, "maximum": 65535 },
    "label": { "type": "string", "pattern": "^[a-z]+$", "maxLength": 5 }
  }
}
"#;

const VECTOR_DIR: &str = "conformance/vectors/endpoint.canonical/basic";
const MUTATION_SHARD: &str = "conformance/mutations/endpoint.canonical/basic.json";

/// A vector of the miniature, with `members` written last.
fn vector(id: &str, kind: &str, layer: &str, provisional: &str, members: &str) -> String {
    format!(
        "{{\n  \"vector_format\": 1, \"id\": \"endpoint/basic/{id}\", \"kind\": \"{kind}\",\n  \"operation\": \"endpoint.canonical\", \"layer\": \"{layer}\",\n  \"rules\": [\"0003#19\"], \"coverage\": [], \"provisional\": {provisional}, \"requires\": [],\n  \"build\": \"test-root-1\", \"seen_red\": null,\n  {members}\n}}\n"
    )
}

const ACCEPTED: &str = r#""mutations": [],
  "input": { "endpoint": "https://a.example/v1" },
  "expect": { "outcome": "accepted", "canonical": "https://a.example/v1" },
  "clear": [{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }]"#;

const BAD_SCHEME: &str = r#""mutations": ["M-mini-dash-accepted"],
  "input": { "endpoint": "https://a.example/v1" },
  "expect": { "outcome": "refused" },
  "clear": [{ "file": "payloads/endpoint-bad.json", "schema": "urn:mini:contract:endpoint", "fails_at": "/endpoint" }],
  "twin": { "of": "endpoint/basic/accepted", "change": { "op": "member-set", "file": "payloads/endpoint-bad.json", "at": "/endpoint", "value": "a-b.example" }, "follows": [] }"#;

const SEMANTIC: &str = r#""mutations": ["M-mini-environment-ignored"],
  "input": { "endpoint": "https://a.example/v1" },
  "environment": { "LANG": "unset" },
  "expect": { "outcome": "refused" },
  "clear": [{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }],
  "twin": { "of": "endpoint/basic/accepted", "change": { "op": "member-added", "at": "/environment" }, "follows": [] }"#;

const PROVISIONAL: &str = r#""mutations": [],
  "input": { "endpoint": "https://b.example" },
  "expect": { "outcome": "accepted", "canonical": "unset" }"#;

/// The mutation shard of the miniature: one entry per negative.
const MUTATIONS: &str = r#"{ "mutations_format": 1, "entries": [
  { "id": "M-mini-dash-accepted", "record_mutation": null, "forbidden": "a dash accepted in a label", "reddens": ["endpoint/basic/bad-scheme"] },
  { "id": "M-mini-environment-ignored", "record_mutation": null, "forbidden": "the environment ignored", "reddens": ["endpoint/basic/semantic"] }
] }
"#;

const PORT_TABLE: &str = r#"{
  "scalar_format": 1, "grammar": "port",
  "definition": { "schema": "urn:mini:contract:endpoint", "pointer": "/$defs/port" },
  "rules": ["0003#19"],
  "rows": [
    { "value": 443, "verdict": "accept", "kind": "value" },
    { "value": 0, "verdict": "reject", "kind": "value" },
    { "value": "1e3", "verdict": "reject", "kind": "lexeme" }
  ]
}
"#;

const LABEL_TABLE: &str = r#"{
  "scalar_format": 1, "grammar": "label",
  "definition": { "schema": "urn:mini:contract:endpoint", "pointer": "/$defs/label" },
  "rules": ["0003#17"],
  "rows": [
    { "value": "abc", "verdict": "accept", "kind": "pattern" },
    { "value": "ABC", "verdict": "reject", "kind": "pattern" },
    { "value": "abcdef", "verdict": "reject", "kind": "value" }
  ]
}
"#;

/// What one run of the binary gave back.
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

struct Mini {
    base: PathBuf,
    root: PathBuf,
}

impl Mini {
    /// A miniature that passes: every rule of the lint has something to
    /// judge in it.
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after the epoch")
            .as_nanos();
        let unique = format!(
            "lint-{name}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        );
        let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(unique);
        fs::create_dir_all(base.parent().expect("a parent")).expect("target tmp dir");
        fs::create_dir(&base).expect("a scratch directory that does not exist yet");
        let base = base.canonicalize().expect("scratch path");
        for part in ["home", "tmp", "repo"] {
            fs::create_dir(base.join(part)).expect("a directory of the scratch");
        }
        let mini = Mini {
            root: base.join("repo"),
            base,
        };
        let format = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/format");
        for schema in FORMAT_SCHEMAS {
            let text =
                fs::read_to_string(format.join(schema)).expect("a format schema of the repository");
            mini.write(&format!("conformance/format/{schema}"), &text);
        }
        mini.write("conformance/format/bindings.json", &bindings(&[]));
        let registry = Path::new(env!("CARGO_MANIFEST_DIR")).join("../equipage-contract/registry");
        for file in REGISTRY_FILES {
            let text = fs::read_to_string(registry.join(file))
                .expect("a published registry file of the repository");
            mini.write(&format!("{REGISTRY_DIR}/{file}"), &text);
        }
        mini.write(
            "conformance/format/derivations.json",
            &fs::read_to_string(format.join("derivations.json"))
                .expect("derivations.json of the repository"),
        );
        mini.write(MUTATION_SHARD, MUTATIONS);
        mini.write(
            "conformance/format/operations/endpoint.canonical/input.schema.json",
            INPUT_SCHEMA,
        );
        mini.write(
            "conformance/format/operations/endpoint.canonical/expect.schema.json",
            EXPECT_SCHEMA,
        );
        mini.write(
            "conformance/reductions.json",
            "{ \"reductions_format\": 1, \"reductions\": [] }\n",
        );
        mini.write(
            "conformance/build.json",
            "{ \"build_format\": 1, \"entries\": { \"test-root-1\": {} } }\n",
        );
        mini.write("conformance/README.md", "The runner contract.\n");
        mini.write("conformance/gen/notes.txt", "Not runner input.\n");
        mini.write(
            "conformance/payloads/endpoint-good.json",
            "{ \"endpoint\": \"a.example\" }\n",
        );
        mini.write(
            "conformance/payloads/endpoint-bad.json",
            "{ \"endpoint\": \"a-b.example\" }\n",
        );
        mini.write(
            "crates/equipage-contract/schemas/endpoint.schema.json",
            CONTRACT_SCHEMA,
        );
        mini.write("conformance/scalars/port.json", PORT_TABLE);
        mini.write("conformance/scalars/label.json", LABEL_TABLE);
        mini.write(
            &format!("{VECTOR_DIR}/accepted.json"),
            &vector("accepted", "positive", "schema", "null", ACCEPTED),
        );
        mini.write(
            &format!("{VECTOR_DIR}/bad-scheme.json"),
            &vector("bad-scheme", "negative", "schema", "null", BAD_SCHEME),
        );
        mini.write(
            &format!("{VECTOR_DIR}/semantic.json"),
            &vector("semantic", "negative", "semantic", "null", SEMANTIC),
        );
        mini.write(
            &format!("{VECTOR_DIR}/provisional.json"),
            &vector("provisional", "positive", "semantic", "\"B1\"", PROVISIONAL),
        );
        mini
    }

    fn write(&self, path: &str, content: &str) {
        let full = self.root.join(path);
        fs::create_dir_all(full.parent().expect("a parent")).expect("directories");
        fs::write(full, content).expect("file written");
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root.join(path)).expect("file read")
    }

    /// Replaces `from` by `to` in a file, where it appears exactly once.
    fn edit(&self, path: &str, from: &str, to: &str) {
        let text = self.read(path);
        assert_eq!(text.matches(from).count(), 1, "{path}: `{from}`");
        self.write(path, &text.replacen(from, to, 1));
    }

    fn run(&self, command: &str, path: &std::ffi::OsStr) -> Run {
        let output = Command::new(env!("CARGO_BIN_EXE_equipage-conformance"))
            .arg(command)
            .current_dir(&self.root)
            .env_clear()
            .env("PATH", path)
            .env("HOME", self.base.join("home"))
            .env("TMPDIR", self.base.join("tmp"))
            .output()
            .expect("the binary runs");
        Run {
            code: output.status.code(),
            stdout: String::from_utf8(output.stdout).expect("UTF-8"),
            stderr: String::from_utf8(output.stderr).expect("UTF-8"),
        }
    }

    fn path() -> std::ffi::OsString {
        std::env::var_os("PATH").expect("PATH")
    }

    /// Writes the index of the miniature as it stands. A file the index
    /// cannot hold leaves it out with exit 1, which the lint then reports.
    fn index(&self) {
        let run = self.run("index", &Self::path());
        assert!(
            matches!(run.code, Some(0 | 1)),
            "index: {}{}",
            run.stdout,
            run.stderr
        );
    }

    /// Runs the lint on the miniature, its index as it stands.
    fn check_unindexed(&self) -> Run {
        self.run("check", &Self::path())
    }

    /// Indexes the miniature as it stands, then runs the lint.
    fn check(&self) -> Run {
        self.index();
        self.check_unindexed()
    }
}

/// `bindings.json` as the repository holds it, the matrix record 0007,
/// section 3, rule 6 fixes, with the rows of `replaced` in place of theirs.
fn bindings(replaced: &[(&str, &str)]) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/format/bindings.json");
    let text = fs::read_to_string(path).expect("bindings.json of the repository");
    text.lines()
        .map(|line| {
            let row = replaced.iter().find(|(operation, _)| {
                line.trim_start().starts_with(&format!("\"{operation}\": "))
            });
            match row {
                Some((operation, row)) => {
                    let comma = if line.ends_with(',') { "," } else { "" };
                    format!("    \"{operation}\": {row}{comma}\n")
                }
                None => format!("{line}\n"),
            }
        })
        .collect()
}

/// The finding lines of a run that found some.
fn red(run: &Run) -> Vec<String> {
    assert_eq!(
        run.code,
        Some(1),
        "stdout: {}\nstderr: {}",
        run.stdout,
        run.stderr
    );
    run.stdout.lines().map(str::to_string).collect()
}

/// The one finding of a run that found exactly one.
fn one(run: &Run) -> String {
    let lines = red(run);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    lines[0].clone()
}

#[test]
fn the_miniature_as_built_passes_and_names_what_it_judged() {
    let run = Mini::new("clean").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "note: conformance/vectors/endpoint.canonical/basic/provisional.json: `endpoint/basic/provisional` is blocked: it waits for B1\n\
         conformance: ok (23 indexed file(s), 11 schema(s), 4 vector(s) of which 1 blocked, 0 container fixture(s) whose class is unchecked until the recipe schema, 2 scalar table(s): 5 row(s) judged, 1 with no lot 1 oracle; 179 registry entries compared both ways, 0 host table(s), 0 bound(s) measured; 2 twin pair(s) compared, 2 mutation entr(y/ies), 0 derived value(s) recomputed)\n"
    );
}

// Lint rule 1: the index.

#[test]
fn a_file_changed_at_equal_length_with_the_index_left_as_it_was_is_red() {
    let mini = Mini::new("equal-length");
    mini.index();
    mini.edit(
        "conformance/payloads/endpoint-good.json",
        "a.example",
        "b.example",
    );
    let line = one(&mini.check_unindexed());
    assert!(
        line.starts_with("conformance/payloads/endpoint-good.json: lint-1: its SHA-384 is "),
        "{line}"
    );
}

#[test]
fn a_file_of_another_length_with_the_index_left_as_it_was_is_red() {
    let mini = Mini::new("length");
    mini.index();
    mini.edit(
        "conformance/payloads/endpoint-good.json",
        "a.example",
        "ab.example",
    );
    let lines = red(&mini.check_unindexed());
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert!(
        lines
            .iter()
            .any(|line| line.ends_with("lint-1: its length is 29, the index says 28")),
        "{lines:#?}"
    );
}

#[test]
fn a_file_outside_the_index_roots_is_red() {
    let mini = Mini::new("outside");
    mini.write("conformance/notes.txt", "x\n");
    assert_eq!(
        one(&mini.check()),
        "conformance/notes.txt: lint-1: a file outside the index roots: it is no runner input and no file of the tree of record 0007, section 3"
    );
}

#[test]
fn a_file_of_the_roots_the_index_does_not_name_is_red() {
    let mini = Mini::new("unindexed");
    mini.index();
    mini.write("conformance/payloads/late.json", "{}\n");
    assert_eq!(
        one(&mini.check_unindexed()),
        "conformance/payloads/late.json: lint-1: a file of the roots the index does not name: run `task conformance:index`"
    );
}

#[test]
fn an_index_that_names_a_missing_file_is_red() {
    let mini = Mini::new("missing");
    mini.index();
    fs::rename(
        mini.root.join("conformance/gen/notes.txt"),
        mini.base.join("notes.txt"),
    )
    .expect("moved aside");
    fs::rename(
        mini.root.join("conformance/scalars/label.json"),
        mini.root.join("conformance/gen/label.json"),
    )
    .expect("moved out of the roots");
    assert_eq!(
        one(&mini.check_unindexed()),
        "conformance/index.json: lint-1: names `scalars/label.json`, which is no file of the roots"
    );
}

#[test]
fn a_symbolic_link_in_the_roots_is_red() {
    let mini = Mini::new("link");
    std::os::unix::fs::symlink(
        "endpoint-good.json",
        mini.root.join("conformance/payloads/link.json"),
    )
    .expect("a link");
    assert_eq!(
        one(&mini.check()),
        "conformance/payloads/link.json: lint-1: a symbolic link: the index holds bytes, and a link may point outside the roots"
    );
}

#[test]
fn a_missing_index_is_red() {
    let mini = Mini::new("no-index");
    let run = mini.check_unindexed();
    assert_eq!(
        one(&run),
        "conformance/index.json: lint-1: the file is missing"
    );
}

// Lint rule 1: the format.

#[test]
fn a_name_written_twice_is_red() {
    let mini = Mini::new("duplicate");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"kind\": \"negative\",",
        "\"kind\": \"negative\", \"kind\": \"positive\",",
    );
    let line = one(&mini.check());
    assert!(
        line.starts_with("conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: refused as a vector: the member `kind` is written twice in one object"),
        "{line}"
    );
}

#[test]
fn a_member_outside_the_vector_format_is_red() {
    let mini = Mini::new("member");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"seen_red\": null,",
        "\"seen_red\": null, \"verdict\": \"ok\",",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /verdict: `additionalProperties`: the member `verdict` is not allowed"
    );
}

#[test]
fn an_input_outside_its_operation_schema_is_red() {
    let mini = Mini::new("input");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
        "\"input\": { }",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /input: `required`: the member `endpoint` is missing"
    );
}

#[test]
fn a_vector_of_an_operation_without_its_schema_is_red() {
    let mini = Mini::new("no-schema");
    fs::rename(
        mini.root
            .join("conformance/format/operations/endpoint.canonical/input.schema.json"),
        mini.base.join("input.schema.json"),
    )
    .expect("moved aside");
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 4, "{lines:#?}");
    assert!(
        lines.iter().all(|line| line.contains(": lint-1: /input: the operation `endpoint.canonical` has no input schema `conformance/format/operations/endpoint.canonical/input.schema.json`")),
        "{lines:#?}"
    );
}

#[test]
fn a_byte_input_that_is_not_canonical_base64url_is_red() {
    let mini = Mini::new("b64u");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"endpoint\": \"https://a.example/v1\" }",
        "\"endpoint\": \"https://a.example/v1\", \"key\": { \"b64u\": \"QR\" } }",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /input/key/b64u: not canonical base64url without padding"
    );
}

#[test]
fn two_vectors_of_one_identifier_are_red() {
    // The provisional vector, which no twin, sibling or mutation entry
    // names, takes the identifier of another.
    let mini = Mini::new("same-id");
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "endpoint/basic/provisional",
        "endpoint/basic/accepted",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/provisional.json: lint-1: the identifier `endpoint/basic/accepted` is also the identifier of conformance/vectors/endpoint.canonical/basic/accepted.json"
    );
}

#[test]
fn a_scalar_table_named_after_another_grammar_is_red() {
    let mini = Mini::new("grammar");
    mini.edit(
        "conformance/scalars/port.json",
        "\"grammar\": \"port\"",
        "\"grammar\": \"ports\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/scalars/port.json: lint-1: /grammar: the table of scalars/port.json names the grammar `port`"
    );
}

#[test]
fn bindings_without_an_operation_are_red() {
    let mini = Mini::new("bindings");
    let without: String = bindings(&[])
        .lines()
        .filter(|line| !line.trim_start().starts_with("\"cli.surface\": "))
        .map(|line| format!("{line}\n"))
        .collect();
    mini.write(BINDINGS, &without);
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 4, "{lines:#?}");
    assert_eq!(
        lines[0],
        "conformance/format/bindings.json: lint-1: /cells: `required`: the member `cli.surface` is missing"
    );
    assert!(
        lines[1..].iter().all(|line| line
            .starts_with("conformance/format/bindings.json: lint-9: /cells/cli.surface/")
            && line.contains(": `nothing`, source none, where ")),
        "{lines:#?}"
    );
}

// Lint rule 2: the schema profile.

const CONTRACT: &str = "crates/equipage-contract/schemas/endpoint.schema.json";

#[test]
fn an_annotation_other_than_x_provisional_is_red() {
    let mini = Mini::new("annotation");
    mini.edit(
        CONTRACT,
        "\"$comment\": \"0003#19 The endpoint.\",",
        "\"$comment\": \"0003#19 The endpoint.\", \"title\": \"Endpoint\",",
    );
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/schemas/endpoint.schema.json: lint-2: /properties/endpoint: the annotation `title`: the one annotation of the profile is `x-provisional`"
    );
}

#[test]
fn an_extension_annotation_is_red() {
    let mini = Mini::new("x-annotation");
    mini.edit(
        CONTRACT,
        "\"$comment\": \"0003#19 The endpoint.\",",
        "\"$comment\": \"0003#19 The endpoint.\", \"x-note\": \"a\",",
    );
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/schemas/endpoint.schema.json: lint-2: /properties/endpoint: the annotation `x-note`: the one annotation of the profile is `x-provisional`"
    );
}

#[test]
fn a_keyword_outside_the_subset_is_red() {
    let mini = Mini::new("keyword");
    mini.edit(
        CONTRACT,
        "\"type\": \"string\", \"pattern\": \"^[a-z]+\\\\.example",
        "\"type\": \"string\", \"format\": \"uri\", \"pattern\": \"^[a-z]+\\\\.example",
    );
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/schemas/endpoint.schema.json: lint-2: /properties/endpoint: the keyword `format` is outside the restricted subset"
    );
}

#[test]
fn a_pattern_construct_outside_the_subset_is_red() {
    let mini = Mini::new("pattern");
    mini.edit(
        CONTRACT,
        "\"pattern\": \"^[a-z]+$\"",
        "\"pattern\": \"^\\\\w+$\"",
    );
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line == "crates/equipage-contract/schemas/endpoint.schema.json: lint-2: /$defs/label: the pattern `^\\w+$`: the escape `\\w` is outside the subset"),
        "{lines:#?}"
    );
}

#[test]
fn a_property_that_cites_no_rule_is_red() {
    let mini = Mini::new("citation");
    mini.edit(
        CONTRACT,
        "\"$comment\": \"0003#19 The endpoint.\",",
        "\"$comment\": \"The endpoint.\",",
    );
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/schemas/endpoint.schema.json: lint-2: /properties/endpoint: the property cites no rule: its `$comment` starts with `<record>#<rule>`"
    );
}

#[test]
fn x_provisional_that_holds_no_decision_is_red() {
    let mini = Mini::new("decision");
    mini.edit(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        "\"x-provisional\": \"B1\"",
        "\"x-provisional\": \"later\"",
    );
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line == "conformance/format/operations/endpoint.canonical/expect.schema.json: lint-2: /properties/canonical: `x-provisional` holds a decision identifier (`A5`, `B1`)"),
        "{lines:#?}"
    );
}

#[test]
fn x_provisional_off_a_property_is_red() {
    let mini = Mini::new("off-property");
    mini.edit(
        CONTRACT,
        "\"port\": { \"type\": \"integer\",",
        "\"port\": { \"x-provisional\": \"B1\", \"type\": \"integer\",",
    );
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/schemas/endpoint.schema.json: lint-2: /$defs/port: `x-provisional` is written on a property only"
    );
}

#[test]
fn an_object_schema_without_additional_properties_is_red() {
    let mini = Mini::new("open-object");
    mini.edit(CONTRACT, "  \"additionalProperties\": false,\n", "");
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/schemas/endpoint.schema.json: lint-2: (root): an object schema states `additionalProperties`"
    );
}

#[test]
fn a_reference_that_resolves_to_nothing_is_red() {
    let mini = Mini::new("reference");
    mini.edit(
        "conformance/format/operations/endpoint.canonical/input.schema.json",
        "vector:1#/$defs/bytes",
        "vector:1#/$defs/byte",
    );
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line == "conformance/format/operations/endpoint.canonical/input.schema.json: lint-2: /properties/key: `$ref` `urn:equipage:conformance:vector:1#/$defs/byte` points at no definition"),
        "{lines:#?}"
    );
}

#[test]
fn two_schemas_of_one_id_are_red() {
    let mini = Mini::new("same-schema-id");
    mini.write(
        "crates/equipage-contract/schemas/other.schema.json",
        "{ \"$id\": \"urn:mini:contract:endpoint\", \"type\": \"string\" }\n",
    );
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line == "crates/equipage-contract/schemas/other.schema.json: lint-2: the `$id` `urn:mini:contract:endpoint` is also the `$id` of crates/equipage-contract/schemas/endpoint.schema.json"),
        "{lines:#?}"
    );
}

// Lint rule 3: the schema as oracle.

#[test]
fn a_schema_negative_that_validates_is_red() {
    let mini = Mini::new("negative-validates");
    mini.edit("conformance/payloads/endpoint-bad.json", "a-b", "ab");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/bad-scheme.json: lint-3: /clear/0: `payloads/endpoint-bad.json` validates against `urn:mini:contract:endpoint`: a schema negative fails at its declared place `/endpoint`"
    );
}

#[test]
fn a_schema_negative_that_fails_elsewhere_than_its_declared_place_is_red() {
    let mini = Mini::new("negative-elsewhere");
    mini.edit(
        &format!("{VECTOR_DIR}/bad-scheme.json"),
        "\"fails_at\": \"/endpoint\"",
        "\"fails_at\": \"/host\"",
    );
    let line = one(&mini.check());
    assert!(
        line.starts_with("conformance/vectors/endpoint.canonical/basic/bad-scheme.json: lint-3: /clear/0: `payloads/endpoint-bad.json` fails elsewhere than its declared place `/host`: /endpoint: `pattern`"),
        "{line}"
    );
}

#[test]
fn a_schema_negative_that_declares_no_place_is_red() {
    let mini = Mini::new("negative-no-place");
    mini.edit(
        &format!("{VECTOR_DIR}/bad-scheme.json"),
        ", \"fails_at\": \"/endpoint\"",
        "",
    );
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line == "conformance/vectors/endpoint.canonical/basic/bad-scheme.json: lint-3: a schema negative declares the clear file it fails and the place it fails at (`clear`, `fails_at`)"),
        "{lines:#?}"
    );
}

#[test]
fn a_semantic_negative_that_fails_its_schema_is_red() {
    let mini = Mini::new("semantic-fails");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "payloads/endpoint-good.json",
        "payloads/endpoint-bad.json",
    );
    let line = one(&mini.check());
    assert!(
        line.starts_with("conformance/vectors/endpoint.canonical/basic/semantic.json: lint-3: /clear/0: `payloads/endpoint-bad.json` fails `urn:mini:contract:endpoint`, and a negative vector of the layer semantic names only clear files that validate: /endpoint: `pattern`"),
        "{line}"
    );
}

#[test]
fn a_positive_whose_clear_file_fails_is_red() {
    let mini = Mini::new("positive-fails");
    mini.edit(
        &format!("{VECTOR_DIR}/accepted.json"),
        "payloads/endpoint-good.json",
        "payloads/endpoint-bad.json",
    );
    let line = one(&mini.check());
    assert!(
        line.starts_with("conformance/vectors/endpoint.canonical/basic/accepted.json: lint-3: /clear/0: `payloads/endpoint-bad.json` fails"),
        "{line}"
    );
}

#[test]
fn a_place_declared_by_a_vector_that_is_no_schema_negative_is_red() {
    let mini = Mini::new("place-on-positive");
    mini.edit(
        &format!("{VECTOR_DIR}/accepted.json"),
        "\"schema\": \"urn:mini:contract:endpoint\" }",
        "\"schema\": \"urn:mini:contract:endpoint\", \"fails_at\": \"/endpoint\" }",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/accepted.json: lint-3: /clear/0: `fails_at` is declared by a schema negative only"
    );
}

#[test]
fn a_container_vector_without_a_fixture_is_red() {
    let mini = Mini::new("container");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"layer\": \"semantic\"",
        "\"layer\": \"container\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-3: a container vector names a fixture under format/fixtures/ (its class is checked once the recipe schema of #54 exists)"
    );
}

#[test]
fn a_scalar_row_whose_stated_verdict_its_definition_contradicts_is_red() {
    let mini = Mini::new("row-verdict");
    mini.edit(
        "conformance/scalars/port.json",
        "{ \"value\": 0, \"verdict\": \"reject\"",
        "{ \"value\": 0, \"verdict\": \"accept\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/scalars/port.json: lint-3: /rows/1: the row states `accept`, and the definition rejects the value: (root): `minimum`: 0 against a bound of 1"
    );
}

#[test]
fn a_scalar_row_rejected_for_another_reason_than_its_kind_is_red() {
    let mini = Mini::new("row-kind");
    mini.edit(
        "conformance/scalars/label.json",
        "\"abcdef\", \"verdict\": \"reject\", \"kind\": \"value\"",
        "\"abcdef\", \"verdict\": \"reject\", \"kind\": \"pattern\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/scalars/label.json: lint-3: /rows/2: a pattern row is rejected by `maxLength`, which is not what a pattern row is judged by"
    );
}

#[test]
fn a_container_fixture_that_exists_is_counted_with_its_class_unchecked() {
    let mini = Mini::new("container-fixture");
    mini.write("conformance/format/fixtures/envelope-1.json", "{}\n");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"layer\": \"semantic\",",
        "\"layer\": \"container\", \"fixture\": \"format/fixtures/envelope-1.json\",",
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(
            ", 1 container fixture(s) whose class is unchecked until the recipe schema, "
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn a_value_written_twice_in_one_scalar_table_is_red() {
    let mini = Mini::new("row-twice");
    mini.edit(
        "conformance/scalars/port.json",
        "{ \"value\": 443, \"verdict\": \"accept\", \"kind\": \"value\" },",
        "{ \"value\": 443, \"verdict\": \"accept\", \"kind\": \"value\" },\n    { \"value\": 443, \"verdict\": \"accept\", \"kind\": \"value\" },",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/scalars/port.json: lint-1: /rows/1/value: the value of /rows/0 again: one row per value"
    );
}

#[test]
fn a_pattern_row_whose_definition_has_no_pattern_is_red() {
    let mini = Mini::new("row-no-pattern");
    mini.edit(
        CONTRACT,
        "\"label\": { \"type\": \"string\", \"pattern\": \"^[a-z]+$\", \"maxLength\": 5 }",
        "\"label\": { \"type\": \"string\", \"maxLength\": 5 }",
    );
    mini.edit(
        "conformance/scalars/label.json",
        "{ \"value\": \"ABC\", \"verdict\": \"reject\", \"kind\": \"pattern\" },\n",
        "",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/scalars/label.json: lint-3: /rows/0: a pattern row, and the definition holds no `pattern`: nothing would judge it"
    );
}

#[test]
fn a_value_row_whose_definition_has_no_range_length_or_enumeration_is_red() {
    let mini = Mini::new("row-no-range");
    mini.edit(
        CONTRACT,
        "\"port\": { \"type\": \"integer\", \"minimum\": 1, \"maximum\": 65535 }",
        "\"port\": { \"type\": \"integer\" }",
    );
    mini.edit(
        "conformance/scalars/port.json",
        "    { \"value\": 0, \"verdict\": \"reject\", \"kind\": \"value\" },\n",
        "",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/scalars/port.json: lint-3: /rows/0: a value row, and the definition holds no rule of minimum, maximum, minLength, maxLength, enum, const that applies to integer: nothing would judge it"
    );
}

// Lint rule 9: consistency.

#[test]
fn a_time_without_requires_is_red() {
    let mini = Mini::new("time");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"endpoint\": \"https://a.example/v1\" }",
        "\"endpoint\": \"https://a.example/v1\", \"time\": \"2026-12-23T00:00:00Z\" }",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-9: /input/time holds a time: the vector requires `time`"
    );
}

#[test]
fn requires_time_without_a_time_is_red() {
    let mini = Mini::new("requires");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"requires\": []",
        "\"requires\": [\"time\"]",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-9: the vector requires `time` and no input holds one"
    );
}

#[test]
fn a_build_that_names_no_entry_is_red() {
    let mini = Mini::new("build");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"build\": \"test-root-1\"",
        "\"build\": \"test-root-2\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-9: /build: `test-root-2` is no entry of build.json"
    );
}

#[test]
fn a_build_without_build_json_is_red() {
    let mini = Mini::new("no-build");
    fs::rename(
        mini.root.join("conformance/build.json"),
        mini.base.join("build.json"),
    )
    .expect("moved aside");
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 4, "{lines:#?}");
    assert!(
        lines.iter().all(|line| line.ends_with(
            ": lint-9: /build: `test-root-1` names an entry of build.json, which does not exist"
        )),
        "{lines:#?}"
    );
}

const BINDINGS: &str = "conformance/format/bindings.json";

/// The finding of a cell of the matrix that differs from record 0007,
/// section 3, rule 6.
fn cell_finding(at: &str, found: &str, fixed: &str) -> String {
    format!(
        "conformance/format/bindings.json: lint-9: /cells/{at}: {found}, where record 0007, section 3, rule 6 fixes {fixed}"
    )
}

#[test]
fn an_open_cell_is_red_with_no_vector_of_its_operation() {
    let mini = Mini::new("open-cell-alone");
    mini.write(
        BINDINGS,
        &bindings(&[(
            "resolve",
            r#"{ "in-process": { "cell": "must-run", "source": "C1" }, "binary": { "cell": "open" }, "core-test": { "cell": "must-run", "source": "C1" } }"#,
        )]),
    );
    assert_eq!(
        one(&mini.check()),
        cell_finding(
            "resolve/binary",
            "`open`, source none",
            "`must-run`, source C1"
        )
    );
}

#[test]
fn a_changed_cell_in_a_row_with_no_vector_is_red() {
    let mini = Mini::new("changed-cell");
    mini.write(
        BINDINGS,
        &bindings(&[(
            "resolve",
            r#"{ "in-process": { "cell": "must-run", "source": "C1" }, "binary": { "cell": "not-assigned", "by": "C1", "source": "C1" }, "core-test": { "cell": "must-run", "source": "C1" } }"#,
        )]),
    );
    assert_eq!(
        one(&mini.check()),
        cell_finding(
            "resolve/binary",
            "`not-assigned` by C1, source C1",
            "`must-run`, source C1"
        )
    );
}

#[test]
fn a_cell_emptied_by_another_rule_is_red() {
    let mini = Mini::new("changed-by");
    mini.write(
        BINDINGS,
        &bindings(&[(
            "state/read",
            r#"{ "in-process": { "cell": "must-run", "source": "C1" }, "binary": { "cell": "must-run", "via": "org status", "source": "C1" }, "core-test": { "cell": "not-assigned", "by": "0001#3", "source": "C1" } }"#,
        )]),
    );
    assert_eq!(
        one(&mini.check()),
        cell_finding(
            "state/read/core-test",
            "`not-assigned` by 0001#3, source C1",
            "`not-assigned` by 0001#2.1, source C1"
        )
    );
}

#[test]
fn a_cell_of_another_source_is_red() {
    let mini = Mini::new("changed-source");
    mini.write(
        BINDINGS,
        &bindings(&[(
            "verify/table",
            r#"{ "in-process": { "cell": "not-assigned", "by": "A6", "source": "A6" }, "binary": { "cell": "not-assigned", "by": "A6", "source": "A6" }, "core-test": { "cell": "must-run", "source": "C1" } }"#,
        )]),
    );
    assert_eq!(
        one(&mini.check()),
        cell_finding(
            "verify/table/core-test",
            "`must-run`, source C1",
            "`must-run`, source A6"
        )
    );
}

#[test]
fn a_vector_of_an_operation_with_an_open_cell_is_red() {
    // The matrix is red on its own; the vectors of the operation add no
    // finding while it keeps a `must-run` cell.
    let mini = Mini::new("open-cell");
    mini.write(
        BINDINGS,
        &bindings(&[(
            "endpoint.canonical",
            r#"{ "in-process": { "cell": "must-run", "source": "C1" }, "binary": { "cell": "open" }, "core-test": { "cell": "must-run", "source": "C1" } }"#,
        )]),
    );
    assert_eq!(
        one(&mini.check()),
        cell_finding(
            "endpoint.canonical/binary",
            "`open`, source none",
            "`not-assigned` by C1, source C1"
        )
    );
}

#[test]
fn a_vector_of_an_operation_assigned_to_no_binding_is_red() {
    let mini = Mini::new("unassigned");
    mini.write(
        BINDINGS,
        &bindings(&[(
            "endpoint.canonical",
            r#"{ "in-process": { "cell": "not-assigned", "by": "C1", "source": "C1" }, "binary": { "cell": "not-assigned", "by": "C1", "source": "C1" }, "core-test": { "cell": "not-assigned", "by": "0001#2.1", "source": "C1" } }"#,
        )]),
    );
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 6, "{lines:#?}");
    assert_eq!(
        lines[..2],
        [
            cell_finding(
                "endpoint.canonical/core-test",
                "`not-assigned` by 0001#2.1, source C1",
                "`must-run`, source C1"
            ),
            cell_finding(
                "endpoint.canonical/in-process",
                "`not-assigned` by C1, source C1",
                "`must-run`, source C1"
            ),
        ]
    );
    assert!(
        lines[2..].iter().all(|line| line.ends_with(": lint-9: the operation `endpoint.canonical` is assigned to no binding in bindings.json: no runner would run the vector")),
        "{lines:#?}"
    );
}

#[test]
fn a_primitive_operation_assigned_to_a_host_binding_is_red() {
    let mini = Mini::new("primitive");
    mini.write(
        BINDINGS,
        &bindings(&[(
            "verify/table",
            r#"{ "in-process": { "cell": "not-assigned", "by": "A6", "source": "A6" }, "binary": { "cell": "must-run", "source": "A6" }, "core-test": { "cell": "must-run", "source": "A6" } }"#,
        )]),
    );
    assert_eq!(
        one(&mini.check()),
        cell_finding(
            "verify/table/binary",
            "`must-run`, source A6",
            "`not-assigned` by A6, source A6"
        )
    );
}

#[test]
fn a_cell_without_its_source_is_red() {
    let mini = Mini::new("source");
    mini.write(
        BINDINGS,
        &bindings(&[(
            "endpoint.equal",
            r#"{ "in-process": { "cell": "must-run" }, "binary": { "cell": "not-assigned", "by": "C1", "source": "C1" }, "core-test": { "cell": "must-run", "source": "C1" } }"#,
        )]),
    );
    assert_eq!(
        red(&mini.check()),
        [
            "conformance/format/bindings.json: lint-1: /cells/endpoint.equal/in-process: `oneOf`: the value matches 0 of the 3 branches, not one (0 more through `unset`)".to_string(),
            cell_finding("endpoint.equal/in-process", "`must-run`, source none", "`must-run`, source C1"),
        ]
    );
}

#[test]
fn a_schema_positive_without_a_clear_file_is_red() {
    for kind in ["positive", "limit"] {
        let mini = Mini::new(&format!("no-clear-{kind}"));
        let path = format!("{VECTOR_DIR}/accepted.json");
        mini.edit(&path, ",\n  \"clear\": [{ \"file\": \"payloads/endpoint-good.json\", \"schema\": \"urn:mini:contract:endpoint\" }]", "");
        mini.edit(
            &path,
            "\"kind\": \"positive\"",
            &format!("\"kind\": \"{kind}\""),
        );
        assert_eq!(
            one(&mini.check()),
            format!(
                "conformance/vectors/endpoint.canonical/basic/accepted.json: lint-3: a schema {kind} names the clear file that validates (`clear`): nothing would be judged"
            )
        );
    }
}

#[test]
fn a_value_row_whose_rule_does_not_apply_to_its_type_is_red() {
    let mini = Mini::new("row-type");
    mini.edit(
        "conformance/scalars/port.json",
        "{ \"value\": 443, \"verdict\": \"accept\", \"kind\": \"value\" },",
        "{ \"value\": 443, \"verdict\": \"accept\", \"kind\": \"value\" },\n    { \"value\": \"oops\", \"verdict\": \"reject\", \"kind\": \"value\" },",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/scalars/port.json: lint-3: /rows/1: a value row, and the definition holds no rule of minimum, maximum, minLength, maxLength, enum, const that applies to string: nothing would judge it"
    );
}

#[test]
fn an_accepted_pattern_row_decided_by_another_branch_is_red() {
    let mini = Mini::new("row-other-branch");
    mini.edit(
        CONTRACT,
        "\"port\": {",
        "\"either\": { \"oneOf\": [{ \"type\": \"string\", \"pattern\": \"^a$\" }, { \"const\": \"b\" }] },\n    \"port\": {",
    );
    mini.write(
        "conformance/scalars/either.json",
        r#"{ "scalar_format": 1, "grammar": "either",
  "definition": { "schema": "urn:mini:contract:endpoint", "pointer": "/$defs/either" },
  "rules": ["0003#19"],
  "rows": [
    { "value": "a", "verdict": "accept", "kind": "pattern" },
    { "value": "b", "verdict": "accept", "kind": "pattern" }
  ] }
"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/scalars/either.json: lint-3: /rows/1: an accepted pattern row matches a branch of the definition that holds no rule of its kind: that rule does not decide its verdict"
    );
}

#[test]
fn a_pattern_row_is_judged_through_a_reference() {
    let mini = Mini::new("row-reference");
    mini.edit(
        CONTRACT,
        "\"port\": {",
        "\"alias\": { \"$ref\": \"#/$defs/label\" },\n    \"port\": {",
    );
    mini.write(
        "conformance/scalars/alias.json",
        r#"{ "scalar_format": 1, "grammar": "alias",
  "definition": { "schema": "urn:mini:contract:endpoint", "pointer": "/$defs/alias" },
  "rules": ["0003#17"],
  "rows": [
    { "value": "abc", "verdict": "accept", "kind": "pattern" },
    { "value": "AB", "verdict": "reject", "kind": "pattern" }
  ] }
"#,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr
            .contains(", 3 scalar table(s): 7 row(s) judged, "),
        "{}",
        run.stderr
    );
}

#[test]
fn a_pattern_row_is_judged_through_the_branches_of_one_of() {
    let mini = Mini::new("row-one-of");
    mini.edit(
        CONTRACT,
        "\"port\": {",
        "\"choice\": { \"oneOf\": [{ \"type\": \"string\", \"pattern\": \"^a$\" }, { \"$ref\": \"#/$defs/b\" }] },\n    \"b\": { \"type\": \"string\", \"pattern\": \"^b$\" },\n    \"port\": {",
    );
    mini.write(
        "conformance/scalars/choice.json",
        r#"{ "scalar_format": 1, "grammar": "choice",
  "definition": { "schema": "urn:mini:contract:endpoint", "pointer": "/$defs/choice" },
  "rules": ["0003#19"],
  "rows": [
    { "value": "a", "verdict": "accept", "kind": "pattern" },
    { "value": "b", "verdict": "accept", "kind": "pattern" },
    { "value": "c", "verdict": "reject", "kind": "pattern" }
  ] }
"#,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr
            .contains(", 3 scalar table(s): 8 row(s) judged, "),
        "{}",
        run.stderr
    );
}

#[test]
fn a_bound_at_no_place_of_the_input_is_red() {
    let mini = Mini::new("bound");
    mini.edit(&format!("{VECTOR_DIR}/semantic.json"), "\"seen_red\": null,", "\"seen_red\": null, \"bound\": { \"constant\": \"max_endpoint\", \"offset\": 1, \"at\": \"/input/host\" },");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-9: /bound/at: `/input/host` is no place of the vector's input or steps"
    );
}

#[test]
fn a_vector_with_input_and_steps_is_red() {
    let mini = Mini::new("steps");
    mini.edit(&format!("{VECTOR_DIR}/semantic.json"), "\"seen_red\": null,", "\"seen_red\": null, \"steps\": [{ \"operation\": \"endpoint.canonical\", \"input\": { \"endpoint\": \"https://a.example\" }, \"expect\": { \"outcome\": \"accepted\" } }],");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-9: a vector holds `input` and `expect`, or `steps`, and not both"
    );
}

// Lint rule 11 (a): provisional vectors.

#[test]
fn a_provisional_vector_whose_contested_member_is_written_is_red() {
    let mini = Mini::new("provisional-written");
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "\"canonical\": \"unset\"",
        "\"canonical\": \"https://b.example\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/provisional.json: lint-11a: expect/canonical: the contested member of `B1` is written: it holds `unset`, and no guess"
    );
}

#[test]
fn a_provisional_vector_without_its_contested_member_is_red() {
    let mini = Mini::new("provisional-absent");
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        ", \"canonical\": \"unset\"",
        "",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/provisional.json: lint-11a: the vector waits for `B1`, and its expect holds no member whose property carries `x-provisional` `B1`: the contested member is present and `unset`"
    );
}

#[test]
fn unset_outside_a_provisional_vector_is_judged_by_the_schema() {
    // The decision named is not the one the property waits for: the
    // member is judged as written, and `unset` is outside its enumeration.
    let mini = Mini::new("unset-elsewhere");
    mini.edit(
        &format!("{VECTOR_DIR}/semantic.json"),
        "\"outcome\": \"refused\"",
        "\"outcome\": \"unset\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /expect/outcome: `enum`: a value outside the enumeration"
    );
}

// What leaves nothing judged.

#[test]
fn a_repository_without_conformance_is_exit_2() {
    let mini = Mini::new("no-conformance");
    fs::rename(mini.root.join("conformance"), mini.base.join("conformance")).expect("moved aside");
    let run = mini.check_unindexed();
    assert_eq!(run.code, Some(2), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert!(
        run.stderr.contains("conformance/ is not a directory"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_lint_without_openssl_is_exit_2_never_a_pass() {
    let mini = Mini::new("no-openssl");
    mini.index();
    let empty = mini.base.join("tmp");
    let run = mini.run("check", empty.as_os_str());
    assert_eq!(run.code, Some(2), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert!(
        run.stderr.contains("openssl is not on the PATH"),
        "{}",
        run.stderr
    );
}

#[test]
fn the_repository_tree_passes() {
    // The lint the gate runs, on the tree as committed: the format files
    // validate, the schemas keep the profile, and the index is current.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new(env!("CARGO_BIN_EXE_equipage-conformance"))
        .arg("check")
        .current_dir(&root)
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Lint rule 6: the registries, the codes of the vectors, the host tables.

const ERRORS: &str = "crates/equipage-contract/registry/errors.json";
const CONSTANTS: &str = "crates/equipage-contract/registry/constants.json";
const CONTRACTS: &str = "crates/equipage-contract/registry/contracts.json";

/// The line of a published file that holds `needle`, exactly one.
fn line_of(mini: &Mini, path: &str, needle: &str) -> String {
    let text = mini.read(path);
    let lines: Vec<&str> = text.lines().filter(|line| line.contains(needle)).collect();
    assert_eq!(lines.len(), 1, "{path}: `{needle}`: {lines:#?}");
    lines[0].to_string()
}

#[test]
fn a_code_missing_from_the_published_registry_is_red_alone() {
    let mini = Mini::new("registry-code-missing");
    let line = line_of(&mini, ERRORS, "\"code\": \"state_locked\"");
    mini.edit(ERRORS, &format!("{line}\n"), "");
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/registry/errors.json: lint-6: /codes: `state_locked` is in the crate and not in the published registry"
    );
}

#[test]
fn a_code_the_crate_does_not_hold_is_red_alone() {
    let mini = Mini::new("registry-code-extra");
    let line = line_of(&mini, ERRORS, "\"code\": \"state_locked\"");
    let extra = line.replace("\"state_locked\"", "\"state_unlocked\"");
    mini.edit(ERRORS, &format!("{line}\n"), &format!("{line}\n{extra}\n"));
    let finding = one(&mini.check());
    assert!(
        finding.starts_with("crates/equipage-contract/registry/errors.json: lint-6: /codes/")
            && finding
                .ends_with(": `state_unlocked` is in the published registry and not in the crate"),
        "{finding}"
    );
}

#[test]
fn a_member_of_a_published_code_that_differs_is_red() {
    let mini = Mini::new("registry-code-class");
    let line = line_of(&mini, ERRORS, "\"code\": \"redirect_refused\"");
    let changed = line.replace("\"class\": \"host\"", "\"class\": \"refusal\"");
    mini.edit(ERRORS, &line, &changed);
    let finding = one(&mini.check());
    assert!(
        finding.ends_with(
            ": `redirect_refused`: the member `class` is \"refusal\"; the crate gives \"host\""
        ),
        "{finding}"
    );
}

#[test]
fn an_emitter_set_that_differs_on_the_published_side_is_red() {
    let mini = Mini::new("registry-emitter-set");
    let line = line_of(&mini, ERRORS, "\"code\": \"document_too_large\"");
    let changed = line.replace(
        "\"emitter\": [\"core\", \"state-layer\"]",
        "\"emitter\": [\"core\"]",
    );
    assert_ne!(changed, line, "the published set of `document_too_large`");
    mini.edit(ERRORS, &line, &changed);
    let finding = one(&mini.check());
    assert!(
        finding.ends_with(
            ": `document_too_large`: the member `emitter` is [\"core\"]; the crate gives [\"core\", \"state-layer\"]"
        ),
        "{finding}"
    );
}

#[test]
fn a_pending_refusal_the_crate_does_not_hold_is_red() {
    let mini = Mini::new("registry-pending");
    mini.edit(
        ERRORS,
        "\"pending\": []",
        "\"pending\": [\n    { \"pending\": \"usage\", \"decision\": \"B1\", \"refusal\": \"the usage refusal\", \"rules\": [\"0001#3.4\"], \"entries\": [] }\n  ]",
    );
    let finding = one(&mini.check());
    assert!(
        finding.starts_with("crates/equipage-contract/registry/errors.json: lint-6: /pending/")
            && finding.ends_with(": `usage` is in the published registry and not in the crate"),
        "{finding}"
    );
}

#[test]
fn a_vocabulary_word_removed_or_added_on_the_published_side_is_red() {
    let mini = Mini::new("registry-vocabulary-removed");
    mini.edit(
        CONSTANTS,
        "\"high\", \"xhigh\", \"max\"",
        "\"high\", \"max\"",
    );
    let finding = one(&mini.check());
    assert!(
        finding.ends_with(": `effort`: the member `words` is [\"none\", \"minimal\", \"low\", \"medium\", \"high\", \"max\"]; the crate gives [\"none\", \"minimal\", \"low\", \"medium\", \"high\", \"xhigh\", \"max\"]"),
        "{finding}"
    );
    let mini = Mini::new("registry-vocabulary-added");
    mini.edit(
        CONSTANTS,
        "\"words\": [\"public\", \"private\"]",
        "\"words\": [\"public\", \"private\", \"internal\"]",
    );
    let finding = one(&mini.check());
    assert!(
        finding.contains(": `network`: the member `words` is "),
        "{finding}"
    );
}

#[test]
fn a_constant_changed_or_missing_on_the_published_side_is_red() {
    let mini = Mini::new("registry-constant-changed");
    mini.edit(CONSTANTS, "\"value\": 131072", "\"value\": 131073");
    let finding = one(&mini.check());
    assert!(
        finding.ends_with(
            ": `bundle_max_bytes`: the member `value` is 131073; the crate gives 131072"
        ),
        "{finding}"
    );
    let mini = Mini::new("registry-constant-missing");
    let line = line_of(&mini, CONSTANTS, "\"name\": \"clock_tolerance_seconds\"");
    mini.edit(CONSTANTS, &format!("{line}\n"), "");
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/registry/constants.json: lint-6: /constants: `clock_tolerance_seconds` is in the crate and not in the published registry"
    );
}

#[test]
fn an_evolution_row_or_a_contract_code_missing_on_the_published_side_is_red() {
    let mini = Mini::new("registry-evolution");
    let line = line_of(&mini, CONTRACTS, "\"meets\": \"format-w-plus-1-known\"");
    mini.edit(CONTRACTS, &format!("{line}\n"), "");
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/registry/contracts.json: lint-6: /evolution: `state_format 1 format-w-plus-1-known` is in the crate and not in the published registry"
    );
    let mini = Mini::new("registry-contract-code");
    let line = line_of(
        &mini,
        CONTRACTS,
        "\"contract\": \"equipage.consent/1\", \"record\"",
    );
    let changed = line.replace("\"codes\": [\"consent_required\"]", "\"codes\": []");
    mini.edit(CONTRACTS, &line, &changed);
    let finding = one(&mini.check());
    assert!(
        finding.ends_with(": `equipage.consent/1`: the member `codes` is []; the crate gives [\"consent_required\"]"),
        "{finding}"
    );
}

#[test]
fn a_missing_published_file_or_a_table_the_crate_does_not_hold_is_red() {
    let mini = Mini::new("registry-missing");
    fs::rename(
        mini.root.join(CONTRACTS),
        mini.base.join("tmp").join("contracts.json"),
    )
    .expect("moved aside");
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/registry/contracts.json: lint-6: the published form of the registry is missing: nothing of it is compared with the crate"
    );
    let mini = Mini::new("registry-table");
    mini.edit(
        ERRORS,
        "\"registry_format\": 1,",
        "\"registry_format\": 1, \"aliases\": [],",
    );
    assert_eq!(
        one(&mini.check()),
        "crates/equipage-contract/registry/errors.json: lint-6: /aliases: no table of the crate is published under this name"
    );
}

const READ_INPUT: &str = r#"{
  "$id": "urn:mini:operation:state-read:input",
  "$comment": "0007#3.1 The input of state/read in the miniature.",
  "type": "object",
  "additionalProperties": false,
  "properties": {}
}
"#;

const READ_EXPECT: &str = r#"{
  "$id": "urn:mini:operation:state-read:expect",
  "$comment": "0007#3.1 The projection of state/read in the miniature: a refusal.",
  "type": "object",
  "additionalProperties": false,
  "required": ["outcome", "code", "document", "signer", "detail"],
  "properties": {
    "outcome": { "$comment": "0007#3.2 Refused.", "const": "refused" },
    "code": { "$comment": "0001#1.3 A code.", "type": "string" },
    "document": { "$comment": "0002#7.5 The kind of the document.", "oneOf": [{ "type": "null" }, { "type": "string" }] },
    "signer": { "$comment": "0002#7.5 The signer.", "oneOf": [{ "type": "null" }, { "type": "string" }] },
    "detail": { "$comment": "0002#7.5 The detail.", "oneOf": [{ "type": "null" }, { "type": "string" }, { "type": "object", "additionalProperties": false, "required": ["step", "uncertain"], "properties": { "step": { "$comment": "0006#7 The step that failed.", "type": "integer" }, "uncertain": { "$comment": "0006#7 Whether the publication is uncertain.", "type": "boolean" } } }] }
  }
}
"#;

const READ_VECTOR: &str = "conformance/vectors/state/read/basic/conflict.json";

/// A miniature with one refusal vector of `state/read`, whose expectation
/// holds `code`, `document` and `detail` as given. Its valid twin, which
/// leaves the environment unset, and its mutation entry keep lint rules 4
/// and 5 quiet.
fn with_refusal(name: &str, code: &str, document: &str, detail: &str) -> Mini {
    let mini = Mini::new(name);
    mini.write(
        "conformance/format/operations/state/read/input.schema.json",
        READ_INPUT,
    );
    mini.write(
        "conformance/format/operations/state/read/expect.schema.json",
        READ_EXPECT,
    );
    mini.write(
        READ_VECTOR,
        &format!(
            "{{\n  \"vector_format\": 1, \"id\": \"state/read/conflict\", \"kind\": \"negative\",\n  \"operation\": \"state/read\", \"layer\": \"state\",\n  \"rules\": [\"0006#13\"], \"coverage\": [], \"provisional\": null, \"requires\": [],\n  \"build\": \"test-root-1\", \"mutations\": [\"M-mini-read\"], \"seen_red\": null,\n  \"input\": {{}}, \"environment\": {{ \"LANG\": \"unset\" }},\n  \"expect\": {{ \"outcome\": \"refused\", \"code\": {code}, \"document\": {document}, \"signer\": null, \"detail\": {detail} }},\n  \"twin\": {{ \"of\": \"state/read/locked\", \"change\": {{ \"op\": \"member-added\", \"at\": \"/environment\" }}, \"follows\": [] }}\n}}\n"
        ),
    );
    mini.write(
        "conformance/vectors/state/read/basic/locked.json",
        "{\n  \"vector_format\": 1, \"id\": \"state/read/locked\", \"kind\": \"positive\",\n  \"operation\": \"state/read\", \"layer\": \"state\",\n  \"rules\": [\"0006#13\"], \"coverage\": [], \"provisional\": null, \"requires\": [],\n  \"build\": \"test-root-1\", \"mutations\": [], \"seen_red\": null,\n  \"input\": {},\n  \"expect\": { \"outcome\": \"refused\", \"code\": \"state_locked\", \"document\": null, \"signer\": null, \"detail\": null }\n}\n",
    );
    mini.write(
        "conformance/mutations/state/read/basic.json",
        "{ \"mutations_format\": 1, \"entries\": [\n  { \"id\": \"M-mini-read\", \"record_mutation\": null, \"forbidden\": \"the environment ignored\", \"reddens\": [\"state/read/conflict\"] }\n] }\n",
    );
    mini
}

#[test]
fn a_code_with_a_word_of_its_detail_passes() {
    let run = with_refusal("code-known", "\"state_conflict\"", "null", "\"behind\"").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    let run = with_refusal("code-plain", "\"state_locked\"", "null", "null").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_code_outside_the_registry_is_red() {
    let mini = with_refusal("code-unknown", "\"state_conflicting\"", "null", "null");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/code: `state_conflicting` is no code of the registry"
    );
}

#[test]
fn a_detail_outside_the_vocabulary_of_its_code_is_red() {
    let mini = with_refusal("detail-other", "\"state_conflict\"", "null", "\"ahead\"");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/detail: \"ahead\" is no word of `conflict_reason`, the detail of the code `state_conflict`"
    );
    let mini = with_refusal("detail-none", "\"state_locked\"", "null", "\"behind\"");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/detail: the code `state_locked` carries no detail, and the expectation holds \"behind\""
    );
}

#[test]
fn a_detail_or_a_document_of_answer_b2_passes_its_words_alone_and_unset_only_when_provisional() {
    for (name, code, document, detail) in [
        (
            "b2-profile",
            "\"profile_invalid\"",
            "\"profile\"",
            "\"alias-chain\"",
        ),
        (
            "b2-envelope",
            "\"envelope_invalid\"",
            "\"delegation\"",
            "\"base64url\"",
        ),
        (
            "b2-table",
            "\"signer_table_invalid\"",
            "\"root\"",
            "\"kid-duplicate\"",
        ),
        (
            "b2-state-io",
            "\"state_io\"",
            "null",
            "{ \"step\": 8, \"uncertain\": true }",
        ),
        (
            "b1-header",
            "\"header_member_invalid\"",
            "\"snapshot\"",
            "\"typ\"",
        ),
    ] {
        let run = with_refusal(name, code, document, detail).check();
        assert_eq!(run.code, Some(0), "{name}: {}{}", run.stdout, run.stderr);
    }
    let mini = with_refusal("detail-b2", "\"profile_invalid\"", "null", "\"rule-9\"");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/detail: \"rule-9\" is no word of `profile_rule`, the detail of the code `profile_invalid`"
    );
    let mini = with_refusal("detail-b1", "\"header_member_invalid\"", "null", "\"crit\"");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/detail: \"crit\" is no word of `header_required_member`, the detail of the code `header_member_invalid`"
    );
    let mini = with_refusal("detail-state-io", "\"state_io\"", "null", "\"step-6\"");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/detail: \"step-6\" is no detail of `state_io`: it is not the object `{ step, uncertain }`"
    );
    let mini = with_refusal(
        "detail-state-io-step",
        "\"state_io\"",
        "null",
        "{ \"step\": 4, \"uncertain\": false }",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/detail: { \"step\": 4, \"uncertain\": false } is no detail of `state_io`: `step` is 4, not a step of [2, 3, 6, 7, 8]"
    );
    let mini = with_refusal("document-b2", "\"expired\"", "\"payload\"", "null");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/document: `payload` is no word of `document_kind`"
    );
    let mini = with_refusal("unset-not-provisional", "\"unset\"", "null", "null");
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/code: `unset` is no code of the registry"
    );
}

const HOST_TABLE: &str = "conformance/hosts/host-a/efforts.json";

/// A host table that passes: every effort once, two refused.
fn host_table(rows_after: &str) -> String {
    format!(
        "{{\n  \"efforts_format\": 1, \"rules\": [\"0003#28\"],\n  \"absent\": {{ \"sends\": null }},\n  \"efforts\": [\n    {{ \"effort\": \"none\", \"refused\": \"effort_unsupported_by_host\" }},\n    {{ \"effort\": \"minimal\", \"refused\": \"effort_unsupported_by_host\" }},\n    {{ \"effort\": \"low\", \"sends\": \"low\" }},\n    {{ \"effort\": \"medium\", \"sends\": \"medium\" }},\n    {{ \"effort\": \"high\", \"sends\": \"high\" }},\n    {{ \"effort\": \"xhigh\", \"sends\": \"xhigh\" }},\n    {{ \"effort\": \"max\", \"sends\": \"max\" }}{rows_after}\n  ]\n}}\n"
    )
}

#[test]
fn a_host_table_that_answers_for_every_effort_passes_and_is_counted() {
    let mini = Mini::new("host-table");
    mini.write(HOST_TABLE, &host_table(""));
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains(", 1 host table(s), "), "{}", run.stderr);
}

#[test]
fn an_effort_outside_the_vocabulary_in_a_host_table_is_red() {
    let mini = Mini::new("host-table-word");
    mini.write(
        HOST_TABLE,
        &host_table(",\n    { \"effort\": \"ultra\", \"sends\": \"ultra\" }"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/hosts/host-a/efforts.json: lint-6: /efforts/7/effort: `ultra` is no word of the effort vocabulary"
    );
}

#[test]
fn an_effort_twice_or_without_a_row_in_a_host_table_is_red() {
    let mini = Mini::new("host-table-twice");
    mini.write(
        HOST_TABLE,
        &host_table(",\n    { \"effort\": \"low\", \"sends\": \"low\" }"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/hosts/host-a/efforts.json: lint-6: /efforts/7/effort: `low` has a row already: one row per effort"
    );
    let mini = Mini::new("host-table-missing");
    mini.write(
        HOST_TABLE,
        &host_table("").replace("\n    { \"effort\": \"xhigh\", \"sends\": \"xhigh\" },", ""),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/hosts/host-a/efforts.json: lint-6: /efforts: the effort `xhigh` has no row: the table answers for every effort of the vocabulary"
    );
}

#[test]
fn a_host_table_that_refuses_with_an_unknown_code_or_breaks_its_schema_is_red() {
    let mini = Mini::new("host-table-code");
    mini.write(
        HOST_TABLE,
        &host_table("").replacen("effort_unsupported_by_host", "effort_unsupported", 1),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/hosts/host-a/efforts.json: lint-6: /efforts/0/refused: `effort_unsupported` is no code of the registry"
    );
    let mini = Mini::new("host-table-other-code");
    mini.write(
        HOST_TABLE,
        &host_table("").replacen("effort_unsupported_by_host", "expired", 1),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/hosts/host-a/efforts.json: lint-6: /efforts/0/refused: `expired`, where record 0003, rule 28 has a host refuse an effort it cannot express with `effort_unsupported_by_host` alone"
    );
    let mini = Mini::new("host-table-schema");
    mini.write(
        HOST_TABLE,
        &host_table("").replace("\"absent\": { \"sends\": null }", "\"absent\": {}"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/hosts/host-a/efforts.json: lint-1: /absent: `required`: the member `sends` is missing"
    );
}

// Lint rule 12: the bounds.

/// The semantic vector of the miniature with a bound and, when given, a
/// `key` in its input.
fn with_bound(name: &str, key: &str, bound: &str) -> Mini {
    let mini = Mini::new(name);
    let path = format!("{VECTOR_DIR}/semantic.json");
    mini.edit(
        &path,
        "\"seen_red\": null,",
        &format!("\"seen_red\": null, \"bound\": {bound},"),
    );
    if !key.is_empty() {
        // The twins of `semantic` and `bad-scheme` hold the same key: the
        // bound is the one thing judged.
        for file in [path.as_str(), ACCEPTED_FILE, BAD_FILE] {
            mini.edit(
                file,
                "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
                &format!("\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {key} }}"),
            );
        }
    }
    mini
}

#[test]
fn a_boundary_vector_at_the_length_its_constant_and_offset_give_passes() {
    for (name, key, bound) in [
        (
            "bound-string",
            "",
            r#"{ "constant": "endpoint_input_max_bytes", "offset": -1004, "at": "/input/endpoint" }"#,
        ),
        (
            "bound-b64u",
            r#"{ "b64u": "AAA" }"#,
            r#"{ "constant": "signature_bytes_es384", "offset": -94, "at": "/input/key" }"#,
        ),
        (
            "bound-assemble",
            r#"{ "assemble": "carrier", "sha384": "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000", "len": 131073 }"#,
            r#"{ "constant": "bundle_max_bytes", "offset": 1, "at": "/input/key" }"#,
        ),
    ] {
        let run = with_bound(name, key, bound).check();
        assert_eq!(run.code, Some(0), "{name}: {}{}", run.stdout, run.stderr);
        assert!(
            run.stderr.contains(", 1 bound(s) measured; "),
            "{name}: {}",
            run.stderr
        );
    }
}

#[test]
fn a_boundary_vector_one_byte_off_its_constant_and_offset_is_red() {
    let mini = with_bound(
        "bound-off-string",
        "",
        r#"{ "constant": "endpoint_input_max_bytes", "offset": -1005, "at": "/input/endpoint" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /input/endpoint: measures 20 byte(s); the constant `endpoint_input_max_bytes` (1024) plus the offset -1005 gives 19"
    );
    let mini = with_bound(
        "bound-off-b64u",
        r#"{ "b64u": "AAA" }"#,
        r#"{ "constant": "signature_bytes_es384", "offset": -95, "at": "/input/key" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /input/key: measures 2 byte(s); the constant `signature_bytes_es384` (96) plus the offset -95 gives 1"
    );
    let mini = with_bound(
        "bound-off-assemble",
        r#"{ "assemble": "carrier", "sha384": "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000", "len": 131072 }"#,
        r#"{ "constant": "bundle_max_bytes", "offset": 1, "at": "/input/key" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /input/key: measures 131072 byte(s); the constant `bundle_max_bytes` (131072) plus the offset 1 gives 131073"
    );
}

#[test]
fn a_bound_on_a_constant_that_is_no_length_in_bytes_is_red() {
    for (name, constant, said) in [
        (
            "bound-characters",
            "resource_label_max_characters",
            "/bound/constant: `resource_label_max_characters` counts characters, in a unit that waits for R3: no length is measured against it",
        ),
        (
            "bound-seconds",
            "clock_tolerance_seconds",
            "/bound/constant: `clock_tolerance_seconds` counts seconds, and a bound measures a length in bytes",
        ),
        (
            "bound-list",
            "algorithms",
            "/bound/constant: `algorithms` is a list, and a bound measures a length in bytes",
        ),
        (
            "bound-unknown",
            "max_endpoint",
            "/bound/constant: `max_endpoint` is no constant of the registry",
        ),
    ] {
        let mini = with_bound(
            name,
            "",
            &format!(r#"{{ "constant": "{constant}", "offset": 0, "at": "/input/endpoint" }}"#),
        );
        assert_eq!(
            one(&mini.check()),
            format!("conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: {said}"),
            "{name}"
        );
    }
}

#[test]
fn a_bound_inside_a_byte_input_is_red() {
    // The text of a `b64u` is three characters, its bytes two: a bound
    // that names the text would pass at the wrong length.
    let mini = with_bound(
        "bound-inside-b64u",
        r#"{ "b64u": "AAA" }"#,
        r#"{ "constant": "signature_bytes_es384", "offset": -93, "at": "/input/key/b64u" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /bound/at: `/input/key/b64u` lies inside the byte input `/input/key`: a bound names the whole input and measures its bytes"
    );
    let mini = with_bound(
        "bound-inside-assemble",
        r#"{ "assemble": "carrier", "sha384": "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000", "len": 1 }"#,
        r#"{ "constant": "bundle_max_bytes", "offset": 0, "at": "/input/key/len" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /bound/at: `/input/key/len` lies inside the byte input `/input/key`: a bound names the whole input and measures its bytes"
    );
}

#[test]
fn an_absent_effort_that_sends_a_setting_or_refuses_is_red() {
    for (name, absent) in [
        ("host-table-absent-sends", "{ \"sends\": \"off\" }"),
        (
            "host-table-absent-refused",
            "{ \"refused\": \"effort_unsupported_by_host\" }",
        ),
    ] {
        let mini = Mini::new(name);
        mini.write(
            HOST_TABLE,
            &host_table("").replace(
                "\"absent\": { \"sends\": null }",
                &format!("\"absent\": {absent}"),
            ),
        );
        let findings = red(&mini.check());
        assert!(
            findings.iter().all(|finding| finding
                .starts_with("conformance/hosts/host-a/efforts.json: lint-1: /absent")),
            "{name}: {findings:#?}"
        );
    }
}

// Lint rule 4: twins, clear-file share.

const SEMANTIC_FILE: &str = "conformance/vectors/endpoint.canonical/basic/semantic.json";
const BAD_FILE: &str = "conformance/vectors/endpoint.canonical/basic/bad-scheme.json";
const ACCEPTED_FILE: &str = "conformance/vectors/endpoint.canonical/basic/accepted.json";

#[test]
fn a_negative_without_a_twin_is_red() {
    let mini = Mini::new("no-twin");
    mini.edit(SEMANTIC_FILE, ",\n  \"twin\": { \"of\": \"endpoint/basic/accepted\", \"change\": { \"op\": \"member-added\", \"at\": \"/environment\" }, \"follows\": [] }", "");
    assert_eq!(
        one(&mini.check()),
        format!("{SEMANTIC_FILE}: lint-4: a negative names one valid twin (`twin`)")
    );
}

#[test]
fn a_positive_that_names_a_twin_is_red() {
    let mini = Mini::new("positive-twin");
    mini.edit(ACCEPTED_FILE, "\"mutations\": [],", "\"mutations\": [], \"twin\": { \"of\": \"endpoint/basic/semantic\", \"change\": { \"op\": \"member-removed\", \"at\": \"/environment\" }, \"follows\": [] },");
    assert_eq!(
        one(&mini.check()),
        format!(
            "{ACCEPTED_FILE}: lint-4: a positive vector names no twin: only a negative or an order vector has one"
        )
    );
}

#[test]
fn a_negative_with_two_twins_is_red() {
    let mini = Mini::new("negative-two-twins");
    mini.edit(SEMANTIC_FILE, "\"twin\": {", "\"twin\": [{ \"of\": \"endpoint/basic/accepted\", \"change\": { \"op\": \"member-added\", \"at\": \"/environment/LC_ALL\" }, \"follows\": [] }, {");
    mini.edit(SEMANTIC_FILE, "\"follows\": [] }\n", "\"follows\": [] }]\n");
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: a negative names one valid twin, not two: two twins are an order vector's"
        )
    );
}

#[test]
fn a_second_difference_outside_the_declared_dependents_is_red() {
    let mini = Mini::new("second-difference");
    mini.edit(
        SEMANTIC_FILE,
        "\"https://a.example/v1\"",
        "\"https://a.example/v2\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /input/endpoint: a second difference from `endpoint/basic/accepted`, outside the declared change and its dependents"
        )
    );
}

#[test]
fn a_second_difference_in_a_clear_file_is_red() {
    let mini = Mini::new("second-difference-file");
    mini.write(
        "conformance/payloads/endpoint-other.json",
        "{ \"endpoint\": \"b.example\" }\n",
    );
    mini.edit(
        SEMANTIC_FILE,
        "payloads/endpoint-good.json",
        "payloads/endpoint-other.json",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: `payloads/endpoint-other.json` /endpoint: a second difference from `endpoint/basic/accepted`, outside the declared change and its dependents"
        )
    );
}

/// The two inputs of `semantic` and `accepted` given a byte input
/// `assemble` whose digest differs.
fn assembled_inputs(mini: &Mini, follows: &str) {
    let key = |digit: char| {
        format!(
            "\"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"carrier\", \"sha384\": \"{}\", \"len\": 10 }} }}",
            digit.to_string().repeat(96)
        )
    };
    mini.edit(
        SEMANTIC_FILE,
        "\"endpoint\": \"https://a.example/v1\" }",
        &key('a'),
    );
    mini.edit(
        ACCEPTED_FILE,
        "\"endpoint\": \"https://a.example/v1\" }",
        &key('b'),
    );
    mini.edit(
        BAD_FILE,
        "\"endpoint\": \"https://a.example/v1\" }",
        &key('b'),
    );
    mini.edit(SEMANTIC_FILE, "\"follows\": []", follows);
}

#[test]
fn a_dependent_neither_recomputable_nor_declared_is_red() {
    let mini = Mini::new("dependent-undeclared");
    assembled_inputs(&mini, "\"follows\": []");
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /input/key/sha384: a dependent neither recomputable nor declared in `follows`"
        )
    );
}

#[test]
fn an_assembled_dependent_declared_is_red_before_the_recipe_share() {
    let mini = Mini::new("dependent-assembled");
    assembled_inputs(&mini, "\"follows\": [\"digest-recomputed\"]");
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /input/key/sha384: `digest-recomputed` is declared, and the digest and the length of assembled bytes are recomputed by the recipe share (#54), not here"
        )
    );
}

/// The SHA-384 of `bytes`, from the `openssl` of the `PATH`.
fn openssl_sha384(mini: &Mini, name: &str, bytes: &[u8]) -> String {
    let path = mini.base.join(name);
    fs::write(&path, bytes).expect("preimage written");
    let output = Command::new("openssl")
        .args(["dgst", "-sha384", "-r"])
        .arg(&path)
        .output()
        .expect("openssl runs");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("UTF-8")[..96].to_string()
}

/// `semantic` and its twin `accepted` each name a payload of their own in
/// `clear` and hold its digest in their input, declared as a derived value:
/// `semantic`'s change is in its payload, the digest its dependent.
fn derived_inputs(mini: &Mini, follows: &str) {
    for (name, file, vector) in [
        ("one", "payloads/one.json", SEMANTIC_FILE),
        ("two", "payloads/two.json", ACCEPTED_FILE),
        ("two", "payloads/two.json", BAD_FILE),
    ] {
        let content = format!("{{ \"endpoint\": \"{name}.example\" }}\n");
        mini.write(&format!("conformance/{file}"), &content);
        let digest = openssl_sha384(mini, &format!("{name}.bin"), content.as_bytes());
        mini.edit(
            vector,
            "\"endpoint\": \"https://a.example/v1\" }",
            &format!("\"endpoint\": \"{digest}\" }}"),
        );
        let (last, clear) = if vector == BAD_FILE {
            (
                "\"fails_at\": \"/endpoint\" }]",
                "\"fails_at\": \"/endpoint\" }",
            )
        } else {
            (
                "\"schema\": \"urn:mini:contract:endpoint\" }]",
                "\"schema\": \"urn:mini:contract:endpoint\" }",
            )
        };
        mini.edit(
            vector,
            last,
            &format!(
                "{clear}, {{ \"file\": \"{file}\", \"schema\": \"urn:mini:contract:endpoint\" }}]"
            ),
        );
        if vector != BAD_FILE {
            mini.edit(
                vector,
                "\"seen_red\": null,",
                &format!("\"seen_red\": null, \"derived\": [{{ \"derivation\": \"payload-sha384\", \"at\": \"/input/endpoint\", \"parts\": [{{ \"file\": \"{file}\" }}] }}],"),
            );
        }
    }
    mini.edit(
        SEMANTIC_FILE,
        "\n  \"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini.edit(
        SEMANTIC_FILE,
        "{ \"op\": \"member-added\", \"at\": \"/environment\" }",
        "{ \"op\": \"member-set\", \"file\": \"payloads/one.json\", \"at\": \"/endpoint\" }",
    );
    mini.edit(SEMANTIC_FILE, "\"follows\": []", follows);
}

#[test]
fn a_recomputed_dependent_declared_passes() {
    let mini = Mini::new("dependent-recomputed");
    derived_inputs(&mini, "\"follows\": [\"digest-recomputed\"]");
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(
            "2 twin pair(s) compared, 2 mutation entr(y/ies), 2 derived value(s) recomputed)"
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn a_recomputed_dependent_not_declared_is_red() {
    let mini = Mini::new("dependent-not-declared");
    derived_inputs(&mini, "\"follows\": []");
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /input/endpoint: a derived value the change recomputes, and `follows` does not declare `digest-recomputed`"
        )
    );
}

#[test]
fn a_derived_value_its_twin_does_not_declare_is_a_second_difference() {
    let mini = Mini::new("dependent-one-side");
    derived_inputs(&mini, "\"follows\": [\"digest-recomputed\"]");
    mini.edit(
        ACCEPTED_FILE,
        " \"derived\": [{ \"derivation\": \"payload-sha384\", \"at\": \"/input/endpoint\", \"parts\": [{ \"file\": \"payloads/two.json\" }] }],",
        "",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: /input/endpoint: a second difference from `endpoint/basic/accepted`, outside the declared change and its dependents")),
        "{lines:#?}"
    );
}

#[test]
fn a_dependent_declared_that_nothing_needs_is_red() {
    let mini = Mini::new("follows-unused");
    mini.edit(
        SEMANTIC_FILE,
        "\"follows\": []",
        "\"follows\": [\"length-updated\"]",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /follows: `length-updated` is declared, and no dependent of that kind differs"
        )
    );
}

#[test]
fn a_declared_change_that_is_not_the_difference_is_red() {
    let mini = Mini::new("change-not-there");
    mini.edit(
        SEMANTIC_FILE,
        "\"op\": \"member-added\"",
        "\"op\": \"member-removed\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the declared change `member-removed` at `/environment` is not what tells the vector from `endpoint/basic/accepted` there"
        )
    );
}

#[test]
fn a_declared_value_the_vector_does_not_hold_is_red() {
    let mini = Mini::new("change-value");
    mini.edit(
        BAD_FILE,
        "\"value\": \"a-b.example\"",
        "\"value\": \"x-y.example\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{BAD_FILE}: lint-4: /twin: /change/value: the vector holds another value at `/endpoint`"
        )
    );
}

#[test]
fn a_changed_file_the_vector_does_not_name_is_red() {
    let mini = Mini::new("change-file");
    mini.edit(
        BAD_FILE,
        "\"file\": \"payloads/endpoint-bad.json\", \"at\"",
        "\"file\": \"payloads/endpoint-good.json\", \"at\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{BAD_FILE}: lint-4: /twin: /change/file: `payloads/endpoint-good.json` is no clear file the vector names in `clear`"
        )
    );
}

#[test]
fn a_change_of_the_recipe_share_is_red() {
    let mini = Mini::new("change-recipe");
    mini.edit(
        SEMANTIC_FILE,
        "\"op\": \"member-added\"",
        "\"op\": \"signer-removed\", \"signer\": \"org-a-signer-2\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the change `signer-removed` is of the recipe share of lint rule 4, judged once the recipe schema and the oracle exist (#54): no vector carries it before"
        )
    );
}

#[test]
fn a_twin_that_names_no_vector_is_red() {
    let mini = Mini::new("twin-missing");
    mini.edit(
        SEMANTIC_FILE,
        "\"of\": \"endpoint/basic/accepted\"",
        "\"of\": \"endpoint/basic/missing\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!("{SEMANTIC_FILE}: lint-4: /twin/of: `endpoint/basic/missing` is no vector")
    );
}

#[test]
fn the_twin_of_a_negative_that_is_not_valid_is_red() {
    let mini = Mini::new("twin-negative");
    mini.edit(
        SEMANTIC_FILE,
        "\"of\": \"endpoint/basic/accepted\"",
        "\"of\": \"endpoint/basic/bad-scheme\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin/of: `endpoint/basic/bad-scheme` is a negative vector: the twin of a negative is valid, a positive or a limit"
        )
    );
}

const ORDER_FILE: &str = "conformance/vectors/endpoint.canonical/basic/both.json";

/// Adds `both`, an order vector of the two faults of `bad-scheme` and
/// `semantic`, its twins, and its mutation entry.
fn with_order(mini: &Mini) {
    mini.write(
        ORDER_FILE,
        &vector(
            "both",
            "order",
            "schema",
            "null",
            r#""mutations": ["M-mini-both"],
  "input": { "endpoint": "https://a.example/v1" },
  "environment": { "LANG": "unset" },
  "expect": { "outcome": "refused" },
  "clear": [{ "file": "payloads/endpoint-bad.json", "schema": "urn:mini:contract:endpoint", "fails_at": "/endpoint" }],
  "twin": [
    { "of": "endpoint/basic/bad-scheme", "change": { "op": "member-added", "at": "/environment" }, "follows": [] },
    { "of": "endpoint/basic/semantic", "change": { "op": "member-set", "file": "payloads/endpoint-bad.json", "at": "/endpoint" }, "follows": [] }
  ]"#,
        ),
    );
    mini.edit(
        MUTATION_SHARD,
        "\n] }",
        ",\n  { \"id\": \"M-mini-both\", \"record_mutation\": null, \"forbidden\": \"the checks in the other order\", \"reddens\": [\"endpoint/basic/both\"] }\n] }",
    );
}

#[test]
fn an_order_vector_with_its_two_twins_passes() {
    let mini = Mini::new("order");
    with_order(&mini);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr
            .contains("; 4 twin pair(s) compared, 3 mutation entr(y/ies), "),
        "{}",
        run.stderr
    );
}

#[test]
fn an_order_vector_with_one_twin_is_red() {
    let mini = Mini::new("order-one-twin");
    with_order(&mini);
    mini.edit(ORDER_FILE, "\"twin\": [\n    { \"of\": \"endpoint/basic/bad-scheme\", \"change\": { \"op\": \"member-added\", \"at\": \"/environment\" }, \"follows\": [] },\n    {", "\"twin\": {");
    mini.edit(ORDER_FILE, "\"follows\": [] }\n  ]", "\"follows\": [] }");
    assert_eq!(
        one(&mini.check()),
        format!(
            "{ORDER_FILE}: lint-4: an order vector names two twins, each a negative of one of its two faults"
        )
    );
}

#[test]
fn a_twin_of_an_order_vector_that_is_valid_is_red() {
    let mini = Mini::new("order-valid-twin");
    with_order(&mini);
    mini.edit(
        ORDER_FILE,
        "\"of\": \"endpoint/basic/bad-scheme\"",
        "\"of\": \"endpoint/basic/accepted\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{ORDER_FILE}: lint-4: /twin/0/of: `endpoint/basic/accepted` is a positive vector: each twin of an order vector is a negative of one of its faults, never valid and never holding both"
        )
    );
}

#[test]
fn a_twin_of_an_order_vector_without_a_valid_twin_is_red() {
    let mini = Mini::new("order-twin-twin");
    with_order(&mini);
    mini.edit(
        BAD_FILE,
        "\"of\": \"endpoint/basic/accepted\"",
        "\"of\": \"endpoint/basic/provisional\"",
    );
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "\"positive\"",
        "\"negative\"",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{ORDER_FILE}: lint-4: /twin/0/of: `endpoint/basic/bad-scheme` names no valid twin of its own: each twin of an order vector has one")),
        "{lines:#?}"
    );
}

#[test]
fn two_twins_of_an_order_vector_at_one_place_are_red() {
    let mini = Mini::new("order-one-place");
    with_order(&mini);
    mini.edit(
        ORDER_FILE,
        "{ \"op\": \"member-set\", \"file\": \"payloads/endpoint-bad.json\", \"at\": \"/endpoint\" }",
        "{ \"op\": \"member-added\", \"at\": \"/environment\" }",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{ORDER_FILE}: lint-4: /twin/1/change: the place of the other twin's change: the two twins of an order vector each take away another fault")),
        "{lines:#?}"
    );
}

// Lint rule 5: mutations.

#[test]
fn a_mutation_entry_that_names_a_vector_which_does_not_cite_it_is_red() {
    let mini = Mini::new("entry-not-cited");
    mini.edit(
        MUTATION_SHARD,
        "\"reddens\": [\"endpoint/basic/bad-scheme\"]",
        "\"reddens\": [\"endpoint/basic/bad-scheme\", \"endpoint/basic/accepted\"]",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{MUTATION_SHARD}: lint-5: /entries/0/reddens/1: the entry `M-mini-dash-accepted` reddens `endpoint/basic/accepted`, which does not cite it in its mutations"
        )
    );
}

#[test]
fn a_vector_that_cites_an_entry_which_does_not_name_it_is_red() {
    let mini = Mini::new("cited-not-named");
    mini.edit(
        ACCEPTED_FILE,
        "\"mutations\": []",
        "\"mutations\": [\"M-mini-dash-accepted\"]",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{ACCEPTED_FILE}: lint-5: /mutations/0: the vector cites `M-mini-dash-accepted`, whose entry in {MUTATION_SHARD} does not name it in `reddens`"
        )
    );
}

#[test]
fn a_vector_that_cites_no_entry_of_any_shard_is_red() {
    let mini = Mini::new("cited-missing");
    mini.edit(
        ACCEPTED_FILE,
        "\"mutations\": []",
        "\"mutations\": [\"M-mini-nothing\"]",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{ACCEPTED_FILE}: lint-5: /mutations/0: `M-mini-nothing` is no entry of a shard under mutations/"
        )
    );
}

#[test]
fn a_negative_that_cites_no_entry_is_red() {
    let mini = Mini::new("negative-no-entry");
    mini.edit(
        SEMANTIC_FILE,
        "\"mutations\": [\"M-mini-environment-ignored\"]",
        "\"mutations\": []",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!(
            "{SEMANTIC_FILE}: lint-5: a negative vector cites one entry of a mutation list or more"
        )),
        "{lines:#?}"
    );
}

#[test]
fn an_entry_that_reddens_no_vector_is_red() {
    let mini = Mini::new("entry-no-vector");
    mini.edit(
        MUTATION_SHARD,
        "\"reddens\": [\"endpoint/basic/semantic\"]",
        "\"reddens\": [\"endpoint/basic/semantic\", \"endpoint/basic/missing\"]",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{MUTATION_SHARD}: lint-5: /entries/1/reddens/1: `endpoint/basic/missing` is no vector"
        )
    );
}

#[test]
fn two_entries_of_one_identifier_are_red() {
    let mini = Mini::new("entry-twice");
    let other = "conformance/mutations/endpoint.canonical/other.json";
    mini.write(
        other,
        "{ \"mutations_format\": 1, \"entries\": [\n  { \"id\": \"M-mini-dash-accepted\", \"record_mutation\": null, \"forbidden\": \"again\", \"reddens\": [\"endpoint/basic/bad-scheme\"] }\n] }\n",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{other}: lint-5: /entries/0/id: the entry `M-mini-dash-accepted` is also an entry of {MUTATION_SHARD}: an identifier is unique across the shards"
        )
    );
}

#[test]
fn a_shard_outside_its_path_is_red() {
    let mini = Mini::new("shard-path");
    let other = "conformance/mutations/basic.json";
    mini.write(other, &mini.read(MUTATION_SHARD));
    fs::rename(mini.root.join(MUTATION_SHARD), mini.base.join("basic.json")).expect("moved aside");
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{other}: lint-5: a file under mutations/ that is not mutations/<operation>/<group>.json, <operation> one of the closed list")),
        "{lines:#?}"
    );
}

// Lint rule 7: permutation siblings, vector share.

const SIBLING_FILE: &str = "conformance/vectors/endpoint.canonical/basic/accepted-sibling.json";

/// Adds `accepted-sibling`, the sibling of `accepted` in the other order.
fn with_sibling(mini: &Mini) {
    mini.write(
        SIBLING_FILE,
        &vector(
            "accepted-sibling",
            "positive",
            "semantic",
            "null",
            r#""mutations": [],
  "input": { "endpoint": "https://a.example/v1" },
  "expect": { "outcome": "accepted", "canonical": "https://a.example/v1" },
  "permutation_of": "endpoint/basic/accepted""#,
        ),
    );
    mini.edit(
        ACCEPTED_FILE,
        "\"mutations\": [],",
        "\"mutations\": [], \"permutation_of\": \"endpoint/basic/accepted-sibling\",",
    );
}

#[test]
fn reciprocal_siblings_of_one_expect_pass() {
    let mini = Mini::new("siblings");
    with_sibling(&mini);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_permutation_that_is_not_reciprocal_is_red() {
    let mini = Mini::new("siblings-one-way");
    with_sibling(&mini);
    mini.edit(
        ACCEPTED_FILE,
        " \"permutation_of\": \"endpoint/basic/accepted-sibling\",",
        "",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SIBLING_FILE}: lint-7: /permutation_of: `endpoint/basic/accepted` does not name this vector back: `permutation_of` is reciprocal"
        )
    );
}

#[test]
fn siblings_of_two_expects_are_red() {
    let mini = Mini::new("siblings-expect");
    with_sibling(&mini);
    mini.edit(
        SIBLING_FILE,
        "\"canonical\": \"https://a.example/v1\"",
        "\"canonical\": \"https://a.example/v2\"",
    );
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert!(
        lines.contains(&format!("{SIBLING_FILE}: lint-7: /permutation_of: `endpoint/basic/accepted` holds another `expect`: two siblings in the other order hold the same")),
        "{lines:#?}"
    );
}

#[test]
fn a_vector_that_is_its_own_sibling_is_red() {
    let mini = Mini::new("sibling-self");
    mini.edit(
        ACCEPTED_FILE,
        "\"mutations\": [],",
        "\"mutations\": [], \"permutation_of\": \"endpoint/basic/accepted\",",
    );
    assert_eq!(
        one(&mini.check()),
        format!("{ACCEPTED_FILE}: lint-7: /permutation_of: a vector is not its own sibling")
    );
}

#[test]
fn a_sibling_that_is_no_vector_is_red() {
    let mini = Mini::new("sibling-missing");
    mini.edit(
        ACCEPTED_FILE,
        "\"mutations\": [],",
        "\"mutations\": [], \"permutation_of\": \"endpoint/basic/missing\",",
    );
    assert_eq!(
        one(&mini.check()),
        format!("{ACCEPTED_FILE}: lint-7: /permutation_of: `endpoint/basic/missing` is no vector")
    );
}

// Lint rule 8: derivations, on the four vectors of record 0003, rule 17.
// They land in the tree with `build.json` (#54); until then they live here.

const SLUG_DIR: &str = "conformance/vectors/id.slug/slug";
const SLUG_SHARD: &str = "conformance/mutations/id.slug/slug.json";
const DERIVATIONS: &str = "conformance/format/derivations.json";

/// One vector of `id.slug`.
fn slug_vector(name: &str, rules: &str, organisation: &str, resource: &str, slug: &str) -> String {
    format!(
        r#"{{
  "vector_format": 1, "id": "id.slug/slug/{name}", "kind": "positive",
  "operation": "id.slug", "layer": "semantic",
  "rules": [{rules}], "coverage": ["0003-D05", "0003-V14"], "provisional": null, "requires": [],
  "build": "test-root-1",
  "input": {{ "organisation": "{organisation}", "resource": "{resource}" }},
  "expect": {{ "slug": "{slug}" }},
  "derived": [{{ "derivation": "slug", "at": "/expect/slug", "parts": [{{ "input": "/organisation" }}, {{ "input": "/resource" }}] }}],
  "mutations": ["M-0003-V14-zero-byte-removed"], "seen_red": null
}}
"#
    )
}

/// The four vectors: their file name, rules, identifiers and slug, each
/// slug the first 20 characters of `openssl dgst -sha384` over the
/// organisation, one zero byte and the resource.
fn slug_vectors() -> Vec<(&'static str, &'static str, String, String, &'static str)> {
    vec![
        (
            "stated-constant",
            "\"0003#17\"",
            "example-org".to_string(),
            "llm-main".to_string(),
            "ba9be02f3aa28973c573",
        ),
        (
            "two-63-character-identifiers",
            "\"0003#15\", \"0003#17\"",
            format!("example-org-{}", "a".repeat(51)),
            format!("llm-main-{}", "b".repeat(54)),
            "c9ba514500302e000533",
        ),
        (
            "zero-byte-pair-ab-c",
            "\"0003#17\", \"0003#18\"",
            "ab".to_string(),
            "c".to_string(),
            "17c62fcfc8ddb828bc92",
        ),
        (
            "zero-byte-pair-a-bc",
            "\"0003#17\", \"0003#18\"",
            "a".to_string(),
            "bc".to_string(),
            "ce465e9e2360e040acf3",
        ),
    ]
}

const SLUG_MUTATIONS: &str = r#"{ "mutations_format": 1, "entries": [
  { "id": "M-0003-V14-zero-byte-removed", "record_mutation": "0003-V14",
    "forbidden": "the zero byte between the two identifiers removed: (ab, c) and (a, bc) give one slug",
    "reddens": ["id.slug/slug/stated-constant", "id.slug/slug/two-63-character-identifiers", "id.slug/slug/zero-byte-pair-ab-c", "id.slug/slug/zero-byte-pair-a-bc"] }
] }
"#;

impl Mini {
    /// The miniature with the schemas of `id.slug` of the repository and
    /// the four vectors of record 0003, rule 17.
    fn with_slug(name: &str) -> Self {
        let mini = Mini::new(name);
        let operations = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../conformance/format/operations/id.slug");
        for part in ["input", "expect"] {
            let text = fs::read_to_string(operations.join(format!("{part}.schema.json")))
                .expect("an id.slug schema of the repository");
            mini.write(
                &format!("conformance/format/operations/id.slug/{part}.schema.json"),
                &text,
            );
        }
        for (file, rules, organisation, resource, slug) in slug_vectors() {
            mini.write(
                &format!("{SLUG_DIR}/{file}.json"),
                &slug_vector(file, rules, &organisation, &resource, slug),
            );
        }
        mini.write(SLUG_SHARD, SLUG_MUTATIONS);
        mini
    }
}

fn slug_file(name: &str) -> String {
    format!("{SLUG_DIR}/{name}.json")
}

#[test]
fn the_four_slug_vectors_pass_each_slug_recomputed_by_openssl() {
    let run = Mini::with_slug("slug").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(
            "; 2 twin pair(s) compared, 3 mutation entr(y/ies), 4 derived value(s) recomputed)"
        ),
        "{}",
        run.stderr
    );
}

const SEPARATOR: &str = "{ \"separator\": \"00\" }, ";

#[test]
fn the_separator_removed_from_the_slug_shape_reddens_the_pair() {
    let mini = Mini::with_slug("slug-no-separator");
    mini.edit(
        DERIVATIONS,
        &format!("{SEPARATOR}{{ \"reference\": \"input\", \"pointer\": \"/resource\" }}"),
        "{ \"reference\": \"input\", \"pointer\": \"/resource\" }",
    );
    let lines = red(&mini.check());
    for (file, slug) in [
        ("zero-byte-pair-ab-c", "17c62fcfc8ddb828bc92"),
        ("zero-byte-pair-a-bc", "ce465e9e2360e040acf3"),
    ] {
        assert!(
            lines.contains(&format!("{}: lint-8: /expect/slug: the literal `{slug}` is not `cb00753f45a35e8bb5a0`, the `slug` of its parts (0003#17)", slug_file(file))),
            "{lines:#?}"
        );
    }
    assert!(
        lines.contains(&format!("{}: lint-8: /expect/slug: its parts give the preimage the other parts of {} /expect/slug give: the shape of `slug` does not separate its parts", slug_file("zero-byte-pair-ab-c"), slug_file("zero-byte-pair-a-bc"))),
        "{lines:#?}"
    );
}

#[test]
fn the_separator_removed_with_the_literals_rewritten_still_collides() {
    // The shape and the pair's literals edited together: the literals
    // agree with the shape, and the pair still shows it joins its parts.
    let mini = Mini::with_slug("slug-collision");
    mini.edit(
        DERIVATIONS,
        &format!("{SEPARATOR}{{ \"reference\": \"input\", \"pointer\": \"/resource\" }}"),
        "{ \"reference\": \"input\", \"pointer\": \"/resource\" }",
    );
    for (file, slug) in [
        ("zero-byte-pair-ab-c", "17c62fcfc8ddb828bc92"),
        ("zero-byte-pair-a-bc", "ce465e9e2360e040acf3"),
    ] {
        mini.edit(&slug_file(file), slug, "cb00753f45a35e8bb5a0");
    }
    let lines = red(&mini.check());
    let pair: Vec<&String> = lines
        .iter()
        .filter(|line| line.contains("zero-byte-pair"))
        .collect();
    assert_eq!(
        pair,
        vec![&format!(
            "{}: lint-8: /expect/slug: its parts give the preimage the other parts of {} /expect/slug give: the shape of `slug` does not separate its parts",
            slug_file("zero-byte-pair-ab-c"),
            slug_file("zero-byte-pair-a-bc")
        )],
        "{lines:#?}"
    );
}

#[test]
fn a_slug_typed_by_hand_is_red() {
    let mini = Mini::with_slug("slug-literal");
    mini.edit(
        &slug_file("stated-constant"),
        "ba9be02f3aa28973c573",
        "ba9be02f3aa28973c574",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{}: lint-8: /expect/slug: the literal `ba9be02f3aa28973c574` is not `ba9be02f3aa28973c573`, the `slug` of its parts (0003#17)",
            slug_file("stated-constant")
        )
    );
}

#[test]
fn a_part_that_points_at_another_file_is_red() {
    let mini = Mini::with_slug("slug-other-file");
    mini.edit(
        &slug_file("stated-constant"),
        "{ \"input\": \"/organisation\" }",
        "{ \"file\": \"vectors/id.slug/slug/zero-byte-pair-a-bc.json\" }",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{}: lint-8: /derived/0: /parts/0: the part points at another file: the shape of `slug` takes `/organisation` of the vector's own input",
            slug_file("stated-constant")
        )
    );
}

#[test]
fn a_part_that_points_at_another_file_than_a_payload_is_red() {
    let mini = Mini::new("payload-other-file");
    derived_inputs(&mini, "\"follows\": [\"digest-recomputed\"]");
    mini.edit(
        SEMANTIC_FILE,
        "\"parts\": [{ \"file\": \"payloads/one.json\" }]",
        "\"parts\": [{ \"file\": \"format/derivations.json\" }]",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{SEMANTIC_FILE}: lint-8: /derived/0: /parts/0: the part points at another file, `format/derivations.json`: the shape of `payload-sha384` takes a file under payloads/ the index holds")),
        "{lines:#?}"
    );
}

#[test]
fn swapped_parts_are_red() {
    let mini = Mini::with_slug("slug-swapped");
    mini.edit(
        &slug_file("stated-constant"),
        "[{ \"input\": \"/organisation\" }, { \"input\": \"/resource\" }]",
        "[{ \"input\": \"/resource\" }, { \"input\": \"/organisation\" }]",
    );
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert!(
        lines.contains(&format!("{}: lint-8: /derived/0: /parts/0: `/resource` of the input, where the shape of `slug` takes `/organisation`: a swapped or wrong part", slug_file("stated-constant"))),
        "{lines:#?}"
    );
}

#[test]
fn a_slug_vector_without_its_derivation_is_red() {
    let mini = Mini::with_slug("slug-undeclared");
    mini.edit(&slug_file("stated-constant"), "\n  \"derived\": [{ \"derivation\": \"slug\", \"at\": \"/expect/slug\", \"parts\": [{ \"input\": \"/organisation\" }, { \"input\": \"/resource\" }] }],", "");
    assert_eq!(
        one(&mini.check()),
        format!(
            "{}: lint-8: a vector of `id.slug` declares the derivation `slug` of its literal at `/expect/slug`",
            slug_file("stated-constant")
        )
    );
}

#[test]
fn a_derivation_of_no_shape_is_red() {
    let mini = Mini::with_slug("slug-no-shape");
    mini.edit(
        &slug_file("stated-constant"),
        "\"derivation\": \"slug\"",
        "\"derivation\": \"slugs\"",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!(
            "{}: lint-8: /derived/0: `slugs` is no shape of format/derivations.json",
            slug_file("stated-constant")
        )),
        "{lines:#?}"
    );
}

#[test]
fn a_count_of_parts_off_the_shape_is_red() {
    let mini = Mini::with_slug("slug-count");
    mini.edit(
        &slug_file("stated-constant"),
        ", { \"input\": \"/resource\" }]",
        "]",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{}: lint-8: /derived/0: /parts: 1 part(s), where the shape of `slug` takes 2",
            slug_file("stated-constant")
        )
    );
}

#[test]
fn a_literal_that_is_no_string_is_red() {
    let mini = Mini::with_slug("slug-at");
    mini.edit(
        &slug_file("stated-constant"),
        "\"at\": \"/expect/slug\", \"parts\"",
        "\"at\": \"/expect/none\", \"parts\"",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!(
            "{}: lint-8: /derived/0: /at: `/expect/none` holds no string",
            slug_file("stated-constant")
        )),
        "{lines:#?}"
    );
}

#[test]
fn a_reference_no_tree_holds_yet_is_red() {
    let mini = Mini::new("kid-early");
    mini.edit(ACCEPTED_FILE, "\"mutations\": [],", "\"mutations\": [], \"derived\": [{ \"derivation\": \"kid\", \"at\": \"/input/endpoint\", \"parts\": [{ \"file\": \"payloads/endpoint-good.json\" }, { \"file\": \"payloads/endpoint-good.json\" }] }],");
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{ACCEPTED_FILE}: lint-8: /derived/0: /parts/1: the reference `key` of `kid` is of a manifest entry (#53), which no tree holds yet: no vector carries this derivation before it")),
        "{lines:#?}"
    );
}

#[test]
fn a_shape_missing_from_derivations_is_red() {
    let mini = Mini::new("shape-missing");
    let text = mini.read(DERIVATIONS);
    let start = text.find("    \"root-fingerprint\"").expect("the shape");
    let end = text.find("    \"payload-sha384\"").expect("the next shape");
    mini.write(DERIVATIONS, &format!("{}{}", &text[..start], &text[end..]));
    assert_eq!(
        one(&mini.check()),
        "conformance/format/derivations.json: lint-8: /derivations: the shape `root-fingerprint` (0002#3.1) is missing"
    );
}

#[test]
fn a_shape_that_cites_another_rule_is_red() {
    let mini = Mini::new("shape-rule");
    mini.edit(
        DERIVATIONS,
        "\"rule\": \"0003#17\"",
        "\"rule\": \"0003#18\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/format/derivations.json: lint-8: /derivations/slug/rule: `0003#18`, where record 0007, section 2, rule 6 and 0003#17 fix `0003#17`"
    );
}

#[test]
fn a_shape_the_record_does_not_ask_for_is_red() {
    let mini = Mini::new("shape-extra");
    mini.edit(DERIVATIONS, "    \"slug\": {", "    \"label\": { \"rule\": \"0003#17\", \"parts\": [{ \"reference\": \"payload\" }], \"hash\": \"sha384\", \"encoding\": \"hex\", \"keep\": 96, \"carried_by\": [] },\n    \"slug\": {");
    assert_eq!(
        one(&mini.check()),
        "conformance/format/derivations.json: lint-8: /derivations/label: no rule of record 0007, section 2, rule 6 asks for this shape"
    );
}

#[test]
fn a_missing_derivations_file_is_red() {
    let mini = Mini::new("no-derivations");
    fs::rename(
        mini.root.join(DERIVATIONS),
        mini.base.join("derivations.json"),
    )
    .expect("moved aside");
    assert_eq!(
        one(&mini.check()),
        "conformance/format/derivations.json: lint-1: the file is missing"
    );
}

// The shapes of derivations.json against the shapes the record fixes,
// with no vector.

const SLUG_PARTS: &str = "[{ \"reference\": \"input\", \"pointer\": \"/organisation\" }, { \"separator\": \"00\" }, { \"reference\": \"input\", \"pointer\": \"/resource\" }]";
const FIXED_SLUG_PARTS: &str = "[input /organisation, separator 00, input /resource]";

#[test]
fn a_separator_changed_in_a_shape_is_red() {
    let mini = Mini::new("shape-separator");
    mini.edit(
        DERIVATIONS,
        SLUG_PARTS,
        &SLUG_PARTS.replace("\"00\"", "\"2f\""),
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "conformance/format/derivations.json: lint-8: /derivations/slug/parts: [input /organisation, separator 2f, input /resource], where record 0007, section 2, rule 6 and 0003#17 fix {FIXED_SLUG_PARTS}"
        )
    );
}

#[test]
fn a_part_reordered_in_a_shape_is_red() {
    let mini = Mini::new("shape-order");
    mini.edit(
        DERIVATIONS,
        SLUG_PARTS,
        "[{ \"reference\": \"input\", \"pointer\": \"/resource\" }, { \"separator\": \"00\" }, { \"reference\": \"input\", \"pointer\": \"/organisation\" }]",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "conformance/format/derivations.json: lint-8: /derivations/slug/parts: [input /resource, separator 00, input /organisation], where record 0007, section 2, rule 6 and 0003#17 fix {FIXED_SLUG_PARTS}"
        )
    );
}

#[test]
fn a_keep_changed_in_a_shape_is_red() {
    let mini = Mini::new("shape-keep");
    mini.edit(DERIVATIONS, "\"keep\": 20", "\"keep\": 24");
    assert_eq!(
        one(&mini.check()),
        "conformance/format/derivations.json: lint-8: /derivations/slug/keep: 24, where record 0007, section 2, rule 6 and 0003#17 fix 20"
    );
}

#[test]
fn an_encoding_changed_in_a_shape_is_red() {
    let mini = Mini::new("shape-encoding");
    mini.edit(
        DERIVATIONS,
        "\"encoding\": \"base64url\"",
        "\"encoding\": \"hex\"",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/format/derivations.json: lint-8: /derivations/kid/encoding: `hex`, where record 0007, section 2, rule 6 and 0002#2.3 fix `base64url`"
    );
}

#[test]
fn a_carrier_dropped_from_a_shape_is_red() {
    let mini = Mini::new("shape-carrier");
    mini.edit(
        DERIVATIONS,
        "[{ \"operation\": \"id.slug\", \"at\": \"/expect/slug\" }]",
        "[]",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/format/derivations.json: lint-8: /derivations/slug/carried_by: [], where record 0007, section 2, rule 6 and 0003#17 fix [id.slug /expect/slug]"
    );
}

// Round 1 of the review.

#[test]
fn a_member_set_above_two_changed_members_is_red() {
    // Two members of the input change under one change at `/input`.
    let mini = Mini::new("broad-change");
    mini.edit(
        SEMANTIC_FILE,
        "\"endpoint\": \"https://a.example/v1\" }",
        "\"endpoint\": \"https://a.example/v2\", \"key\": { \"b64u\": \"QQ\" } }",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\n  \"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini.edit(
        SEMANTIC_FILE,
        "{ \"op\": \"member-added\", \"at\": \"/environment\" }",
        "{ \"op\": \"member-set\", \"at\": \"/input\" }",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: `/input` covers 2 differing places (/input/endpoint, /input/key): a twin differs by one field, and the change names that one member"
        )
    );
}

#[test]
fn a_member_set_at_the_one_changed_member_passes() {
    let mini = Mini::new("narrow-change");
    mini.edit(
        SEMANTIC_FILE,
        "\"endpoint\": \"https://a.example/v1\" }",
        "\"endpoint\": \"https://a.example/v2\" }",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\n  \"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini.edit(
        SEMANTIC_FILE,
        "{ \"op\": \"member-added\", \"at\": \"/environment\" }",
        "{ \"op\": \"member-set\", \"at\": \"/input/endpoint\" }",
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_hash_changed_in_a_shape_and_its_schema_is_red() {
    let mini = Mini::new("shape-hash");
    mini.edit(
        "conformance/format/derivations.schema.json",
        "\"enum\": [\"sha384\"]",
        "\"enum\": [\"sha384\", \"sha256\"]",
    );
    mini.edit(
        DERIVATIONS,
        "\"hash\": \"sha384\", \"encoding\": \"hex\", \"keep\": 20",
        "\"hash\": \"sha256\", \"encoding\": \"hex\", \"keep\": 20",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/format/derivations.json: lint-8: /derivations/slug/hash: `sha256`, where record 0007, section 2, rule 6 and 0003#17 fix `sha384`"
    );
}

#[test]
fn a_payload_part_the_vector_does_not_name_in_clear_is_red() {
    // An indexed payload that is no JSON, with its right digest: it is
    // hashed only once the reader and a schema have judged it.
    let mini = Mini::new("payload-raw");
    derived_inputs(&mini, "\"follows\": [\"digest-recomputed\"]");
    mini.write("conformance/payloads/raw.json", "not-json");
    let digest = openssl_sha384(&mini, "raw.bin", b"not-json");
    let accepted = mini.read(ACCEPTED_FILE);
    let two = openssl_sha384(
        &mini,
        "two-again.bin",
        mini.read("conformance/payloads/two.json").as_bytes(),
    );
    mini.write(
        ACCEPTED_FILE,
        &accepted.replace(&two, &digest).replace(
            "\"parts\": [{ \"file\": \"payloads/two.json\" }]",
            "\"parts\": [{ \"file\": \"payloads/raw.json\" }]",
        ),
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{ACCEPTED_FILE}: lint-8: /derived/0: /parts/0: the payload `payloads/raw.json` is no clear file the vector names in `clear` without `fails_at`: a part is hashed once the reader and its schema have judged it")),
        "{lines:#?}"
    );
}

#[test]
fn a_value_of_another_shape_over_the_same_bytes_does_not_mask_a_collision() {
    // A payload digest over `123` comes before the slugs of (`1`, `23`)
    // and (`12`, `3`), which the shape joins once its separator is gone.
    let mini = Mini::with_slug("collision-order");
    mini.edit(
        DERIVATIONS,
        &format!("{SEPARATOR}{{ \"reference\": \"input\", \"pointer\": \"/resource\" }}"),
        "{ \"reference\": \"input\", \"pointer\": \"/resource\" }",
    );
    mini.write("conformance/payloads/number.json", "123");
    let digest = openssl_sha384(&mini, "number.bin", b"123");
    mini.edit(
        ACCEPTED_FILE,
        "\"schema\": \"urn:mini:contract:endpoint\" }]",
        "\"schema\": \"urn:mini:contract:endpoint\" }, { \"file\": \"payloads/number.json\", \"schema\": \"urn:mini:contract:endpoint#/$defs/port\" }]",
    );
    mini.edit(
        ACCEPTED_FILE,
        "\"mutations\": [],",
        "\"mutations\": [], \"derived\": [{ \"derivation\": \"payload-sha384\", \"at\": \"/input/endpoint\", \"parts\": [{ \"file\": \"payloads/number.json\" }] }],",
    );
    mini.edit(
        ACCEPTED_FILE,
        "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
        &format!("\"input\": {{ \"endpoint\": \"{digest}\" }}"),
    );
    let slug = &digest[..20];
    for (file, organisation, resource) in
        [("one-twenty-three", "1", "23"), ("twelve-three", "12", "3")]
    {
        mini.write(
            &slug_file(file),
            &slug_vector(file, "\"0003#17\"", organisation, resource, slug).replace(
                "\"mutations\": [\"M-0003-V14-zero-byte-removed\"]",
                "\"mutations\": []",
            ),
        );
    }
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{}: lint-8: /expect/slug: its parts give the preimage the other parts of {} /expect/slug give: the shape of `slug` does not separate its parts", slug_file("twelve-three"), slug_file("one-twenty-three"))),
        "{lines:#?}"
    );
}

#[test]
fn an_entry_in_the_shard_of_another_operation_is_red() {
    // `M-mini-dash-accepted` moves to the shard of `id.slug`, its
    // `reddens` and the citation of `bad-scheme` kept.
    let mini = Mini::new("entry-other-operation");
    let moved = "  { \"id\": \"M-mini-dash-accepted\", \"record_mutation\": null, \"forbidden\": \"a dash accepted in a label\", \"reddens\": [\"endpoint/basic/bad-scheme\"] },\n";
    mini.edit(MUTATION_SHARD, moved, "");
    let other = "conformance/mutations/id.slug/slug.json";
    mini.write(
        other,
        &format!(
            "{{ \"mutations_format\": 1, \"entries\": [\n{}\n] }}\n",
            moved.trim_end().trim_end_matches(',')
        ),
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{other}: lint-5: /entries/0/reddens/0: `endpoint/basic/bad-scheme` is a vector of `endpoint.canonical`, and the shard holds the entries of `id.slug`: an entry lies in the shard of the operation of the vectors it reddens"
        )
    );
}
