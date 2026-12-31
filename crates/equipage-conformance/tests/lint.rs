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

#[path = "support/segments.rs"]
mod segments;

use std::fs;

use base64::Engine as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The root of the miniature's one build, the repository's first test
/// root, and its SHA-384.
const MINI_ROOT_FILE: &str = "conformance/payloads/roots/test-root-1.json";
const MINI_ROOT_SHA384: &str = "72a5db4f7547ff202236a5fcafc59305b2498f1eeb7579061e4e1e68ae2dd9d728309f2f12c8a0b5be04c5bef1783615";

/// The format schemas of the repository, which every miniature holds.
const FORMAT_SCHEMAS: [&str; 17] = [
    "vector.schema.json",
    "recipe.schema.json",
    "template.schema.json",
    "triple.schema.json",
    "key-manifest.schema.json",
    "corpus-source.schema.json",
    "corpus-mapping.schema.json",
    "build.schema.json",
    "coverage.schema.json",
    "lock.schema.json",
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
    "label": { "$comment": "0003#2 A display string.", "type": "string" },
    "key": { "$comment": "0007#3.2 Bytes.", "$ref": "urn:equipage:conformance:vector:1#/$defs/bytes" },
    "applied": { "$comment": "0002#5.7 An applied record, bytes.", "$ref": "urn:equipage:conformance:vector:1#/$defs/bytes" },
    "table": { "$comment": "0002#2.2 Any object, taken whole.", "type": "object", "additionalProperties": {} },
    "bundle": { "$comment": "0002#3.6 A signed container, assembled.", "$ref": "urn:equipage:conformance:vector:1#/$defs/assembled" }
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
const ANNEX: &str = "docs/adr/0007-annex-traceability.md";
const RECORD_0007: &str = "docs/adr/0007-conformance-vectors-and-the-tools-of-lot-1.md";
const SHARDS: &str = "conformance/records/coverage";
const LOCK: &str = "conformance/records/lock.json";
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
            &format!("{{ \"build_format\": 1, \"entries\": {{ \"test-root-1\": {{ \"root\": \"payloads/roots/test-root-1.json\", \"fingerprint\": \"{MINI_ROOT_SHA384}\", \"snapshot_not_before\": \"2026-11-01T00:00:00Z\" }} }} }}\n"),
        );
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        mini.write(
            MINI_ROOT_FILE,
            &fs::read_to_string(repository.join(MINI_ROOT_FILE)).expect("the first test root"),
        );
        // The shared grammars the format schemas refer to, and the schema
        // of a root document, which judges the root of a build.
        for schema in ["scalars", "root"] {
            let file = format!("crates/equipage-contract/schemas/{schema}.schema.json");
            mini.write(
                &file,
                &fs::read_to_string(repository.join(&file))
                    .expect("a schema of the contract crate"),
            );
        }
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
        // Lint rule 10: the annex and record 0007, whose open points it
        // reads, the coverage shards of the repository as they are, and a
        // lock written over the miniature's two records.
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        mini.write(
            ANNEX,
            &fs::read_to_string(repository.join(ANNEX)).expect("the annex of the repository"),
        );
        mini.write(
            RECORD_0007,
            &fs::read_to_string(repository.join(RECORD_0007))
                .expect("record 0007 of the repository"),
        );
        let shards = repository.join(SHARDS);
        for record in fs::read_dir(&shards).expect("the coverage shards") {
            let record = record.expect("a record directory");
            for shard in fs::read_dir(record.path()).expect("a record's shards") {
                let shard = shard.expect("a shard");
                let name = format!(
                    "{SHARDS}/{}/{}",
                    record.file_name().to_string_lossy(),
                    shard.file_name().to_string_lossy()
                );
                mini.write(
                    &name,
                    &miniature_shard(
                        &fs::read_to_string(shard.path()).expect("a shard of the repository"),
                    ),
                );
            }
        }
        mini.lock();
        mini
    }

    /// Writes the record lock of the miniature as its records stand.
    fn lock(&self) {
        let run = self.run("lock", &Self::path());
        assert_eq!(run.code, Some(0), "lock: {}{}", run.stdout, run.stderr);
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

/// A shard of the repository as the miniature holds it, whose vectors and
/// host tables it does not hold: a `vectors` or `host-data` disposition
/// becomes the `planned` entry of the shard's own ticket, and a share item of
/// vectors a guard item of `conformance:check` by the same ticket; the text stays as written
/// elsewhere, so that "0 of them by vectors" holds in the miniature and an
/// edit of a test still finds its line.
fn miniature_shard(text: &str) -> String {
    let ticket = text
        .split("\"ticket\": \"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("the ticket of the shard")
        .to_string();
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("{\"vectors\": [") {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let close = after.find(']').expect("the list of vectors closes");
        let tail = &after[close + 1..];
        if let Some(by) = tail.strip_prefix(", \"by\"") {
            out.push_str("{\"guard\": [\"conformance:check\"], \"by\"");
            rest = by;
        } else {
            let tail = tail
                .strip_prefix('}')
                .expect("a disposition of vectors closes");
            out.push_str(&format!("{{\"planned\": \"{ticket}\"}}"));
            rest = tail;
        }
    }
    out.push_str(rest);
    let mut text = String::new();
    let mut rest = out.as_str();
    while let Some(start) = rest.find("{\"host-data\": \"") {
        text.push_str(&rest[..start]);
        text.push_str(&format!("{{\"planned\": \"{ticket}\"}}"));
        let close = rest[start..].find('}').expect("a host table closes");
        rest = &rest[start + close + 1..];
    }
    text.push_str(rest);
    text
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
    let lines: Vec<&str> = run.stderr.lines().collect();
    assert_eq!(lines.len(), 15, "{}", run.stderr);
    assert_eq!(
        lines[0],
        "note: conformance/vectors/endpoint.canonical/basic/provisional.json: `endpoint/basic/provisional` is blocked: it waits for B1"
    );
    // One state per row of the published contracts, none frozen: the
    // miniature holds none of their schemas.
    for line in &lines[1..14] {
        assert!(
            line.starts_with("note: crates/equipage-contract/registry/contracts.json: `")
                && line.contains("` is open: "),
            "{line}"
        );
    }
    assert_eq!(
        lines[14],
        "conformance: ok (33 indexed file(s), 22 schema(s), 4 vector(s) of which 1 blocked, 0 container fixture(s) of their class, 2 scalar table(s): 5 row(s) judged, 1 with no lot 1 oracle; 194 registry entries compared both ways, 0 host table(s), 0 bound(s) measured; 2 twin pair(s) compared, 2 mutation entr(y/ies), 0 derived value(s) recomputed; 0 value(s) of an answer compared with what it read; 0 template(s), 0 recipe(s), 0 signature entr(y/ies), 0 sibling(s) in the other order, 0 assembled place(s), no bundle; 2 record(s) locked, 339 annex line(s) in 71 shard(s), 118 row(s), 121 (code, detail) pair(s) and 97 cited rule(s) with one disposition each, 0 of them by vectors; 13 contract(s) of which 0 frozen, 0 reduction(s))"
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

/// The contract schema of an output of the core in the miniature, which a
/// byte input `file` names in `clear`.
const OUTPUT_SCHEMA: &str = r#"{
  "$id": "urn:equipage:contract:endpoint-output:1",
  "$comment": "0003#19 An output of the core in the miniature.",
  "type": "object",
  "additionalProperties": false,
  "required": ["endpoint"],
  "properties": {
    "endpoint": { "$comment": "0003#19 The endpoint.", "type": "string", "pattern": "^[a-z]+\\.example$" }
  }
}
"#;

/// Gives the provisional vector of the miniature, which has no twin, the
/// input member `member` holding `value`, and one clear file with its
/// schema; writes the contract schema of an output of the core.
fn with_member(mini: &Mini, member: &str, value: &str, file: &str, schema: &str) {
    mini.write(
        "crates/equipage-contract/schemas/endpoint-output.schema.json",
        OUTPUT_SCHEMA,
    );
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "\"input\": { \"endpoint\": \"https://b.example\" }",
        &format!(
            "\"input\": {{ \"endpoint\": \"https://b.example\", \"{member}\": {value} }},\n  \"clear\": [{{ \"file\": \"{file}\", \"schema\": \"{schema}\" }}]"
        ),
    );
}

/// The applied record of the repository's applied-record fixture, written
/// under `payloads/` of the miniature with the schemas it reaches.
fn with_applied_schemas(mini: &Mini) {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for schema in ["applied-record", "consent", "bind-answer"] {
        let file = format!("crates/equipage-contract/schemas/{schema}.schema.json");
        mini.write(
            &file,
            &fs::read_to_string(repository.join(&file)).expect("a contract schema"),
        );
    }
    for (fixture, payload) in [
        ("accept", "applied"),
        ("reject-root-short", "applied-root-short"),
    ] {
        mini.write(
            &format!("conformance/payloads/{payload}.json"),
            &fs::read_to_string(repository.join(format!(
                "conformance/wire/fixtures/applied-record/{fixture}.json"
            )))
            .expect("an applied-record fixture"),
        );
    }
}

/// The byte input `applied`, the one role pinned in `CARRIER_SCHEMAS`, and
/// the clear file `payloads/applied.json` named with the applied-record
/// schema.
fn with_applied(mini: &Mini, applied: &str) {
    with_applied_schemas(mini);
    with_member(
        mini,
        "applied",
        applied,
        "payloads/applied.json",
        "urn:equipage:contract:applied-record:1",
    );
}

/// The negative `semantic` and its twin `accepted`, each carrying a record at
/// `applied`: the valid one, and `text` as `payloads/other.json`, named in
/// `clear` with `entry` beside its file, the change `change`.
fn with_carried_pair(name: &str, text: &str, entry: &str, change: &str) -> Mini {
    let mini = Mini::new(name);
    with_applied_schemas(&mini);
    without_bad_scheme(&mini);
    mini.write("conformance/payloads/other.json", text);
    let input = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    let clear =
        r#"{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }"#;
    for (file, record, entry) in [
        (ACCEPTED_FILE, "applied", ""),
        (SEMANTIC_FILE, "other", entry),
    ] {
        mini.edit(
            file,
            input,
            &format!(
                "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"applied\": {{ \"file\": \"payloads/{record}.json\" }} }}"
            ),
        );
        mini.edit(
            file,
            clear,
            &format!(
                r#"{{ "file": "payloads/{record}.json", "schema": "urn:equipage:contract:applied-record:1"{entry} }}"#
            ),
        );
    }
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini.edit(
        SEMANTIC_FILE,
        r#"{ "op": "member-added", "at": "/environment" }"#,
        change,
    );
    mini
}

/// The applied record of the fixture with `from` replaced by `to`, once.
fn applied_with(from: &str, to: &str) -> String {
    let mini = Mini::new("applied-text");
    with_applied_schemas(&mini);
    let text = mini.read("conformance/payloads/applied.json");
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replacen(from, to, 1)
}

const LATER: &str =
    r#"{ "op": "member-set", "file": "payloads/other.json", "at": "/applied_format", "value": 2 }"#;
const AT_FORMAT: &str = r#", "fails_at": "/applied_format""#;

fn later_record() -> String {
    applied_with(r#""applied_format": 1"#, r#""applied_format": 2"#)
}

#[test]
fn a_twin_by_a_record_its_schema_refuses_passes() {
    let run = with_carried_pair("carried-later", &later_record(), AT_FORMAT, LATER).check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_twin_by_a_refused_record_differs_by_its_declared_member_alone() {
    let twice = later_record().replacen(r#""org": ""#, r#""org": "x"#, 1);
    let lines = red(&with_carried_pair("carried-twice", &twice, AT_FORMAT, LATER).check());
    assert_eq!(
        lines,
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: `payloads/other.json` /org: a second difference from `endpoint/basic/accepted`, outside the declared change and its dependents"
        )]
    );
}

#[test]
fn a_twin_by_a_record_that_validates_is_the_change_of_its_name() {
    // Another organisation: a whole record, so the change is the file the
    // input names and no member of it.
    let other = applied_with(r#""org": ""#, r#""org": "x"#);
    let change = r#"{ "op": "member-set", "file": "payloads/other.json", "at": "/org" }"#;
    let lines = red(&with_carried_pair("carried-valid", &other, "", change).check());
    let line = format!(
        "{SEMANTIC_FILE}: lint-4: /twin: /input/applied/file: a second difference from `endpoint/basic/accepted`, outside the declared change and its dependents"
    );
    assert!(lines.contains(&line), "{lines:#?}");
}

/// Adds to `mini` the vector `id` that carries `text` at `applied` as
/// `payloads/<id>.json`, with `rest` after its `clear`.
fn with_record_vector(mini: &Mini, id: &str, kind: &str, text: &str, rest: &str) {
    mini.write(&format!("conformance/payloads/{id}.json"), text);
    let (refused, mutations) = if kind == "positive" {
        ("", String::new())
    } else {
        mini.edit(
            MUTATION_SHARD,
            "\n] }",
            &format!(
                ",\n  {{ \"id\": \"M-mini-{id}\", \"record_mutation\": null, \"forbidden\": \"the record {id} read\", \"reddens\": [\"endpoint/basic/{id}\"] }}\n] }}"
            ),
        );
        (AT_FORMAT, format!("\"M-mini-{id}\""))
    };
    let refused = if text.contains(r#""applied_format": 2"#) {
        refused
    } else {
        ""
    };
    let expect = if kind == "positive" {
        r#"{ "outcome": "accepted", "canonical": "https://a.example/v1" }"#
    } else {
        r#"{ "outcome": "refused" }"#
    };
    mini.write(
        &format!("{VECTOR_DIR}/{id}.json"),
        &vector(
            id,
            kind,
            "semantic",
            "null",
            &format!(
                "\"mutations\": [{mutations}],\n  \"input\": {{ \"endpoint\": \"https://a.example/v1\", \"applied\": {{ \"file\": \"payloads/{id}.json\" }} }},\n  \"expect\": {expect},\n  \"clear\": [{{ \"file\": \"payloads/{id}.json\", \"schema\": \"urn:equipage:contract:applied-record:1\"{refused} }}]{rest}"
            ),
        ),
    );
}

/// The twin of a vector `with_record_vector` writes: `of` by the change of
/// the member `at` of the record `file`.
fn by_member(of: &str, file: &str, at: &str) -> String {
    format!(
        r#"{{ "of": "endpoint/basic/{of}", "change": {{ "op": "member-set", "file": "payloads/{file}.json", "at": "{at}" }}, "follows": [] }}"#
    )
}

#[test]
fn an_order_vector_of_two_records_with_one_fault_is_red() {
    // Two valid records, two twins of the same fault, and a vector that holds
    // that fault alone, one valid member of each record.
    let until = |text: &str| text.replacen("2027-01-21T10:00:00Z", "2027-01-20T10:00:00Z", 1);
    let org = |text: &str| text.replacen(r#""org": ""#, r#""org": "x"#, 1);
    let later = |text: &str| text.replacen(r#""applied_format": 1"#, r#""applied_format": 2"#, 1);
    let valid = applied_with(r#""applied_format": 1"#, r#""applied_format": 1"#);
    let mini = with_carried_pair("carried-one-fault", &later(&valid), AT_FORMAT, LATER);
    with_record_vector(&mini, "second", "positive", &org(&until(&valid)), "");
    with_record_vector(
        &mini,
        "second-later",
        "negative",
        &later(&org(&until(&valid))),
        &format!(
            ",\n  \"twin\": {}",
            by_member("second", "second-later", "/applied_format")
        ),
    );
    with_record_vector(
        &mini,
        "both",
        "order",
        &later(&until(&valid)),
        &format!(
            ",\n  \"twin\": [{}, {}]",
            by_member("semantic", "both", "/valid_until"),
            by_member("second-later", "both", "/org")
        ),
    );
    assert_eq!(
        red(&mini.check()),
        [("0", "second-later"), ("1", "semantic")].map(|(position, other)| format!(
            "{ORDER_FILE}: lint-4: /twin/{position}/change/at: not the place `endpoint/basic/{other}` differs from its own twin at: between two files, an order vector differs from one twin by the fault of the other"
        ))
    );
}

#[test]
fn an_order_vector_of_another_record_and_a_refused_one_passes() {
    // One twin hands another whole record, a change of its name; the other a
    // record of a later format. The vector holds the two faults.
    let org = |text: &str| text.replacen(r#""org": ""#, r#""org": "x"#, 1);
    let valid = applied_with(r#""applied_format": 1"#, r#""applied_format": 1"#);
    let mini = with_carried_pair("carried-order", &later_record(), AT_FORMAT, LATER);
    with_record_vector(&mini, "second", "positive", &valid, "");
    let both = r#"{ "file": "payloads/another.json", "schema": "urn:equipage:contract:applied-record:1" }"#;
    let own_record =
        r#"{ "file": "payloads/second.json", "schema": "urn:equipage:contract:applied-record:1" }"#;
    with_record_vector(
        &mini,
        "another",
        "negative",
        &org(&valid),
        ",\n  \"twin\": { \"of\": \"endpoint/basic/second\", \"change\": { \"op\": \"member-set\", \"at\": \"/input/applied/file\", \"value\": \"payloads/another.json\" }, \"follows\": [] }",
    );
    for (id, held) in [("second", own_record), ("another", both)] {
        mini.edit(
            &format!("{VECTOR_DIR}/{id}.json"),
            &format!("\"clear\": [{held}]"),
            &format!("\"clear\": [{own_record}, {both}]"),
        );
    }
    with_record_vector(
        &mini,
        "both",
        "order",
        &org(&later_record()),
        &format!(
            ",\n  \"twin\": [{}, {}]",
            by_member("another", "both", "/applied_format"),
            by_member("semantic", "both", "/org")
        ),
    );
    // The two records of the twin by name stand in `clear`, so every vector
    // here names the first of them before its own.
    for (id, own) in [
        ("accepted", "payloads/applied.json"),
        ("semantic", "payloads/other.json"),
        ("both", "payloads/both.json"),
    ] {
        let entry = format!(r#""clear": [{{ "file": "{own}""#);
        mini.edit(
            &format!("{VECTOR_DIR}/{id}.json"),
            &entry,
            &entry.replacen('[', &format!("[{own_record}, "), 1),
        );
    }
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_admission_answers_the_entry_of_its_resource() {
    // The vector is of the repository, its answer edited in a copy: another
    // destination, then no entry of the record for the resource asked.
    let entry_line = |text: &str, from: &str, to: &str| {
        assert!(text.matches(from).count() >= 1, "{from}");
        text.replace(from, to)
    };
    let file = "conformance/vectors/admit/no-verdict/last-second.json";
    for (name, from, to) in [
        (
            "entry-moved",
            r#""destination":"https://gateway.org-a.example/llm""#,
            r#""destination":"https://gateway.org-a.example/llm-next""#,
        ),
        (
            "entry-of-no-resource",
            r#""resource":"llm-main","identity""#,
            r#""resource":"llm-other","identity""#,
        ),
    ] {
        let mini = with_admission(name);
        let text = entry_line(&mini.read(file), from, to);
        mini.write(file, &text);
        let resource = if name == "entry-moved" {
            "llm-main"
        } else {
            "llm-other"
        };
        let line = format!(
            "{file}: lint-9: /expect/entry: not the one entry the record handed in lists for the resource `{resource}`: an admission answers that entry, which the consent covers"
        );
        let lines = red(&mini.check());
        assert!(lines.contains(&line), "{name}: {lines:#?}");
    }
    let lines = red(&with_admission("entry-right").check());
    assert!(
        !lines.iter().any(|line| line.contains("/expect/entry")),
        "{lines:#?}"
    );
}

/// The miniature beside one admission of the repository, with the record it
/// hands in and the schemas both reach.
fn with_admission(name: &str) -> Mini {
    let mini = Mini::new(name);
    for path in [
        "conformance/format/host-operations.schema.json",
        "conformance/format/operations/admit",
        "crates/equipage-contract/schemas",
        "conformance/payloads/applied/org-a.json",
        "conformance/vectors/admit/no-verdict/last-second.json",
    ] {
        copy_into(&mini, path);
    }
    mini
}

const UNPINNED: &str = "a role with no pinned schema in `CARRIER_SCHEMAS`: a carried file is accepted only where the contract schema of its document is pinned";

#[test]
fn a_file_byte_input_in_a_role_with_no_pinned_schema_is_red() {
    // An input member other than `applied`, whatever schema `clear` names:
    // a contract schema of an object, the scalars, a root an object
    // ignores, or the reviewer's object that accepts anything.
    for (name, schema) in [
        ("unpinned-output", "urn:equipage:contract:endpoint-output:1"),
        ("unpinned-scalars", "urn:equipage:contract:scalars:1"),
        ("unpinned-noop", "urn:equipage:contract:noop:1"),
        ("unpinned-open", "urn:equipage:contract:open:1"),
    ] {
        let mini = Mini::new(name);
        mini.write(
            "crates/equipage-contract/schemas/noop.schema.json",
            "{ \"$id\": \"urn:equipage:contract:noop:1\", \"$comment\": \"0007#3.2 A root keyword an object ignores.\", \"minLength\": 0 }\n",
        );
        mini.write(
            "crates/equipage-contract/schemas/open.schema.json",
            "{ \"$id\": \"urn:equipage:contract:open:1\", \"$comment\": \"0007#3.2 Any object.\", \"type\": \"object\", \"properties\": {}, \"additionalProperties\": {} }\n",
        );
        with_member(
            &mini,
            "key",
            r#"{ "file": "payloads/endpoint-good.json" }"#,
            "payloads/endpoint-good.json",
            schema,
        );
        let lines = red(&mini.check());
        assert!(
            lines.contains(&format!("conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /input/key/file: `payloads/endpoint-good.json` stands at `key`, {UNPINNED}")),
            "{name}: {lines:#?}"
        );
    }
    // The content of an entry of the starting tree: a seed at a generation
    // key is a generation file, whatever schema `clear` names.
    let mini = Mini::new("unpinned-tree");
    copy_into(
        &mini,
        "crates/equipage-contract/schemas/generation-file.schema.json",
    );
    mini.write(
        "conformance/payloads/state/seed.json",
        "{ \"endpoint\": \"a.example\" }\n",
    );
    with_member(
        &mini,
        "label",
        r#""a""#,
        "payloads/state/seed.json",
        "urn:equipage:contract:endpoint-output:1",
    );
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "\"input\": {",
        &format!("\"environment\": {{ \"XDG_STATE_HOME\": \"scratch\" }},\n  \"tree\": [{{ \"root\": \"XDG_STATE_HOME\", \"path\": \"{}\", \"type\": \"file\", \"mode\": \"0600\", \"content\": {{ \"file\": \"payloads/state/seed.json\" }} }}],\n  \"input\": {{", generation_path("XDG_STATE_HOME", "org-a")),
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&"conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /tree/0/content/file: `payloads/state/seed.json` is the `generation` a tool hands back, which `clear` names with `urn:equipage:contract:endpoint-output:1`: it is judged by `urn:equipage:contract:generation-file:1`".to_string()),
        "{lines:#?}"
    );
}

#[test]
fn a_pinned_schema_that_judges_no_object_is_red() {
    // The pinned schema of `applied` rewritten into a root of definitions
    // only: the second check refuses what it would let through.
    let mini = Mini::new("pinned-noop");
    with_applied(&mini, r#"{ "file": "payloads/applied.json" }"#);
    mini.write(
        "crates/equipage-contract/schemas/applied-record.schema.json",
        "{ \"$id\": \"urn:equipage:contract:applied-record:1\", \"$comment\": \"0007#3.2 Definitions only.\", \"$defs\": {} }\n",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&"conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /input/applied/file: `urn:equipage:contract:applied-record:1`, the pinned schema of `applied`, judges no object at its root: a carried file is judged by a schema that does".to_string()),
        "{lines:#?}"
    );
}

#[test]
fn a_bundle_input_is_a_byte_input_whose_recipe_digest_and_length_are_checked() {
    let mini = Mini::new("bundle-no-recipe");
    let zeros = "0".repeat(96);
    with_member(
        &mini,
        "bundle",
        &format!(r#"{{ "assemble": "no-such-recipe", "sha384": "{zeros}", "len": 60 }}"#),
        "payloads/endpoint-good.json",
        "urn:mini:contract:endpoint",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&"conformance/vectors/endpoint.canonical/basic/provisional.json: lint-8: /input/bundle/assemble: `no-such-recipe` is no recipe".to_string()),
        "{lines:#?}"
    );
    let mini = Mini::new("bundle-wrong-digest");
    let real = recipe_of(&mini, "carrier", 60, false);
    let digest = real
        .split("\"sha384\": \"")
        .nth(1)
        .and_then(|rest| rest.get(..96))
        .expect("a digest")
        .to_string();
    with_member(
        &mini,
        "bundle",
        &real.replace(&digest, &zeros),
        "payloads/endpoint-good.json",
        "urn:mini:contract:endpoint",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("conformance/vectors/endpoint.canonical/basic/provisional.json: lint-8: /input/bundle/sha384: `carrier` assembles bytes of SHA-384 `{digest}`")),
        "{lines:#?}"
    );
}

#[test]
fn an_applied_record_judged_by_another_contract_schema_is_red() {
    let mini = Mini::new("file-input-applied-schema");
    with_applied_schemas(&mini);
    with_member(
        &mini,
        "applied",
        r#"{ "file": "payloads/endpoint-good.json" }"#,
        "payloads/endpoint-good.json",
        "urn:equipage:contract:endpoint-output:1",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /input/applied/file: `payloads/endpoint-good.json` is the `applied` a tool hands back, which `clear` names with `urn:equipage:contract:endpoint-output:1`: it is judged by `urn:equipage:contract:applied-record:1`"
    );
}

#[test]
fn the_file_a_byte_input_carries_is_judged_on_the_bytes_layer_too() {
    let mini = Mini::new("file-input-bytes-layer");
    with_applied_schemas(&mini);
    with_member(
        &mini,
        "applied",
        r#"{ "file": "payloads/applied-root-short.json" }"#,
        "payloads/applied-root-short.json",
        "urn:equipage:contract:applied-record:1",
    );
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "\"layer\": \"semantic\"",
        "\"layer\": \"bytes\"",
    );
    let line = one(&mini.check());
    assert!(
        line.starts_with("conformance/vectors/endpoint.canonical/basic/provisional.json: lint-3: /clear/0: `payloads/applied-root-short.json` fails `urn:equipage:contract:applied-record:1`"),
        "{line}"
    );
}

#[test]
fn an_object_that_is_no_byte_input_is_never_judged_as_one() {
    // A member its schema takes whole, as verify/table takes a signer
    // table, may hold the names of the byte forms: it is no byte input.
    let mini = Mini::new("not-a-byte-input");
    with_member(
        &mini,
        "table",
        r#"{ "file": "bad", "b64u": "QR", "assemble": "no-such-recipe" }"#,
        "payloads/endpoint-good.json",
        "urn:mini:contract:endpoint",
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn the_pair_schema_of_an_operation_judges_its_input_and_expectation_together() {
    let mini = Mini::new("pair-schema");
    mini.write(
        "conformance/format/operations/endpoint.canonical/pair.schema.json",
        r#"{
  "$id": "urn:mini:operation:endpoint.canonical:pair",
  "$comment": "0007#3.1 An input of b.example is accepted, in the miniature.",
  "type": "object",
  "additionalProperties": false,
  "required": ["input", "expect"],
  "properties": {
    "input": { "$comment": "0007#3.2 The input.", "type": "object", "additionalProperties": {}, "properties": { "endpoint": { "$comment": "0003#19 The endpoint.", "type": "string" } } },
    "expect": { "$comment": "0007#3.2 The expectation.", "type": "object", "additionalProperties": {}, "properties": { "outcome": { "$comment": "0007#3.2 Accepted.", "const": "accepted" } } }
  }
}
"#,
    );
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 2, "{lines:#?}");
    for vector in ["bad-scheme", "semantic"] {
        assert!(
            lines.iter().any(|line| line.starts_with(&format!(
                "conformance/vectors/endpoint.canonical/basic/{vector}.json: lint-1: /expect/outcome"
            ))),
            "{lines:#?}"
        );
    }
}

#[test]
fn a_file_byte_input_named_in_clear_passes() {
    let mini = Mini::new("file-input");
    with_applied(&mini, r#"{ "file": "payloads/applied.json" }"#);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_file_byte_input_beside_another_form_is_red() {
    let mini = Mini::new("file-input-twice");
    with_applied(
        &mini,
        r#"{ "file": "payloads/applied.json", "b64u": "QQ" }"#,
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&"conformance/vectors/endpoint.canonical/basic/provisional.json: lint-1: /input/applied: a byte input holds exactly one of `b64u`, `assemble`, `file` or `repeat`".to_string()),
        "{lines:#?}"
    );
}

#[test]
fn a_file_byte_input_not_named_in_clear_is_red() {
    let mini = Mini::new("file-input-unnamed");
    with_applied(&mini, r#"{ "file": "payloads/endpoint-bad.json" }"#);
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /input/applied/file: `payloads/endpoint-bad.json` is named in no entry of `clear`, with the schema that judges it"
    );
}

#[test]
fn a_file_byte_input_the_index_does_not_hold_is_red() {
    let mini = Mini::new("file-input-missing");
    with_applied(&mini, r#"{ "file": "payloads/endpoint-gone.json" }"#);
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /input/applied/file: `payloads/endpoint-gone.json` is no file the index holds"
    );
}

#[test]
fn a_file_byte_input_outside_payloads_is_red() {
    let mini = Mini::new("file-input-outside");
    with_applied(&mini, r#"{ "file": "scalars/port.json" }"#);
    let lines = red(&mini.check());
    assert!(
        lines.contains(&"conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /input/applied/file: `scalars/port.json` is no output of the core under payloads/".to_string()),
        "{lines:#?}"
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
        "Bytes.\", \"$ref\": \"urn:equipage:conformance:vector:1#/$defs/bytes",
        "Bytes.\", \"$ref\": \"urn:equipage:conformance:vector:1#/$defs/byte",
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
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-3: a container vector names the fixture of its class under format/fixtures/"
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

/// Leaves out `bad-scheme`, whose change is in a clear file its input does not
/// name: beside `accepted`, with one assembled input for the two, it would hand
/// the operation what its twin hands it (lint rule 4).
fn without_bad_scheme(mini: &Mini) {
    fs::remove_file(mini.root.join(BAD_FILE)).expect("bad-scheme removed");
    mini.edit(
        MUTATION_SHARD,
        "  { \"id\": \"M-mini-dash-accepted\", \"record_mutation\": null, \"forbidden\": \"a dash accepted in a label\", \"reddens\": [\"endpoint/basic/bad-scheme\"] },\n",
        "",
    );
}

/// The miniature with `semantic` a container vector naming `fixture`, and
/// its twin, both assembling the free-shape recipe `broken`.
fn container_of(name: &str, fixture: &str) -> Mini {
    let mini = Mini::new(name);
    without_bad_scheme(&mini);
    let key = recipe_of(&mini, "broken", 26, true);
    for file in [SEMANTIC_FILE, ACCEPTED_FILE] {
        mini.edit(
            file,
            "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
            &format!("\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {key} }}"),
        );
    }
    mini.edit(
        SEMANTIC_FILE,
        "\"layer\": \"semantic\",",
        &format!("\"layer\": \"container\", \"fixture\": \"{fixture}\","),
    );
    mini
}

#[test]
fn a_container_fixture_of_its_class_passes_and_another_is_red() {
    // The class of a vector that assembles a free-shape recipe is the
    // recipe's reject fixture.
    let run = container_of(
        "container-fixture",
        "format/fixtures/mini/reject-member-added.json",
    )
    .check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr
            .contains(", 1 container fixture(s) of their class, "),
        "{}",
        run.stderr
    );
    let mini = container_of(
        "container-fixture-other",
        "format/fixtures/mini/accept.json",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-3: /fixture: `format/fixtures/mini/accept.json` is not of the vector's class: the reject fixture of the free-shape recipe it assembles, or the accept fixture of its standard recipe's template (format/fixtures/mini/reject-member-added.json)"
        )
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
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-9: /bound/at: `/input/host` is no place of the input of the vector or of a step, and no padded generation file of the starting tree"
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
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stdout}{stderr}");
    // The computed state of each contract, pinned: all thirteen are frozen,
    // since no property of a schema waits for an answer.
    let prefix = "note: crates/equipage-contract/registry/contracts.json: ";
    let states: Vec<&str> = stderr
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .collect();
    let frozen = [
        "typ v1",
        "equipage.bundle/1",
        "equipage.root/1",
        "equipage.delegation/1",
        "equipage.profile/1",
        "equipage.snapshot/1",
        "equipage.resolved/1",
        "equipage.consent/1",
        "equipage.identity/1",
        "applied_format 1",
        "state_format 1",
        "equipage.cli/1",
        "equipage.cli-test/1",
    ];
    let expected: Vec<String> = frozen
        .iter()
        .map(|contract| format!("`{contract}` is frozen"))
        .collect();
    assert_eq!(states, expected, "{stderr}");
    assert!(
        stderr.contains("13 contract(s) of which 13 frozen"),
        "{stderr}"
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
        "\"emitter\": [\"core\", \"state-layer\", \"binary\"]",
        "\"emitter\": [\"core\"]",
    );
    assert_ne!(changed, line, "the published set of `document_too_large`");
    mini.edit(ERRORS, &line, &changed);
    let finding = one(&mini.check());
    assert!(
        finding.ends_with(
            ": `document_too_large`: the member `emitter` is [\"core\"]; the crate gives [\"core\", \"state-layer\", \"binary\"]"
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
    "detail": { "$comment": "0002#7.5 The detail.", "oneOf": [{ "type": "null" }, { "type": "string" }, { "type": "object", "additionalProperties": false, "required": ["step", "uncertain"], "properties": { "step": { "$comment": "0006#7 The step that failed.", "type": "integer" }, "uncertain": { "$comment": "0006#7 Whether the publication is uncertain.", "type": "boolean" } } }, { "type": "object", "additionalProperties": {}, "required": ["root"], "properties": { "root": { "$comment": "0003#42 The root of a consent entry.", "type": "string" } } }] }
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

/// The consent entry of the repository's consent fixture, compact.
const CONSENT_ENTRY: &str = r#"{ "root": "c716527a99265a149a1882ade6190e3437cb7986e84b8cfbc8dfef3a39c4596ff55ff35caae7cc1e2a312619f5ebc003", "organisation": { "id": "example-org", "name": "Example Organisation" }, "resource": "llm-main", "destination": "https://llm.example.org/gateway", "network": "public", "notice": null }"#;

/// A miniature with one refusal of `consent_required` whose detail is
/// `detail`, and the schema of the consent entry, which judges it.
fn with_consent_detail(name: &str, detail: &str) -> Mini {
    let mini = with_refusal(name, "\"consent_required\"", "null", detail);
    let file = "crates/equipage-contract/schemas/consent.schema.json";
    mini.write(
        file,
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(file),
        )
        .expect("the schema of the consent entry"),
    );
    mini
}

#[test]
fn the_detail_of_consent_required_is_a_consent_entry() {
    let run = with_consent_detail("consent-entry", CONSENT_ENTRY).check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    let added = CONSENT_ENTRY.replace(
        "\"notice\": null }",
        "\"notice\": null, \"given_at\": \"2026-12-20T09:00:00Z\" }",
    );
    let line = one(&with_consent_detail("consent-entry-added", &added).check());
    assert!(
        line.starts_with("conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/detail: {")
            && line.ends_with("is no consent entry, the detail of the code `consent_required`: additionalProperties at `/given_at`"),
        "{line}"
    );
    assert_eq!(
        one(&with_consent_detail("consent-entry-word", "\"llm-main\"").check()),
        "conformance/vectors/state/read/basic/conflict.json: lint-6: /expect/detail: \"llm-main\" is no consent entry, the detail of the code `consent_required`: type at ``"
    );
    // An entry on a code that carries no detail is red as any detail is.
    let mini = with_refusal(
        "consent-entry-other-code",
        "\"resource_unknown\"",
        "null",
        CONSENT_ENTRY,
    );
    let line = one(&mini.check());
    assert!(
        line.contains("lint-6: /expect/detail: the code `resource_unknown` carries no detail"),
        "{line}"
    );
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
/// The one template of the miniature: an object with one payload slot.
const MINI_TEMPLATE: &str = r#"{ "template_format": 1, "template": "mini/1", "rule": "0002#1.2", "schema": "urn:equipage:contract:mini:1", "fixture": "format/fixtures/mini/accept.json",
  "text": { "object_open": "{", "object_close": "}", "array_open": "[", "array_close": "]", "separator": ",", "name_open": "\"", "name_close": "\":", "string_open": "\"", "string_close": "\"" },
  "skeleton": [ { "member": "payload", "slot": { "role": "payload" } } ] }
"#;

/// The SHA-384 of `bytes` from the `openssl` of the `PATH`, in lowercase
/// hexadecimal.
fn sha384_hex(mini: &Mini, bytes: &[u8]) -> String {
    let file = mini.base.join(format!(
        "tmp/digest-{}",
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&file, bytes).expect("bytes to hash");
    let output = std::process::Command::new("openssl")
        .args(["dgst", "-sha384", "-r"])
        .arg(&file)
        .output()
        .expect("openssl on the PATH: run through devbox");
    assert!(output.status.success(), "openssl dgst");
    String::from_utf8(output.stdout).expect("UTF-8")[..96].to_string()
}

/// Writes the recipe `name` of the template `mini/1`, whose assembled bytes
/// are `len` long: 14 bytes of skeleton and a payload segment, the
/// base64url of a clear payload of `a`. `operation` adds a free-shape
/// operation and its fixture: a member `extra` of value `1`, added last.
/// Returns the byte input that assembles it, its digest from `openssl`.
fn recipe_of(mini: &Mini, name: &str, len: usize, operation: bool) -> String {
    mini.write("conformance/format/templates/mini/1.json", MINI_TEMPLATE);
    mini.write(
        "conformance/format/fixtures/mini/accept.json",
        "{\"payload\":\"e30\"}",
    );
    let base = if operation { len - 10 } else { len };
    let segment_len = base - 14;
    let count = (1..segment_len)
        .find(|count: &usize| (4 * count).div_ceil(3) == segment_len)
        .expect("a length a base64url text can have");
    let clear = "a".repeat(count);
    let segment = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(clear.as_bytes());
    mini.write(&format!("conformance/payloads/{name}.json"), &clear);
    let (extra, assembled) = if operation {
        mini.write(
            "crates/equipage-contract/schemas/mini.schema.json",
            r#"{ "$id": "urn:equipage:contract:mini:1", "$comment": "0002#1.2 A miniature container.", "type": "object", "additionalProperties": false, "required": ["payload"], "properties": { "payload": { "$comment": "0002#1.2 The payload.", "type": "string" } } }"#,
        );
        mini.write(
            "conformance/format/fixtures/mini/reject-member-added.json",
            "{\"payload\":\"e30\",\"extra\":1}",
        );
        (
            r#""operation": { "op": "member-added", "at": "", "name": "extra", "value": "1" }, "fixture": "format/fixtures/mini/reject-member-added.json", "#,
            format!("{{\"payload\":\"{segment}\",\"extra\":1}}"),
        )
    } else {
        ("", format!("{{\"payload\":\"{segment}\"}}"))
    };
    assert_eq!(assembled.len(), len);
    mini.write(
        &format!("conformance/recipes/{name}.json"),
        &format!(
            r#"{{ "recipe_format": 1, "template": "mini/1", {extra}"fill": {{ "payload": {{ "clear": "payloads/{name}.json" }} }} }}"#
        ),
    );
    let digest = sha384_hex(mini, assembled.as_bytes());
    format!(r#"{{ "assemble": "{name}", "sha384": "{digest}", "len": {len} }}"#)
}

fn with_bound(name: &str, key: &str, bound: &str) -> Mini {
    with_bound_on(name, "key", key, bound)
}

/// The semantic vector of the miniature with a bound and, when given, the
/// input member `member` holding `value`.
fn with_bound_on(name: &str, member: &str, value: &str, bound: &str) -> Mini {
    let mini = Mini::new(name);
    // A byte input `{ "assemble": "carrier", "len": N }` is a real recipe of
    // that length.
    let real;
    let value = match value.strip_prefix(r#"{ "assemble": "carrier", "len": "#) {
        Some(rest) => {
            let len = rest.trim_end_matches(" }").parse().expect("a length");
            real = recipe_of(&mini, "carrier", len, false);
            real.as_str()
        }
        None => value,
    };
    let path = format!("{VECTOR_DIR}/semantic.json");
    mini.edit(
        &path,
        "\"seen_red\": null,",
        &format!("\"seen_red\": null, \"bound\": {bound},"),
    );
    if !value.is_empty() {
        // The twin of `semantic` holds the same member: the bound is the one
        // thing judged.
        without_bad_scheme(&mini);
        for file in [path.as_str(), ACCEPTED_FILE] {
            mini.edit(
                file,
                "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
                &format!(
                    "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"{member}\": {value} }}"
                ),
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
            r#"{ "assemble": "carrier", "len": 131073 }"#,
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
        r#"{ "assemble": "carrier", "len": 131072 }"#,
        r#"{ "constant": "bundle_max_bytes", "offset": 1, "at": "/input/key" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /input/key: measures 131072 byte(s); the constant `bundle_max_bytes` (131072) plus the offset 1 gives 131073"
    );
}

/// The repeated bytes of the miniature: a head of one byte, a unit of two
/// bytes 65 536 times and a tail of one byte, 131 074 bytes expanded.
const REPEAT_131074: &str =
    r#"{ "repeat": { "head": "AA", "unit": "AAA", "count": 65536, "tail": "AA" } }"#;

/// The semantic vector of the miniature and its two twins, each holding
/// `key` at `/input/key` and, where given, its own `bound` (twins of a
/// boundary vector measure their own bytes).
fn with_repeat(name: &str, key: &str, bounds: [Option<&str>; 3]) -> Mini {
    let mini = Mini::new(name);
    let semantic = format!("{VECTOR_DIR}/semantic.json");
    for (file, bound) in [semantic.as_str(), ACCEPTED_FILE, BAD_FILE]
        .into_iter()
        .zip(bounds)
    {
        let bound = bound
            .map(|bound| format!("\"bound\": {bound}, "))
            .unwrap_or_default();
        mini.edit(
            file,
            "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
            &format!(
                "{bound}\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {key} }}"
            ),
        );
    }
    mini
}

const BOUND_131074: &str = r#"{ "constant": "bundle_max_bytes", "offset": 2, "at": "/input/key" }"#;

#[test]
fn a_repeat_at_the_place_its_bound_measures_is_measured_from_its_parts() {
    let all = [Some(BOUND_131074); 3];
    let run = with_repeat("repeat-bound", REPEAT_131074, all).check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(", 3 bound(s) measured; "),
        "{}",
        run.stderr
    );
    let off = r#"{ "constant": "bundle_max_bytes", "offset": 1, "at": "/input/key" }"#;
    let mini = with_repeat(
        "repeat-bound-off",
        REPEAT_131074,
        [Some(off), Some(BOUND_131074), Some(BOUND_131074)],
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /input/key: measures 131074 byte(s); the constant `bundle_max_bytes` (131072) plus the offset 1 gives 131073"
    );
}

#[test]
fn a_repeat_away_from_the_place_a_bound_measures_is_red() {
    let elsewhere =
        r#"{ "constant": "endpoint_input_max_bytes", "offset": -1004, "at": "/input/endpoint" }"#;
    let mini = with_repeat(
        "repeat-elsewhere",
        REPEAT_131074,
        [Some(elsewhere), Some(BOUND_131074), Some(BOUND_131074)],
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /input/key: a `repeat` stands only at the place the vector's `bound` measures, which is `/input/endpoint`"
    );
    let mini = with_repeat(
        "repeat-no-bound",
        REPEAT_131074,
        [None, Some(BOUND_131074), Some(BOUND_131074)],
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /input/key: a `repeat` stands only at the place the vector's `bound` measures, and the vector declares no `bound`"
    );
}

#[test]
fn a_repeat_whose_part_is_not_canonical_or_beside_another_form_is_red() {
    for (name, key, finding) in [
        (
            "repeat-head-not-canonical",
            r#"{ "repeat": { "head": "AB", "unit": "AAA", "count": 65536, "tail": "AA" } }"#,
            "/input/key/repeat/head: not canonical base64url without padding",
        ),
        (
            "repeat-unit-not-canonical",
            r#"{ "repeat": { "head": "AA", "unit": "AAB", "count": 65536, "tail": "AA" } }"#,
            "/input/key/repeat/unit: not canonical base64url without padding",
        ),
        (
            "repeat-tail-not-canonical",
            r#"{ "repeat": { "head": "AA", "unit": "AAA", "count": 65536, "tail": "AB" } }"#,
            "/input/key/repeat/tail: not canonical base64url without padding",
        ),
    ] {
        let mini = with_repeat(name, key, [Some(BOUND_131074); 3]);
        let lines = red(&mini.check());
        assert!(
            lines.contains(&format!(
                "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: {finding}"
            )),
            "{name}: {lines:#?}"
        );
    }
    let mini = with_repeat(
        "repeat-beside-b64u",
        r#"{ "repeat": { "unit": "AAA", "count": 65537 }, "b64u": "AA" }"#,
        [Some(BOUND_131074); 3],
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&"conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /input/key: a byte input holds exactly one of `b64u`, `assemble`, `file` or `repeat`".to_string()),
        "{lines:#?}"
    );
}

#[test]
fn a_repeat_outside_its_schema_is_red() {
    for (name, key) in [
        (
            "repeat-unit-empty",
            r#"{ "repeat": { "head": "AA", "unit": "", "count": 1, "tail": "AA" } }"#,
        ),
        (
            "repeat-count-zero",
            r#"{ "repeat": { "unit": "AAA", "count": 0 } }"#,
        ),
        ("repeat-count-missing", r#"{ "repeat": { "unit": "AAA" } }"#),
        ("repeat-unit-missing", r#"{ "repeat": { "count": 3 } }"#),
        (
            "repeat-member-added",
            r#"{ "repeat": { "unit": "AAA", "count": 65537, "pad": "AA" } }"#,
        ),
        ("repeat-nothing", r#"{}"#),
        (
            "repeat-beside-a-note",
            r#"{ "repeat": { "unit": "AAA", "count": 65537 }, "note": "x" }"#,
        ),
        (
            "repeat-head-not-a-string",
            r#"{ "repeat": { "head": 5, "unit": "AAA", "count": 65537 } }"#,
        ),
        (
            "repeat-count-not-an-integer",
            r#"{ "repeat": { "unit": "AAA", "count": "65537" } }"#,
        ),
        ("repeat-not-an-object", r#"{ "repeat": "AAA" }"#),
        (
            "repeat-unit-outside-the-alphabet",
            r#"{ "repeat": { "unit": "A!A", "count": 65537 } }"#,
        ),
        (
            "repeat-head-outside-the-alphabet",
            r#"{ "repeat": { "head": "A!", "unit": "AAA", "count": 65537 } }"#,
        ),
        (
            "repeat-tail-outside-the-alphabet",
            r#"{ "repeat": { "unit": "AAA", "count": 65537, "tail": "A!" } }"#,
        ),
        (
            "repeat-unit-not-a-string",
            r#"{ "repeat": { "unit": 5, "count": 65537 } }"#,
        ),
        (
            "repeat-tail-not-a-string",
            r#"{ "repeat": { "unit": "AAA", "count": 65537, "tail": 5 } }"#,
        ),
    ] {
        let mini = with_repeat(name, key, [Some(BOUND_131074); 3]);
        let lines = red(&mini.check());
        assert!(
            lines.iter().any(|line| line.starts_with(
                "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /input/key: `oneOf`"
            )),
            "{name}: {lines:#?}"
        );
    }
}

#[test]
fn a_repeat_above_its_ceiling_is_red() {
    let key = r#"{ "repeat": { "unit": "AAA", "count": 524289 } }"#;
    let bound = r#"{ "constant": "bundle_max_bytes", "offset": 917506, "at": "/input/key" }"#;
    let mini = with_repeat("repeat-ceiling", key, [Some(bound); 3]);
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 3, "each of the three vectors: {lines:#?}");
    assert!(
        lines.contains(&"conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /input/key: a `repeat` expands to 1048578 bytes, above the ceiling of 1048576".to_string()),
        "{lines:#?}"
    );
    let key = r#"{ "repeat": { "unit": "AAA", "count": 524288 } }"#;
    let bound = r#"{ "constant": "bundle_max_bytes", "offset": 917504, "at": "/input/key" }"#;
    let run = with_repeat("repeat-at-ceiling", key, [Some(bound); 3]).check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    // One byte past the ceiling, with a unit of one byte.
    let key = r#"{ "repeat": { "unit": "AA", "count": 1048577 } }"#;
    let bound = r#"{ "constant": "bundle_max_bytes", "offset": 917505, "at": "/input/key" }"#;
    let lines = red(&with_repeat("repeat-ceiling-one-byte", key, [Some(bound); 3]).check());
    assert!(
        lines.contains(&"conformance/vectors/endpoint.canonical/basic/semantic.json: lint-1: /input/key: a `repeat` expands to 1048577 bytes, above the ceiling of 1048576".to_string()),
        "{lines:#?}"
    );
    let key = r#"{ "repeat": { "unit": "AA", "count": 1048576 } }"#;
    let bound = r#"{ "constant": "bundle_max_bytes", "offset": 917504, "at": "/input/key" }"#;
    let run = with_repeat("repeat-at-ceiling-one-byte", key, [Some(bound); 3]).check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

/// The projection of `endpoint.canonical` in the miniature, with the tree a
/// step leaves, as the expectation of a state operation gives it.
const EXPECT_WITH_BYTES: &str = r#"{
  "$id": "urn:mini:operation:endpoint.canonical:expect",
  "$comment": "0007#3.1 The projection of endpoint.canonical in the miniature.",
  "type": "object",
  "additionalProperties": false,
  "required": ["outcome"],
  "properties": {
    "outcome": { "$comment": "0007#3.2 Accepted or refused.", "enum": ["accepted", "refused"] },
    "canonical": { "$comment": "0003#19 The canonical form.", "type": "string", "x-provisional": "B1" },
    "tree": { "$comment": "0007#3.2 The tree left.", "$ref": "urn:equipage:conformance:vector:1#/$defs/tree" },
    "held": { "$comment": "0007#3.2 Bytes the expectation compares, which no runner builds.", "$ref": "urn:equipage:conformance:vector:1#/$defs/bytes" }
  }
}
"#;

#[test]
fn a_repeat_in_a_step_expectation_is_red() {
    let mini = Mini::new("repeat-step-expect");
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    mini.write(
        &format!("{VECTOR_DIR}/steps.json"),
        &vector(
            "steps",
            "limit",
            "semantic",
            "null",
            r#""mutations": [],
  "bound": { "constant": "bundle_max_bytes", "offset": 0, "at": "/steps/0/expect/held" },
  "steps": [ { "operation": "endpoint.canonical", "input": { "endpoint": "https://a.example/v1" }, "expect": { "outcome": "accepted", "held": { "repeat": { "unit": "AA", "count": 131072 } } } } ]"#,
        ),
    );
    // The bound there is red too: a bound measures an input.
    assert_eq!(
        red(&mini.check()),
        [
            "conformance/vectors/endpoint.canonical/basic/steps.json: lint-1: /steps/0/expect/held: a `repeat` never stands in an expectation, which no runner expands",
            "conformance/vectors/endpoint.canonical/basic/steps.json: lint-9: /bound/at: `/steps/0/expect/held` is no place of the input of the vector or of a step, and no padded generation file of the starting tree",
        ]
    );
}

#[test]
fn a_repeat_in_a_vector_expectation_is_red_once() {
    let mini = Mini::new("repeat-vector-expect");
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    mini.write(
        &format!("{VECTOR_DIR}/expect-tree.json"),
        &vector(
            "expect-tree",
            "limit",
            "semantic",
            "null",
            r#""mutations": [],
  "input": { "endpoint": "https://a.example/v1" },
  "expect": { "outcome": "accepted", "held": { "repeat": { "unit": "AA", "count": 3 } } }"#,
        ),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/expect-tree.json: lint-1: /expect/held: a `repeat` never stands in an expectation, which no runner expands"
    );
}

/// The two forms of a vector whose expectation holds a tree: the vector's
/// own (`/expect/held`) and a step's
/// (`/steps/0/expect/held`).
const EXPECT_TREE_FORMS: [(&str, &str); 2] = [("expect", ""), ("steps", "/steps/0")];

/// Writes `<form>.json`, a vector of the miniature whose expected tree
/// holds one file of content `content`, in the form `form` of
/// [`EXPECT_TREE_FORMS`]; `extra` adds members to the vector.
fn expect_tree_vector(mini: &Mini, form: &str, content: &str, extra: &str) {
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let expect = format!(r#"{{ "outcome": "accepted", "held": {content} }}"#);
    let operation = if form == "steps" {
        format!(
            r#""steps": [ {{ "operation": "endpoint.canonical", "input": {{ "endpoint": "https://a.example/v1" }}, "expect": {expect} }} ]"#
        )
    } else {
        format!(
            r#""input": {{ "endpoint": "https://a.example/v1" }},
  "expect": {expect}"#
        )
    };
    mini.write(
        &format!("{VECTOR_DIR}/{form}.json"),
        &vector(
            form,
            "positive",
            "semantic",
            "null",
            &format!("\"mutations\": [],\n  {operation}{extra}"),
        ),
    );
}

#[test]
fn a_recipe_in_an_expected_tree_held_to_its_bytes_passes() {
    // The valid twin of the three findings below, in both forms.
    for (form, _) in EXPECT_TREE_FORMS {
        let mini = Mini::new(&format!("expect-tree-recipe-{form}"));
        let real = recipe_of(&mini, "carrier", 60, false);
        expect_tree_vector(&mini, form, &real, "");
        let run = mini.check();
        assert_eq!(run.code, Some(0), "{form}: {}{}", run.stdout, run.stderr);
    }
}

#[test]
fn an_expected_tree_that_names_no_recipe_is_red() {
    let zeros = "0".repeat(96);
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = Mini::new(&format!("expect-tree-no-recipe-{form}"));
        expect_tree_vector(
            &mini,
            form,
            &format!(r#"{{ "assemble": "no-such-recipe", "sha384": "{zeros}", "len": 60 }}"#),
            "",
        );
        assert_eq!(
            one(&mini.check()),
            format!(
                "{VECTOR_DIR}/{form}.json: lint-8: {prefix}/expect/held/assemble: `no-such-recipe` is no recipe"
            )
        );
    }
}

#[test]
fn an_expected_tree_off_its_recipe_length_is_red() {
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = Mini::new(&format!("expect-tree-length-{form}"));
        let real = recipe_of(&mini, "carrier", 60, false);
        expect_tree_vector(&mini, form, &real.replace("\"len\": 60", "\"len\": 61"), "");
        assert_eq!(
            one(&mini.check()),
            format!(
                "{VECTOR_DIR}/{form}.json: lint-8: {prefix}/expect/held/len: `carrier` assembles 60 bytes"
            )
        );
    }
}

#[test]
fn an_expected_tree_off_its_recipe_digest_is_red() {
    let zeros = "0".repeat(96);
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = Mini::new(&format!("expect-tree-digest-{form}"));
        let real = recipe_of(&mini, "carrier", 60, false);
        let digest = real
            .split("\"sha384\": \"")
            .nth(1)
            .and_then(|rest| rest.get(..96))
            .expect("a digest")
            .to_string();
        expect_tree_vector(&mini, form, &real.replace(&digest, &zeros), "");
        assert_eq!(
            one(&mini.check()),
            format!(
                "{VECTOR_DIR}/{form}.json: lint-8: {prefix}/expect/held/sha384: `carrier` assembles bytes of SHA-384 `{digest}`"
            )
        );
    }
}

/// The byte input of `golden/envelope`, the recipe of two signature
/// entries of the miniature with its recipes.
fn golden_content(mini: &Mini) -> String {
    let golden = mini.read("conformance/keys/test/golden/envelope.bytes");
    format!(
        "{{ \"assemble\": \"golden/envelope\", \"sha384\": \"{}\", \"len\": {} }}",
        sha384_hex(mini, golden.as_bytes()),
        golden.len()
    )
}

#[test]
fn a_recipe_of_two_entries_in_an_expected_tree_asks_for_no_sibling() {
    // An output the runner compares is no input of two entries: lint rule 7
    // asks for no sibling in the other order, in either form.
    for (form, _) in EXPECT_TREE_FORMS {
        let mini = with_recipes(&format!("expect-tree-no-sibling-{form}"));
        let golden = golden_content(&mini);
        expect_tree_vector(&mini, form, &golden, "");
        let run = mini.check();
        assert_eq!(run.code, Some(0), "{form}: {}{}", run.stdout, run.stderr);
    }
}

/// Writes the siblings `pair` and `pair-reversed` in the form `form` of
/// [`EXPECT_TREE_FORMS`]: their inputs assemble `golden/envelope` and its
/// sibling, and their expected trees hold `mine` and `theirs`.
fn expect_tree_siblings(mini: &Mini, form: &str, mine: &str, theirs: &str) {
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let golden = golden_content(mini);
    let reversed = reversed_golden_key(mini);
    for (name, other, key, content) in [
        ("pair", "pair-reversed", &golden, mine),
        ("pair-reversed", "pair", &reversed, theirs),
    ] {
        let input = format!(r#"{{ "endpoint": "https://a.example/v1", "key": {key} }}"#);
        let expect = format!(r#"{{ "outcome": "accepted", "held": {content} }}"#);
        let operation = if form == "steps" {
            format!(
                r#""steps": [ {{ "operation": "endpoint.canonical", "input": {input}, "expect": {expect} }} ]"#
            )
        } else {
            format!("\"input\": {input},\n  \"expect\": {expect}")
        };
        mini.write(
            &format!("{VECTOR_DIR}/{name}.json"),
            &vector(
                name,
                "positive",
                "semantic",
                "null",
                &format!(
                    "\"mutations\": [],\n  {operation},\n  \"permutation_of\": \"endpoint/basic/{other}\""
                ),
            ),
        );
    }
}

#[test]
fn siblings_that_expect_the_same_recipe_in_their_tree_are_red() {
    // The core stores a bundle in its input's order: a sibling expects in
    // its tree the sibling recipe of one of two entries or more, never the
    // same one (record 0007, section 3, rule 2, row `permutation_of`).
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = with_recipes(&format!("expect-tree-same-{form}"));
        let golden = golden_content(&mini);
        expect_tree_siblings(&mini, form, &golden, &golden);
        assert_eq!(
            red(&mini.check()),
            ["pair-reversed", "pair"].map(|name| format!(
                "{VECTOR_DIR}/{name}.json: lint-7: /permutation_of: at `{prefix}/expect/held`, `golden/envelope` holds 2 signature entries, and the sibling's `golden/envelope` is not its sibling in the other order"
            )),
            "{form}"
        );
    }
}

#[test]
fn siblings_that_expect_the_sibling_recipe_outside_a_carrier_differ_in_expect() {
    // The place-by-place comparison takes the sibling recipe of an expected
    // byte place. Outside a carrier of the stored bundle's digest and the
    // content of a generation each sibling leaves in place, the two
    // `expect` still differ there (record 0007, section 3, rule 2, row
    // `permutation_of`).
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = with_recipes(&format!("expect-tree-paired-{form}"));
        let golden = golden_content(&mini);
        let reversed = reversed_golden_key(&mini);
        expect_tree_siblings(&mini, form, &golden, &reversed);
        let mut lines = Vec::new();
        for (name, other) in [("pair-reversed", "pair"), ("pair", "pair-reversed")] {
            for member in ["assemble", "sha384"] {
                lines.push(format!(
                    "{VECTOR_DIR}/{name}.json: lint-7: /permutation_of: `endpoint/basic/{other}` holds another `expect` at `{prefix}/expect/held/{member}`: two siblings in the other order hold the same, but at the stored bundle's digest and at a generation each leaves in place"
                ));
            }
        }
        assert_eq!(red(&mini.check()), lines, "{form}");
    }
}

#[test]
fn siblings_whose_expected_trees_assemble_at_other_places_are_red() {
    // One sibling expects a recipe in its tree, the other raw bytes: the
    // places differ, which is a finding, never a lookup that fails.
    for (form, _) in EXPECT_TREE_FORMS {
        let mini = with_recipes(&format!("expect-tree-places-{form}"));
        let golden = golden_content(&mini);
        expect_tree_siblings(&mini, form, &golden, r#"{ "b64u": "AAAA" }"#);
        let run = mini.check();
        assert_eq!(run.code, Some(1), "{form}: {}{}", run.stdout, run.stderr);
        let places: Vec<String> = red(&run)
            .into_iter()
            .filter(|line| line.contains("at other places"))
            .collect();
        assert_eq!(
            places,
            [("pair-reversed", "pair"), ("pair", "pair-reversed")].map(|(name, other)| format!(
                "{VECTOR_DIR}/{name}.json: lint-7: /permutation_of: `endpoint/basic/{other}` assembles its recipes at other places: a sibling assembles at the same places"
            )),
            "{form}"
        );
    }
}

/// Writes `p.json`, a vector of the miniature with `members` besides its
/// empty `mutations`, and no sibling in the other order.
fn lone_vector(mini: &Mini, members: &str) {
    mini.write(
        &format!("{VECTOR_DIR}/p.json"),
        &vector(
            "p",
            "positive",
            "semantic",
            "null",
            &format!("\"mutations\": [],\n  {members}"),
        ),
    );
}

#[test]
fn a_recipe_of_two_entries_in_a_step_input_or_a_starting_tree_asks_for_a_sibling() {
    // Inputs outside `/input`, a step's and the tree a runner writes before
    // the operation, ask for the sibling in the other order.
    let mini = with_recipes("input-two-entries-step");
    let golden = golden_content(&mini);
    lone_vector(
        &mini,
        &format!(
            r#""steps": [ {{ "operation": "endpoint.canonical", "input": {{ "endpoint": "https://a.example/v1", "key": {golden} }}, "expect": {{ "outcome": "accepted" }} }} ]"#
        ),
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{VECTOR_DIR}/p.json: lint-7: an assembled input holds 2 signature entries and it names no `permutation_of`: every fixture of two entries or more has its sibling in the other order"
        )
    );
    // A starting tree holds a generation file, whose bundle's entries ask
    // for the sibling.
    let mini = with_generation("input-two-entries-tree", "w");
    let generation = generation_content(&mini, "org-a/generation");
    lone_vector(
        &mini,
        &format!(
            r#""environment": {{ "HOME": "scratch" }},
  "tree": [ {{ "root": "HOME", "path": "{}", "type": "file", "mode": "0600", "content": {generation} }} ],
  "input": {{ "endpoint": "https://a.example/v1" }}, "expect": {{ "outcome": "accepted" }}"#,
            generation_path("HOME", "org-a")
        ),
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{VECTOR_DIR}/p.json: lint-7: an assembled input holds 10 signature entries and it names no `permutation_of`: every fixture of two entries or more has its sibling in the other order"
        )
    );
}

#[test]
fn an_expected_tree_gives_a_container_vector_no_fixture_class() {
    // The input assembles a standard recipe, the expected tree a free-shape
    // one: the input alone classes the vector.
    for (fixture, red) in [
        ("format/fixtures/mini/accept.json", false),
        ("format/fixtures/mini/reject-member-added.json", true),
    ] {
        let mini = Mini::new("expect-tree-class");
        without_bad_scheme(&mini);
        let carrier = recipe_of(&mini, "carrier", 16, false);
        let broken = recipe_of(&mini, "broken", 26, true);
        mini.write(
            "conformance/format/operations/endpoint.canonical/expect.schema.json",
            EXPECT_WITH_BYTES,
        );
        for file in [SEMANTIC_FILE, ACCEPTED_FILE] {
            mini.edit(
                file,
                "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
                &format!(
                    "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {carrier} }}"
                ),
            );
        }
        mini.edit(
            SEMANTIC_FILE,
            "\"layer\": \"semantic\",",
            &format!("\"layer\": \"container\", \"fixture\": \"{fixture}\","),
        );
        mini.edit(
            SEMANTIC_FILE,
            "\"expect\": { \"outcome\": \"refused\" }",
            &format!("\"expect\": {{ \"outcome\": \"refused\", \"held\": {broken} }}"),
        );
        let run = mini.check();
        if red {
            assert_eq!(
                one(&run),
                format!(
                    "{SEMANTIC_FILE}: lint-3: /fixture: `{fixture}` is not of the vector's class: the reject fixture of the free-shape recipe it assembles, or the accept fixture of its standard recipe's template (format/fixtures/mini/accept.json)"
                )
            );
        } else {
            assert_eq!(run.code, Some(0), "{fixture}: {}{}", run.stdout, run.stderr);
        }
    }
}

#[test]
fn a_recipe_in_an_expected_tree_routes_no_twin() {
    // `bad-scheme` changes a clear file of `accepted`; the recipe of that
    // clear file in its expected tree makes it no change of the recipe
    // share. The empty tree is the control.
    for with_recipe in [false, true] {
        let mini = Mini::new("expect-tree-twin");
        let _ = recipe_of(&mini, "carrier", 16, false);
        mini.write(
            "conformance/format/operations/endpoint.canonical/expect.schema.json",
            EXPECT_WITH_BYTES,
        );
        let clear = mini.read("conformance/payloads/endpoint-bad.json");
        let segment = b64u(clear.as_bytes());
        mini.write(
            "conformance/recipes/badwrap.json",
            r#"{ "recipe_format": 1, "template": "mini/1", "fill": { "payload": { "clear": "payloads/endpoint-bad.json" } } }"#,
        );
        let assembled = format!("{{\"payload\":\"{segment}\"}}");
        let content = format!(
            r#"{{ "assemble": "badwrap", "sha384": "{}", "len": {} }}"#,
            sha384_hex(&mini, assembled.as_bytes()),
            assembled.len()
        );
        let held = if with_recipe {
            format!(", \"held\": {content}")
        } else {
            String::new()
        };
        mini.edit(
            BAD_FILE,
            "\"expect\": { \"outcome\": \"refused\" }",
            &format!("\"expect\": {{ \"outcome\": \"refused\"{held} }}"),
        );
        let run = mini.check();
        assert_eq!(
            run.code,
            Some(0),
            "{with_recipe}: {}{}",
            run.stdout,
            run.stderr
        );
    }
}

/// The miniature with its recipes, the key `org-a-signer-1` held for
/// `endpoint/basic/semantic`, and the findings of `golden/envelope.json`.
fn held_key_lines(mini: &Mini) -> Vec<String> {
    mini.edit(
        "conformance/keys/test/manifest.json",
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": null,"#,
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": "endpoint/basic/semantic","#,
    );
    red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with("conformance/recipes/golden/envelope.json: "))
        .collect()
}

#[test]
fn a_held_key_in_the_expected_tree_of_its_negative_alone_is_red() {
    // The negative a key is held for assembles its recipe as an input: an
    // expected tree is an output, which the key signs nothing for.
    let mini = with_recipes("held-key-expect-tree");
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let golden = golden_content(&mini);
    mini.edit(
        SEMANTIC_FILE,
        "\"expect\": { \"outcome\": \"refused\" }",
        &format!("\"expect\": {{ \"outcome\": \"refused\", \"held\": {golden} }}"),
    );
    assert_eq!(
        held_key_lines(&mini),
        [0, 1].map(|entry| format!(
            "conformance/recipes/golden/envelope.json: lint-8: /fill/signatures/{entry}/signature: `org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `golden/envelope` is no recipe that vector or its sibling in the other order assembles"
        ))
    );
}

#[test]
fn a_held_key_in_the_expected_tree_of_another_vector_is_red() {
    // Any other vector that reaches the recipe, an expected tree too, is
    // one the key is not held for.
    let mini = with_recipes("held-key-foreign-tree");
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let golden = golden_content(&mini);
    mini.edit(
        SEMANTIC_FILE,
        "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
        &format!("\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {golden} }}"),
    );
    mini.edit(
        ACCEPTED_FILE,
        "\"expect\": { \"outcome\": \"accepted\", \"canonical\": \"https://a.example/v1\" }",
        &format!("\"expect\": {{ \"outcome\": \"accepted\", \"canonical\": \"https://a.example/v1\", \"held\": {golden} }}"),
    );
    assert_eq!(
        held_key_lines(&mini),
        [0, 1].map(|entry| format!(
            "conformance/recipes/golden/envelope.json: lint-8: /fill/signatures/{entry}/signature: `org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `endpoint/basic/accepted` assembles `golden/envelope` too"
        ))
    );
}

#[test]
fn a_container_vector_whose_recipe_is_in_its_expected_tree_alone_is_of_no_class() {
    // An expected tree is an output: the inputs alone class the fixture.
    let mini = Mini::new("fixture-class-expect-tree");
    recipe_of(&mini, "carrier", 16, false);
    let broken = recipe_of(&mini, "broken", 26, true);
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"layer\": \"semantic\",",
        "\"layer\": \"container\", \"fixture\": \"format/fixtures/mini/reject-member-added.json\",",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"expect\": { \"outcome\": \"refused\" }",
        &format!("\"expect\": {{ \"outcome\": \"refused\", \"held\": {broken} }}"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-3: /fixture: `format/fixtures/mini/reject-member-added.json` is not of the vector's class: the reject fixture of the free-shape recipe it assembles, or the accept fixture of its standard recipe's template (it assembles no recipe as an input)"
    );
}

#[test]
fn a_held_key_in_the_expected_trees_of_its_negative_and_its_sibling_alone_is_red() {
    // The negative and its sibling in the other order hold the recipe in
    // their expected trees alone: neither assembles it as an input.
    let mini = with_recipes("held-key-sibling-trees");
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let golden = golden_content(&mini);
    let tree = format!("\"held\": {golden}");
    mini.edit(
        SEMANTIC_FILE,
        "\"expect\": { \"outcome\": \"refused\" }",
        &format!("\"expect\": {{ \"outcome\": \"refused\", {tree} }}"),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"seen_red\": null,",
        "\"seen_red\": null, \"permutation_of\": \"endpoint/basic/pair-reversed\",",
    );
    mini.write(
        &format!("{VECTOR_DIR}/pair-reversed.json"),
        &vector(
            "pair-reversed",
            "positive",
            "semantic",
            "null",
            &format!(
                "\"mutations\": [],\n  \"input\": {{ \"endpoint\": \"https://a.example/v1\" }},\n  \"expect\": {{ \"outcome\": \"accepted\", {tree} }},\n  \"permutation_of\": \"endpoint/basic/semantic\""
            ),
        ),
    );
    assert_eq!(
        held_key_lines(&mini),
        [0, 1].map(|entry| format!(
            "conformance/recipes/golden/envelope.json: lint-8: /fill/signatures/{entry}/signature: `org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `golden/envelope` is no recipe that vector or its sibling in the other order assembles"
        ))
    );
}

#[test]
fn a_key_held_for_a_positive_vector_is_red() {
    let mini = with_recipes("held-for-positive");
    mini.edit(
        "conformance/keys/test/manifest.json",
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": null,"#,
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": "endpoint/basic/accepted","#,
    );
    let lines: Vec<String> = red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with("conformance/recipes/golden/envelope.json: "))
        .collect();
    assert_eq!(
        lines,
        [0, 1].map(|entry| format!(
            "conformance/recipes/golden/envelope.json: lint-8: /fill/signatures/{entry}/signature: `org-a-signer-1` is held for `endpoint/basic/accepted`, a positive vector: a key is held for one negative alone"
        ))
    );
}

#[test]
fn a_bound_in_an_expectation_is_red() {
    // A bound measures an input: an expected tree is compared, never built.
    let content = format!(r#"{{ "b64u": "{}" }}"#, b64u(&[0x41u8; 64]));
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = Mini::new(&format!("bound-expect-tree-{form}"));
        mini.write(
            "conformance/format/operations/endpoint.canonical/expect.schema.json",
            EXPECT_WITH_BYTES,
        );
        let expect = format!(r#"{{ "outcome": "accepted", "held": {content} }}"#);
        let operation = if form == "steps" {
            format!(
                r#""steps": [ {{ "operation": "endpoint.canonical", "input": {{ "endpoint": "https://a.example/v1" }}, "expect": {expect} }} ]"#
            )
        } else {
            format!(r#""input": {{ "endpoint": "https://a.example/v1" }}, "expect": {expect}"#)
        };
        let at = format!("{prefix}/expect/held");
        mini.write(
            &format!("{VECTOR_DIR}/{form}.json"),
            &vector(
                form,
                "limit",
                "semantic",
                "null",
                &format!(
                    "\"mutations\": [],\n  \"bound\": {{ \"constant\": \"generation_writer_max_bytes\", \"offset\": 0, \"at\": \"{at}\" }},\n  {operation}"
                ),
            ),
        );
        assert_eq!(
            one(&mini.check()),
            format!(
                "{VECTOR_DIR}/{form}.json: lint-9: /bound/at: `{at}` is no place of the input of the vector or of a step, and no padded generation file of the starting tree"
            )
        );
    }
}

/// Writes `steps.json`, a limit vector of one step whose input holds a
/// key of 64 bytes, its bound at `at` with `offset`.
fn bound_step_vector(mini: &Mini, at: &str, offset: i64) {
    let content = format!(r#"{{ "b64u": "{}" }}"#, b64u(&[0x41u8; 64]));
    mini.write(
        &format!("{VECTOR_DIR}/steps.json"),
        &vector(
            "steps",
            "limit",
            "semantic",
            "null",
            &format!(
                r#""mutations": [],
  "bound": {{ "constant": "generation_writer_max_bytes", "offset": {offset}, "at": "{at}" }},
  "steps": [ {{ "operation": "endpoint.canonical", "input": {{ "endpoint": "https://a.example/v1", "key": {content} }}, "expect": {{ "outcome": "accepted" }} }} ]"#
            ),
        ),
    );
}

#[test]
fn a_bound_at_a_step_member_that_is_no_input_is_red() {
    // `endpoint.canonical` is 18 bytes, the constant 64: a step's
    // `operation` holds bytes to measure, but it is no input.
    let mini = Mini::new("bound-step-operation");
    bound_step_vector(&mini, "/steps/0/operation", -46);
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/steps.json: lint-9: /bound/at: `/steps/0/operation` is no place of the input of the vector or of a step, and no padded generation file of the starting tree"
    );
    let mini = Mini::new("bound-step-input");
    bound_step_vector(&mini, "/steps/0/input/key", 0);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_bound_at_an_input_member_named_expect_passes() {
    // An input member may be named `expect`: it is an input, no
    // expectation.
    const KEY_EXPECT: &str = r#""expect": { "$comment": "0007#3.2 Bytes.", "$ref": "urn:equipage:conformance:vector:1#/$defs/bytes" }, "bundle": {"#;
    let mini = Mini::new("bound-input-expect");
    mini.edit(
        "conformance/format/operations/endpoint.canonical/input.schema.json",
        r#""bundle": {"#,
        KEY_EXPECT,
    );
    let content = format!(r#"{{ "b64u": "{}" }}"#, b64u(&[0x41u8; 64]));
    mini.write(
        &format!("{VECTOR_DIR}/steps.json"),
        &vector(
            "steps",
            "limit",
            "semantic",
            "null",
            &format!(
                r#""mutations": [],
  "bound": {{ "constant": "generation_writer_max_bytes", "offset": 0, "at": "/input/expect" }},
  "input": {{ "endpoint": "https://a.example/v1", "expect": {content} }}, "expect": {{ "outcome": "accepted" }}"#
            ),
        ),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(", 1 bound(s) measured"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_repeat_at_the_bound_of_a_step_input_passes() {
    let mini = Mini::new("repeat-step-input");
    mini.write(
        &format!("{VECTOR_DIR}/steps.json"),
        &vector(
            "steps",
            "limit",
            "semantic",
            "null",
            &format!(
                r#""mutations": [],
  "bound": {BOUND_STEP},
  "steps": [ {{ "operation": "endpoint.canonical", "input": {{ "endpoint": "https://a.example/v1", "key": {REPEAT_131074} }}, "expect": {{ "outcome": "accepted" }} }} ]"#
            ),
        ),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(", 1 bound(s) measured; "),
        "{}",
        run.stderr
    );
}

const BOUND_STEP: &str =
    r#"{ "constant": "bundle_max_bytes", "offset": 2, "at": "/steps/0/input/key" }"#;

/// A string of three Unicode scalar values that holds eight bytes of UTF-8
/// and four UTF-16 units: each of the three counts gives another length.
const THREE_CHARACTERS: &str = "\"a\u{20ac}\u{1f600}\"";

#[test]
fn a_bound_in_characters_counts_the_unicode_scalar_values_of_a_string() {
    assert_eq!(THREE_CHARACTERS.len() - 2, 8);
    assert_eq!(THREE_CHARACTERS.encode_utf16().count() - 2, 4);
    let mini = with_bound_on(
        "bound-characters",
        "label",
        THREE_CHARACTERS,
        r#"{ "constant": "resource_label_max_characters", "offset": -61, "at": "/input/label" }"#,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(", 1 bound(s) measured; "),
        "{}",
        run.stderr
    );
    let mini = with_bound_on(
        "bound-characters-off",
        "label",
        THREE_CHARACTERS,
        r#"{ "constant": "resource_label_max_characters", "offset": -62, "at": "/input/label" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /input/label: measures 3 character(s); the constant `resource_label_max_characters` (64) plus the offset -62 gives 2"
    );
}

#[test]
fn a_bound_in_characters_on_a_byte_input_is_red() {
    for (name, key, said) in [
        (
            "bound-characters-b64u",
            r#"{ "b64u": "AAA" }"#,
            "/bound/at: `/input/key` is a byte input, and `notice_text_max_characters` counts characters: bytes have no characters",
        ),
        (
            "bound-characters-assemble",
            r#"{ "assemble": "carrier", "len": 16 }"#,
            "/bound/at: `/input/key` is a byte input, and `notice_text_max_characters` counts characters: bytes have no characters",
        ),
    ] {
        let mini = with_bound(
            name,
            key,
            r#"{ "constant": "notice_text_max_characters", "offset": -1998, "at": "/input/key" }"#,
        );
        assert_eq!(
            one(&mini.check()),
            format!("conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: {said}"),
            "{name}"
        );
    }
}

#[test]
fn a_bound_on_a_constant_that_is_no_length_is_red() {
    for (name, constant, said) in [
        (
            "bound-seconds",
            "clock_tolerance_seconds",
            "/bound/constant: `clock_tolerance_seconds` counts seconds, and a bound measures a length in bytes or in characters",
        ),
        (
            "bound-list",
            "algorithms",
            "/bound/constant: `algorithms` is a list, and a bound measures a length in bytes or in characters",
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
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /bound/at: `/input/key/b64u` lies inside the byte input `/input/key`: a bound names a whole input, never a place inside one"
    );
    let mini = with_bound(
        "bound-inside-assemble",
        r#"{ "assemble": "carrier", "len": 16 }"#,
        r#"{ "constant": "bundle_max_bytes", "offset": 0, "at": "/input/key/len" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /bound/at: `/input/key/len` lies inside the byte input `/input/key`: a bound names a whole input, never a place inside one"
    );
    let mini = with_bound(
        "bound-inside-b64u-characters",
        r#"{ "b64u": "AAA" }"#,
        r#"{ "constant": "notice_text_max_characters", "offset": -1997, "at": "/input/key/b64u" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/semantic.json: lint-12: /bound/at: `/input/key/b64u` lies inside the byte input `/input/key`: a bound names a whole input, never a place inside one"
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

/// The inputs of `semantic` and of its twin `accepted` given byte inputs
/// that assemble two recipes, `carrier-b` and `carrier`, under a change of
/// the vector that is no change of the recipe share.
fn assembled_inputs(mini: &Mini, follows: &str) {
    let key =
        |recipe: String| format!("\"endpoint\": \"https://a.example/v1\", \"key\": {recipe} }}");
    let carrier = recipe_of(mini, "carrier", 16, false);
    let other = recipe_of(mini, "carrier-b", 18, false);
    mini.edit(
        SEMANTIC_FILE,
        "\"endpoint\": \"https://a.example/v1\" }",
        &key(other),
    );
    mini.edit(
        ACCEPTED_FILE,
        "\"endpoint\": \"https://a.example/v1\" }",
        &key(carrier),
    );
    without_bad_scheme(mini);
    mini.edit(SEMANTIC_FILE, "\"follows\": []", follows);
}

#[test]
fn a_dependent_neither_recomputable_nor_declared_is_red() {
    let mini = Mini::new("dependent-undeclared");
    assembled_inputs(&mini, "\"follows\": []");
    assert_eq!(
        mini.check().stdout.lines().collect::<Vec<_>>(),
        [
            format!(
                "{SEMANTIC_FILE}: lint-4: /twin: /input/key/assemble: a second difference from `endpoint/basic/accepted`, outside the declared change and its dependents"
            ),
            format!(
                "{SEMANTIC_FILE}: lint-4: /twin: /input/key/len: a dependent neither recomputable nor declared in `follows`"
            ),
            format!(
                "{SEMANTIC_FILE}: lint-4: /twin: /input/key/sha384: a dependent neither recomputable nor declared in `follows`"
            ),
        ]
    );
}

#[test]
fn an_assembled_dependent_declared_under_a_change_of_the_vector_is_red() {
    let mini = Mini::new("dependent-assembled");
    assembled_inputs(
        &mini,
        "\"follows\": [\"digest-recomputed\", \"length-updated\"]",
    );
    assert_eq!(
        mini.check().stdout.lines().collect::<Vec<_>>(),
        [
            format!(
                "{SEMANTIC_FILE}: lint-4: /twin: /input/key/assemble: a second difference from `endpoint/basic/accepted`, outside the declared change and its dependents"
            ),
            format!(
                "{SEMANTIC_FILE}: lint-4: /twin: /input/key/len: `length-updated` is declared, and an assembled input changes only with a change of the recipe share, which this change is not: a second difference"
            ),
            format!(
                "{SEMANTIC_FILE}: lint-4: /twin: /input/key/sha384: `digest-recomputed` is declared, and an assembled input changes only with a change of the recipe share, which this change is not: a second difference"
            ),
        ]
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
            "2 twin pair(s) compared, 2 mutation entr(y/ies), 2 derived value(s) recomputed;"
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn a_recomputed_dependent_in_a_clear_file_is_compared_by_what_stands_around_it() {
    let judged = |sound: bool| {
        let mini = Mini::new("dependent-in-a-file");
        derived_inputs(&mini, "\"follows\": [\"digest-recomputed\"]");
        mini.write(
            "crates/equipage-contract/schemas/list.schema.json",
            LIST_SCHEMA,
        );
        for (name, vector) in [
            ("one", SEMANTIC_FILE),
            ("two", ACCEPTED_FILE),
            ("two", BAD_FILE),
        ] {
            let content = mini.read(&format!("conformance/payloads/{name}.json"));
            let digest = openssl_sha384(&mini, &format!("{name}.bin"), content.as_bytes());
            let space = if sound || name == "two" { "" } else { " " };
            mini.write(
                &format!("conformance/payloads/of-{name}.json"),
                &format!("{{ \"items\": [{space}\"{digest}\"] }}\n"),
            );
            let held = format!(
                "{{ \"file\": \"payloads/{name}.json\", \"schema\": \"urn:mini:contract:endpoint\" }}"
            );
            mini.edit(
                vector,
                &held,
                &format!("{held}, {{ \"file\": \"payloads/of-{name}.json\", \"schema\": \"urn:mini:contract:list\" }}"),
            );
            if vector != BAD_FILE {
                mini.edit(
                    vector,
                    "\"derived\": [",
                    &format!("\"derived\": [{{ \"derivation\": \"payload-sha384\", \"file\": \"payloads/of-{name}.json\", \"at\": \"/items/0\", \"parts\": [{{ \"file\": \"payloads/{name}.json\" }}] }}, "),
                );
            }
        }
        mini.check()
    };
    let run = judged(true);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(
        one(&judged(false)),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /clear/2: `payloads/of-one.json` and `payloads/of-two.json` of `endpoint/basic/accepted` hold the same members in other bytes outside the declared change and its dependents: a second difference"
        )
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
fn a_change_of_the_recipe_share_between_vectors_that_assemble_no_recipe_is_red() {
    let mini = Mini::new("change-recipe");
    mini.edit(
        SEMANTIC_FILE,
        "\"op\": \"member-added\"",
        "\"op\": \"signer-removed\", \"signer\": \"org-a-signer-2\"",
    );
    assert_eq!(
        mini.check().stdout.lines().collect::<Vec<_>>(),
        [
            format!(
                "{SEMANTIC_FILE}: lint-4: /twin: /environment: a second difference from `endpoint/basic/accepted`: a change of the recipe share differs at one assembled input alone"
            ),
            format!(
                "{SEMANTIC_FILE}: lint-4: /twin: 0 assembled input(s) name another recipe than in `endpoint/basic/accepted`: a change of the recipe share changes one"
            ),
        ]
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

/// Makes the environment the fault of `bad-scheme`, and the second fault of
/// `both` beside that of `semantic`: a fault the runner hands the operation.
fn with_order_of_environment(mini: &Mini) {
    let clear = "\"clear\": [{ \"file\": \"payloads/endpoint-bad.json\", \"schema\": \"urn:mini:contract:endpoint\", \"fails_at\": \"/endpoint\" }]";
    let valid = "\"clear\": [{ \"file\": \"payloads/endpoint-good.json\", \"schema\": \"urn:mini:contract:endpoint\" }]";
    let added = r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#;
    for (file, change) in [
        (
            BAD_FILE,
            r#""change": { "op": "member-set", "file": "payloads/endpoint-bad.json", "at": "/endpoint", "value": "a-b.example" }, "follows": []"#,
        ),
        (
            ORDER_FILE,
            r#""change": { "op": "member-set", "file": "payloads/endpoint-bad.json", "at": "/endpoint" }, "follows": []"#,
        ),
    ] {
        mini.edit(file, "\"layer\": \"schema\"", "\"layer\": \"semantic\"");
        mini.edit(file, clear, valid);
        mini.edit(file, change, added);
    }
    mini.edit(
        BAD_FILE,
        "\"expect\": { \"outcome\": \"refused\" },",
        "\"environment\": { \"LANG\": \"unset\" },\n  \"expect\": { \"outcome\": \"refused\" },",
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

/// The line of rule 7 on siblings neither of which holds an input in the
/// other order.
fn no_reversed_input(file: &str, sibling: &str) -> String {
    format!(
        "{file}: lint-7: /permutation_of: no input of `{sibling}` holds the sibling in the other order of a recipe of two signature entries or more: two siblings differ by the order of one input at least"
    )
}

#[test]
fn reciprocal_siblings_with_no_input_in_the_other_order_are_red() {
    // One expect, reciprocal, and no input of two entries in the other
    // order: nothing tells the two apart (the #121 condition).
    let mini = Mini::new("siblings");
    with_sibling(&mini);
    assert_eq!(
        red(&mini.check()),
        [
            no_reversed_input(SIBLING_FILE, "endpoint/basic/accepted"),
            no_reversed_input(ACCEPTED_FILE, "endpoint/basic/accepted-sibling"),
        ]
    );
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
        red(&mini.check()),
        [
            format!(
                "{SIBLING_FILE}: lint-7: /permutation_of: `endpoint/basic/accepted` does not name this vector back: `permutation_of` is reciprocal"
            ),
            no_reversed_input(SIBLING_FILE, "endpoint/basic/accepted"),
        ]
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
    assert_eq!(lines.len(), 4, "{lines:#?}");
    assert!(
        lines.contains(&format!("{SIBLING_FILE}: lint-7: /permutation_of: `endpoint/basic/accepted` holds another `expect` at `/expect/canonical`: two siblings in the other order hold the same, but at the stored bundle's digest and at a generation each leaves in place")),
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

// Lint rule 8: derivations, on the four vectors of record 0003, rule 17,
// which the miniature takes from the tree with their mutation shard.

const SLUG_DIR: &str = "conformance/vectors/id.slug/slug";
const SLUG_SHARD: &str = "conformance/mutations/id.slug/slug.json";
const DERIVATIONS: &str = "conformance/format/derivations.json";

/// The file names of the four vectors of record 0003, rule 17.
const SLUG_FILES: [&str; 4] = [
    "stated-constant",
    "two-63-character-identifiers",
    "zero-byte-pair-ab-c",
    "zero-byte-pair-a-bc",
];

/// A vector of `id.slug` of another name, rules, identifiers and slug,
/// made from the tree's `stated-constant`, so that its form is the tree's.
fn slug_vector(name: &str, rules: &str, organisation: &str, resource: &str, slug: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut text = fs::read_to_string(root.join(format!("{SLUG_DIR}/stated-constant.json")))
        .expect("the id.slug vector stated-constant of the tree");
    for (from, to) in [
        (
            "\"id.slug/slug/stated-constant\"".to_string(),
            format!("\"id.slug/slug/{name}\""),
        ),
        (
            "\"rules\": [\"0003#17\"]".to_string(),
            format!("\"rules\": [{rules}]"),
        ),
        (
            "{ \"organisation\": \"example-org\", \"resource\": \"llm-main\" }".to_string(),
            format!("{{ \"organisation\": \"{organisation}\", \"resource\": \"{resource}\" }}"),
        ),
        (
            "\"slug\": \"ba9be02f3aa28973c573\"".to_string(),
            format!("\"slug\": \"{slug}\""),
        ),
    ] {
        assert_eq!(
            text.matches(&from).count(),
            1,
            "`{from}` once in stated-constant"
        );
        text = text.replace(&from, &to);
    }
    text
}

impl Mini {
    /// The miniature with the schemas of `id.slug` of the repository, the
    /// shared scalar definitions their identifiers refer to, and the four
    /// vectors of record 0003, rule 17, with their mutation shard, as the
    /// tree holds them.
    fn with_slug(name: &str) -> Self {
        let mini = Mini::new(name);
        let scalars = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../equipage-contract/schemas/scalars.schema.json");
        mini.write(
            "crates/equipage-contract/schemas/scalars.schema.json",
            &fs::read_to_string(scalars).expect("the shared scalars of the repository"),
        );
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
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for file in SLUG_FILES {
            let path = format!("{SLUG_DIR}/{file}.json");
            let text = fs::read_to_string(root.join(&path)).expect("an id.slug vector of the tree");
            mini.write(&path, &text);
        }
        let shard = fs::read_to_string(root.join(SLUG_SHARD))
            .expect("the id.slug mutation shard of the tree");
        mini.write(SLUG_SHARD, &shard);
        mini
    }
}

/// The tree's four vectors keep what record 0003, rule 17, makes each one
/// witness, which the lint, recomputing a slug from whatever inputs a file
/// holds, cannot tell: the constant the record states, two identifiers of
/// the longest length rule 15 allows, and the pair a missing zero byte
/// would confuse.
#[test]
fn the_four_slug_vectors_of_the_tree_keep_what_they_witness() {
    use equipage_conformance::reader::{Role, read_file};
    use equipage_conformance::value::Json;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |file: &str| -> Json {
        read_file(&root.join(format!("{SLUG_DIR}/{file}.json")), Role::Vector)
            .expect("an id.slug vector of the tree reads")
    };
    let field = |vector: &Json, pointer: &str| -> String {
        vector
            .pointer(pointer)
            .and_then(Json::as_str)
            .unwrap_or_else(|| panic!("{pointer} is a string"))
            .to_string()
    };
    let stated = read("stated-constant");
    assert_eq!(field(&stated, "/input/organisation"), "example-org");
    assert_eq!(field(&stated, "/input/resource"), "llm-main");
    assert_eq!(field(&stated, "/expect/slug"), "ba9be02f3aa28973c573");
    let longest = read("two-63-character-identifiers");
    for pointer in ["/input/organisation", "/input/resource"] {
        assert_eq!(field(&longest, pointer).chars().count(), 63, "{pointer}");
    }
    let ab_c = read("zero-byte-pair-ab-c");
    let a_bc = read("zero-byte-pair-a-bc");
    assert_eq!(
        (
            field(&ab_c, "/input/organisation"),
            field(&ab_c, "/input/resource")
        ),
        ("ab".to_string(), "c".to_string())
    );
    assert_eq!(
        (
            field(&a_bc, "/input/organisation"),
            field(&a_bc, "/input/resource")
        ),
        ("a".to_string(), "bc".to_string())
    );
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
            "; 2 twin pair(s) compared, 3 mutation entr(y/ies), 4 derived value(s) recomputed;"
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

// Lint rule 10: the record lock and the coverage shards.

const SHARD_0001_47: &str = "conformance/records/coverage/0001/47.json";
const SHARD_0002_56: &str = "conformance/records/coverage/0002/56.json";
const SHARD_0003_58: &str = "conformance/records/coverage/0003/58.json";
const SHARD_0006_47: &str = "conformance/records/coverage/0006/47.json";
const SHARD_0006_48: &str = "conformance/records/coverage/0006/48.json";
const ROW_0006_V19: &str = r#"{"line": "0006-V19", "ticket": "not lot 1: lot 3b", "disposition": {"not-data": "lot 3b", "reason": "Two tools on one state"}}"#;
const ROW_0003_V07: &str =
    r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"planned": "#58"}}"##;
const PAIR_STATE_LOCKED: &str = r#"{"code": "state_locked", "detail": null, "disposition": {"waiver": "lot 2", "reason": "Needs a held lock"}}"#;
const PAIR_BUNDLE_INVALID: &str =
    r##"{"code": "bundle_invalid", "detail": null, "disposition": {"planned": "#56"}}"##;
const RULE_0002_11: &str = r#"{"rule": "0002#11", "disposition": {"guard": ["lint-6", "test"]}}"#;

/// The findings of a run, which must hold `expected` among them.
fn red_with(run: &Run, expected: &str) {
    let lines = red(run);
    assert!(
        lines.iter().any(|line| line == expected),
        "`{expected}` is not among {lines:#?}"
    );
}

#[test]
fn an_edited_record_byte_is_red() {
    let mini = Mini::new("record-byte");
    mini.edit(ANNEX, "This annex gives", "This annex Gives");
    let finding = one(&mini.check());
    assert!(
        finding.starts_with("docs/adr/0007-annex-traceability.md: lint-10: its SHA-384 is ")
            && finding.ends_with(": the record changed since its coverage was written"),
        "{finding}"
    );
}

#[test]
fn a_record_of_another_length_is_red_by_its_length_and_its_digest() {
    let mini = Mini::new("record-length");
    let before = mini.read(ANNEX).len();
    mini.edit(ANNEX, "This annex gives", "This annex gives,");
    let lines = red(&mini.check());
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert!(lines[0].contains(": its SHA-384 is "), "{lines:#?}");
    let length = format!(": its length is {}, the lock says {before}:", before + 1);
    assert!(lines[1].contains(&length), "{lines:#?}");
}

#[test]
fn a_record_the_lock_does_not_name_is_red() {
    let mini = Mini::new("record-unlocked");
    mini.write("docs/adr/0009-a-later-record.md", "# 0009\n");
    assert_eq!(
        one(&mini.check()),
        "docs/adr/0009-a-later-record.md: lint-10: a record the lock does not name: run `task conformance:lock`"
    );
}

#[test]
fn a_lock_that_names_no_record_is_red() {
    let mini = Mini::new("record-gone");
    mini.write("docs/adr/0009-a-later-record.md", "# 0009\n");
    mini.lock();
    fs::rename(
        mini.root.join("docs/adr/0009-a-later-record.md"),
        mini.root.join("docs/adr/README.md"),
    )
    .expect("the record renamed to no record name");
    assert_eq!(
        one(&mini.check()),
        "conformance/records/lock.json: lint-10: names `0009-a-later-record.md`, which is no record under docs/adr"
    );
}

#[test]
fn a_missing_lock_is_red() {
    let mini = Mini::new("lock-missing");
    fs::rename(mini.root.join(LOCK), mini.base.join("lock.json")).expect("the lock moved out");
    assert_eq!(
        one(&mini.check()),
        "conformance/records/lock.json: lint-10: the record lock is missing: run `task conformance:lock`"
    );
}

#[test]
fn a_row_without_disposition_is_red() {
    let mini = Mini::new("row-bare");
    mini.edit(
        SHARD_0006_48,
        ROW_0006_V19,
        r#"{"line": "0006-V19", "ticket": "not lot 1: lot 3b"}"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0006/48.json: lint-10: `0006-V19` is a Verification row without a disposition"
    );
}

#[test]
fn a_row_in_two_shards_is_red() {
    let mini = Mini::new("row-twice");
    mini.edit(
        SHARD_0006_47,
        "\"lines\": [\n",
        &format!("\"lines\": [\n    {ROW_0006_V19},\n"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0006/48.json: lint-10: `0006-V19` is written 2 times across the shards (conformance/records/coverage/0006/47.json, conformance/records/coverage/0006/48.json): exactly once"
    );
}

#[test]
fn a_line_of_the_annex_in_no_shard_is_red() {
    let mini = Mini::new("line-missing");
    mini.edit(SHARD_0006_48, &format!("    {ROW_0006_V19},\n"), "");
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage: lint-10: `0006-V19` of the annex is in no shard"
    );
}

#[test]
fn a_shard_line_that_is_no_line_of_the_annex_is_red() {
    let mini = Mini::new("line-unknown");
    mini.edit(
        SHARD_0006_48,
        "\"lines\": [\n",
        "\"lines\": [\n    {\"line\": \"0006-D99\", \"ticket\": \"#60\"},\n",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0006/48.json: lint-10: `0006-D99` is no line of the annex"
    );
}

#[test]
fn a_ticket_other_than_the_annex_writes_is_red() {
    let mini = Mini::new("line-ticket");
    mini.edit(
        SHARD_0001_47,
        r##"{"line": "0001-D01", "ticket": "#47"}"##,
        r##"{"line": "0001-D01", "ticket": "#46"}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0001/47.json: lint-10: `0001-D01`: its ticket is `#46`, where the annex writes `#47`"
    );
}

#[test]
fn a_witness_other_than_the_annex_writes_is_red() {
    let mini = Mini::new("line-witness");
    mini.edit(
        SHARD_0001_47,
        r##""witness": "#52""##,
        r##""witness": "#53""##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0001/47.json: lint-10: `0001-C01`: its witness is `#53`, where the annex writes `#52`"
    );
}

#[test]
fn a_deliverable_with_a_disposition_is_red() {
    let mini = Mini::new("line-disposed");
    mini.edit(
        SHARD_0001_47,
        r##"{"line": "0001-D01", "ticket": "#47"}"##,
        r##"{"line": "0001-D01", "ticket": "#47", "disposition": {"guard": ["lint-6"]}}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0001/47.json: lint-10: `0001-D01` is no Verification row: it has no disposition (a code's pairs have theirs)"
    );
}

#[test]
fn a_row_of_a_later_lot_that_is_not_not_data_is_red() {
    let mini = Mini::new("row-later-lot");
    mini.edit(
        SHARD_0006_48,
        ROW_0006_V19,
        &ROW_0006_V19.replace("\"not-data\": \"lot 3b\"", "\"waiver\": \"lot 3\""),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0006/48.json: lint-10: `0006-V19`: the annex gives it to lot 3b: its disposition is `not-data` `lot 3b`, with its reason"
    );
}

#[test]
fn a_row_of_lot_1_written_not_data_is_red() {
    let mini = Mini::new("row-lot-1");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"not-data": "lot 4", "reason": "A host's"}}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: the annex gives it to a ticket of lot 1: it is no `not-data`, unless the share of lot 1 has landed and its `share` says so"
    );
}

#[test]
fn a_line_in_the_shard_of_another_record_is_red() {
    let mini = Mini::new("line-record");
    mini.edit(SHARD_0006_48, &format!("    {ROW_0006_V19},\n"), "");
    let shard = "conformance/records/coverage/0005/48.json";
    mini.edit(
        shard,
        "\"lines\": [\n",
        &format!("\"lines\": [\n    {ROW_0006_V19},\n"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0005/48.json: lint-10: `0006-V19` belongs to record 0006: its shard is under records/coverage/0006/"
    );
}

#[test]
fn a_pair_without_disposition_is_red() {
    let mini = Mini::new("pair-missing");
    mini.edit(SHARD_0006_48, &format!("    {PAIR_STATE_LOCKED},\n"), "");
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage: lint-10: the pair (`state_locked`, null) is in no shard"
    );
}

#[test]
fn a_pair_in_two_shards_is_red() {
    let mini = Mini::new("pair-twice");
    mini.edit(
        SHARD_0006_47,
        "\"pairs\": [\n",
        &format!("\"pairs\": [\n    {PAIR_STATE_LOCKED},\n"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0006/48.json: lint-10: (`state_locked`, null) is written 2 times across the shards (conformance/records/coverage/0006/47.json, conformance/records/coverage/0006/48.json): exactly once"
    );
}

#[test]
fn a_pair_the_registry_does_not_define_is_red() {
    let mini = Mini::new("pair-unknown");
    mini.edit(
        SHARD_0006_48,
        PAIR_STATE_LOCKED,
        &format!("{PAIR_STATE_LOCKED},\n    {{\"code\": \"state_locked\", \"detail\": \"behind\", \"disposition\": {{\"waiver\": \"lot 2\", \"reason\": \"Needs a held lock\"}}}}"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0006/48.json: lint-10: (`state_locked`, \"behind\") is no pair of the registry"
    );
}

#[test]
fn a_waived_pair_written_otherwise_is_red() {
    let mini = Mini::new("pair-waiver");
    mini.edit(
        SHARD_0006_48,
        PAIR_STATE_LOCKED,
        r#"{"code": "state_locked", "detail": null, "disposition": {"waiver": "lots 2 and 3a", "reason": "Needs a held lock"}}"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0006/48.json: lint-10: (`state_locked`, null): the registry waives its code to lot 2: its disposition is `waiver` `lot 2`, with its reason"
    );
}

#[test]
fn a_waiver_of_a_pair_whose_code_has_vectors_is_red() {
    let mini = Mini::new("pair-waived-vector");
    mini.edit(
        SHARD_0002_56,
        PAIR_BUNDLE_INVALID,
        r#"{"code": "bundle_invalid", "detail": null, "disposition": {"waiver": "lot 2", "reason": "None"}}"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0002/56.json: lint-10: (`bundle_invalid`, null): the registry gives its code a vector witness, no waiver"
    );
}

#[test]
fn a_pair_planned_for_no_witness_ticket_of_its_code_is_red() {
    let mini = Mini::new("pair-planned");
    mini.edit(
        SHARD_0002_56,
        PAIR_BUNDLE_INVALID,
        &PAIR_BUNDLE_INVALID.replace("#56", "#57"),
    );
    red_with(
        &mini.check(),
        "conformance/records/coverage/0002/56.json: lint-10: (`bundle_invalid`, null): planned for #57, which is no witness ticket of its code (#56)",
    );
}

#[test]
fn a_rule_the_registry_cites_in_no_shard_is_red() {
    let mini = Mini::new("rule-missing");
    let shard = "conformance/records/coverage/0002/47.json";
    let text = mini.read(shard);
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.contains("\"rule\": \"0002#11\""))
        .collect();
    assert_eq!(lines.len() + 1, text.lines().count());
    mini.write(shard, &(lines.join("\n").replace(",\n  ]", "\n  ]") + "\n"));
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage: lint-10: the rule `0002#11`, which the registry cites, is in no shard"
    );
}

#[test]
fn a_rule_in_two_shards_is_red() {
    let mini = Mini::new("rule-twice");
    mini.edit(
        SHARD_0002_56,
        "\"rules\": [\n",
        &format!("\"rules\": [\n    {RULE_0002_11},\n"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0002/56.json: lint-10: `0002#11` is written 2 times across the shards (conformance/records/coverage/0002/47.json, conformance/records/coverage/0002/56.json): exactly once"
    );
}

/// The shard of `ticket` with the entry of the rule `rule` of record
/// `record` rewritten as left open on `point`, whatever disposition the
/// shard holds for it: the entry is found by its rule, so the tests rest on
/// no disposition a ticket may change.
fn with_rule_open_on(mini: &Mini, record: &str, ticket: &str, rule: &str, point: &str) {
    let shard = format!("{SHARDS}/{record}/{ticket}.json");
    let marker = format!("\"rule\": \"{rule}\"");
    let text = mini.read(&shard);
    let mut found = 0;
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            if !line.contains(&marker) {
                return line.to_string();
            }
            found += 1;
            let comma = if line.trim_end().ends_with(',') {
                ","
            } else {
                ""
            };
            format!(r##"    {{{marker}, "disposition": {{"open": "{point}"}}}}{comma}"##)
        })
        .collect();
    assert_eq!(found, 1, "{shard}: the entry of `{rule}`");
    mini.write(&shard, &(lines.join("\n") + "\n"));
}

/// Moves record 0007 out of the miniature and locks what is left.
fn without_record_0007(mini: &Mini) {
    fs::rename(mini.root.join(RECORD_0007), mini.base.join("0007.md"))
        .expect("record 0007 moved out");
    mini.lock();
}

/// The one point the miniature's record 0007 lists among those that amend a
/// record, so that the tests of an `open` entry and of a reduction rest on
/// no point the owner may answer.
const MINI_POINT: &str = "Z9";

/// The row of [`MINI_POINT`].
const MINI_ROW: &str = "| Z9 | A point the miniature adds | 0003 rule 34 | none | none |\n";

/// The points that amend a record in the miniature's record 0007 are
/// [`MINI_POINT`] alone, whatever the real record lists there; then locks the
/// records again.
fn with_mini_point(mini: &Mini) {
    let text = mini.read(RECORD_0007);
    let (before, rest) = text
        .split_once("*These amend a record.*")
        .expect("the points that amend a record");
    let (_, after) = rest
        .split_once("*These block nothing.*")
        .expect("the points that block nothing");
    let table = "| Point | Question | Amends, record and rule | Witness vector | Contract that waits |\n| --- | --- | --- | --- | --- |\n";
    mini.write(
        RECORD_0007,
        &format!(
            "{before}*These amend a record.*\n\n{table}{MINI_ROW}\n*These block nothing.*{after}"
        ),
    );
    mini.lock();
}

const NO_RECORD_0007: &str = "docs/adr: lint-10: record 0007 is not under docs/adr, or cannot be read as text: no `open` entry of the shards is judged";

#[test]
fn an_open_entry_on_a_point_record_0007_still_lists_passes() {
    // Lint rule 10 checks that the point is listed, not which rule it amends.
    let mini = Mini::new("open-listed");
    with_mini_point(&mini);
    with_rule_open_on(&mini, "0003", "50", "0003#34", MINI_POINT);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_open_entry_passes_on_a_row_written_without_spaces_or_with_more() {
    for (name, row) in [("open-row-tight", "|Z9|"), ("open-row-loose", " |  Z9  |")] {
        let mini = Mini::new(name);
        with_mini_point(&mini);
        mini.edit(RECORD_0007, "| Z9 |", row);
        mini.lock();
        with_rule_open_on(&mini, "0003", "50", "0003#34", MINI_POINT);
        let run = mini.check();
        assert_eq!(run.code, Some(0), "{name}: {}{}", run.stdout, run.stderr);
    }
}

#[test]
fn an_open_entry_passes_on_a_suffixed_point_record_0007_lists() {
    let mini = Mini::new("open-row-suffixed");
    with_mini_point(&mini);
    mini.edit(
        RECORD_0007,
        "| Z9 |",
        "| Z9a | A suffixed point | 0003 rule 34 | none | none |\n| Z9 |",
    );
    mini.lock();
    with_rule_open_on(&mini, "0003", "50", "0003#34", "Z9a");
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_open_entry_on_a_point_record_0007_no_longer_lists_is_red() {
    // R3 amended rule 10 of record 0003, whose entry #58 owes.
    let mini = Mini::new("open-answered");
    with_rule_open_on(&mini, "0003", "58", "0003#10", "R3");
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003#10`: open on `R3`, which record 0007 no longer lists under \"What stays open\": the entry is owed its disposition"
    );
}

#[test]
fn a_missing_record_0007_is_red_without_any_open_entry() {
    let mini = Mini::new("record-0007-missing");
    without_record_0007(&mini);
    assert_eq!(one(&mini.check()), NO_RECORD_0007);
}

#[test]
fn a_missing_record_0007_is_red_beside_missing_shards() {
    let mini = Mini::new("record-0007-and-shards-missing");
    without_record_0007(&mini);
    fs::rename(mini.root.join(SHARDS), mini.base.join("coverage")).expect("the shards moved out");
    let findings = red(&mini.check());
    assert_eq!(findings.len(), 2, "{findings:#?}");
    for expected in [
        NO_RECORD_0007,
        "conformance/records/coverage: lint-10: the coverage shards are missing: nothing of the annex is covered",
    ] {
        assert!(
            findings.iter().any(|line| line == expected),
            "`{expected}` is not among {findings:#?}"
        );
    }
}

#[test]
fn an_open_entry_without_record_0007_is_reported_once_for_the_record() {
    let mini = Mini::new("open-unread");
    with_rule_open_on(&mini, "0003", "50", "0003#34", MINI_POINT);
    without_record_0007(&mini);
    assert_eq!(one(&mini.check()), NO_RECORD_0007);
}

#[test]
fn a_rule_no_entry_of_the_registry_cites_is_red() {
    let mini = Mini::new("rule-uncited");
    mini.edit(
        SHARD_0002_56,
        "\"rules\": [\n",
        "\"rules\": [\n    {\"rule\": \"0002#99\", \"disposition\": {\"planned\": \"#56\"}},\n",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0002/56.json: lint-10: `0002#99` is cited by no entry of the registry"
    );
}

#[test]
fn a_provisional_vector_counted_as_coverage_is_red() {
    let mini = Mini::new("coverage-blocked");
    let path = format!("{VECTOR_DIR}/provisional.json");
    mini.edit(&path, "\"coverage\": []", "\"coverage\": [\"0003-V07\"]");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"vectors": ["endpoint/basic/provisional"]}}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: `endpoint/basic/provisional` is blocked, it waits for B1: a blocked vector counts as no coverage"
    );
}

#[test]
fn a_vector_that_covers_its_row_is_counted() {
    let mini = Mini::new("coverage-vector");
    let path = format!("{VECTOR_DIR}/provisional.json");
    mini.edit(&path, "\"provisional\": \"B1\"", "\"provisional\": null");
    mini.edit(
        &path,
        "\"canonical\": \"unset\"",
        "\"canonical\": \"https://b.example\"",
    );
    mini.edit(&path, "\"coverage\": []", "\"coverage\": [\"0003-V07\"]");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"vectors": ["endpoint/basic/provisional"]}}"##,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(", 1 of them by vectors;"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_vector_that_does_not_name_its_row_or_does_not_exist_is_red() {
    let mini = Mini::new("coverage-unnamed");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"vectors": ["endpoint/basic/accepted", "endpoint/basic/gone"]}}"##,
    );
    let lines = red(&mini.check());
    assert_eq!(
        lines,
        [
            "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: `endpoint/basic/accepted` does not name it in its `coverage`",
            "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: `endpoint/basic/gone` is no vector",
        ]
    );
}

#[test]
fn a_guard_that_is_no_member_of_the_gate_is_red() {
    let mini = Mini::new("guard-unknown");
    mini.edit(
        "conformance/records/coverage/0002/47.json",
        RULE_0002_11,
        r#"{"rule": "0002#11", "disposition": {"guard": ["lint-6", "lint-66"]}}"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0002/47.json: lint-10: `0002#11`: `lint-66` is no member of the gate and no rule of the lint"
    );
}

#[test]
fn a_planned_entry_in_the_shard_of_another_ticket_is_red() {
    let mini = Mini::new("planned-elsewhere");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"planned": "#61"}}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: planned for #61, in the shard of #58: a planned entry lives in the shard of the ticket that fills it"
    );
}

#[test]
fn host_data_that_names_no_host_table_is_red() {
    let mini = Mini::new("host-data");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"host-data": "hosts/example/efforts.json"}}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: `hosts/example/efforts.json` is no host table of conformance/hosts/"
    );
    mini.edit(
        SHARD_0003_58,
        "hosts/example/efforts.json",
        "payloads/endpoint-good.json",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: `payloads/endpoint-good.json` is no host table of conformance/hosts/"
    );
}

#[test]
fn a_lock_outside_its_schema_is_red() {
    let mini = Mini::new("lock-schema");
    mini.edit(LOCK, "\"lock_format\": 1,", "\"lock_format\": 2,");
    let finding = one(&mini.check());
    assert!(
        finding.starts_with("conformance/records/lock.json: lint-10: /lock_format: `const`"),
        "{finding}"
    );
}

#[test]
fn a_shard_whose_record_or_ticket_is_not_its_place_is_red() {
    let mini = Mini::new("shard-place");
    mini.edit(
        SHARD_0006_48,
        r##""record": "0006", "ticket": "#48""##,
        r##""record": "0005", "ticket": "#47""##,
    );
    assert_eq!(
        red(&mini.check()),
        [
            "conformance/records/coverage/0006/48.json: lint-10: its `record` is not `0006`, the name of its directory",
            "conformance/records/coverage/0006/48.json: lint-10: its `ticket` is not `#48`, the name of its file",
        ]
    );
}

#[test]
fn a_file_under_records_that_is_no_shard_is_red() {
    let mini = Mini::new("shard-name");
    mini.write("conformance/records/coverage/0006/notes.json", "{}\n");
    mini.write("conformance/records/coverage/misc/48.json", "{}\n");
    mini.write("conformance/records/notes.txt", "notes\n");
    assert_eq!(
        red(&mini.check()),
        [
            "conformance/records/coverage/0006/notes.json: lint-10: a shard is a file `<ticket number>.json`",
            "conformance/records/coverage/misc: lint-10: coverage/ holds one directory per record, named by its four digits",
            "conformance/records/notes.txt: lint-10: records/ holds lock.json and the directory coverage/ alone",
        ]
    );
}

#[test]
fn a_shard_outside_its_schema_is_red() {
    let mini = Mini::new("shard-schema");
    mini.edit(
        SHARD_0006_48,
        ROW_0006_V19,
        &ROW_0006_V19.replace("Two tools on one state", ""),
    );
    let lines = red(&mini.check());
    assert!(
        !lines.is_empty()
            && lines.iter().all(|line| line
                .starts_with("conformance/records/coverage/0006/48.json: lint-10: /lines/")),
        "{lines:#?}"
    );
}

// Lint rule 11 (b): the state of each contract, and the reductions.

/// A schema for `equipage.cli/1`, the one contract of the registry with
/// no operation: with it, the miniature computes that contract frozen.
const CLI_SCHEMA: &str = r#"{
  "$id": "urn:mini:contract:cli",
  "$comment": "0001#3.2 The surface of the miniature.",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "verb": { "$comment": "0001#3.2 A verb.", "type": "string" }
  }
}
"#;

fn state_of<'a>(run: &'a Run, contract: &str) -> &'a str {
    let prefix =
        format!("note: crates/equipage-contract/registry/contracts.json: `{contract}` is ");
    let state = run
        .stderr
        .lines()
        .find_map(|line| line.strip_prefix(&prefix));
    assert!(state.is_some(), "no state of `{contract}`: {}", run.stderr);
    state.unwrap_or_default()
}

#[test]
fn a_blocked_vector_leaves_the_contract_of_its_operation_open() {
    let run = Mini::new("state-blocked").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        state_of(&run, "equipage.resolved/1").contains(
            "; the vector `endpoint/basic/provisional` of `endpoint.canonical` is blocked: it waits for B1;"
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn a_contract_whose_schema_exists_and_waits_for_nothing_is_computed_frozen() {
    let mini = Mini::new("state-frozen");
    assert_eq!(
        state_of(&mini.check(), "equipage.cli/1"),
        "open: the schema `cli.schema.json` does not exist"
    );
    mini.write(
        "crates/equipage-contract/schemas/cli.schema.json",
        CLI_SCHEMA,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(state_of(&run, "equipage.cli/1"), "frozen");
    assert!(
        run.stderr
            .contains("; 13 contract(s) of which 1 frozen, 0 reduction(s))"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_contract_whose_schema_carries_x_provisional_is_computed_open() {
    let mini = Mini::new("state-provisional");
    mini.write(
        "crates/equipage-contract/schemas/cli.schema.json",
        &CLI_SCHEMA.replace(
            "\"type\": \"string\" }",
            "\"type\": \"string\", \"x-provisional\": \"C2\" }",
        ),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(
        state_of(&run, "equipage.cli/1"),
        "open: `cli.schema.json` /properties/verb carries `x-provisional` C2"
    );
}

/// A schema no row names, which `CLI_SCHEMA` reaches when its verb refers
/// to it.
const SHARED_SCHEMA: &str = r#"{
  "$id": "urn:mini:contract:shared",
  "$comment": "0001#3.2 A definition the miniature shares.",
  "$defs": {
    "verb": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "word": { "$comment": "0001#3.2 A word.", "type": "string" }
      }
    }
  }
}
"#;

#[test]
fn a_contract_is_open_while_a_schema_it_reaches_by_ref_carries_x_provisional() {
    let mini = Mini::new("state-reached");
    mini.write(
        "crates/equipage-contract/schemas/cli.schema.json",
        &cli_reaching_shared(),
    );
    mini.write(
        "crates/equipage-contract/schemas/shared.schema.json",
        SHARED_SCHEMA,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(state_of(&run, "equipage.cli/1"), "frozen");
    mini.write(
        "crates/equipage-contract/schemas/shared.schema.json",
        &SHARED_SCHEMA.replace(
            "\"type\": \"string\" }",
            "\"type\": \"string\", \"x-provisional\": \"C2\" }",
        ),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(
        state_of(&run, "equipage.cli/1"),
        "open: `shared.schema.json` /$defs/verb/properties/word carries `x-provisional` C2, reached from `cli.schema.json`"
    );
}

/// `CLI_SCHEMA` with its verb referring to the shared `verb` definition.
fn cli_reaching_shared() -> String {
    CLI_SCHEMA.replace(
        "\"type\": \"string\" }",
        "\"$ref\": \"urn:mini:contract:shared#/$defs/verb\" }",
    )
}

/// A third schema, which the shared `verb` reaches when its word refers to
/// it: `cli`, then `shared`, then `third`.
const THIRD_SCHEMA: &str = r#"{
  "$id": "urn:mini:contract:third",
  "$comment": "0001#3.2 A definition two references away.",
  "$defs": {
    "word": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "letter": { "$comment": "0001#3.2 A letter.", "type": "string", "x-provisional": "C2" }
      }
    }
  }
}
"#;

#[test]
fn a_contract_is_open_while_a_schema_two_references_away_carries_x_provisional() {
    let mini = Mini::new("state-reached-twice");
    mini.write(
        "crates/equipage-contract/schemas/cli.schema.json",
        &cli_reaching_shared(),
    );
    mini.write(
        "crates/equipage-contract/schemas/shared.schema.json",
        &SHARED_SCHEMA.replace(
            "\"type\": \"string\" }",
            "\"$ref\": \"urn:mini:contract:third#/$defs/word\" }",
        ),
    );
    mini.write(
        "crates/equipage-contract/schemas/third.schema.json",
        THIRD_SCHEMA,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(
        state_of(&run, "equipage.cli/1"),
        "open: `third.schema.json` /$defs/word/properties/letter carries `x-provisional` C2, reached from `cli.schema.json`"
    );
}

const REDUCTIONS: &str = "conformance/reductions.json";

fn reductions_of(answer: &str, omits: &str, left_out: &str) -> String {
    format!(
        "{{ \"reductions_format\": 1, \"reductions\": [\n  {{ \"answer\": \"{answer}\", \"text\": \"Left out.\", \"left_out\": {left_out}, \"omits\": [{omits}], \"blocked_vectors\": [], \"blocked_tickets\": [\"#90\"] }}\n] }}\n"
    )
}

/// A reduction on the miniature's own open point, omitting rule 21 of
/// record 0003.
fn reductions(left_out: &str) -> String {
    reductions_of(MINI_POINT, "\"0003#21\"", left_out)
}

/// Copies records 0003 and 0007 of the repository into the miniature, for
/// a reduction to be judged against, adds the miniature's open point, and
/// locks them.
fn with_records(mini: &Mini) {
    let records = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/adr");
    for entry in fs::read_dir(&records).expect("the decision records") {
        let name = entry
            .expect("a record")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if (name.starts_with("0003-") || name.starts_with("0007-c")) && name.ends_with(".md") {
            mini.write(
                &format!("docs/adr/{name}"),
                &fs::read_to_string(records.join(&name)).expect("a record of the repository"),
            );
        }
    }
    with_mini_point(mini);
}

#[test]
fn a_reduction_of_an_open_operation_passes() {
    let mini = Mini::new("reduction-open");
    with_records(&mini);
    mini.write(
        REDUCTIONS,
        &reductions("{ \"operation\": \"endpoint.canonical\" }"),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains(", 1 reduction(s))"), "{}", run.stderr);
}

const SHARED_WORD: &str = "urn:mini:contract:shared#/$defs/verb/properties/word";

#[test]
fn a_reduction_of_a_member_its_contract_reaches_by_ref_passes() {
    let mini = Mini::new("reduction-reached");
    with_records(&mini);
    mini.write(
        "crates/equipage-contract/schemas/cli.schema.json",
        &cli_reaching_shared(),
    );
    mini.write(
        "crates/equipage-contract/schemas/shared.schema.json",
        &SHARED_SCHEMA.replace(
            "\"type\": \"string\" }",
            &format!("\"type\": \"string\", \"x-provisional\": \"{MINI_POINT}\" }}"),
        ),
    );
    mini.write(
        REDUCTIONS,
        &reductions(&format!("{{ \"member\": \"{SHARED_WORD}\" }}")),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains(", 1 reduction(s))"), "{}", run.stderr);
}

#[test]
fn a_reduction_of_a_member_only_frozen_contracts_reach_is_red() {
    let mini = Mini::new("reduction-reached-frozen");
    with_records(&mini);
    mini.write(
        "crates/equipage-contract/schemas/cli.schema.json",
        &cli_reaching_shared(),
    );
    mini.write(
        "crates/equipage-contract/schemas/shared.schema.json",
        SHARED_SCHEMA,
    );
    mini.write(
        REDUCTIONS,
        &reductions(&format!("{{ \"member\": \"{SHARED_WORD}\" }}")),
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "conformance/reductions.json: lint-11b: /reductions/0/left_out: the member `{SHARED_WORD}` belongs to frozen contracts only (equipage.cli/1): the reduction names nothing open"
        )
    );
}

#[test]
fn a_reduction_that_names_nothing_open_is_red() {
    let mini = Mini::new("reduction-frozen");
    with_records(&mini);
    mini.write(
        "crates/equipage-contract/schemas/cli.schema.json",
        CLI_SCHEMA,
    );
    mini.write(
        REDUCTIONS,
        &reductions("{ \"member\": \"urn:mini:contract:cli#/properties/verb\" }"),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/reductions.json: lint-11b: /reductions/0/left_out: the member `urn:mini:contract:cli#/properties/verb` belongs to frozen contracts only (equipage.cli/1): the reduction names nothing open"
    );
}

#[test]
fn a_lock_out_of_order_is_red() {
    let mini = Mini::new("lock-order");
    mini.write("docs/adr/0009-a-later-record.md", "# 0009\n");
    mini.lock();
    let text = mini.read(LOCK);
    let lines: Vec<&str> = text.lines().collect();
    // The annex, then record 0007, each followed by a comma: swapped.
    let (annex, record) = (lines[3], lines[4]);
    let swapped = text.replacen(
        &format!("{annex}\n{record}\n"),
        &format!("{record}\n{annex}\n"),
        1,
    );
    mini.write(LOCK, &swapped);
    assert_eq!(
        one(&mini.check()),
        "conformance/records/lock.json: lint-10: `0007-annex-traceability.md` is out of order or written twice: the lock lists each record once, sorted by name"
    );
}

#[test]
fn a_missing_annex_is_red() {
    let mini = Mini::new("annex-missing");
    fs::rename(mini.root.join(ANNEX), mini.base.join("annex.md")).expect("the annex moved out");
    mini.write("docs/adr/0009-a-later-record.md", "# 0009\n");
    mini.lock();
    let run = mini.check();
    red_with(
        &run,
        "docs/adr/0007-annex-traceability.md: lint-10: cannot read the traceability annex: No such file or directory (os error 2)",
    );
    assert!(
        !red(&run)
            .iter()
            .any(|line| line.contains("of the annex is in no shard")),
        "{:#?}",
        red(&run)
    );
}

#[test]
fn a_line_written_twice_in_the_annex_is_red() {
    let mini = Mini::new("annex-twice");
    let text = mini.read(ANNEX);
    let row = text
        .lines()
        .find(|line| line.starts_with("| 0001-D01 |"))
        .expect("the row 0001-D01")
        .to_string();
    mini.edit(ANNEX, &format!("{row}\n"), &format!("{row}\n{row}\n"));
    mini.lock();
    assert_eq!(
        one(&mini.check()),
        "docs/adr/0007-annex-traceability.md: lint-10: `0001-D01` is written twice in the annex"
    );
}

#[test]
fn host_data_for_a_pair_whose_code_has_a_vector_witness_is_red() {
    let mini = Mini::new("pair-host-data");
    mini.write("conformance/hosts/example/efforts.json", "{}\n");
    mini.edit(
        SHARD_0002_56,
        PAIR_BUNDLE_INVALID,
        r#"{"code": "bundle_invalid", "detail": null, "disposition": {"host-data": "hosts/example/efforts.json"}}"#,
    );
    red_with(
        &mini.check(),
        "conformance/records/coverage/0002/56.json: lint-10: (`bundle_invalid`, null): the registry gives its code a vector witness, no host data",
    );
}

const RULE_0003_20: &str = r##"{"rule": "0003#20", "disposition": {"planned": "#58"}}"##;
const PAIR_ENDPOINT_INVALID: &str =
    r##"{"code": "endpoint_invalid", "detail": null, "disposition": {"planned": "#58"}}"##;

/// The provisional vector of the miniature made plain, so that it may
/// count as coverage.
fn plain_vector(mini: &Mini) -> String {
    let path = format!("{VECTOR_DIR}/provisional.json");
    mini.edit(&path, "\"provisional\": \"B1\"", "\"provisional\": null");
    mini.edit(
        &path,
        "\"canonical\": \"unset\"",
        "\"canonical\": \"https://b.example\"",
    );
    path
}

#[test]
fn a_vector_counts_for_a_rule_it_cites_and_no_other() {
    let mini = Mini::new("coverage-rule");
    plain_vector(&mini);
    mini.edit(
        SHARD_0003_58,
        RULE_0003_20,
        r#"{"rule": "0003#20", "disposition": {"vectors": ["endpoint/basic/provisional"]}}"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003#20`: `endpoint/basic/provisional` does not name it in its `rules`"
    );
    let path = format!("{VECTOR_DIR}/provisional.json");
    mini.edit(
        &path,
        "\"rules\": [\"0003#19\"]",
        "\"rules\": [\"0003#20\"]",
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_vector_counts_for_a_pair_it_expects_and_no_other() {
    let mini = Mini::new("coverage-pair");
    let path = plain_vector(&mini);
    mini.edit(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        "\"outcome\": { \"$comment\": \"0007#3.2 Accepted or refused.\", \"enum\": [\"accepted\", \"refused\"] },",
        "\"outcome\": { \"$comment\": \"0007#3.2 Accepted or refused.\", \"enum\": [\"accepted\", \"refused\"] },\n    \"code\": { \"$comment\": \"0001#1.3 A code.\", \"type\": \"string\" },\n    \"detail\": { \"$comment\": \"0002#7.5 Its detail.\", \"type\": \"null\" },",
    );
    mini.edit(
        &path,
        "\"canonical\": \"https://b.example\"",
        "\"canonical\": \"https://b.example\", \"code\": \"endpoint_not_canonical\", \"detail\": null",
    );
    mini.edit(
        SHARD_0003_58,
        PAIR_ENDPOINT_INVALID,
        r#"{"code": "endpoint_invalid", "detail": null, "disposition": {"vectors": ["endpoint/basic/provisional"]}}"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: (`endpoint_invalid`, null): `endpoint/basic/provisional` does not name it as the code and detail of an expectation"
    );
    mini.edit(&path, "\"endpoint_not_canonical\"", "\"endpoint_invalid\"");
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_reduction_of_a_gate_the_record_does_not_list_is_red() {
    let mini = Mini::new("reduction-gate");
    with_records(&mini);
    mini.write(
        REDUCTIONS,
        &reductions_of(
            "R9",
            "\"0003#34\"",
            "{ \"operation\": \"endpoint.canonical\" }",
        ),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/reductions.json: lint-11b: /reductions/0/answer: `R9` is no point that record 0007 still lists under \"What stays open\""
    );
}

#[test]
fn a_reduction_that_omits_a_rule_its_record_does_not_hold_is_red() {
    let mini = Mini::new("reduction-omits");
    with_records(&mini);
    mini.write(
        REDUCTIONS,
        &reductions_of(
            MINI_POINT,
            "\"0003#9999\"",
            "{ \"operation\": \"endpoint.canonical\" }",
        ),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/reductions.json: lint-11b: /reductions/0/omits/0: `0003#9999` is no rule of its record"
    );
}

#[test]
fn a_misnamed_record_is_red_and_cannot_be_locked() {
    let mini = Mini::new("record-misnamed");
    mini.write("docs/adr/0008-Changed.md", "# 0008\n");
    assert_eq!(
        one(&mini.check()),
        "docs/adr/0008-Changed.md: lint-10: a file of the records whose name is no record name (`<nnnn>-<lowercase name>.md`): the lock cannot hold it"
    );
    let run = mini.run("lock", &Mini::path());
    assert_eq!(run.code, Some(2), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr
            .contains("docs/adr/0008-Changed.md is no record name"),
        "{}",
        run.stderr
    );
}

const ROW_0001_V05_IN_52: &str = r##"{"line": "0001-V05", "ticket": "#45, #52", "disposition": {"not-data": "lots 4 and 5", "reason": "The guard on each host adapter that calls the core with no time of its own"}"##;

#[test]
fn a_share_beside_a_guard_that_claims_the_whole_row_is_red() {
    let mini = Mini::new("share-guard");
    let shard = "conformance/records/coverage/0001/52.json";
    mini.edit(
        shard,
        ROW_0001_V05_IN_52,
        r##"{"line": "0001-V05", "ticket": "#45, #52", "disposition": {"guard": ["lint-9"]}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0001/52.json: lint-10: `0001-V05`: a `share` names what has landed of an entry still owed: its disposition names what owes the rest, never a guard or vectors, which claim the whole"
    );
}

#[test]
fn a_share_that_names_no_guard_of_the_gate_is_red() {
    let mini = Mini::new("share-unknown");
    let shard = "conformance/records/coverage/0001/52.json";
    mini.edit(
        shard,
        r##"{"guard": ["lint-9"], "by": "#45"}"##,
        r##"{"guard": ["lint-99"], "by": "#45"}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0001/52.json: lint-10: `0001-V05`: the share's `lint-99` is no member of the gate and no rule of the lint"
    );
}

#[test]
fn a_row_of_lot_1_whose_share_landed_may_leave_the_rest_to_a_later_lot() {
    let mini = Mini::new("share-not-data");
    let shard = "conformance/records/coverage/0001/44.json";
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    mini.edit(
        shard,
        r##", "share": [{"guard": ["contract:cross"], "by": "#44"}]"##,
        "",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0001/44.json: lint-10: `0001-V06`: the annex gives it to a ticket of lot 1: it is no `not-data`, unless the share of lot 1 has landed and its `share` says so"
    );
}

/// Row 0003-V07 of the miniature, still planned for #58, with a share of
/// two parts: a guard landed by #45 and the vectors `ids` landed by #58.
fn row_0003_v07_with_a_share_of_vectors(ids: &str) -> String {
    format!(
        r##"{{"line": "0003-V07", "ticket": "#58", "disposition": {{"planned": "#58"}}, "share": [{{"guard": ["lint-9"], "by": "#45"}}, {{"vectors": [{ids}], "by": "#58"}}]}}"##
    )
}

/// The provisional vector of the miniature, answered and naming 0003-V07.
fn answer_the_provisional_vector_for_0003_v07(mini: &Mini) {
    let path = format!("{VECTOR_DIR}/provisional.json");
    mini.edit(&path, "\"provisional\": \"B1\"", "\"provisional\": null");
    mini.edit(
        &path,
        "\"canonical\": \"unset\"",
        "\"canonical\": \"https://b.example\"",
    );
    mini.edit(&path, "\"coverage\": []", "\"coverage\": [\"0003-V07\"]");
}

#[test]
fn a_share_of_two_parts_one_of_vectors_that_name_the_row_passes_and_claims_no_whole() {
    let mini = Mini::new("share-vectors");
    answer_the_provisional_vector_for_0003_v07(&mini);
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        &row_0003_v07_with_a_share_of_vectors(r#""endpoint/basic/provisional""#),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(", 0 of them by vectors;"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_share_whose_vector_is_gone_is_red() {
    let mini = Mini::new("share-vectors-gone");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        &row_0003_v07_with_a_share_of_vectors(r#""endpoint/basic/gone""#),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: the share's `endpoint/basic/gone` is no vector"
    );
}

#[test]
fn a_share_whose_vector_is_blocked_is_red() {
    let mini = Mini::new("share-vectors-blocked");
    let path = format!("{VECTOR_DIR}/provisional.json");
    mini.edit(&path, "\"coverage\": []", "\"coverage\": [\"0003-V07\"]");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        &row_0003_v07_with_a_share_of_vectors(r#""endpoint/basic/provisional""#),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: the share's `endpoint/basic/provisional` is blocked, it waits for B1: a blocked vector counts as no coverage"
    );
}

#[test]
fn a_share_whose_vector_does_not_name_the_row_is_red() {
    let mini = Mini::new("share-vectors-unnamed");
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        &row_0003_v07_with_a_share_of_vectors(r#""endpoint/basic/accepted""#),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: the share's `endpoint/basic/accepted` does not name it in its `coverage`"
    );
}

#[test]
fn a_share_of_no_part_or_in_the_single_form_is_red() {
    let shard = "conformance/records/coverage/0001/44.json";
    let landed = r##""share": [{"guard": ["contract:cross"], "by": "#44"}]"##;
    let no_branch = "/lines/1/share/0: `oneOf`: the value matches 0 of the 2 branches, not one (0 more through `unset`)";
    for (name, form, finding) in [
        (
            "share-empty",
            r##""share": []"##,
            "/lines/1/share: `minItems`: 0 item(s) against a bound of 1",
        ),
        (
            "share-single",
            r##""share": {"guard": ["contract:cross"], "by": "#44"}"##,
            "/lines/1/share: `type`: object where array is expected",
        ),
        (
            "share-repeated",
            r##""share": [{"guard": ["contract:cross"], "by": "#44"}, {"guard": ["contract:cross"], "by": "#44"}]"##,
            "/lines/1/share: `uniqueItems`: an item is repeated",
        ),
        (
            "share-guard-empty",
            r##""share": [{"guard": [], "by": "#44"}]"##,
            no_branch,
        ),
        (
            "share-vectors-empty",
            r##""share": [{"vectors": [], "by": "#44"}]"##,
            no_branch,
        ),
        ("share-not-object", r##""share": ["landed"]"##, no_branch),
        (
            "share-guard-without-by",
            r##""share": [{"guard": ["contract:cross"]}]"##,
            no_branch,
        ),
        (
            "share-guard-repeated",
            r##""share": [{"guard": ["contract:cross", "contract:cross"], "by": "#44"}]"##,
            no_branch,
        ),
        (
            "share-ticket-alone",
            r##""share": [{"by": "#44"}]"##,
            no_branch,
        ),
        (
            "share-guard-not-a-word",
            r##""share": [{"guard": [1], "by": "#44"}]"##,
            no_branch,
        ),
        (
            "share-guard-not-a-list",
            r##""share": [{"guard": "contract:cross", "by": "#44"}]"##,
            no_branch,
        ),
        (
            "share-vectors-not-a-list",
            r##""share": [{"vectors": "x", "by": "#44"}]"##,
            no_branch,
        ),
        (
            "share-vectors-not-an-identifier",
            r##""share": [{"vectors": [1], "by": "#44"}]"##,
            no_branch,
        ),
        (
            "share-guard-ticket-malformed",
            r##""share": [{"guard": ["contract:cross"], "by": "44"}]"##,
            no_branch,
        ),
    ] {
        let mini = Mini::new(name);
        mini.edit(shard, landed, form);
        assert_eq!(
            one(&mini.check()),
            format!("{shard}: lint-10: {finding}"),
            "{name}"
        );
    }
}

#[test]
fn a_share_of_vectors_whose_ticket_is_malformed_is_red() {
    let mini = Mini::new("share-vectors-ticket-malformed");
    answer_the_provisional_vector_for_0003_v07(&mini);
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"planned": "#58"}, "share": [{"vectors": ["endpoint/basic/provisional"], "by": "58"}]}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: /lines/5/share/0: `oneOf`: the value matches 0 of the 2 branches, not one (0 more through `unset`)"
    );
}

#[test]
fn a_share_that_repeats_a_vector_is_red() {
    let mini = Mini::new("share-vectors-repeated");
    answer_the_provisional_vector_for_0003_v07(&mini);
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        &row_0003_v07_with_a_share_of_vectors(
            r#""endpoint/basic/provisional", "endpoint/basic/provisional""#,
        ),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: /lines/5/share/1: `oneOf`: the value matches 0 of the 2 branches, not one (0 more through `unset`)"
    );
}

#[test]
fn a_share_of_vectors_that_names_no_ticket_is_red() {
    let mini = Mini::new("share-vectors-without-by");
    let shard = "conformance/records/coverage/0001/44.json";
    mini.edit(
        shard,
        r##""share": [{"guard": ["contract:cross"], "by": "#44"}]"##,
        r##""share": [{"vectors": ["endpoint/basic/accepted"]}]"##,
    );
    assert_eq!(
        red(&mini.check()),
        [
            format!(
                "{shard}: lint-10: /lines/1/share/0: `oneOf`: the value matches 0 of the 2 branches, not one (0 more through `unset`)"
            ),
            format!(
                "{shard}: lint-10: `0001-V06`: the share's `endpoint/basic/accepted` does not name it in its `coverage`"
            ),
        ]
    );
}

#[test]
fn a_share_on_a_line_with_no_disposition_is_red() {
    for (name, shard, line, label) in [
        (
            "share-deliverable",
            "conformance/records/coverage/0001/52.json",
            r##"{"line": "0001-D05", "ticket": "#52, #173"}"##,
            "0001-D05",
        ),
        (
            "share-code-entry",
            "conformance/records/coverage/0001/47.json",
            r##"{"line": "0001-C01", "ticket": "#47", "witness": "#52"}"##,
            "0001-C01",
        ),
    ] {
        let mini = Mini::new(name);
        let shared = format!(
            "{}, \"share\": [{{\"guard\": [\"lint-9\"], \"by\": \"#45\"}}]}}",
            line.strip_suffix('}').expect("a line ends its object")
        );
        mini.edit(shard, line, &shared);
        assert_eq!(
            one(&mini.check()),
            format!(
                "{shard}: lint-10: `{label}` is no Verification row: it has no share, which is part of a disposition"
            ),
            "{name}"
        );
    }
}

#[test]
fn a_share_on_a_row_the_annex_gives_to_a_later_lot_is_red() {
    let mini = Mini::new("share-later-lot");
    let shard = "conformance/records/coverage/0001/48.json";
    let row = r##""reason": "Trace of the binary"}}"##;
    mini.edit(
        shard,
        row,
        r##""reason": "Trace of the binary"}, "share": [{"guard": ["lint-9"], "by": "#45"}]}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0001/48.json: lint-10: `0001-V08`: the annex gives it to lots 2 and 3a, with no share in lot 1: it carries no `share`"
    );
}

#[test]
fn a_later_lot_row_with_another_disposition_and_a_share_answers_the_mismatch_alone() {
    let shard = "conformance/records/coverage/0001/48.json";
    let row = r##""disposition": {"not-data": "lots 2 and 3a", "reason": "Trace of the binary"}}"##;
    for (name, disposition) in [
        (
            "share-later-lot-other-lot",
            r##""disposition": {"not-data": "lot 4", "reason": "Trace of the binary"}"##,
        ),
        (
            "share-later-lot-planned",
            r##""disposition": {"planned": "#48"}"##,
        ),
    ] {
        let mini = Mini::new(name);
        mini.edit(
            shard,
            row,
            &format!(r##"{disposition}, "share": [{{"guard": ["lint-9"], "by": "#45"}}]}}"##),
        );
        assert_eq!(
            one(&mini.check()),
            "conformance/records/coverage/0001/48.json: lint-10: `0001-V08`: the annex gives it to lots 2 and 3a: its disposition is `not-data` `lots 2 and 3a`, with its reason",
            "{name}"
        );
    }
}

#[test]
fn a_share_beside_vectors_that_claim_the_whole_row_is_red() {
    let mini = Mini::new("share-beside-vectors");
    answer_the_provisional_vector_for_0003_v07(&mini);
    mini.edit(
        SHARD_0003_58,
        ROW_0003_V07,
        r##"{"line": "0003-V07", "ticket": "#58", "disposition": {"vectors": ["endpoint/basic/provisional"]}, "share": [{"guard": ["lint-9"], "by": "#45"}]}"##,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: a `share` names what has landed of an entry still owed: its disposition names what owes the rest, never a guard or vectors, which claim the whole"
    );
}

#[test]
fn a_share_of_vectors_on_a_pair_or_a_rule_is_judged() {
    for (name, entry, shared, finding) in [
        (
            "share-vectors-pair",
            PAIR_ENDPOINT_INVALID,
            r##"{"code": "endpoint_invalid", "detail": null, "disposition": {"planned": "#58"}, "share": [{"vectors": ["endpoint/basic/accepted"], "by": "#58"}]}"##,
            "(`endpoint_invalid`, null): the share's `endpoint/basic/accepted` does not name it as the code and detail of an expectation",
        ),
        (
            "share-vectors-rule",
            RULE_0003_20,
            r##"{"rule": "0003#20", "disposition": {"planned": "#58"}, "share": [{"vectors": ["endpoint/basic/accepted"], "by": "#58"}]}"##,
            "`0003#20`: the share's `endpoint/basic/accepted` does not name it in its `rules`",
        ),
        (
            "share-guard-rule",
            RULE_0003_20,
            r##"{"rule": "0003#20", "disposition": {"planned": "#58"}, "share": [{"guard": ["lint-99"], "by": "#58"}]}"##,
            "`0003#20`: the share's `lint-99` is no member of the gate and no rule of the lint",
        ),
        (
            "share-beside-guard-rule",
            RULE_0003_20,
            r##"{"rule": "0003#20", "disposition": {"guard": ["lint-9"]}, "share": [{"guard": ["lint-9"], "by": "#58"}]}"##,
            "`0003#20`: a `share` names what has landed of an entry still owed: its disposition names what owes the rest, never a guard or vectors, which claim the whole",
        ),
    ] {
        let mini = Mini::new(name);
        mini.edit(SHARD_0003_58, entry, shared);
        assert_eq!(
            one(&mini.check()),
            format!("conformance/records/coverage/0003/58.json: lint-10: {finding}"),
            "{name}"
        );
    }
}

#[test]
fn every_item_of_a_share_is_judged_whatever_its_place() {
    for (name, items, finding) in [
        (
            "share-guard-second",
            r##"[{"guard": ["lint-9"], "by": "#45"}, {"guard": ["lint-99"], "by": "#58"}]"##,
            "the share's `lint-99` is no member of the gate and no rule of the lint",
        ),
        (
            "share-vector-first",
            r##"[{"vectors": ["endpoint/basic/gone"], "by": "#58"}, {"guard": ["lint-9"], "by": "#45"}]"##,
            "the share's `endpoint/basic/gone` is no vector",
        ),
        (
            "share-guard-first",
            r##"[{"guard": ["lint-99"], "by": "#45"}, {"guard": ["lint-9"], "by": "#58"}]"##,
            "the share's `lint-99` is no member of the gate and no rule of the lint",
        ),
    ] {
        let mini = Mini::new(name);
        mini.edit(
            SHARD_0003_58,
            ROW_0003_V07,
            &format!(
                r##"{{"line": "0003-V07", "ticket": "#58", "disposition": {{"planned": "#58"}}, "share": {items}}}"##
            ),
        );
        assert_eq!(
            one(&mini.check()),
            format!("conformance/records/coverage/0003/58.json: lint-10: `0003-V07`: {finding}"),
            "{name}"
        );
    }
}

#[test]
fn a_reduction_of_a_point_that_blocks_nothing_is_red() {
    let mini = Mini::new("reduction-blocks-nothing");
    with_records(&mini);
    mini.write(
        REDUCTIONS,
        &reductions_of(
            "W2",
            "\"0003#34\"",
            "{ \"operation\": \"endpoint.canonical\" }",
        ),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/reductions.json: lint-11b: /reductions/0/answer: `W2` is no point that record 0007 still lists under \"What stays open\""
    );
}

#[test]
fn a_reduction_that_omits_a_step_its_rule_does_not_write_is_red() {
    let mini = Mini::new("reduction-step");
    with_records(&mini);
    mini.write(
        REDUCTIONS,
        &reductions_of(
            MINI_POINT,
            "\"0003#21.zzz\"",
            "{ \"operation\": \"endpoint.canonical\" }",
        ),
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/reductions.json: lint-11b: /reductions/0/omits/0: `0003#21.zzz` is no rule of its record"
    );
}

#[test]
fn an_annex_row_without_its_outer_pipes_is_read() {
    let mini = Mini::new("annex-bare-row");
    let text = mini.read(ANNEX);
    let row = text
        .lines()
        .find(|line| line.starts_with("| 0003-V20 |"))
        .expect("the row 0003-V20")
        .to_string();
    mini.edit(
        ANNEX,
        &format!("{row}\n"),
        &format!("{row}\n0003-V99 | rule 40 | New verification | #58 | witness\n"),
    );
    mini.lock();
    assert_eq!(
        one(&mini.check()),
        "conformance/records/coverage: lint-10: `0003-V99` of the annex is in no shard"
    );
}

#[test]
fn a_reworded_gate_heading_of_record_0007_leaves_no_reduction_judged() {
    let mini = Mini::new("reduction-heading");
    with_records(&mini);
    let record = fs::read_dir(mini.root.join("docs/adr"))
        .expect("the miniature's records")
        .map(|entry| {
            entry
                .expect("a record")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .find(|name| name.starts_with("0007-c"))
        .expect("record 0007");
    mini.edit(
        &format!("docs/adr/{record}"),
        "*These amend a record.*",
        "*These change a record.*",
    );
    mini.lock();
    mini.write(
        REDUCTIONS,
        &reductions("{ \"operation\": \"endpoint.canonical\" }"),
    );
    assert_eq!(
        red(&mini.check()),
        [
            "docs/adr: lint-10: the heading *These amend a record.* is found 0 time(s) under \"What stays open\", where it is found once: the gates are not read: no `open` entry of the shards is judged",
            "docs/adr: lint-11b: the heading *These amend a record.* is found 0 time(s) under \"What stays open\", where it is found once: the gates are not read, so no reduction is judged",
        ]
    );
}

#[test]
fn a_reduction_without_record_0007_is_not_judged_and_is_red() {
    let mini = Mini::new("reduction-no-record");
    without_record_0007(&mini);
    mini.write(
        REDUCTIONS,
        &reductions("{ \"operation\": \"endpoint.canonical\" }"),
    );
    assert_eq!(
        red(&mini.check()),
        [
            NO_RECORD_0007,
            "docs/adr: lint-11b: record 0007 is not under docs/adr: the gates are not read, so no reduction is judged",
        ]
    );
}

// Lint rule 8 but its derivations, the recipe shares of rules 7 and 4, on a
// copy of the repository's templates and recipes: the golden envelope and
// the bundle of `org-a` under the first test root.

/// What the recipe miniatures copy from the repository, files or trees.
/// The miniature holds the golden documents of `org-a` alone, whose segments
/// `with_recipes` copies: a dated document of the state vectors would bring
/// its own segments and the second test root.
const RECIPE_COPIES: [&str; 23] = [
    "conformance/format/templates",
    "conformance/format/fixtures/envelope",
    "conformance/format/fixtures/bundle",
    "conformance/format/fixtures/generation-file",
    "crates/equipage-contract/schemas/envelope.schema.json",
    "crates/equipage-contract/schemas/bundle.schema.json",
    "crates/equipage-contract/schemas/generation-file.schema.json",
    "conformance/recipes/golden",
    "conformance/recipes/org-a/bundle.json",
    "conformance/recipes/org-a/bundle-reversed.json",
    "conformance/recipes/org-a/delegation.json",
    "conformance/recipes/org-a/delegation-reversed.json",
    "conformance/recipes/org-a/profile.json",
    "conformance/recipes/org-a/profile-reversed.json",
    "conformance/recipes/org-a/snapshot.json",
    "conformance/recipes/org-a/snapshot-reversed.json",
    "conformance/payloads/golden",
    "conformance/payloads/org-a/delegation.json",
    "conformance/payloads/org-a/profile.json",
    "conformance/payloads/org-a/snapshot.json",
    "conformance/payloads/roots/test-root-1.json",
    "conformance/keys/test/manifest.json",
    "conformance/keys/test/golden/envelope.bytes",
];

const GOLDEN: &str = "conformance/recipes/golden/envelope.json";
const GOLDEN_REVERSED: &str = "conformance/recipes/golden/envelope-reversed.json";
const GOLDEN_CLEAR: &str = "conformance/payloads/golden/envelope.json";

fn golden_payload(mini: &Mini) -> String {
    b64u(&fs::read(mini.root.join(GOLDEN_CLEAR)).expect("the golden payload"))
}

fn golden_signature() -> String {
    segments::golden("ml-dsa-87", "signature")
}

fn copy_into(mini: &Mini, relative: &str) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    if source.is_dir() {
        for entry in fs::read_dir(&source).expect("a tree of the repository") {
            let name = entry.expect("an entry").file_name();
            copy_into(mini, &format!("{relative}/{}", name.to_string_lossy()));
        }
    } else {
        let target = mini.root.join(relative);
        fs::create_dir_all(target.parent().expect("a parent")).expect("directories");
        fs::copy(&source, &target).expect("a file copied");
    }
}

fn with_recipes(name: &str) -> Mini {
    let mini = Mini::new(name);
    for id in [
        "golden/envelope",
        "org-a/profile",
        "org-a/delegation",
        "org-a/snapshot",
    ] {
        segments::copy_into(&mini.root, id);
    }
    for relative in RECIPE_COPIES {
        copy_into(&mini, relative);
    }
    mini
}

fn b64u(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Writes `recipes/golden/<name>.json`, an envelope of one ML-DSA-87 entry
/// of `org-a-signer-1` over the golden payload, its header literal
/// `header` and its protected segment the base64url of it; `signature`
/// names its signature segment and `extra` adds members to the recipe.
/// Returns the assembled bytes.
fn one_entry(
    mini: &Mini,
    name: &str,
    header: &str,
    signature: &str,
    expect: &str,
    extra: &str,
) -> String {
    let protected = b64u(header.as_bytes());
    let segment = format!("conformance/segments/golden/{name}.protected.b64u");
    mini.write(&segment, &protected);
    let escaped = header.replace('"', "\\\"");
    mini.write(
        &format!("conformance/recipes/golden/{name}.json"),
        &format!(
            r#"{{ "recipe_format": 1, "template": "envelope/1", {extra}"fill": {{
  "payload": {{ "clear": "payloads/golden/envelope.json" }},
  "signatures": [ {{
    "protected": {{ "segment": "segments/golden/{name}.protected.b64u", "header": "{escaped}" }},
    "signature": {{ "segment": "{signature}", "alg": "ML-DSA-87", "key": {{ "signer": "org-a-signer-1" }}, "signs": ["protected", "2E", "payload"], "expect": {expect} }}
  }} ]
}} }}
"#
        ),
    );
    format!(
        r#"{{"payload":"{}","signatures":[{{"protected":"{protected}","signature":"{}"}}]}}"#,
        golden_payload(mini),
        mini.read(&format!("conformance/{signature}"))
    )
}

/// The golden header of the ML-DSA-87 entry of `org-a-signer-1`, `typ`
/// given.
fn golden_header(mini: &Mini, typ: &str) -> String {
    let protected = mini.read(&format!(
        "conformance/{}",
        segments::golden("ml-dsa-87", "protected")
    ));
    let header = String::from_utf8(
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(protected)
            .expect("a base64url segment"),
    )
    .expect("UTF-8");
    header.replace("equipage-profile-v1+json", typ)
}

#[test]
fn the_recipes_of_the_repository_pass_and_the_lint_says_what_it_judged() {
    let run = with_recipes("recipes").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(
            "; 3 template(s), 10 recipe(s), 24 signature entr(y/ies), 10 sibling(s) in the other order, 0 assembled place(s), the largest bundle `org-a/bundle` of 51886 bytes against the bound of 131 072; "
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn a_literal_of_a_skeleton_changed_is_red() {
    let mini = with_recipes("template-literal");
    mini.edit(
        "conformance/format/templates/envelope/1.json",
        r#""name_close": "\":""#,
        r#""name_close": "\": ""#,
    );
    let lines = red(&mini.check());
    for (path, start) in [
        (
            "conformance/format/templates/envelope/1.json",
            "lint-8: applied to the segments of `format/fixtures/envelope/accept.json`, the template gives 7006 bytes that differ from the fixture's 7000 at byte 11",
        ),
        (
            "conformance/format/templates/bundle/1.json",
            "lint-8: applied to the segments of `format/fixtures/bundle/accept.json`, the template gives 29041 bytes that differ from the fixture's 29023 at byte 160",
        ),
        (
            GOLDEN,
            "lint-8: /pinned: the recipe assembles 6858 bytes that differ from the 6852 of `keys/test/golden/envelope.bytes` at byte 11",
        ),
    ] {
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with(&format!("{path}: {start}"))),
            "{path}: {lines:#?}"
        );
    }
}

#[test]
fn the_pinned_bytes_changed_by_one_byte_are_red() {
    let mini = with_recipes("pinned");
    let pinned = "conformance/keys/test/golden/envelope.bytes";
    let mut bytes = mini.read(pinned).into_bytes();
    bytes[6000] = if bytes[6000] == b'A' { b'B' } else { b'A' };
    mini.write(pinned, &String::from_utf8(bytes).expect("ASCII"));
    assert_eq!(
        one(&mini.check()),
        format!(
            "{GOLDEN}: lint-8: /pinned: the recipe assembles 6852 bytes that differ from the 6852 of `keys/test/golden/envelope.bytes` at byte 6000"
        )
    );
}

#[test]
fn a_changed_clear_payload_changes_the_pinned_envelope() {
    let mini = with_recipes("clear-twin");
    mini.edit(GOLDEN_CLEAR, "test_only", "test-only");
    let line = one(&mini.check());
    assert!(
        line.starts_with(&format!(
            "{GOLDEN}: lint-8: /pinned: the recipe assembles 6852 bytes that differ from the 6852"
        )),
        "{line}"
    );
}

#[test]
fn a_protected_segment_off_its_header_literal_is_red() {
    let mini = with_recipes("header-twin");
    let path = format!("conformance/{}", segments::golden("ml-dsa-87", "protected"));
    let other = mini.read(&format!(
        "conformance/{}",
        segments::golden("es384", "protected")
    ));
    mini.write(&path, &other);
    let digest = sha384_hex(&mini, other.as_bytes());
    assert_eq!(
        red(&mini.check()),
        [
            format!(
                "{GOLDEN_REVERSED}: lint-8: /fill/signatures/1/protected: the protected segment is not the base64url of its header literal"
            ),
            format!(
                "{GOLDEN}: lint-8: /fill/signatures/0/protected: the protected segment is not the base64url of its header literal"
            ),
            format!(
                "{GOLDEN}: lint-8: /pinned: the recipe assembles 6847 bytes that differ from the 6852 of `keys/test/golden/envelope.bytes` at byte 185"
            ),
            "conformance/recipes/org-a/profile-reversed.json: lint-8: /fill/signatures/3/protected: the protected segment is not the base64url of its header literal".to_string(),
            "conformance/recipes/org-a/profile.json: lint-8: /fill/signatures/0/protected: the protected segment is not the base64url of its header literal".to_string(),
            format!(
                "{path}: lint-8: generated segment name does not match SHA-384 `{digest}` of its stored bytes"
            ),
        ]
    );
}

#[test]
fn a_declared_signing_input_other_than_the_templates_is_red() {
    let mini = with_recipes("signs");
    let header = golden_header(&mini, "equipage-profile-v1+json");
    one_entry(
        &mini,
        "signs",
        &header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    mini.edit(
        "conformance/recipes/golden/signs.json",
        r#""signs": ["protected", "2E", "payload"]"#,
        r#""signs": ["protected", "payload"]"#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/recipes/golden/signs.json: lint-8: /fill/signatures/0/signature: the declared signing input is not the template's: protected, the byte 0x2E, payload, of the same entry (record 0002, rule 1.9)"
    );
}

#[test]
fn a_key_that_signs_outside_its_signer_and_role_is_red() {
    let key_rule = "the ML-DSA-87 key of `org-a-signer-1` signs for its one signer and role (record 0007, section 4, rule 9), and";
    let held =
        ": a key that breaks the rule on purpose is held for its one negative in the manifest";
    let mini = with_recipes("role-typ");
    let header = golden_header(&mini, "equipage-delegation-v1+json");
    one_entry(&mini, "role", &header, &golden_signature(), "\"fails\"", "");
    assert_eq!(
        one(&mini.check()),
        format!(
            "conformance/recipes/golden/role.json: lint-8: /fill/signatures/0/signature: {key_rule} its `typ` `equipage-delegation-v1+json` is no document kind of the signer's role{held}"
        )
    );
    let mini = with_recipes("role-kid");
    let header =
        golden_header(&mini, "equipage-profile-v1+json").replacen("\"kid\":\"", "\"kid\":\"x", 1);
    one_entry(&mini, "role", &header, &golden_signature(), "\"fails\"", "");
    assert_eq!(
        one(&mini.check()),
        format!(
            "conformance/recipes/golden/role.json: lint-8: /fill/signatures/0/signature: {key_rule} its `kid` is not the key's{held}"
        )
    );
    let mini = with_recipes("role-member");
    one_entry(
        &mini,
        "role",
        r#"{"alg":"ML-DSA-87","typ":"equipage-profile-v1+json"}"#,
        &golden_signature(),
        "\"fails\"",
        "",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "conformance/recipes/golden/role.json: lint-8: /fill/signatures/0/signature: {key_rule} its header literal is no object with the strings `alg`, `kid` and `typ`{held}"
        )
    );
}

#[test]
fn a_key_held_for_a_negative_signs_for_that_vector_alone() {
    let mini = with_recipes("held");
    mini.edit(
        "conformance/keys/test/manifest.json",
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": null,"#,
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": "endpoint/basic/semantic","#,
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{GOLDEN}: lint-8: /fill/signatures/0/signature: `org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `golden/envelope` is no recipe that vector or its sibling in the other order assembles")),
        "{lines:#?}"
    );
    let mini = with_recipes("held-absent");
    mini.edit(
        "conformance/keys/test/manifest.json",
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": null,"#,
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": "verify/absent/one","#,
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{GOLDEN}: lint-8: /fill/signatures/0/signature: `org-a-signer-1` is held for `verify/absent/one`, which is no vector")),
        "{lines:#?}"
    );
}

#[test]
fn a_root_of_another_kind_is_red() {
    let mini = with_recipes("root-kind");
    let root = "conformance/payloads/roots/test-root-1.json";
    let old = sha384_hex(&mini, mini.read(root).as_bytes());
    mini.edit(root, "\"kind\": \"test\"", "\"kind\": \"pilot\"");
    let new = sha384_hex(&mini, mini.read(root).as_bytes());
    // The build of the miniature pins the same root.
    for file in [
        "conformance/recipes/org-a/bundle.json",
        "conformance/recipes/org-a/bundle-reversed.json",
        "conformance/build.json",
    ] {
        mini.edit(file, &old, &new);
    }
    let detail = "lint-8: /fill/root: `payloads/roots/test-root-1.json` is a root that does not say `kind: test`: every root of the vectors is a test root (record 0002, rule 9.3)";
    assert_eq!(
        red(&mini.check()),
        [
            "conformance/build.json: lint-8: /entries/test-root-1/root: `payloads/roots/test-root-1.json` does not say `kind: test`: every root a run pins is a test root (record 0002, rule 9.3)".to_string(),
            format!("conformance/recipes/org-a/bundle-reversed.json: {detail}"),
            format!("conformance/recipes/org-a/bundle.json: {detail}"),
        ]
    );
}

#[test]
fn a_root_literal_off_its_fingerprint_is_red() {
    let mini = with_recipes("root-literal");
    let bundle = "conformance/recipes/org-a/bundle.json";
    let text = mini.read(bundle);
    let at = text.find("\"literal\": \"").expect("the root literal") + 12;
    let literal = &text[at..at + 96];
    let changed = format!(
        "{}{}",
        if literal.starts_with('0') { "1" } else { "0" },
        &literal[1..]
    );
    mini.edit(bundle, literal, &changed);
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{bundle}: lint-8: the root literal `{changed}` is not the fingerprint `{literal}` of its root payload (record 0002, rule 3.1)")),
        "{lines:#?}"
    );
}

#[test]
fn a_clear_payload_is_encoded_once_without_parsing_or_trimming() {
    let mini = Mini::new("clear-bytes");
    let _ = recipe_of(&mini, "carrier", 16, false);
    let library = library_of(&mini);
    let dir = mini.root.join("conformance");
    for (bytes, encoded) in [
        (b"".as_slice(), ""),
        (b"\xfb\xff", "-_8"),
        (b"{}\n", "e30K"),
        (b"e30", "ZTMw"),
        (b"\0", "AA"),
    ] {
        fs::write(dir.join("payloads/carrier.json"), bytes).expect("raw bytes");
        let built = library.build(&dir, "carrier");
        assert_eq!(built.findings, [], "{bytes:?}");
        assert_eq!(
            built.assembled().expect("assembled").as_bytes(),
            format!(r#"{{"payload":"{encoded}"}}"#).as_bytes(),
            "{bytes:?}"
        );
    }
}

#[test]
fn a_clear_payload_must_name_a_present_file_under_payloads() {
    for path in ["payloads/missing.json", "build.json"] {
        let mini = with_recipes("clear-path");
        mini.edit(GOLDEN, "payloads/golden/envelope.json", path);
        let lines = red(&mini.check());
        assert!(
            lines.contains(&format!(
                "{GOLDEN}: lint-8: /fill/payload: `{path}` is no clear file under payloads/"
            )),
            "{lines:#?}"
        );
    }
}

#[test]
fn a_generated_segment_belongs_to_its_role() {
    for (role, other) in [("protected", "signature"), ("signature", "protected")] {
        let mini = with_recipes("segment-role");
        let wrong = segments::golden("ml-dsa-87", other);
        mini.edit(GOLDEN, &segments::golden("ml-dsa-87", role), &wrong);
        let lines = red(&mini.check());
        assert!(lines.contains(&format!("{GOLDEN}: lint-8: /fill/signatures/0/{role}/segment: `{wrong}` is not a generated {role} segment")), "{lines:#?}");
    }
}

/// The profile of `org-a` under a padded payload segment and the bundle that
/// nests it, each with its sibling in the other order.
fn with_nested_malformed_payload(name: &str) -> Mini {
    let mini = with_recipes(name);
    let clear = mini.read("conformance/payloads/org-a/profile.json");
    let segment = "segments/org-a/profile-padded.b64u";
    mini.write(
        &format!("conformance/{segment}"),
        &format!("{}=", b64u(clear.as_bytes())),
    );
    let variant = |recipe: &str, edits: &[(&str, String)]| {
        for (order, other) in [("", "-reversed"), ("-reversed", "")] {
            let mut text = mini.read(&format!("conformance/recipes/{recipe}{order}.json"));
            let sibling = |id: &str| format!(r#""permutation_of": "{id}{other}""#);
            for (from, to) in [(
                sibling(recipe).as_str(),
                sibling(&format!("{recipe}-malformed")),
            )]
            .into_iter()
            .chain(edits.iter().map(|(from, to)| (*from, to.clone())))
            {
                assert!(text.contains(from), "{recipe}{order}: `{from}`");
                text = text.replace(from, &to);
            }
            mini.write(
                &format!("conformance/recipes/{recipe}-malformed{order}.json"),
                &text,
            );
        }
    };
    variant(
        "org-a/profile",
        &[
            (
                r#""template": "envelope/1","#,
                r#""template": "envelope/1", "operation": { "op": "slot-form", "at": "/payload" }, "fixture": "format/fixtures/envelope/reject-unused-bits.json","#.to_string(),
            ),
            (
                r#""clear":"#,
                format!(r#""segment": "{segment}", "clear":"#),
            ),
            (r#""expect": "verifies""#, r#""expect": "fails""#.to_string()),
        ],
    );
    variant(
        "org-a/bundle",
        &[(
            r#""recipe": "org-a/profile"#,
            r#""recipe": "org-a/profile-malformed"#.to_string(),
        )],
    );
    mini
}

#[test]
fn a_nested_malformed_payload_and_its_sibling_pass_the_whole_lint() {
    let run = with_nested_malformed_payload("nested-malformed").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_nested_malformed_payload_is_a_twin_change_named_from_the_top() {
    let mini = with_nested_malformed_payload("nested-malformed-twin");
    let change = equipage_conformance::reader::parse_bytes(
        br#"{ "op": "slot-form", "file": "recipes/org-a/profile-malformed.json", "at": "/profile/payload" }"#,
        equipage_conformance::reader::Role::Payload,
    )
    .expect("a change");
    let (findings, kept) = equipage_conformance::recipes::compare_twin(
        &library_of(&mini),
        &mini.root.join("conformance"),
        "org-a/bundle-malformed",
        "org-a/bundle",
        &change,
        &["digest-recomputed", "length-updated"],
        true,
    );
    assert_eq!(findings, Vec::<String>::new());
    assert_eq!(kept.len(), 4);
}

#[test]
fn a_generated_signature_is_named_by_its_digest() {
    let mini = with_recipes("signature-name");
    let path = format!("conformance/{}", segments::golden("es384", "signature"));
    let text = mini.read(&path);
    let flipped = if text.starts_with('A') { "B" } else { "A" };
    let text = format!("{flipped}{}", &text[1..]);
    mini.write(&path, &text);
    let digest = sha384_hex(&mini, text.as_bytes());
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{path}: lint-8: generated segment name does not match SHA-384 `{digest}` of its stored bytes")),
        "{lines:#?}"
    );
}

#[test]
fn a_payload_witness_is_no_generated_segment() {
    let mini = payload_form("payload-witness-role", &|strict| format!("{strict}=="));
    let held = "conformance/segments/golden/forms-neg.b64u";
    let text = mini.read(held);
    let path = format!(
        "segments/signature/{}.b64u",
        sha384_hex(&mini, text.as_bytes())
    );
    mini.write(&format!("conformance/{path}"), &text);
    mini.edit(NEG_FILE, "segments/golden/forms-neg.b64u", &path);
    fs::remove_file(mini.root.join(held)).expect("the witness moved");
    let lines = rule8_of(&mini.check(), NEG_FILE);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("is not a generated payload segment")),
        "{lines:#?}"
    );
}

#[test]
fn a_slot_form_at_a_payload_without_its_segment_is_red() {
    let mini = payload_form("payload-form-alone", &|strict| format!("{strict}=="));
    mini.edit(
        NEG_FILE,
        r#""segment": "segments/golden/forms-neg.b64u", "#,
        "",
    );
    let lines = rule8_of(&mini.check(), NEG_FILE);
    assert!(
        lines
            .iter()
            .any(|line| line
                .contains("a `slot-form` operation names a segment of the slot's own form")),
        "{lines:#?}"
    );
}

#[test]
fn a_malformed_segment_must_still_hold_its_clear_payload() {
    for change in ["truncate", "append"] {
        let mini = payload_form(change, &|strict| match change {
            "truncate" => format!("{}==", &strict[..strict.len() - 4]),
            _ => format!("{strict}AAAA=="),
        });
        let lines = rule8_of(&mini.check(), NEG_FILE);
        assert!(lines.iter().any(|line| line.contains("the payload segment is not the base64url of its clear twin `payloads/golden/forms.json`")), "{change}: {lines:#?}");
    }
}

#[test]
fn a_segment_of_another_form_is_red_unless_an_operation_names_it() {
    let mini = with_recipes("signature-form");
    let signature = mini.read(&format!("conformance/{}", golden_signature()));
    mini.write(
        "conformance/segments/golden/padded.b64u",
        &format!("{signature}="),
    );
    mini.edit(GOLDEN, &golden_signature(), "segments/golden/padded.b64u");
    let lines = red(&mini.check());
    assert!(lines.contains(&format!("{GOLDEN}: lint-8: /fill/signatures/0/signature: the signature segment is not of its form (base64url without padding, zero unused bits), and no `slot-form` operation names it")), "{lines:#?}");
}

#[test]
fn an_explicit_payload_segment_requires_the_exact_slot_form_operation() {
    for operation in [
        "",
        r#"{ "op": "slot-form", "at": "/signatures/0/signature" }"#,
        r#"{ "op": "member-removed", "at": "/payload" }"#,
    ] {
        let mini = with_recipes("explicit-payload");
        let extra = if operation.is_empty() {
            String::new()
        } else {
            free(operation, "envelope/reject-padding.json")
        };
        one_entry(
            &mini,
            "explicit",
            &golden_header(&mini, "equipage-profile-v1+json"),
            &golden_signature(),
            "\"verifies\"",
            &extra,
        );
        let file = "conformance/recipes/golden/explicit.json";
        mini.write(
            "conformance/segments/golden/legacy.b64u",
            &golden_payload(&mini),
        );
        mini.edit(
            file,
            r#""clear":"#,
            r#""segment": "segments/golden/legacy.b64u", "clear":"#,
        );
        let lines = red(&mini.check());
        assert!(lines.contains(&format!("{file}: lint-8: /fill/payload: an explicit payload segment requires a `slot-form` operation at this slot")), "{operation}: {lines:#?}");
    }
}

#[test]
fn a_segment_no_recipe_names_is_red() {
    let mini = with_recipes("orphan");
    mini.write("conformance/segments/golden/stray.b64u", "AAAA");
    assert_eq!(
        one(&mini.check()),
        "conformance/segments/golden/stray.b64u: lint-8: a file under segments/ that no recipe names"
    );
}

#[test]
fn an_operation_without_its_fixture_is_red() {
    let mini = with_recipes("operation");
    let header = golden_header(&mini, "equipage-profile-v1+json");
    one_entry(
        &mini,
        "free",
        &header,
        &golden_signature(),
        "\"verifies\"",
        r#""operation": { "op": "bytes-appended", "text": " x" }, "#,
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/recipes/golden/free.json: lint-8: `operation` and `fixture` go together: a free-shape recipe names the reject fixture of its operation, and a standard recipe neither"
    );
}

#[test]
fn a_recipe_without_its_sibling_or_with_one_in_the_same_order_is_red() {
    let mini = with_recipes("sibling-missing");
    mini.edit(
        GOLDEN,
        "  \"permutation_of\": \"golden/envelope-reversed\",\n",
        "",
    );
    assert_eq!(
        red(&mini.check()),
        [
            format!(
                "{GOLDEN_REVERSED}: lint-7: /permutation_of: `golden/envelope` does not name `golden/envelope-reversed` back"
            ),
            format!(
                "{GOLDEN}: lint-7: 2 signature entries and no `permutation_of`: a recipe with two entries or more has its sibling in the other order"
            ),
        ]
    );
    let mini = with_recipes("sibling-order");
    let golden = mini.read(GOLDEN);
    let fill = &golden[golden.find("  \"fill\"").expect("the fill")..];
    let reversed = mini.read(GOLDEN_REVERSED);
    let head = &reversed[..reversed.find("  \"fill\"").expect("the fill")];
    mini.write(GOLDEN_REVERSED, &format!("{head}{fill}"));
    let detail = "does not hold the same entries in the reverse order, envelope by envelope";
    assert_eq!(
        red(&mini.check()),
        [
            format!("{GOLDEN_REVERSED}: lint-7: /permutation_of: `golden/envelope` {detail}"),
            format!("{GOLDEN}: lint-7: /permutation_of: `golden/envelope-reversed` {detail}"),
        ]
    );
}

#[test]
fn an_assembled_input_off_its_recipe_is_red() {
    let mini = with_recipes("assembled");
    let bytes = mini.read("conformance/keys/test/golden/envelope.bytes");
    let digest = sha384_hex(&mini, bytes.as_bytes());
    let wrong = format!(
        "{}{}",
        if digest.starts_with('0') { "1" } else { "0" },
        &digest[1..]
    );
    for file in [SEMANTIC_FILE, ACCEPTED_FILE, BAD_FILE] {
        mini.edit(
            file,
            "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
            &format!("\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"golden/envelope\", \"sha384\": \"{wrong}\", \"len\": 6851 }} }}"),
        );
    }
    let lines = red(&mini.check());
    for file in [ACCEPTED_FILE, BAD_FILE, SEMANTIC_FILE] {
        assert!(
            lines.contains(&format!(
                "{file}: lint-8: /input/key/len: `golden/envelope` assembles 6852 bytes"
            )),
            "{lines:#?}"
        );
        assert!(lines.contains(&format!("{file}: lint-8: /input/key/sha384: `golden/envelope` assembles bytes of SHA-384 `{digest}`")), "{lines:#?}");
    }
}

#[test]
fn a_build_off_its_root_is_red() {
    let mini = Mini::new("build-fingerprint");
    let changed = format!("0{}", &MINI_ROOT_SHA384[1..]);
    mini.edit("conformance/build.json", MINI_ROOT_SHA384, &changed);
    assert_eq!(
        one(&mini.check()),
        format!(
            "conformance/build.json: lint-8: /entries/test-root-1/fingerprint: `{changed}` is not the SHA-384 `{MINI_ROOT_SHA384}` of `payloads/roots/test-root-1.json` (record 0002, rule 3.1)"
        )
    );
    let mini = Mini::new("build-kind");
    mini.edit(MINI_ROOT_FILE, "\"kind\": \"test\"", "\"kind\": \"pilot\"");
    let digest = sha384_hex(&mini, mini.read(MINI_ROOT_FILE).as_bytes());
    mini.edit("conformance/build.json", MINI_ROOT_SHA384, &digest);
    assert_eq!(
        one(&mini.check()),
        "conformance/build.json: lint-8: /entries/test-root-1/root: `payloads/roots/test-root-1.json` does not say `kind: test`: every root a run pins is a test root (record 0002, rule 9.3)"
    );
    let mini = Mini::new("build-schema");
    mini.write(MINI_ROOT_FILE, "{\"kind\":\"test\"}");
    let digest = sha384_hex(&mini, b"{\"kind\":\"test\"}");
    mini.edit("conformance/build.json", MINI_ROOT_SHA384, &digest);
    let lines = red(&mini.check());
    assert!(
        !lines.is_empty()
            && lines.iter().all(|line| line.starts_with("conformance/build.json: lint-8: /entries/test-root-1/root: `payloads/roots/test-root-1.json` is no root document of its schema: (root): `required`: ")),
        "{lines:#?}"
    );
}

#[test]
fn a_root_slot_that_is_no_root_document_is_red() {
    let mini = with_recipes("root-schema");
    let root = "conformance/payloads/roots/test-root-1.json";
    let text = mini.read(root);
    let old = sha384_hex(&mini, text.as_bytes());
    let without = text.replacen("  \"expires_at\": \"2027-12-01T00:00:00Z\",\n", "", 1);
    assert_ne!(without, text);
    mini.write(root, &without);
    let new = sha384_hex(&mini, without.as_bytes());
    for bundle in [
        "conformance/recipes/org-a/bundle.json",
        "conformance/recipes/org-a/bundle-reversed.json",
    ] {
        mini.edit(bundle, &old, &new);
    }
    let detail = "lint-8: /fill/root: `payloads/roots/test-root-1.json` is no root document of its schema: (root): `required`: ";
    let lines = red(&mini.check());
    for bundle in [
        "conformance/recipes/org-a/bundle-reversed.json",
        "conformance/recipes/org-a/bundle.json",
    ] {
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with(&format!("{bundle}: {detail}"))),
            "{lines:#?}"
        );
    }
}

#[test]
fn a_key_held_for_a_negative_and_assembled_by_another_vector_is_red() {
    let mini = with_recipes("held-shared");
    let bytes = mini.read("conformance/keys/test/golden/envelope.bytes");
    let key = format!(
        "{{ \"assemble\": \"golden/envelope\", \"sha384\": \"{}\", \"len\": {} }}",
        sha384_hex(&mini, bytes.as_bytes()),
        bytes.len()
    );
    for file in [SEMANTIC_FILE, ACCEPTED_FILE, BAD_FILE] {
        mini.edit(
            file,
            "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
            &format!("\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {key} }}"),
        );
    }
    mini.edit(
        "conformance/keys/test/manifest.json",
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": null,"#,
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": "endpoint/basic/semantic","#,
    );
    let lines = red(&mini.check());
    for other in ["endpoint/basic/accepted", "endpoint/basic/bad-scheme"] {
        assert!(
            lines.contains(&format!("{GOLDEN}: lint-8: /fill/signatures/0/signature: `org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `{other}` assembles `golden/envelope` too")),
            "{lines:#?}"
        );
    }
}

/// The miniature with `semantic` assembling `golden/one-negative`, the
/// golden ML-DSA-87 entry alone with its signature replaced, and its twin
/// `accepted` (and `bad-scheme`) assembling `golden/one`, that entry as it
/// stands; `payload` changes the negative's payload as well.
fn segment_twins(name: &str, payload: bool) -> Mini {
    let mini = with_recipes(name);
    let header = golden_header(&mini, "equipage-profile-v1+json");
    let valid = one_entry(
        &mini,
        "one",
        &header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    let mut flipped = mini
        .read(&format!("conformance/{}", golden_signature()))
        .into_bytes();
    flipped[100] = if flipped[100] == b'A' { b'B' } else { b'A' };
    mini.write(
        "conformance/segments/golden/flipped.b64u",
        &String::from_utf8(flipped).expect("ASCII"),
    );
    let mut negative = one_entry(
        &mini,
        "one-negative",
        &header,
        "segments/golden/flipped.b64u",
        "\"fails\"",
        "",
    );
    if payload {
        let other = b"{\"schema\":\"equipage.profile/1\"}";
        mini.write(
            "conformance/payloads/golden/other.json",
            std::str::from_utf8(other).expect("ASCII"),
        );
        mini.edit(
            "conformance/recipes/golden/one-negative.json",
            r#""payload": { "clear": "payloads/golden/envelope.json" }"#,
            r#""payload": { "clear": "payloads/golden/other.json" }"#,
        );
        negative = negative.replacen(&golden_payload(&mini), &b64u(other), 1);
    }
    let input = |assembled: &str, name: &str| {
        format!(
            "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"golden/{name}\", \"sha384\": \"{}\", \"len\": {} }} }}",
            sha384_hex(&mini, assembled.as_bytes()),
            assembled.len()
        )
    };
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    mini.edit(SEMANTIC_FILE, old, &input(&negative, "one-negative"));
    mini.edit(ACCEPTED_FILE, old, &input(&valid, "one"));
    without_bad_scheme(&mini);
    let follows = if payload {
        r#"["digest-recomputed", "length-updated"]"#
    } else {
        r#"["digest-recomputed"]"#
    };
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(r#""change": {{ "op": "segment-replaced", "file": "recipes/golden/one-negative.json", "at": "/signatures/0/signature" }}, "follows": {follows}"#),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini
}

#[test]
fn a_twin_whose_recipe_differs_by_its_declared_segment_passes() {
    let run = segment_twins("segment-twin", false).check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains("; 1 twin pair(s) compared, "),
        "{}",
        run.stderr
    );
}

#[test]
fn a_twin_whose_second_segment_differs_is_red() {
    let mini = segment_twins("segment-twin-second", true);
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the payload slot at `/payload` differs from the twin's recipe `golden/one`: a second difference, outside the declared change and the signatures it makes again"
        )
    );
}

// #126: the twin changes of an entry and of an array item.

/// Writes `recipes/golden/<name>.json`, an envelope over the golden payload
/// whose entries are the golden halves named by `entries`, each
/// `half:expect[@signer]`, `half` being `ml-dsa-87` or `es384`; returns the
/// assembled bytes. The segments are the golden envelope's.
fn halves(mini: &Mini, name: &str, entries: &[&str], extra: &str) -> String {
    let mut fills = Vec::new();
    let mut assembled = Vec::new();
    for (position, spec) in entries.iter().enumerate() {
        let (spec, signer) = spec.split_once('@').unwrap_or((spec, "org-a-signer-1"));
        // `+sig-<half>` and `+prot-<half>` take that segment from the other half;
        // `+typ` writes the header of a snapshot, in a protected segment of its own;
        // `+other` holds another signature of the same length.
        let mut parts = spec.split('+');
        let (half, expect) = parts
            .next()
            .and_then(|head| head.split_once(':'))
            .expect("half:expect");
        let (mut sig_half, mut prot_half) = (half, half);
        let mut snapshot = false;
        let mut second = false;
        for part in parts {
            if part == "typ" {
                snapshot = true;
                continue;
            }
            if part == "other" {
                second = true;
                continue;
            }
            match part.split_once('-') {
                Some(("sig", other)) => sig_half = other,
                Some(("prot", other)) => prot_half = other,
                _ => panic!("a segment option: {part}"),
            }
        }
        let alg = if half == "es384" {
            "ES384"
        } else {
            "ML-DSA-87"
        };
        let mut protected = segments::golden(prot_half, "protected");
        let mut signature = segments::golden(sig_half, "signature");
        if second {
            let mut other = mini.read(&format!("conformance/{signature}")).into_bytes();
            other[9] = if other[9] == b'A' { b'B' } else { b'A' };
            signature = format!("segments/golden/{name}.{position}.signature.b64u");
            mini.write(
                &format!("conformance/{signature}"),
                std::str::from_utf8(&other).expect("ASCII"),
            );
        }
        let header = String::from_utf8(
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(mini.read(&format!(
                    "conformance/{}",
                    segments::golden(half, "protected")
                )))
                .expect("a base64url segment"),
        )
        .expect("UTF-8")
        .replace('"', "\\\"");
        let header = if snapshot {
            header.replace("equipage-profile-v1+json", "equipage-snapshot-v1+json")
        } else {
            header
        };
        if snapshot {
            protected = format!("segments/golden/{name}.{position}.protected.b64u");
            mini.write(
                &format!("conformance/{protected}"),
                &b64u(header.replace("\\\"", "\"").as_bytes()),
            );
        }
        fills.push(format!(
            r#"{{ "protected": {{ "segment": "{protected}", "header": "{header}" }},
    "signature": {{ "segment": "{signature}", "alg": "{alg}", "key": {{ "signer": "{signer}" }}, "signs": ["protected", "2E", "payload"], "expect": "{expect}" }} }}"#
        ));
        assembled.push(format!(
            r#"{{"protected":"{}","signature":"{}"}}"#,
            mini.read(&format!("conformance/{protected}")),
            mini.read(&format!("conformance/{signature}"))
        ));
    }
    mini.write(
        &format!("conformance/recipes/golden/{name}.json"),
        &format!(
            r#"{{ "recipe_format": 1, "template": "envelope/1", {extra}"fill": {{
  "payload": {{ "clear": "payloads/golden/envelope.json" }},
  "signatures": [ {} ]
}} }}
"#,
            fills.join(",\n  ")
        ),
    );
    format!(
        r#"{{"payload":"{}","signatures":[{}]}}"#,
        golden_payload(mini),
        assembled.join(",")
    )
}

/// The negative `semantic` and its twin `accepted` assemble `golden/neg`
/// and `golden/twin`, whose entries are `negative` and `twin`; `change` is
/// the twin change `semantic` declares, `follows` its updates.
fn entry_twins(name: &str, twin: &[&str], negative: &[&str], change: &str, follows: &str) -> Mini {
    twins_of_envelopes(name, twin, negative, change, follows, false)
}

/// As [`entry_twins`], the two envelopes being the `profile` of two bundles
/// `golden/btwin` and `golden/bneg` when `nested`: the places of the change
/// are then under `/profile`, and the vectors assemble the bundles.
fn twins_of_envelopes(
    name: &str,
    twin: &[&str],
    negative: &[&str],
    change: &str,
    follows: &str,
    nested: bool,
) -> Mini {
    let mini = with_recipes(name);
    let mut valid = halves(&mini, "twin", twin, "");
    let mut broken = halves(&mini, "neg", negative, "");
    let (twin_recipe, neg_recipe) = if nested {
        let bundle = mini
            .read("conformance/recipes/org-a/bundle.json")
            .replace("  \"permutation_of\": \"org-a/bundle-reversed\",\n", "");
        for (bundle_name, envelope) in [("btwin", "twin"), ("bneg", "neg")] {
            mini.write(
                &format!("conformance/recipes/golden/{bundle_name}.json"),
                &bundle.replace(
                    "\"recipe\": \"org-a/profile\"",
                    &format!("\"recipe\": \"golden/{envelope}\""),
                ),
            );
        }
        // Their assembled bytes are not computed: the miniature holds the
        // two envelopes' bytes, which differ as the bundles' do.
        valid.push('\n');
        broken.push('\n');
        ("btwin", "bneg")
    } else {
        ("twin", "neg")
    };
    let input = |assembled: &str, recipe: &str| {
        format!(
            "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"golden/{recipe}\", \"sha384\": \"{}\", \"len\": {} }} }}",
            sha384_hex(&mini, assembled.as_bytes()),
            assembled.len()
        )
    };
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    mini.edit(SEMANTIC_FILE, old, &input(&broken, neg_recipe));
    mini.edit(ACCEPTED_FILE, old, &input(&valid, twin_recipe));
    mini.edit(BAD_FILE, old, &input(&valid, twin_recipe));
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(r#""change": {change}, "follows": {follows}"#),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini
}

/// The findings of lint rule 4 on the negative `semantic`.
fn twin_findings(run: &Run) -> Vec<String> {
    let prefix = format!("{SEMANTIC_FILE}: lint-4: ");
    run.stdout
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_string)
        .collect()
}

const BOTH_FOLLOWS: &str = r#"["digest-recomputed", "length-updated"]"#;
const TWO: [&str; 2] = ["ml-dsa-87:verifies", "es384:verifies"];

fn removed(at: &str) -> String {
    format!(r#"{{ "op": "entry-removed", "file": "recipes/golden/neg.json", "at": "{at}" }}"#)
}

fn repeated(at: &str) -> String {
    format!(r#"{{ "op": "entry-repeated", "file": "recipes/golden/neg.json", "at": "{at}" }}"#)
}

#[test]
fn an_entry_removed_passes_when_the_rest_is_the_twins() {
    let run = entry_twins(
        "entry-removed",
        &TWO,
        &["ml-dsa-87:verifies"],
        &removed("/signatures/1"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn an_entry_removed_at_another_place_than_the_difference_is_red() {
    let run = entry_twins(
        "entry-removed-place",
        &TWO,
        &["ml-dsa-87:verifies"],
        &removed("/signatures/0"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/neg` is not `golden/twin` with the entry at `/signatures/0` removed and the others in their order, each with its segments and declarations"
        )]
    );
}

#[test]
fn two_entries_removed_under_one_change_are_red() {
    let three = ["ml-dsa-87:verifies", "es384:verifies", "ml-dsa-87:verifies"];
    let run = entry_twins(
        "entry-removed-two",
        &three,
        &["es384:verifies"],
        &removed("/signatures/0"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/neg` is not `golden/twin` with the entry at `/signatures/0` removed and the others in their order, each with its segments and declarations"
        )]
    );
}

#[test]
fn an_entry_removed_that_leaves_another_declaration_in_the_rest_is_red() {
    // The kept entry is the twin's first entry, and declared otherwise.
    let run = entry_twins(
        "entry-removed-declared",
        &TWO,
        &["ml-dsa-87:verifies@org-a-signer-2"],
        &removed("/signatures/1"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/neg` is not `golden/twin` with the entry at `/signatures/1` removed and the others in their order, each with its segments and declarations"
        )]
    );
}

#[test]
fn an_entry_removed_that_leaves_another_expectation_in_the_rest_is_red() {
    let run = entry_twins(
        "entry-removed-expect",
        &TWO,
        &["ml-dsa-87:fails"],
        &removed("/signatures/1"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/neg` is not `golden/twin` with the entry at `/signatures/1` removed and the others in their order, each with its segments and declarations"
        )]
    );
}

#[test]
fn an_entry_removed_that_changes_the_payload_is_red() {
    let mini = entry_twins(
        "entry-removed-payload",
        &TWO,
        &["ml-dsa-87:verifies"],
        &removed("/signatures/1"),
        BOTH_FOLLOWS,
    );
    let other = b"{\"schema\":\"equipage.profile/1\"}";
    mini.write(
        "conformance/payloads/golden/other.json",
        std::str::from_utf8(other).expect("ASCII"),
    );
    mini.edit(
        "conformance/recipes/golden/neg.json",
        r#""payload": { "clear": "payloads/golden/envelope.json" }"#,
        r#""payload": { "clear": "payloads/golden/other.json" }"#,
    );
    let run = mini.check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: the payload slot at `/payload` differs from the twin's recipe `golden/twin`: a second difference, outside the declared change and the signatures it makes again")),
        "{}",
        run.stdout
    );
}

#[test]
fn an_entry_removed_in_the_recipe_of_another_file_is_red() {
    let change =
        r#"{ "op": "entry-removed", "file": "recipes/golden/twin.json", "at": "/signatures/1" }"#;
    let run = entry_twins(
        "entry-removed-file",
        &TWO,
        &["ml-dsa-87:verifies"],
        change,
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/file: an entry removed is a change of the negative's recipe `recipes/golden/neg.json`"
        )]
    );
}

#[test]
fn an_entry_removed_that_declares_signatures_made_again_is_red() {
    let follows = r#"["digest-recomputed", "length-updated", "signatures-remade"]"#;
    let run = entry_twins(
        "entry-removed-remade",
        &TWO,
        &["ml-dsa-87:verifies"],
        &removed("/signatures/1"),
        follows,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /follows: an entry removed re-encodes no payload and makes no signature again"
        )]
    );
}

#[test]
fn an_entry_removed_without_the_updates_that_occur_is_red() {
    let run = entry_twins(
        "entry-removed-follows",
        &TWO,
        &["ml-dsa-87:verifies"],
        &removed("/signatures/1"),
        "[]",
    )
    .check();
    let lines = twin_findings(&run);
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert!(
        lines[0].contains("`follows` does not declare `digest-recomputed`"),
        "{lines:#?}"
    );
    assert!(
        lines[1].contains("`follows` does not declare `length-updated`"),
        "{lines:#?}"
    );
}

#[test]
fn an_entry_repeated_passes_when_the_copy_is_exact() {
    let run = entry_twins(
        "entry-repeated",
        &["ml-dsa-87:verifies"],
        &["ml-dsa-87:verifies", "ml-dsa-87:verifies"],
        &repeated("/signatures/0"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn an_entry_repeated_after_another_one_passes_in_its_place() {
    let run = entry_twins(
        "entry-repeated-second",
        &TWO,
        &["ml-dsa-87:verifies", "es384:verifies", "es384:verifies"],
        &repeated("/signatures/1"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn an_entry_repeated_whose_copy_differs_is_red() {
    let run = entry_twins(
        "entry-repeated-copy",
        &["ml-dsa-87:verifies"],
        &["ml-dsa-87:verifies", "ml-dsa-87:fails"],
        &repeated("/signatures/0"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/neg` is not `golden/twin` with the entry at `/signatures/0` followed by an exact copy of itself and the others in their order, each with its segments and declarations"
        )]
    );
}

#[test]
fn an_entry_repeated_at_another_entry_than_the_copy_is_red() {
    let run = entry_twins(
        "entry-repeated-place",
        &TWO,
        &["ml-dsa-87:verifies", "es384:verifies", "es384:verifies"],
        &repeated("/signatures/0"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/neg` is not `golden/twin` with the entry at `/signatures/0` followed by an exact copy of itself and the others in their order, each with its segments and declarations"
        )]
    );
}

#[test]
fn an_entry_beyond_the_array_is_red() {
    let run = entry_twins(
        "entry-removed-beyond",
        &TWO,
        &["ml-dsa-87:verifies"],
        &removed("/signatures/7"),
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/neg` is not `golden/twin` with the entry at `/signatures/7` removed and the others in their order, each with its segments and declarations"
        )]
    );
}

#[test]
fn an_entry_removed_of_a_nested_envelope_is_judged_at_its_own_array() {
    let at = |at: &str| {
        format!(r#"{{ "op": "entry-removed", "file": "recipes/golden/bneg.json", "at": "{at}" }}"#)
    };
    let run = twins_of_envelopes(
        "nested-removed",
        &TWO,
        &["ml-dsa-87:verifies"],
        &at("/profile/signatures/1"),
        BOTH_FOLLOWS,
        true,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let run = twins_of_envelopes(
        "nested-removed-elsewhere",
        &TWO,
        &["ml-dsa-87:verifies"],
        &at("/delegation/signatures/1"),
        BOTH_FOLLOWS,
        true,
    )
    .check();
    let lines = twin_findings(&run);
    assert!(
        lines.iter().any(|line| line.contains("/change: `golden/bneg` is not `golden/btwin` with the entry at `/delegation/signatures/1` removed")),
        "{lines:#?}"
    );
}

#[test]
fn an_entry_repeated_of_a_nested_envelope_passes() {
    let change = r#"{ "op": "entry-repeated", "file": "recipes/golden/bneg.json", "at": "/profile/signatures/0" }"#;
    let run = twins_of_envelopes(
        "nested-repeated",
        &["es384:verifies"],
        &["es384:verifies", "es384:verifies"],
        change,
        BOTH_FOLLOWS,
        true,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn an_entry_removed_that_leaves_another_signature_or_protected_segment_in_the_rest_is_red() {
    let red_change = format!(
        "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/neg` is not `golden/twin` with the entry at `/signatures/1` removed and the others in their order, each with its segments and declarations"
    );
    for (name, kept) in [
        ("entry-removed-signature", "ml-dsa-87:verifies+sig-es384"),
        ("entry-removed-protected", "ml-dsa-87:verifies+prot-es384"),
    ] {
        let run = entry_twins(name, &TWO, &[kept], &removed("/signatures/1"), BOTH_FOLLOWS).check();
        assert!(
            twin_findings(&run).contains(&red_change),
            "{name}: {}",
            run.stdout
        );
    }
}

#[test]
fn a_signer_removed_that_the_twin_does_not_hold_is_red() {
    let run = twins_of_envelopes("signer-absent", &TWO, &TWO, SIGNER_2, "[]", true).check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/bneg` at `/profile` is not `golden/btwin` with every entry of `org-a-signer-2` removed and the others in their order"
        )]
    );
}

#[test]
fn a_twin_change_of_a_word_outside_the_closed_list_is_red() {
    let change =
        r#"{ "op": "entry-moved", "file": "recipes/golden/neg.json", "at": "/signatures/1" }"#;
    let run = entry_twins(
        "entry-moved",
        &["ml-dsa-87:verifies"],
        &TWO,
        change,
        BOTH_FOLLOWS,
    )
    .check();
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with(&format!("{SEMANTIC_FILE}: lint-1: /twin: "))),
        "{}",
        run.stdout
    );
}

#[test]
fn an_item_added_at_a_place_beyond_the_array_is_red() {
    let run = item_twins(
        "item-beyond",
        r#"["a", "b"]"#,
        r#"["a", "b", "c"]"#,
        &item("item-added", "/input/table/signers/9"),
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the declared change `item-added` at `/input/table/signers/9` is not what tells the vector from `endpoint/basic/accepted` there"
        )]
    );
}

const SIGNER_2: &str = r#"{ "op": "signer-removed", "file": "recipes/golden/bneg.json", "at": "/profile", "signer": "org-a-signer-2" }"#;
const FOUR: [&str; 4] = [
    "ml-dsa-87:verifies",
    "es384:verifies",
    "ml-dsa-87:verifies@org-a-signer-2",
    "es384:verifies@org-a-signer-2",
];

#[test]
fn a_signer_removed_passes_when_the_rest_is_the_twins() {
    let run =
        twins_of_envelopes("signer-removed", &FOUR, &TWO, SIGNER_2, BOTH_FOLLOWS, true).check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn a_signer_removed_that_changes_the_payload_is_red() {
    let mini = twins_of_envelopes(
        "signer-removed-payload",
        &FOUR,
        &TWO,
        SIGNER_2,
        BOTH_FOLLOWS,
        true,
    );
    let other = b"{\"schema\":\"equipage.profile/1\"}";
    mini.write(
        "conformance/payloads/golden/other.json",
        std::str::from_utf8(other).expect("ASCII"),
    );
    mini.edit(
        "conformance/recipes/golden/neg.json",
        r#""payload": { "clear": "payloads/golden/envelope.json" }"#,
        r#""payload": { "clear": "payloads/golden/other.json" }"#,
    );
    let run = mini.check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: the payload slot at `/profile/payload` differs from the twin's recipe `golden/btwin`: a second difference, outside the declared change and the signatures it makes again")),
        "{}",
        run.stdout
    );
}

#[test]
fn a_signer_removed_that_leaves_another_declaration_in_the_rest_is_red() {
    let run = twins_of_envelopes(
        "signer-removed-declared",
        &FOUR,
        &["ml-dsa-87:verifies", "es384:fails"],
        SIGNER_2,
        BOTH_FOLLOWS,
        true,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change: `golden/bneg` at `/profile` is not `golden/btwin` with every entry of `org-a-signer-2` removed and the others in their order"
        )]
    );
}

/// The vectors `semantic` and `accepted` hold, in their input, a table
/// whose `signers` are `negative` and `twin`; `change` is `semantic`'s.
fn item_twins(name: &str, twin: &str, negative: &str, change: &str) -> Mini {
    let mini = Mini::new(name);
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    let input = |signers: &str| {
        format!(
            "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"table\": {{ \"threshold\": 1, \"signers\": {signers} }} }}"
        )
    };
    mini.edit(SEMANTIC_FILE, old, &input(negative));
    mini.edit(ACCEPTED_FILE, old, &input(twin));
    mini.edit(BAD_FILE, old, &input(twin));
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(r#""change": {change}, "follows": []"#),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini
}

fn item(op: &str, at: &str) -> String {
    format!(r#"{{ "op": "{op}", "at": "{at}" }}"#)
}

#[test]
fn an_item_added_to_a_table_array_passes_where_it_is_inserted() {
    for (name, negative, at) in [
        (
            "item-added-last",
            r#"["a", "b", "c"]"#,
            "/input/table/signers/2",
        ),
        (
            "item-added-first",
            r#"["c", "a", "b"]"#,
            "/input/table/signers/0",
        ),
    ] {
        let run = item_twins(name, r#"["a", "b"]"#, negative, &item("item-added", at)).check();
        assert_eq!(
            twin_findings(&run),
            Vec::<String>::new(),
            "{name}: {}",
            run.stdout
        );
    }
}

#[test]
fn an_item_removed_from_a_table_array_passes_where_the_twin_holds_it() {
    let run = item_twins(
        "item-removed",
        r#"["a", "b", "c"]"#,
        r#"["a", "c"]"#,
        &item("item-removed", "/input/table/signers/1"),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn an_item_added_with_the_value_it_declares_passes_and_another_is_red() {
    let change = |value: &str| {
        format!(r#"{{ "op": "item-added", "at": "/input/table/signers/2", "value": {value} }}"#)
    };
    let run = item_twins(
        "item-value",
        r#"["a", "b"]"#,
        r#"["a", "b", "c"]"#,
        &change(r#""c""#),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let run = item_twins(
        "item-value-other",
        r#"["a", "b"]"#,
        r#"["a", "b", "c"]"#,
        &change(r#""d""#),
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/value: the vector holds another value at `/input/table/signers/2`"
        )]
    );
}

#[test]
fn an_item_change_that_is_not_the_one_difference_is_red() {
    let not_it = |at: &str| {
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the declared change `item-added` at `{at}` is not what tells the vector from `endpoint/basic/accepted` there"
        )
    };
    // Two items added, one declared.
    let run = item_twins(
        "item-two",
        r#"["a"]"#,
        r#"["a", "b", "c"]"#,
        &item("item-added", "/input/table/signers/2"),
    )
    .check();
    assert_eq!(twin_findings(&run), [not_it("/input/table/signers/2")]);
    // One item added and another changed.
    let run = item_twins(
        "item-and-set",
        r#"["a", "b"]"#,
        r#"["x", "b", "c"]"#,
        &item("item-added", "/input/table/signers/2"),
    )
    .check();
    assert_eq!(twin_findings(&run), [not_it("/input/table/signers/2")]);
    // The arrays of one length.
    let run = item_twins(
        "item-same-length",
        r#"["a", "b"]"#,
        r#"["a", "c"]"#,
        &item("item-added", "/input/table/signers/1"),
    )
    .check();
    assert_eq!(twin_findings(&run), [not_it("/input/table/signers/1")]);
    // An item removed declared as added.
    let run = item_twins(
        "item-wrong-word",
        r#"["a", "b", "c"]"#,
        r#"["a", "b"]"#,
        &item("item-added", "/input/table/signers/2"),
    )
    .check();
    assert_eq!(twin_findings(&run), [not_it("/input/table/signers/2")]);
}

#[test]
fn an_item_removed_that_declares_a_value_is_red() {
    let change = r#"{ "op": "item-removed", "at": "/input/table/signers/1", "value": "b" }"#;
    let run = item_twins(
        "item-removed-value",
        r#"["a", "b", "c"]"#,
        r#"["a", "c"]"#,
        change,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/value: an item removed has no value"
        )]
    );
}

#[test]
fn an_item_change_at_a_member_of_an_object_is_red() {
    let run = item_twins(
        "item-at-member",
        r#"["a", "b"]"#,
        r#"["a", "b", "c"]"#,
        &item("item-added", "/input/table/threshold"),
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the declared change `item-added` at `/input/table/threshold` is not what tells the vector from `endpoint/basic/accepted` there"
        )]
    );
}

const LIST_SCHEMA: &str = r#"{
  "$id": "urn:mini:contract:list",
  "$comment": "0002#2.2 A list document of the miniature.",
  "type": "object",
  "additionalProperties": false,
  "required": ["items"],
  "properties": {
    "items": { "$comment": "0002#2.2 The items.", "type": "array", "items": { "type": "string" } }
  }
}
"#;

/// `semantic` and `accepted` name one clear list file each, `negative` and
/// `twin`.
fn list_twins(name: &str, twin: &str, negative: &str, change: &str) -> Mini {
    let mini = Mini::new(name);
    mini.write(
        "crates/equipage-contract/schemas/list.schema.json",
        LIST_SCHEMA,
    );
    mini.write(
        "conformance/payloads/list-twin.json",
        &format!("{{ \"items\": {twin} }}\n"),
    );
    mini.write(
        "conformance/payloads/list-negative.json",
        &format!("{{ \"items\": {negative} }}\n"),
    );
    mini.edit(
        ACCEPTED_FILE,
        r#"{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }"#,
        r#"{ "file": "payloads/list-twin.json", "schema": "urn:mini:contract:list" }"#,
    );
    mini.edit(
        SEMANTIC_FILE,
        r#"{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }"#,
        r#"{ "file": "payloads/list-negative.json", "schema": "urn:mini:contract:list" }"#,
    );
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(r#""change": {change}, "follows": []"#),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini
}

#[test]
fn an_item_of_a_clear_file_added_or_removed_passes_and_a_second_item_is_red() {
    let at = |op: &str, at: &str| {
        format!(r#"{{ "op": "{op}", "file": "payloads/list-negative.json", "at": "{at}" }}"#)
    };
    let run = list_twins(
        "list-added",
        r#"["a", "b"]"#,
        r#"["a", "b", "c"]"#,
        &at("item-added", "/items/2"),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let removed =
        r#"{ "op": "item-removed", "file": "payloads/list-negative.json", "at": "/items/1" }"#;
    let run = list_twins(
        "list-removed",
        r#"["a", "b", "c"]"#,
        r#"["a", "c"]"#,
        removed,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let run = list_twins(
        "list-two",
        r#"["a"]"#,
        r#"["a", "b", "c"]"#,
        &at("item-added", "/items/2"),
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the declared change `item-added` at `/items/2` of `payloads/list-negative.json` is not what tells the vector from `endpoint/basic/accepted` there"
        )]
    );
}

/// A positive vector `endpoint/basic/<name>` of layer semantic, its key the
/// byte input that assembles `recipe`, its sibling `sibling` when given.
fn assembling_vector(mini: &Mini, name: &str, recipe: &str, sibling: Option<&str>) {
    let bytes = {
        let mut sibling_mini_bytes = None;
        // The assembled bytes of a golden recipe: the pinned envelope, or
        // its entries in the other order.
        if recipe == "golden/envelope" {
            sibling_mini_bytes = Some(mini.read("conformance/keys/test/golden/envelope.bytes"));
        }
        sibling_mini_bytes
    };
    let key = match bytes {
        Some(bytes) => format!(
            "{{ \"assemble\": \"{recipe}\", \"sha384\": \"{}\", \"len\": {} }}",
            sha384_hex(mini, bytes.as_bytes()),
            bytes.len()
        ),
        None => reversed_golden_key(mini),
    };
    let permutation = sibling
        .map(|sibling| format!(",\n  \"permutation_of\": \"endpoint/basic/{sibling}\""))
        .unwrap_or_default();
    mini.write(
        &format!("{VECTOR_DIR}/{name}.json"),
        &vector(
            name,
            "positive",
            "semantic",
            "null",
            &format!(
                "\"mutations\": [],\n  \"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {key} }},\n  \"expect\": {{ \"outcome\": \"accepted\", \"canonical\": \"https://a.example/v1\" }}{permutation}"
            ),
        ),
    );
}

/// The byte input of `golden/envelope-reversed`: the golden envelope with
/// its two entries in the other order.
fn reversed_golden_key(mini: &Mini) -> String {
    let golden = mini.read("conformance/keys/test/golden/envelope.bytes");
    let start = golden.find("\"signatures\":[").expect("the entries") + 14;
    let end = golden.len() - 2;
    let entries = &golden[start..end];
    let middle = entries.find("},{").expect("two entries") + 1;
    let reversed = format!(
        "{}{},{}{}",
        &golden[..start],
        &entries[middle + 1..],
        &entries[..middle],
        &golden[end..]
    );
    assert_eq!(reversed.len(), golden.len());
    format!(
        "{{ \"assemble\": \"golden/envelope-reversed\", \"sha384\": \"{}\", \"len\": {} }}",
        sha384_hex(mini, reversed.as_bytes()),
        reversed.len()
    )
}

#[test]
fn siblings_that_assemble_two_recipes_in_the_other_order_pass() {
    let mini = with_recipes("vector-siblings");
    assembling_vector(&mini, "pair", "golden/envelope", Some("pair-reversed"));
    assembling_vector(
        &mini,
        "pair-reversed",
        "golden/envelope-reversed",
        Some("pair"),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains(", 2 assembled place(s), "),
        "{}",
        run.stderr
    );
}

#[test]
fn a_vector_of_two_entries_without_its_sibling_is_red() {
    let mini = with_recipes("vector-no-sibling");
    assembling_vector(&mini, "pair", "golden/envelope", None);
    assert_eq!(
        one(&mini.check()),
        format!(
            "{VECTOR_DIR}/pair.json: lint-7: an assembled input holds 2 signature entries and it names no `permutation_of`: every fixture of two entries or more has its sibling in the other order"
        )
    );
}

#[test]
fn siblings_that_assemble_the_same_recipe_are_red() {
    let mini = with_recipes("vector-same-order");
    assembling_vector(&mini, "pair", "golden/envelope", Some("pair-again"));
    assembling_vector(&mini, "pair-again", "golden/envelope", Some("pair"));
    assert_eq!(
        red(&mini.check()),
        [
            format!(
                "{VECTOR_DIR}/pair-again.json: lint-7: /permutation_of: at `/input/key`, `golden/envelope` holds 2 signature entries, and the sibling's `golden/envelope` is not its sibling in the other order"
            ),
            no_reversed_input(
                &format!("{VECTOR_DIR}/pair-again.json"),
                "endpoint/basic/pair"
            ),
            format!(
                "{VECTOR_DIR}/pair.json: lint-7: /permutation_of: at `/input/key`, `golden/envelope` holds 2 signature entries, and the sibling's `golden/envelope` is not its sibling in the other order"
            ),
            no_reversed_input(
                &format!("{VECTOR_DIR}/pair.json"),
                "endpoint/basic/pair-again"
            ),
        ]
    );
}

#[test]
fn a_key_held_for_a_negative_also_serves_its_sibling_in_the_other_order() {
    let mini = with_recipes("held-sibling");
    let golden = mini.read("conformance/keys/test/golden/envelope.bytes");
    let key = format!(
        "{{ \"assemble\": \"golden/envelope\", \"sha384\": \"{}\", \"len\": {} }}",
        sha384_hex(&mini, golden.as_bytes()),
        golden.len()
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
        &format!("\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {key} }}"),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"seen_red\": null,",
        "\"seen_red\": null, \"permutation_of\": \"endpoint/basic/pair-reversed\",",
    );
    assembling_vector(
        &mini,
        "pair-reversed",
        "golden/envelope-reversed",
        Some("semantic"),
    );
    mini.edit(
        "conformance/keys/test/manifest.json",
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": null,"#,
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": "endpoint/basic/semantic","#,
    );
    let lines = red(&mini.check());
    assert!(
        !lines.iter().any(
            |line| line.contains("conformance/recipes/golden/") && line.contains("is held for")
        ),
        "{lines:#?}"
    );
    assert!(
        lines.contains(&"conformance/recipes/org-a/profile.json: lint-8: /fill/signatures/0/signature: `org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `org-a/profile` is no recipe that vector or its sibling in the other order assembles".to_string()),
        "{lines:#?}"
    );
}

#[test]
fn siblings_that_assemble_unrelated_recipes_are_red() {
    let mini = with_recipes("vector-unrelated");
    assembling_vector(&mini, "pair", "golden/envelope", Some("pair-reversed"));
    assembling_vector(
        &mini,
        "pair-reversed",
        "golden/envelope-reversed",
        Some("pair"),
    );
    mini.edit(
        &format!("{VECTOR_DIR}/pair-reversed.json"),
        "\"assemble\": \"golden/envelope-reversed\"",
        "\"assemble\": \"org-a/snapshot\"",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{VECTOR_DIR}/pair.json: lint-7: /permutation_of: at `/input/key`, `golden/envelope` holds 2 signature entries, and the sibling's `org-a/snapshot` is not its sibling in the other order")),
        "{lines:#?}"
    );
}

#[test]
fn a_sibling_that_leaves_one_input_of_two_entries_in_its_order_is_red() {
    let mini = with_recipes("vector-two-places");
    assembling_vector(&mini, "pair", "golden/envelope", Some("pair-reversed"));
    assembling_vector(
        &mini,
        "pair-reversed",
        "golden/envelope-reversed",
        Some("pair"),
    );
    // A second input, the golden envelope in its own order on both sides.
    mini.edit(
        "conformance/format/operations/endpoint.canonical/input.schema.json",
        "\"key\": { \"$comment\": \"0007#3.2 Bytes.\", \"$ref\": \"urn:equipage:conformance:vector:1#/$defs/bytes\" }",
        "\"key\": { \"$comment\": \"0007#3.2 Bytes.\", \"$ref\": \"urn:equipage:conformance:vector:1#/$defs/bytes\" },\n    \"key2\": { \"$comment\": \"0007#3.2 Other bytes.\", \"$ref\": \"urn:equipage:conformance:vector:1#/$defs/bytes\" }",
    );
    let golden = mini.read("conformance/keys/test/golden/envelope.bytes");
    let second = format!(
        ", \"key2\": {{ \"assemble\": \"golden/envelope\", \"sha384\": \"{}\", \"len\": {} }}",
        sha384_hex(&mini, golden.as_bytes()),
        golden.len()
    );
    for name in ["pair", "pair-reversed"] {
        let file = format!("{VECTOR_DIR}/{name}.json");
        let text = mini.read(&file);
        let at = text.find("\n  \"expect\"").expect("the expect");
        let close = text[..at].rfind(" }").expect("the end of the input");
        mini.write(
            &file,
            &format!("{}{}{}", &text[..close], second, &text[close..]),
        );
    }
    assert_eq!(
        red(&mini.check()),
        [
            format!(
                "{VECTOR_DIR}/pair-reversed.json: lint-7: /permutation_of: at `/input/key2`, `golden/envelope` holds 2 signature entries, and the sibling's `golden/envelope` is not its sibling in the other order"
            ),
            format!(
                "{VECTOR_DIR}/pair.json: lint-7: /permutation_of: at `/input/key2`, `golden/envelope` holds 2 signature entries, and the sibling's `golden/envelope` is not its sibling in the other order"
            ),
        ]
    );
}

#[test]
fn a_template_of_no_entry_at_least_is_red() {
    let mini = with_recipes("template-min");
    mini.edit(
        "conformance/format/templates/envelope/1.json",
        "\"min\": 1",
        "\"min\": 0",
    );
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line.starts_with(
            "conformance/format/templates/envelope/1.json: lint-8: /skeleton/1: `oneOf`"
        )),
        "{lines:#?}"
    );
}

#[test]
fn a_sibling_that_changes_an_input_of_fewer_than_two_entries_is_red() {
    let mini = with_recipes("vector-small-input");
    assembling_vector(&mini, "pair", "golden/envelope", Some("pair-reversed"));
    assembling_vector(
        &mini,
        "pair-reversed",
        "golden/envelope-reversed",
        Some("pair"),
    );
    mini.edit(
        "conformance/format/operations/endpoint.canonical/input.schema.json",
        "\"key\": { \"$comment\": \"0007#3.2 Bytes.\", \"$ref\": \"urn:equipage:conformance:vector:1#/$defs/bytes\" }",
        "\"key\": { \"$comment\": \"0007#3.2 Bytes.\", \"$ref\": \"urn:equipage:conformance:vector:1#/$defs/bytes\" },\n    \"key2\": { \"$comment\": \"0007#3.2 Other bytes.\", \"$ref\": \"urn:equipage:conformance:vector:1#/$defs/bytes\" }",
    );
    // A second input of no signature entry, another recipe on each side.
    for (name, recipe, len) in [("pair", "carrier", 16), ("pair-reversed", "carrier-b", 18)] {
        let key = recipe_of(&mini, recipe, len, false);
        let file = format!("{VECTOR_DIR}/{name}.json");
        let text = mini.read(&file);
        let at = text.find("\n  \"expect\"").expect("the expect");
        let close = text[..at].rfind(" }").expect("the end of the input");
        mini.write(
            &file,
            &format!("{}, \"key2\": {key}{}", &text[..close], &text[close..]),
        );
    }
    assert_eq!(
        red(&mini.check()),
        [
            format!(
                "{VECTOR_DIR}/pair-reversed.json: lint-7: /permutation_of: at `/input/key2`, `carrier-b` holds fewer than two signature entries, and the sibling's `carrier` is another recipe: the sibling holds it the same"
            ),
            format!(
                "{VECTOR_DIR}/pair.json: lint-7: /permutation_of: at `/input/key2`, `carrier` holds fewer than two signature entries, and the sibling's `carrier-b` is another recipe: the sibling holds it the same"
            ),
        ]
    );
}

// #126: the kept signature, the held-key exemption and the table keys.

/// The raw public key of `signer` for `alg`, from the manifest of the
/// repository.
fn raw_key(signer: &str, alg: &str) -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/keys/test/manifest.json");
    let text = fs::read_to_string(path).expect("the manifest of the repository");
    let after = &text[text
        .find(&format!("\"id\": \"{signer}\""))
        .expect("a signer")..];
    let after = &after[after.find(&format!("\"{alg}\": {{")).expect("a key")..];
    let after = &after[after.find("\"raw\": \"").expect("a raw key") + 8..];
    after[..after.find('"').expect("an end")].to_string()
}

/// A signer of a table, written with the raw keys of the manifest.
fn table_signer(id: &str) -> String {
    format!(
        r#"{{ "id": "{id}", "keys": {{ "ML-DSA-87": "{}", "ES384": "{}" }} }}"#,
        raw_key(id, "ML-DSA-87"),
        raw_key(id, "ES384")
    )
}

const TABLE_REFUSED: &str = r#"{ "outcome": "refused", "code": "signer_table_invalid", "document": "delegation", "signer": null, "detail": "keys-shape" }"#;

/// The three vectors of the miniature are `verify/table` vectors: `accepted`
/// holds the table `twin`, `semantic` the table `negative`, both of the
/// document and role `head` (a JSON text of `"document": ..., "role": ...`),
/// `change` being `semantic`'s twin change.
fn table_vectors(name: &str, head: &str, twin: &str, negative: &str, change: &str) -> Mini {
    let mini = with_recipes(name);
    for schema in ["input", "expect"] {
        copy_into(
            &mini,
            &format!("conformance/format/operations/verify/table/{schema}.schema.json"),
        );
    }
    let input = |table: &str| format!("\"input\": {{ {head}, \"table\": {table} }}");
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    mini.write("conformance/mutations/verify/table/basic.json", MUTATIONS);
    // The shard of the miniature's own `endpoint.canonical` vectors, which
    // this miniature wrote itself, moves to the operation of its vectors.
    fs::remove_file(mini.root.join(MUTATION_SHARD)).expect("the shard the miniature wrote");
    for (file, table, expect) in [
        (ACCEPTED_FILE, twin, r#"{ "outcome": "accepted" }"#),
        (BAD_FILE, twin, TABLE_REFUSED),
        (SEMANTIC_FILE, negative, TABLE_REFUSED),
    ] {
        mini.edit(
            file,
            "\"operation\": \"endpoint.canonical\"",
            "\"operation\": \"verify/table\"",
        );
        mini.edit(file, old, &input(table));
        let current = mini.read(file);
        let start = current.find("\"expect\": ").expect("an expect");
        let end = current[start..].find('\n').expect("a line") + start;
        let line = current[start..end].to_string();
        mini.edit(file, &line, &format!("\"expect\": {expect},"));
    }
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(r#""change": {change}, "follows": []"#),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini
}

/// The findings of lint rule 4 on `file`.
fn rule4_of(run: &Run, file: &str) -> Vec<String> {
    let prefix = format!("{file}: lint-4: ");
    run.stdout
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_string)
        .collect()
}

fn table_of(signers: &[String], threshold: u32) -> String {
    format!(
        r#"{{ "threshold": {threshold}, "signers": [{}] }}"#,
        signers.join(", ")
    )
}

const DELEGATION_HEAD: &str = r#""document": "delegation", "role": null"#;
const THRESHOLD: &str = r#"{ "op": "member-set", "at": "/input/table/threshold" }"#;

fn mistyped(key: &str) -> String {
    let mut text = key.to_string();
    let last = text.pop().expect("a key");
    text.push(if last == 'A' { 'B' } else { 'A' });
    text
}

fn key_finding(file: &str, place: &str, alg: &str, id: &str) -> String {
    format!(
        "{file}: lint-4: {place}: the `{alg}` key string is not the raw key of the manifest of `{id}`, the table's own signer (record 0007, section 4, rule 9 (b))"
    )
}

#[test]
fn the_keys_of_a_table_that_are_its_signers_raw_keys_pass() {
    let one = [table_signer("org-a-signer-1")];
    let mini = table_vectors(
        "table-keys",
        DELEGATION_HEAD,
        &table_of(&one, 1),
        &table_of(&one, 0),
        THRESHOLD,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_mistyped_key_of_a_table_is_red_in_every_vector_that_holds_it() {
    let good = table_signer("org-a-signer-1");
    let bad = good.replace(
        &raw_key("org-a-signer-1", "ES384"),
        &mistyped(&raw_key("org-a-signer-1", "ES384")),
    );
    let (twin, negative) = (table_of(std::slice::from_ref(&bad), 1), table_of(&[bad], 0));
    let run = table_vectors(
        "table-mistyped",
        DELEGATION_HEAD,
        &twin,
        &negative,
        THRESHOLD,
    )
    .check();
    let place = "/input/table/signers/0/keys/ES384";
    assert_eq!(
        rule4_of(&run, ACCEPTED_FILE),
        [key_finding(ACCEPTED_FILE, place, "ES384", "org-a-signer-1")]
    );
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        [key_finding(SEMANTIC_FILE, place, "ES384", "org-a-signer-1")]
    );
}

#[test]
fn the_one_place_a_twin_changes_may_hold_another_key_string() {
    let good = table_signer("org-a-signer-1");
    let ml = raw_key("org-a-signer-1", "ML-DSA-87");
    let deformed = good.replace(&ml, &mistyped(&ml));
    let change = r#"{ "op": "member-set", "at": "/input/table/signers/0/keys/ML-DSA-87" }"#;
    let run = table_vectors(
        "table-changed-key",
        DELEGATION_HEAD,
        &table_of(std::slice::from_ref(&good), 1),
        &table_of(std::slice::from_ref(&deformed), 1),
        change,
    )
    .check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    // The same deformation, declared at another place, is a second finding.
    let elsewhere = r#"{ "op": "member-set", "at": "/input/table/signers/0/keys/ES384" }"#;
    let run = table_vectors(
        "table-changed-elsewhere",
        DELEGATION_HEAD,
        &table_of(&[good], 1),
        &table_of(&[deformed], 1),
        elsewhere,
    )
    .check();
    assert!(
        rule4_of(&run, SEMANTIC_FILE).contains(&key_finding(
            SEMANTIC_FILE,
            "/input/table/signers/0/keys/ML-DSA-87",
            "ML-DSA-87",
            "org-a-signer-1"
        )),
        "{}",
        run.stdout
    );
}

#[test]
fn a_key_of_another_signer_in_a_table_is_red() {
    let one = table_signer("org-a-signer-1");
    let other = raw_key("org-a-signer-2", "ES384");
    let swapped = one.replace(&raw_key("org-a-signer-1", "ES384"), &other);
    let run = table_vectors(
        "table-swapped",
        DELEGATION_HEAD,
        &table_of(std::slice::from_ref(&swapped), 1),
        &table_of(&[swapped], 0),
        THRESHOLD,
    )
    .check();
    assert_eq!(
        rule4_of(&run, ACCEPTED_FILE),
        [key_finding(
            ACCEPTED_FILE,
            "/input/table/signers/0/keys/ES384",
            "ES384",
            "org-a-signer-1"
        )]
    );
}

#[test]
fn a_signer_of_another_role_or_of_no_manifest_entry_is_red() {
    let root_signer = table_signer("test-root-1-root-1");
    let held = |head: &str, signer: &str, name: &str| {
        let table = table_of(&[signer.to_string()], 1);
        table_vectors(
            name,
            head,
            &table,
            &table_of(&[signer.to_string()], 0),
            THRESHOLD,
        )
        .check()
    };
    let fits = held(
        r#""document": "root", "role": "root""#,
        &root_signer,
        "table-role-fits",
    );
    assert_eq!(
        rule4_of(&fits, ACCEPTED_FILE),
        Vec::<String>::new(),
        "{}",
        fits.stdout
    );
    let wrong_role = held(
        r#""document": "root", "role": "snapshot""#,
        &root_signer,
        "table-role",
    );
    assert_eq!(
        rule4_of(&wrong_role, ACCEPTED_FILE),
        [format!(
            "{ACCEPTED_FILE}: lint-4: /input/table/signers/0: `test-root-1-root-1` is no signer of the manifest of the table's role or organisation: a key of a table is the raw key of its own signer (record 0007, section 4, rule 9 (b))"
        )]
    );
    let in_a_delegation = held(DELEGATION_HEAD, &root_signer, "table-delegation");
    assert_eq!(
        rule4_of(&in_a_delegation, ACCEPTED_FILE).len(),
        1,
        "{}",
        in_a_delegation.stdout
    );
    let unknown = held(
        DELEGATION_HEAD,
        &root_signer.replace("test-root-1-root-1", "nobody"),
        "table-unknown",
    );
    assert_eq!(
        rule4_of(&unknown, ACCEPTED_FILE),
        [format!(
            "{ACCEPTED_FILE}: lint-4: /input/table/signers/0: `nobody` is no signer of the manifest: a key of a table is the raw key of its own signer (record 0007, section 4, rule 9 (b))"
        )]
    );
}

#[test]
fn a_signer_added_to_a_table_may_hold_what_the_twin_changes_alone() {
    let one = table_signer("org-a-signer-1");
    let stranger = table_signer("org-a-signer-2").replace("org-a-signer-2", "nobody");
    let change = r#"{ "op": "item-added", "at": "/input/table/signers/1" }"#;
    let run = table_vectors(
        "table-added",
        DELEGATION_HEAD,
        &table_of(std::slice::from_ref(&one), 1),
        &table_of(&[one.clone(), stranger.clone()], 1),
        change,
    )
    .check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    // Another signer beyond the one added is judged.
    let mistaken = one.replace(
        &raw_key("org-a-signer-1", "ES384"),
        &mistyped(&raw_key("org-a-signer-1", "ES384")),
    );
    let run = table_vectors(
        "table-added-and-mistyped",
        DELEGATION_HEAD,
        &table_of(std::slice::from_ref(&mistaken), 1),
        &table_of(&[mistaken, stranger], 1),
        change,
    )
    .check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        [key_finding(
            SEMANTIC_FILE,
            "/input/table/signers/0/keys/ES384",
            "ES384",
            "org-a-signer-1"
        )]
    );
}

#[test]
fn the_keys_of_a_clear_root_payload_a_vector_names_are_judged() {
    let mini = with_recipes("clear-root-keys");
    let root = mini.read("conformance/payloads/roots/test-root-1.json");
    let ml = raw_key("test-root-1-root-1", "ML-DSA-87");
    mini.write(
        "conformance/payloads/roots/test-root-1-bad.json",
        &root.replacen(&ml, &mistyped(&ml), 1),
    );
    let entry = |file: &str| {
        format!(
            r#"{{ "file": "payloads/roots/{file}", "schema": "urn:equipage:contract:root:1" }}"#
        )
    };
    let clear =
        r#"{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }"#;
    mini.edit(ACCEPTED_FILE, clear, &entry("test-root-1.json"));
    let run = mini.check();
    assert_eq!(
        rule4_of(&run, ACCEPTED_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    mini.edit(
        ACCEPTED_FILE,
        &entry("test-root-1.json"),
        &entry("test-root-1-bad.json"),
    );
    let run = mini.check();
    assert_eq!(
        rule4_of(&run, ACCEPTED_FILE),
        [format!(
            "{ACCEPTED_FILE}: lint-4: `payloads/roots/test-root-1-bad.json` /roles/root/signers/0/keys/ML-DSA-87: the `ML-DSA-87` key string is not the raw key of the manifest of `test-root-1-root-1`, the table's own signer (record 0007, section 4, rule 9 (b))"
        )]
    );
}

/// `accepted` assembles `golden/one`, the valid entry; `semantic` assembles
/// `golden/neg`, the same entry under `header` with `expect`, its signature
/// kept; the twin change is `change` and `follows` what occurs.
fn kept_twins(
    name: &str,
    header: &dyn Fn(&str) -> String,
    expect: &str,
    follows: Option<&str>,
) -> Mini {
    let mini = with_recipes(name);
    let valid_header = golden_header(&mini, "equipage-profile-v1+json");
    let valid = one_entry(
        &mini,
        "one",
        &valid_header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    let changed = header(&valid_header);
    let broken = one_entry(&mini, "neg", &changed, &golden_signature(), expect, "");
    let input = |assembled: &str, recipe: &str| {
        format!(
            "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"golden/{recipe}\", \"sha384\": \"{}\", \"len\": {} }} }}",
            sha384_hex(&mini, assembled.as_bytes()),
            assembled.len()
        )
    };
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    mini.edit(SEMANTIC_FILE, old, &input(&broken, "neg"));
    mini.edit(ACCEPTED_FILE, old, &input(&valid, "one"));
    mini.edit(BAD_FILE, old, &input(&valid, "one"));
    let follows = follows.map(str::to_string).unwrap_or_else(|| {
        if broken.len() == valid.len() {
            r#"["digest-recomputed"]"#.to_string()
        } else {
            r#"["digest-recomputed", "length-updated"]"#.to_string()
        }
    });
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(
            r#""change": {{ "op": "segment-replaced", "file": "recipes/golden/neg.json", "at": "/signatures/0/protected" }}, "follows": {follows}"#
        ),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini
}

fn typ_snapshot(header: &str) -> String {
    header.replace("equipage-profile-v1+json", "equipage-snapshot-v1+json")
}

fn kid_of(header: &str) -> String {
    let start = header.find("\"kid\":\"").expect("a kid") + 7;
    header[start..start + header[start..].find('"').expect("an end")].to_string()
}

fn other_kid(header: &str) -> String {
    let kid = kid_of(header);
    header.replace(&kid, &mistyped(&kid))
}

const NEG_FILE: &str = "conformance/recipes/golden/neg.json";

fn rule8_of(run: &Run, file: &str) -> Vec<String> {
    let prefix = format!("{file}: lint-8: ");
    run.stdout
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_string)
        .collect()
}

const TYP_VIOLATION: &str = "conformance/recipes/golden/neg.json: lint-8: /fill/signatures/0/signature: the ML-DSA-87 key of `org-a-signer-1` signs for its one signer and role (record 0007, section 4, rule 9), and its `typ` `equipage-snapshot-v1+json` is no document kind of the signer's role: a key that breaks the rule on purpose is held for its one negative in the manifest";

#[test]
fn a_signature_kept_over_a_header_its_twin_changes_is_exempt_for_that_member_alone() {
    // The typ, the kid and the algorithm in turn: one member differs.
    for (name, header) in [
        (
            "kept-typ",
            Box::new(typ_snapshot) as Box<dyn Fn(&str) -> String>,
        ),
        ("kept-kid", Box::new(other_kid)),
        (
            "kept-alg",
            Box::new(|header: &str| header.replace("\"alg\":\"ML-DSA-87\"", "\"alg\":\"ES384\"")),
        ),
    ] {
        let mini = kept_twins(name, &*header, "\"fails\"", None);
        without_bad_scheme(&mini);
        let run = mini.check();
        assert_eq!(run.code, Some(0), "{name}: {}{}", run.stdout, run.stderr);
    }
}

#[test]
fn a_kept_signature_whose_header_lacks_the_member_its_twin_changes_is_exempt_too() {
    let without_kid =
        |header: &str| header.replace(&format!("\"kid\":\"{}\",", kid_of(header)), "");
    let mini = kept_twins("kept-no-kid", &without_kid, "\"fails\"", None);
    without_bad_scheme(&mini);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_header_that_differs_in_two_members_exempts_neither() {
    let both = |header: &str| typ_snapshot(&other_kid(header));
    let run = kept_twins("kept-two-members", &both, "\"fails\"", None).check();
    let lines = rule8_of(&run, NEG_FILE);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(lines[0].contains("and its `kid` is not the key's, its `typ` `equipage-snapshot-v1+json` is no document kind"), "{lines:#?}");
}

#[test]
fn a_kept_signature_declared_otherwise_than_fails_is_no_dependent_and_no_exemption() {
    let run = kept_twins("kept-verifies", &typ_snapshot, "\"verifies\"", None).check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the signature slot at `/signatures/0/signature` is kept over the changed `/signatures/0/protected` and is no declared dependent of it: it is not declared `fails`"
        )]
    );
    assert_eq!(rule8_of(&run, NEG_FILE), [TYP_VIOLATION]);
}

#[test]
fn an_unclean_twin_pair_exempts_nothing() {
    let run = kept_twins("kept-unclean", &typ_snapshot, "\"fails\"", Some("[]")).check();
    assert!(!rule4_of(&run, SEMANTIC_FILE).is_empty(), "{}", run.stdout);
    assert_eq!(rule8_of(&run, NEG_FILE), [TYP_VIOLATION]);
}

#[test]
fn another_vector_that_assembles_the_recipe_of_a_kept_signature_is_red() {
    let mini = kept_twins("kept-foreign", &typ_snapshot, "\"fails\"", None);
    // `bad-scheme`, another negative, assembles the negative's recipe too.
    let assembled = mini.read(BAD_FILE);
    let start = assembled
        .find("\"assemble\": \"golden/one\"")
        .expect("an input");
    mini.edit(
        BAD_FILE,
        &assembled[start..start + 24],
        "\"assemble\": \"golden/neg\"",
    );
    let run = mini.check();
    let lines = rule8_of(&run, NEG_FILE);
    assert!(
        lines.contains(&"conformance/recipes/golden/neg.json: lint-8: /fill/signatures/0/signature: a signature of `org-a-signer-1` is kept over an input its negative's twin changes, and `endpoint/basic/bad-scheme` assembles `golden/neg` too: the exemption of section 4, rule 9 (a) serves that negative and its sibling alone".to_string()),
        "{lines:#?}"
    );
    assert!(lines.contains(&TYP_VIOLATION.to_string()), "{lines:#?}");
}

#[test]
fn a_signature_replaced_by_one_of_its_length_goes_from_verifies_to_fails_and_nothing_else() {
    let replaced = |edit: &dyn Fn(&Mini)| {
        let mini = segment_twins("replaced-signature", false);
        edit(&mini);
        rule4_of(&mini.check(), SEMANTIC_FILE)
    };
    let slot = "conformance/recipes/golden/one-negative.json";
    // Declared as the twin is: no dependent of anything, and no `fails`.
    let lines =
        replaced(&|mini| mini.edit(slot, "\"expect\": \"fails\"", "\"expect\": \"verifies\""));
    assert_eq!(
        lines,
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: the signature slot `/signatures/0/signature` replaced goes from `verifies` in the twin to `fails`, or to `not-judged`, in the negative"
        )]
    );
    // Another declaration beyond `expect`.
    let lines = replaced(&|mini| {
        mini.edit(
            slot,
            "\"signer\": \"org-a-signer-1\"",
            "\"signer\": \"org-a-signer-2\"",
        )
    });
    assert_eq!(
        lines,
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: the declaration of the signature slot `/signatures/0/signature` differs from the twin's beyond `expect`"
        )]
    );
    // A signature of another length declared `fails`.
    let lines = replaced(&|mini| {
        mini.edit(
            slot,
            "segments/golden/flipped.b64u",
            &segments::golden("es384", "signature"),
        )
    });
    assert!(
        lines.contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: /change/at: the signature at `/signatures/0/signature` is declared `fails` and is of another length than the twin's: a signature of another length is a case of `not-judged`, never of this change")),
        "{lines:#?}"
    );
    // The same signature, declared a `not-judged` case, is not that error.
    let lines = replaced(&|mini| {
        mini.edit(
            slot,
            "segments/golden/flipped.b64u",
            &segments::golden("es384", "signature"),
        );
        mini.edit(
            slot,
            "\"expect\": \"fails\"",
            "\"expect\": { \"not-judged\": \"length\" }",
        );
    });
    assert!(
        !lines.iter().any(|line| line.contains("/change/at:")),
        "{lines:#?}"
    );
}

#[test]
fn a_signature_remade_is_a_dependent_only_when_the_twin_declares_it() {
    // The header changes, the signature is another one of its length, declared as
    // the twin's: made again, which `follows` says or the slot is a second difference.
    let remade = |follows: &str| {
        let mini = kept_twins("remade", &typ_snapshot, "\"verifies\"", Some(follows));
        let mut flipped = mini
            .read(&format!("conformance/{}", golden_signature()))
            .into_bytes();
        flipped[100] = if flipped[100] == b'A' { b'B' } else { b'A' };
        mini.write(
            "conformance/segments/golden/flipped.b64u",
            &String::from_utf8(flipped).expect("ASCII"),
        );
        mini.edit(
            NEG_FILE,
            &golden_signature(),
            "segments/golden/flipped.b64u",
        );
        rule4_of(&mini.check(), SEMANTIC_FILE)
    };
    let declared = r#"["digest-recomputed", "length-updated", "signatures-remade"]"#;
    let lines = remade(declared);
    assert!(
        !lines.iter().any(|line| line.contains("second difference")),
        "{lines:#?}"
    );
    let lines = remade(r#"["digest-recomputed", "length-updated"]"#);
    assert!(
        lines.contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: the signature slot at `/signatures/0/signature` differs from the twin's recipe `golden/one`: a second difference, outside the declared change and the signatures it makes again")),
        "{lines:#?}"
    );
}

#[test]
fn a_kept_signature_is_no_remade_one() {
    let run = kept_twins(
        "kept-and-remade",
        &typ_snapshot,
        "\"fails\"",
        Some(r#"["digest-recomputed", "length-updated", "signatures-remade"]"#),
    )
    .check();
    assert!(
        rule4_of(&run, SEMANTIC_FILE).iter().any(
            |line| line.contains("`signatures-remade` is declared, and this signature is kept")
        ),
        "{}",
        run.stdout
    );
}

#[test]
fn a_slot_that_no_change_touches_keeps_its_declaration() {
    // The replaced signature is the first entry's; the second entry's, whose
    // bytes are the twin's, is declared for another signer: a second difference.
    let twin = ["ml-dsa-87:verifies", "es384:verifies"];
    let negative = ["ml-dsa-87:fails+sig-es384", "es384:verifies@org-a-signer-2"];
    let change = r#"{ "op": "segment-replaced", "file": "recipes/golden/neg.json", "at": "/signatures/0/signature" }"#;
    let run = entry_twins("declaration-kept", &twin, &negative, change, BOTH_FOLLOWS).check();
    assert!(
        rule4_of(&run, SEMANTIC_FILE).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: the signature slot at `/signatures/1/signature` differs from the twin's recipe `golden/twin`: a second difference, outside the declared change and the signatures it makes again")),
        "{}",
        run.stdout
    );
}

#[test]
fn a_kept_signature_whose_twin_declares_neither_verifies_nor_fails_is_no_dependent() {
    let mini = kept_twins("kept-twin-not-judged", &typ_snapshot, "\"fails\"", None);
    mini.edit(
        "conformance/recipes/golden/one.json",
        "\"expect\": \"verifies\"",
        "\"expect\": { \"not-judged\": \"length\" }",
    );
    let run = mini.check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the signature slot at `/signatures/0/signature` is kept over the changed `/signatures/0/protected` and is no declared dependent of it: the twin is valid and does not declare `verifies`"
        )]
    );
}

#[test]
fn the_sibling_of_the_negative_may_assemble_the_recipe_of_a_kept_signature() {
    let mini = kept_twins("kept-sibling", &typ_snapshot, "\"fails\"", None);
    let bad = mini.read(BAD_FILE);
    let start = bad.find("\"assemble\": \"golden/one\"").expect("an input");
    mini.edit(
        BAD_FILE,
        &bad[start..start + 24],
        "\"assemble\": \"golden/neg\"",
    );
    mini.edit(
        BAD_FILE,
        "\"mutations\": [\"M-mini-dash-accepted\"],",
        "\"mutations\": [\"M-mini-dash-accepted\"], \"permutation_of\": \"endpoint/basic/semantic\",",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"mutations\": [\"M-mini-environment-ignored\"],",
        "\"mutations\": [\"M-mini-environment-ignored\"], \"permutation_of\": \"endpoint/basic/bad-scheme\",",
    );
    let run = mini.check();
    assert_eq!(
        rule8_of(&run, NEG_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn a_kept_signature_recipe_in_the_expected_tree_of_another_vector_is_red() {
    // The exemption of section 4, rule 9 (a) serves the negative and its
    // sibling: another vector that holds the recipe, an expected tree too,
    // voids it.
    let mini = kept_twins("kept-foreign-tree", &typ_snapshot, "\"fails\"", None);
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let semantic = mini.read(SEMANTIC_FILE);
    let start = semantic
        .find("{ \"assemble\": \"golden/neg\"")
        .expect("the negative's input");
    let end = start + semantic[start..].find('}').expect("its end") + 1;
    let content = semantic[start..end].to_string();
    mini.edit(
        BAD_FILE,
        "\"expect\": { \"outcome\": \"refused\" }",
        &format!("\"expect\": {{ \"outcome\": \"refused\", \"held\": {content} }}"),
    );
    let run = mini.check();
    assert_eq!(
        rule8_of(&run, NEG_FILE),
        [
            "conformance/recipes/golden/neg.json: lint-8: /fill/signatures/0/signature: a signature of `org-a-signer-1` is kept over an input its negative's twin changes, and `endpoint/basic/bad-scheme` assembles `golden/neg` too: the exemption of section 4, rule 9 (a) serves that negative and its sibling alone",
            TYP_VIOLATION,
        ],
        "{}",
        run.stdout
    );
}

#[test]
fn the_keys_of_a_clear_delegation_payload_are_those_of_its_organisation() {
    let mini = with_recipes("clear-delegation-keys");
    let clear =
        r#"{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }"#;
    mini.write(
        "crates/equipage-contract/schemas/any.schema.json",
        "{ \"$id\": \"urn:mini:contract:any\", \"$comment\": \"0002#3.2 Any object.\", \"type\": \"object\" }\n",
    );
    let delegation = |file: &str| {
        format!(r#"{{ "file": "payloads/{file}", "schema": "urn:mini:contract:any" }}"#)
    };
    mini.edit(ACCEPTED_FILE, clear, &delegation("org-a/delegation.json"));
    let run = mini.check();
    assert_eq!(
        rule4_of(&run, ACCEPTED_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    let text = mini.read("conformance/payloads/org-a/delegation.json");
    mini.write(
        "conformance/payloads/org-a/of-b.json",
        &text.replacen("\"org\": \"org-a\"", "\"org\": \"org-b\"", 1),
    );
    mini.edit(
        ACCEPTED_FILE,
        &delegation("org-a/delegation.json"),
        &delegation("org-a/of-b.json"),
    );
    let run = mini.check();
    let lines = rule4_of(&run, ACCEPTED_FILE);
    assert_eq!(lines.len(), 3, "{lines:#?}");
    assert_eq!(
        lines[0],
        format!(
            "{ACCEPTED_FILE}: lint-4: `payloads/org-a/of-b.json` /signers/0: `org-a-signer-1` is no signer of the manifest of the table's role or organisation: a key of a table is the raw key of its own signer (record 0007, section 4, rule 9 (b))"
        )
    );
}

#[test]
fn a_kept_signature_declared_for_another_signer_than_its_twins_is_no_dependent() {
    let mini = kept_twins("kept-other-signer", &typ_snapshot, "\"fails\"", None);
    mini.edit(
        NEG_FILE,
        "\"signer\": \"org-a-signer-1\"",
        "\"signer\": \"org-a-signer-2\"",
    );
    let run = mini.check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the signature slot at `/signatures/0/signature` is kept over the changed `/signatures/0/protected` and is no declared dependent of it: its declaration differs from the twin's beyond `expect`"
        )]
    );
}

#[test]
fn a_replaced_signature_is_a_not_judged_case_only_of_a_twin_that_verifies() {
    let mini = segment_twins("replaced-not-judged", false);
    let slot = "conformance/recipes/golden/one-negative.json";
    mini.edit(
        "conformance/recipes/golden/one.json",
        "\"expect\": \"verifies\"",
        "\"expect\": \"fails\"",
    );
    mini.edit(
        slot,
        "\"expect\": \"fails\"",
        "\"expect\": { \"not-judged\": \"length\" }",
    );
    let lines = rule4_of(&mini.check(), SEMANTIC_FILE);
    assert!(
        lines.contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: /change/at: the signature slot `/signatures/0/signature` replaced goes from `verifies` in the twin to `fails`, or to `not-judged`, in the negative")),
        "{lines:#?}"
    );
}

#[test]
fn a_header_of_another_algorithm_than_its_key_is_red() {
    let mini = with_recipes("header-alg");
    let header = golden_header(&mini, "equipage-profile-v1+json")
        .replace("\"alg\":\"ML-DSA-87\"", "\"alg\":\"ES384\"");
    one_entry(
        &mini,
        "other",
        &header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    let lines = rule8_of(&mini.check(), "conformance/recipes/golden/other.json");
    assert_eq!(
        lines,
        [
            "conformance/recipes/golden/other.json: lint-8: /fill/signatures/0/signature: the ML-DSA-87 key of `org-a-signer-1` signs for its one signer and role (record 0007, section 4, rule 9), and its `alg` is `ES384`: a key that breaks the rule on purpose is held for its one negative in the manifest"
        ]
    );
}

#[test]
fn a_table_whose_keys_cannot_be_judged_for_want_of_the_manifest_is_red() {
    let one = [table_signer("org-a-signer-1")];
    let mini = table_vectors(
        "table-no-manifest",
        DELEGATION_HEAD,
        &table_of(&one, 1),
        &table_of(&one, 0),
        THRESHOLD,
    );
    fs::remove_file(mini.root.join("conformance/keys/test/manifest.json"))
        .expect("the copy of the manifest");
    let run = mini.check();
    let expected = |file: &str| {
        format!(
            "{file}: lint-4: the table keys are not judged: the manifest `keys/test/manifest.json` cannot be read, and a key of a table is the raw key of its own signer (record 0007, section 4, rule 9 (b))"
        )
    };
    assert!(
        run.stdout
            .lines()
            .any(|line| line == expected(ACCEPTED_FILE)),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout
            .lines()
            .any(|line| line == expected(SEMANTIC_FILE)),
        "{}",
        run.stdout
    );
}

#[test]
fn the_signers_of_one_delegation_table_belong_to_one_organisation() {
    let a = [
        table_signer("org-a-signer-1"),
        table_signer("org-a-signer-2"),
    ];
    let run = table_vectors(
        "table-one-org",
        DELEGATION_HEAD,
        &table_of(&a, 1),
        &table_of(&a, 0),
        THRESHOLD,
    )
    .check();
    assert_eq!(
        rule4_of(&run, ACCEPTED_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    let mixed = [
        table_signer("org-a-signer-1"),
        table_signer("org-b-signer-1"),
    ];
    let run = table_vectors(
        "table-two-orgs",
        DELEGATION_HEAD,
        &table_of(&mixed, 1),
        &table_of(&mixed, 0),
        THRESHOLD,
    )
    .check();
    assert_eq!(
        rule4_of(&run, ACCEPTED_FILE),
        [format!(
            "{ACCEPTED_FILE}: lint-4: /input/table/signers/1: `org-b-signer-1` belongs to the organisation `org-b` and another signer of the table to `org-a`: the signers of one delegation table belong to one organisation (record 0007, section 4, rule 9 (b))"
        )]
    );
    // A signer added from another organisation is the twin's change: its place is exempt.
    let change = r#"{ "op": "item-added", "at": "/input/table/signers/1" }"#;
    let run = table_vectors(
        "table-added-org",
        DELEGATION_HEAD,
        &table_of(&a[..1], 1),
        &table_of(&mixed, 1),
        change,
    )
    .check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

// #126: the twin and the sibling of a free-shape recipe.

fn rule7_of(run: &Run, file: &str) -> Vec<String> {
    let prefix = format!("{file}: lint-7: ");
    run.stdout
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_string)
        .collect()
}

/// The `operation` and `fixture` members of a free-shape recipe.
fn free(operation: &str, fixture: &str) -> String {
    format!(r#""operation": {operation}, "fixture": "format/fixtures/{fixture}", "#)
}

const ADD_EXTRA: &str = r#"{ "op": "member-added", "at": "", "name": "header", "value": "null" }"#;
const REMOVE_SIGNATURE: &str = r#"{ "op": "member-removed", "at": "/signatures/0/signature" }"#;

/// `accepted` assembles `golden/one`, `semantic` assembles `golden/neg`,
/// the same recipe with the structural operation `operation` and its
/// reject fixture; `edit` makes the assembled bytes of `neg` from those of
/// `one`; `change` is `semantic`'s twin change.
fn operation_twins(
    name: &str,
    operation: &str,
    fixture: &str,
    edit: &dyn Fn(&Mini, &str) -> String,
    change: &str,
    follows: &str,
) -> Mini {
    let mini = with_recipes(name);
    let header = golden_header(&mini, "equipage-profile-v1+json");
    let valid = one_entry(
        &mini,
        "one",
        &header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    one_entry(
        &mini,
        "neg",
        &header,
        &golden_signature(),
        "\"verifies\"",
        &free(operation, fixture),
    );
    let broken = edit(&mini, &valid);
    let input = |assembled: &str, recipe: &str| {
        format!(
            "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"golden/{recipe}\", \"sha384\": \"{}\", \"len\": {} }} }}",
            sha384_hex(&mini, assembled.as_bytes()),
            assembled.len()
        )
    };
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    mini.edit(SEMANTIC_FILE, old, &input(&broken, "neg"));
    mini.edit(ACCEPTED_FILE, old, &input(&valid, "one"));
    mini.edit(BAD_FILE, old, &input(&valid, "one"));
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(r#""change": {change}, "follows": {follows}"#),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini
}

fn with_extra(_: &Mini, valid: &str) -> String {
    format!("{},\"extra\":null}}", valid.trim_end_matches('}'))
}

fn without_signature(mini: &Mini, valid: &str) -> String {
    valid.replacen(
        &format!(
            ",\"signature\":\"{}\"",
            mini.read(&format!("conformance/{}", golden_signature()))
        ),
        "",
        1,
    )
}

const ADDED: &str = r#"{ "op": "member-added", "file": "recipes/golden/neg.json", "at": "/header", "value": null }"#;
const REMOVED: &str = r#"{ "op": "member-removed", "file": "recipes/golden/neg.json", "at": "/signatures/0/signature" }"#;

#[test]
fn the_twin_of_a_free_shape_recipe_is_its_operation() {
    let run = operation_twins(
        "op-added",
        ADD_EXTRA,
        "envelope/reject-member-added.json",
        &with_extra,
        ADDED,
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    assert_eq!(
        rule8_of(&run, NEG_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    let run = operation_twins(
        "op-removed",
        REMOVE_SIGNATURE,
        "envelope/reject-entry-member-removed.json",
        &without_signature,
        REMOVED,
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn a_change_that_is_not_the_operation_of_a_free_shape_twin_is_red() {
    let at = |change: &str| {
        operation_twins(
            "op-wrong",
            ADD_EXTRA,
            "envelope/reject-member-added.json",
            &with_extra,
            change,
            BOTH_FOLLOWS,
        )
        .check()
    };
    let red = |detail: &str| format!("{SEMANTIC_FILE}: lint-4: /twin: {detail}");
    let run =
        at(r#"{ "op": "member-removed", "file": "recipes/golden/neg.json", "at": "/header" }"#);
    assert!(twin_findings(&run).contains(&red("/change/op: the negative's recipes hold one more operation than the twin's, `member-added` in `golden/neg`, and it is the change: `member-removed` is another word")), "{}", run.stdout);
    let run = at(
        r#"{ "op": "member-added", "file": "recipes/golden/neg.json", "at": "/other", "value": null }"#,
    );
    assert!(twin_findings(&run).contains(&red("/change/at: the operation names `/header` from the top recipe, and the change names `/other`")), "{}", run.stdout);
    let run = at(
        r#"{ "op": "member-added", "file": "recipes/golden/one.json", "at": "/header", "value": null }"#,
    );
    assert!(twin_findings(&run).contains(&red("/change/file: an operation is a change of the recipe that holds it, `recipes/golden/neg.json`")), "{}", run.stdout);
    let run = at(
        r#"{ "op": "member-added", "file": "recipes/golden/neg.json", "at": "/header", "value": "other" }"#,
    );
    assert!(
        twin_findings(&run).contains(&red(
            "/change/value: the value the change gives is not the operation's"
        )),
        "{}",
        run.stdout
    );
}

#[test]
fn an_operation_makes_no_signature_again() {
    let follows = r#"["digest-recomputed", "length-updated", "signatures-remade"]"#;
    let run = operation_twins(
        "op-remade",
        ADD_EXTRA,
        "envelope/reject-member-added.json",
        &with_extra,
        ADDED,
        follows,
    )
    .check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: /follows: an operation re-encodes no payload and makes no signature again")),
        "{}",
        run.stdout
    );
}

#[test]
fn a_second_slot_that_differs_under_an_operation_is_red() {
    // The operation is the whole change: the entry's declaration stays.
    let run = operation_twins(
        "op-slot",
        ADD_EXTRA,
        "envelope/reject-member-added.json",
        &with_extra,
        ADDED,
        BOTH_FOLLOWS,
    );
    run.edit(
        NEG_FILE,
        "\"signer\": \"org-a-signer-1\"",
        "\"signer\": \"org-a-signer-2\"",
    );
    let lines = twin_findings(&run.check());
    assert!(
        lines.contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: the signature slot at `/signatures/0/signature` differs from the twin's recipe `golden/one`: a second difference, outside the declared change and the signatures it makes again")),
        "{lines:#?}"
    );
}

#[test]
fn a_slot_form_is_the_change_of_the_slot_it_names_and_its_dependents_are_kept_signatures() {
    let padded = |mini: &Mini, valid: &str| {
        let payload = golden_payload(mini);
        mini.write(
            "conformance/segments/golden/neg.payload.b64u",
            &format!("{payload}="),
        );
        valid.replacen(
            &format!("\"payload\":\"{payload}\""),
            &format!("\"payload\":\"{payload}=\""),
            1,
        )
    };
    let operation = r#"{ "op": "slot-form", "at": "/payload" }"#;
    let change = r#"{ "op": "slot-form", "file": "recipes/golden/neg.json", "at": "/payload" }"#;
    let build = |name: &str, expect: &str| {
        let mini = operation_twins(
            name,
            operation,
            "envelope/reject-unused-bits.json",
            &padded,
            change,
            BOTH_FOLLOWS,
        );
        mini.edit(
            NEG_FILE,
            r#""clear": "payloads/golden/envelope.json""#,
            r#""segment": "segments/golden/neg.payload.b64u", "clear": "payloads/golden/envelope.json""#,
        );
        mini.edit(
            NEG_FILE,
            "\"expect\": \"verifies\"",
            &format!("\"expect\": {expect}"),
        );
        mini
    };
    let run = build("slot-form", "\"fails\"").check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    // The kept signature declared as the twin's is no declared dependent.
    let run = build("slot-form-verifies", "\"verifies\"").check();
    assert!(
        twin_findings(&run).iter().any(|line| line.contains("is no declared dependent of it: it is not declared `fails`")),
        "{}",
        run.stdout
    );
    // A slot-form that names a slot holding the twin's segment.
    let mini = build("slot-form-same", "\"fails\"");
    mini.write(
        "conformance/segments/golden/neg.payload.b64u",
        &golden_payload(&mini),
    );
    let run = mini.check();
    assert!(rule8_of(&run, NEG_FILE).contains(&format!("{NEG_FILE}: lint-8: /fill/payload: a `slot-form` operation names a segment of the slot's own form")), "{}", run.stdout);
    assert!(
        twin_findings(&run).iter().any(|line| line.contains(
            "/change/at: `/payload` is no slot whose segment tells `golden/neg` from `golden/one`"
        )),
        "{}",
        run.stdout
    );
}

/// The bundle recipe `name` of `org-a`'s, its `profile` the recipe `profile`,
/// and `operation` when given.
fn bundle_over(mini: &Mini, name: &str, profile: &str, operation: Option<(&str, &str)>) {
    let text = mini
        .read("conformance/recipes/org-a/bundle.json")
        .replace("  \"permutation_of\": \"org-a/bundle-reversed\",\n", "")
        .replace(
            "\"recipe\": \"org-a/profile\"",
            &format!("\"recipe\": \"{profile}\""),
        );
    let text = match operation {
        Some((operation, fixture)) => text.replacen(
            "\"template\": \"bundle/1\",",
            &format!("\"template\": \"bundle/1\", {}", free(operation, fixture)),
            1,
        ),
        None => text,
    };
    mini.write(&format!("conformance/recipes/golden/{name}.json"), &text);
}

/// Two bundles assembled by `semantic` (`golden/bneg`) and `accepted` and
/// `bad-scheme` (`golden/btwin`): the profile of `bneg` is `golden/neg`.
fn bundle_twins(name: &str, bundle_operation: Option<(&str, &str)>, change: &str) -> Mini {
    let mini = operation_twins(
        name,
        ADD_EXTRA,
        "envelope/reject-member-added.json",
        &with_extra,
        ADDED,
        BOTH_FOLLOWS,
    );
    bundle_over(&mini, "btwin", "golden/one", None);
    bundle_over(&mini, "bneg", "golden/neg", bundle_operation);
    for (file, recipe, tail) in [
        (SEMANTIC_FILE, "bneg", "x"),
        (ACCEPTED_FILE, "btwin", ""),
        (BAD_FILE, "btwin", ""),
    ] {
        let current = mini.read(file);
        let start = current
            .find("\"assemble\": \"golden/")
            .expect("an assemble");
        let end = current[start..].find("\"sha384\"").expect("a digest") + start;
        let digest = sha384_hex(&mini, format!("{recipe}{tail}").as_bytes());
        let length = 40 + tail.len() + recipe.len();
        let rest = &current[end..];
        let stop = rest.find('}').expect("an end") + end;
        mini.edit(
            file,
            &current[start..stop],
            &format!(
                "\"assemble\": \"golden/{recipe}\", \"sha384\": \"{digest}\", \"len\": {length}"
            ),
        );
    }
    let old = mini.read(SEMANTIC_FILE);
    let start = old.find("\"change\": ").expect("a change");
    let end = old[start..].find(", \"follows\"").expect("follows") + start;
    mini.edit(
        SEMANTIC_FILE,
        &old[start..end],
        &format!("\"change\": {change}"),
    );
    mini.edit(SEMANTIC_FILE, BOTH_FOLLOWS, r#"["digest-recomputed"]"#);
    mini
}

#[test]
fn an_operation_of_a_nested_recipe_is_the_change_at_its_place_from_the_top() {
    let change = r#"{ "op": "member-added", "file": "recipes/golden/neg.json", "at": "/profile/header", "value": null }"#;
    let run = bundle_twins("nested-op", None, change).check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn a_second_operation_hidden_in_a_nested_recipe_is_red() {
    // The bundle holds an operation too, while the change names the nested one.
    let top = (
        r#"{ "op": "member-removed", "at": "/snapshot" }"#,
        "bundle/reject-member-removed.json",
    );
    let change = r#"{ "op": "member-added", "file": "recipes/golden/neg.json", "at": "/profile/header", "value": null }"#;
    let run = bundle_twins("nested-two", Some(top), change).check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the structural operations of `golden/bneg` and of `golden/btwin`, those of the recipes they reach, differ by more than one operation of the negative's (2 it holds that the twin's do not, 0 of the twin's it lacks): a second difference"
        )]
    );
}

#[test]
fn the_two_twins_of_an_order_vector_are_each_judged_against_it() {
    let build = |name: &str, order_op: &str| {
        let mini = operation_twins(
            name,
            ADD_EXTRA,
            "envelope/reject-member-added.json",
            &with_extra,
            ADDED,
            BOTH_FOLLOWS,
        );
        // `bad-scheme` is the fault of the environment, `semantic` the
        // operation: the order vector holds both.
        mini.edit(
            SEMANTIC_FILE,
            "\"change\": { \"op\": \"member-added\"",
            "\"change\": { \"op\": \"member-added\"",
        );
        with_order(&mini);
        let neg = mini.read(SEMANTIC_FILE);
        let start = neg.find("\"input\": ").expect("an input");
        let end = neg[start..].find("\n").expect("a line") + start;
        mini.edit(
            ORDER_FILE,
            "\"input\": { \"endpoint\": \"https://a.example/v1\" },",
            &neg[start..end],
        );
        mini.edit(
            ORDER_FILE,
            "{ \"of\": \"endpoint/basic/bad-scheme\", \"change\": { \"op\": \"member-added\", \"at\": \"/environment\" }, \"follows\": [] }",
            &format!("{{ \"of\": \"endpoint/basic/bad-scheme\", \"change\": {order_op}, \"follows\": {BOTH_FOLLOWS} }}"),
        );
        with_order_of_environment(&mini);
        mini
    };
    let run = build("order-free", ADDED).check();
    assert_eq!(
        rule4_of(&run, ORDER_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    let run = build("order-free-wrong", r#"{ "op": "member-added", "file": "recipes/golden/neg.json", "at": "/other", "value": null }"#).check();
    assert_eq!(
        rule4_of(&run, ORDER_FILE),
        [format!(
            "{ORDER_FILE}: lint-4: /twin/0: /change/at: the operation names `/header` from the top recipe, and the change names `/other`"
        )]
    );
}

const PROFILE: &str = "conformance/recipes/org-a/profile.json";
const PROFILE_REVERSED: &str = "conformance/recipes/org-a/profile-reversed.json";
const ORG_A_BUNDLE: &str = "conformance/recipes/org-a/bundle.json";

/// The profile envelope of `org-a` and its sibling, each holding the
/// removal of the signature member of the entry `at` and `at_reversed`.
fn profile_siblings(name: &str, at: &str, at_reversed: &str) -> Mini {
    let mini = with_recipes(name);
    for (file, at) in [(PROFILE, at), (PROFILE_REVERSED, at_reversed)] {
        mini.edit(
            file,
            "  \"template\": \"envelope/1\",\n",
            &format!(
                "  \"template\": \"envelope/1\",\n  \"operation\": {{ \"op\": \"member-removed\", \"at\": \"{at}\" }},\n  \"fixture\": \"format/fixtures/envelope/reject-entry-member-removed.json\",\n"
            ),
        );
    }
    mini
}

#[test]
fn the_sibling_of_a_free_shape_recipe_names_the_same_entry_in_its_new_place() {
    // Four entries: the entry 0 is the entry 3 of the other order.
    let run = profile_siblings(
        "sibling-op",
        "/signatures/0/signature",
        "/signatures/3/signature",
    )
    .check();
    assert_eq!(
        rule7_of(&run, PROFILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    assert_eq!(
        rule7_of(&run, PROFILE_REVERSED),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    assert_eq!(
        rule7_of(&run, ORG_A_BUNDLE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn an_operation_at_the_same_position_in_the_other_order_is_red_in_the_recipe_and_in_the_bundle_over_it()
 {
    let run = profile_siblings(
        "sibling-same-place",
        "/signatures/0/signature",
        "/signatures/0/signature",
    )
    .check();
    let detail = |of: &str, other: &str| {
        format!(
            "/permutation_of: the operations of `{of}`, with those of the recipes it reaches, are not those of `{other}` with each entry they name in its new place, and the same fixtures"
        )
    };
    assert!(
        rule7_of(&run, PROFILE).contains(&format!(
            "{PROFILE}: lint-7: {}",
            detail("org-a/profile-reversed", "org-a/profile")
        )),
        "{}",
        run.stdout
    );
    // The bundle over the profile reaches the operation through its nested recipe.
    assert!(
        rule7_of(&run, ORG_A_BUNDLE).iter().any(|line| line.contains("/permutation_of: the operations of `org-a/bundle-reversed`")),
        "{}",
        run.stdout
    );
}

#[test]
fn another_fixture_than_the_siblings_is_red() {
    let mini = profile_siblings(
        "sibling-fixture",
        "/signatures/0/signature",
        "/signatures/3/signature",
    );
    mini.edit(
        PROFILE_REVERSED,
        "reject-entry-member-removed.json",
        "reject-signatures-empty.json",
    );
    let run = mini.check();
    assert!(
        rule7_of(&run, PROFILE).iter().any(
            |line| line.contains("/permutation_of: the operations of `org-a/profile-reversed`")
        ),
        "{}",
        run.stdout
    );
}

#[test]
fn another_operation_than_the_siblings_is_red() {
    let mini = profile_siblings(
        "sibling-operation",
        "/signatures/0/signature",
        "/signatures/3/signature",
    );
    mini.edit(
        PROFILE_REVERSED,
        "\"member-removed\"",
        "\"member-repeated\"",
    );
    let run = mini.check();
    assert!(
        rule7_of(&run, PROFILE).iter().any(
            |line| line.contains("/permutation_of: the operations of `org-a/profile-reversed`")
        ),
        "{}",
        run.stdout
    );
}

#[test]
fn a_recipe_whose_entries_are_the_same_in_every_order_has_no_sibling() {
    let mini = with_recipes("alike");
    halves(
        &mini,
        "alike",
        &["ml-dsa-87:verifies", "ml-dsa-87:verifies"],
        "",
    );
    let file = "conformance/recipes/golden/alike.json";
    let run = mini.check();
    assert_eq!(rule7_of(&run, file), Vec::<String>::new(), "{}", run.stdout);
    // One that names a sibling anyway is red.
    mini.edit(
        file,
        "\"template\": \"envelope/1\",",
        "\"template\": \"envelope/1\", \"permutation_of\": \"golden/alike-reversed\",",
    );
    let run = mini.check();
    assert!(
        rule7_of(&run, file).contains(&format!("{file}: lint-7: /permutation_of: the signature entries of every envelope are byte-equal in their segments and declarations: the recipe has the same bytes in every order, and no sibling")),
        "{}",
        run.stdout
    );
    // Two entries that differ in anything have one.
    halves(
        &mini,
        "unlike",
        &["ml-dsa-87:verifies", "ml-dsa-87:fails"],
        "",
    );
    let run = mini.check();
    assert!(
        rule7_of(&run, "conformance/recipes/golden/unlike.json").contains(&"conformance/recipes/golden/unlike.json: lint-7: 2 signature entries and no `permutation_of`: a recipe with two entries or more has its sibling in the other order".to_string()),
        "{}",
        run.stdout
    );
}

#[test]
fn a_vector_that_assembles_entries_the_same_in_every_order_names_no_sibling() {
    let mini = with_recipes("alike-vector");
    let assembled = halves(
        &mini,
        "alike",
        &["ml-dsa-87:verifies", "ml-dsa-87:verifies"],
        "",
    );
    mini.edit(
        ACCEPTED_FILE,
        "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
        &format!(
            "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"golden/alike\", \"sha384\": \"{}\", \"len\": {} }} }}",
            sha384_hex(&mini, assembled.as_bytes()),
            assembled.len()
        ),
    );
    let run = mini.check();
    assert_eq!(
        rule7_of(&run, ACCEPTED_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

/// A neg recipe `golden/bound` holding `operation` and `fixture`; the
/// findings of lint rule 8 about its fixture.
fn bound(name: &str, operation: &str, fixture: &str) -> Vec<String> {
    let mini = with_recipes(name);
    let header = golden_header(&mini, "equipage-profile-v1+json");
    one_entry(
        &mini,
        "bound",
        &header,
        &golden_signature(),
        "\"verifies\"",
        &free(operation, fixture),
    );
    let file = "conformance/recipes/golden/bound.json";
    let prefix = format!("{file}: lint-8: /fixture: ");
    mini.check()
        .stdout
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_string)
        .collect()
}

#[test]
fn a_free_shape_recipe_names_the_reject_fixture_of_its_operation() {
    let ok = [
        (ADD_EXTRA, "envelope/reject-member-added.json"),
        (
            r#"{ "op": "member-added", "at": "/signatures/0", "name": "header", "value": "1" }"#,
            "envelope/reject-entry-member-added.json",
        ),
        (
            REMOVE_SIGNATURE,
            "envelope/reject-entry-member-removed.json",
        ),
        (
            r#"{ "op": "member-removed", "at": "/signatures" }"#,
            "envelope/reject-member-removed.json",
        ),
        (
            r#"{ "op": "member-removed", "at": "/signatures/0" }"#,
            "envelope/reject-signatures-empty.json",
        ),
        (
            r#"{ "op": "slot-form", "at": "/signatures/0/signature" }"#,
            "envelope/reject-padding.json",
        ),
        (
            r#"{ "op": "slot-form", "at": "/payload" }"#,
            "envelope/reject-unused-bits.json",
        ),
    ];
    for (position, (operation, fixture)) in ok.iter().enumerate() {
        assert_eq!(
            bound(&format!("bound-{position}"), operation, fixture),
            Vec::<String>::new(),
            "{operation} {fixture}"
        );
    }
    let wrong = [
        // A member added, a fixture that lacks a member.
        (ADD_EXTRA, "envelope/reject-member-removed.json"),
        // A member added to the container, a fixture that adds one to an entry.
        (ADD_EXTRA, "envelope/reject-entry-member-added.json"),
        // One member of an entry removed, a fixture that empties the entries.
        (REMOVE_SIGNATURE, "envelope/reject-signatures-empty.json"),
        // A member removed, a fixture that adds one.
        (REMOVE_SIGNATURE, "envelope/reject-entry-member-added.json"),
        // A member added, another name than the fixture's.
        (
            r#"{ "op": "member-added", "at": "", "name": "extra", "value": "null" }"#,
            "envelope/reject-member-added.json",
        ),
        // A member of an entry added, the name an entry's fixture does not add.
        (
            r#"{ "op": "member-added", "at": "/signatures/0", "name": "extra", "value": "1" }"#,
            "envelope/reject-entry-member-added.json",
        ),
        // A member removed, another than the one the fixture lacks.
        (
            r#"{ "op": "member-removed", "at": "/payload" }"#,
            "envelope/reject-member-removed.json",
        ),
        (
            r#"{ "op": "member-removed", "at": "/signatures/0/protected" }"#,
            "envelope/reject-entry-member-removed.json",
        ),
        // A slot of another form, another slot.
        (
            r#"{ "op": "slot-form", "at": "/payload" }"#,
            "envelope/reject-padding.json",
        ),
        // A slot of another form, a fixture that adds a member.
        (
            r#"{ "op": "slot-form", "at": "/payload" }"#,
            "envelope/reject-member-added.json",
        ),
    ];
    for (position, (operation, fixture)) in wrong.iter().enumerate() {
        let lines = bound(&format!("unbound-{position}"), operation, fixture);
        assert_eq!(lines.len(), 1, "{operation} {fixture}: {lines:#?}");
        assert!(
            lines[0].contains(&format!(
                "`format/fixtures/{fixture}` is no reject fixture of the operation: "
            )),
            "{lines:#?}"
        );
    }
}

#[test]
fn the_operation_of_a_bundle_names_a_bundle_fixture_of_its_kind() {
    let bundle = |name: &str, fixture: &str| {
        let mini = with_recipes(name);
        bundle_over(
            &mini,
            "bounded",
            "org-a/profile",
            Some((r#"{ "op": "member-removed", "at": "/snapshot" }"#, fixture)),
        );
        let prefix = "conformance/recipes/golden/bounded.json: lint-8: /fixture: ";
        mini.check()
            .stdout
            .lines()
            .filter(|line| line.starts_with(prefix))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        bundle("bundle-bound", "bundle/reject-member-removed.json"),
        Vec::<String>::new()
    );
    let lines = bundle("bundle-unbound", "bundle/reject-root.json");
    assert_eq!(lines.len(), 1, "{lines:#?}");
}

#[test]
fn a_change_of_the_entries_beside_an_operation_that_names_one_is_refused() {
    let mini = entry_twins(
        "entry-and-operation",
        &TWO,
        &["ml-dsa-87:verifies"],
        &removed("/signatures/1"),
        BOTH_FOLLOWS,
    );
    halves(
        &mini,
        "twin",
        &TWO,
        &free(
            REMOVE_SIGNATURE,
            "envelope/reject-entry-member-removed.json",
        ),
    );
    halves(
        &mini,
        "neg",
        &["ml-dsa-87:verifies"],
        &free(
            REMOVE_SIGNATURE,
            "envelope/reject-entry-member-removed.json",
        ),
    );
    let run = mini.check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: the operation at `/signatures/0/signature` names an entry of an array this change moves: a change of the entries of a pair that holds such an operation is not defined")),
        "{}",
        run.stdout
    );
}

#[test]
fn operations_that_differ_in_their_members_or_their_fixture_are_not_the_same_operation() {
    let second = |extra: &str| {
        let mini = operation_twins(
            "op-differ",
            ADD_EXTRA,
            "envelope/reject-member-added.json",
            &with_extra,
            ADDED,
            BOTH_FOLLOWS,
        );
        mini.edit(
            "conformance/recipes/golden/one.json",
            "\"template\": \"envelope/1\",",
            &format!("\"template\": \"envelope/1\", {extra}"),
        );
        twin_findings(&mini.check())
    };
    let red = format!(
        "{SEMANTIC_FILE}: lint-4: /twin: the structural operations of `golden/neg` and of `golden/one`, those of the recipes they reach, differ by more than one operation of the negative's (1 it holds that the twin's do not, 1 of the twin's it lacks): a second difference"
    );
    // The twin holds the operation of the negative with another value.
    let other_value = free(
        r#"{ "op": "member-added", "at": "", "name": "header", "value": "1" }"#,
        "envelope/reject-member-added.json",
    );
    assert_eq!(second(&other_value), std::slice::from_ref(&red));
    // The twin holds it with another fixture.
    let other_fixture = free(ADD_EXTRA, "envelope/reject-entry-member-added.json");
    assert_eq!(second(&other_fixture), std::slice::from_ref(&red));
    // The twin holds exactly the operation of the negative: the change is another.
    let same = free(ADD_EXTRA, "envelope/reject-member-added.json");
    let lines = second(&same);
    assert!(!lines.contains(&red), "{lines:#?}");
}

#[test]
fn the_same_operation_at_another_place_from_the_top_is_not_the_same_operation() {
    let mini = bundle_twins("op-place", None, ADDED);
    let header = golden_header(&mini, "equipage-profile-v1+json");
    one_entry(
        &mini,
        "opone",
        &header,
        &golden_signature(),
        "\"verifies\"",
        &free(ADD_EXTRA, "envelope/reject-member-added.json"),
    );
    // The twin holds the operation in its profile, the negative in its snapshot.
    bundle_over(&mini, "btwin", "golden/opone", None);
    bundle_over(&mini, "bneg", "golden/one", None);
    mini.edit(
        "conformance/recipes/golden/bneg.json",
        "\"recipe\": \"org-a/snapshot\"",
        "\"recipe\": \"golden/opone\"",
    );
    let run = mini.check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: the structural operations of `golden/bneg` and of `golden/btwin`, those of the recipes they reach, differ by more than one operation of the negative's (1 it holds that the twin's do not, 1 of the twin's it lacks): a second difference")),
        "{}",
        run.stdout
    );
}

#[test]
fn a_reject_fixture_that_the_schema_accepts_is_no_reject_fixture() {
    let mini = with_recipes("bound-accepted");
    let accept = mini.read("conformance/format/fixtures/envelope/accept.json");
    mini.write(
        "conformance/format/fixtures/envelope/reject-fake.json",
        &accept,
    );
    let header = golden_header(&mini, "equipage-profile-v1+json");
    one_entry(
        &mini,
        "bound",
        &header,
        &golden_signature(),
        "\"verifies\"",
        &free(ADD_EXTRA, "envelope/reject-fake.json"),
    );
    let run = mini.check();
    assert!(
        run.stdout.lines().any(|line| line == "conformance/recipes/golden/bound.json: lint-8: /fixture: `format/fixtures/envelope/reject-fake.json` is no reject fixture of the operation: `urn:equipage:contract:envelope:1` accepts it"),
        "{}",
        run.stdout
    );
}

const REPEAT_ENTRY: &str = r#"{ "op": "member-repeated", "at": "/signatures/0" }"#;

fn with_entry_repeated(_: &Mini, valid: &str) -> String {
    let start = valid.find("\"signatures\":[").expect("entries") + 14;
    let entry = &valid[start..valid.len() - 2];
    format!("{}{entry},{entry}]}}", &valid[..start])
}

#[test]
fn the_twin_of_a_member_repeated_is_the_operation_at_its_place() {
    let change = |at: &str| {
        format!(r#"{{ "op": "member-repeated", "file": "recipes/golden/neg.json", "at": "{at}" }}"#)
    };
    let build = |name: &str, at: &str| {
        operation_twins(
            name,
            REPEAT_ENTRY,
            "envelope/reject-member-added.json",
            &with_entry_repeated,
            &change(at),
            BOTH_FOLLOWS,
        )
        .check()
    };
    let run = build("op-repeated", "/signatures/0");
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let run = build("op-repeated-elsewhere", "/signatures/1");
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: the operation names `/signatures/0` from the top recipe, and the change names `/signatures/1`"
        )]
    );
}

#[test]
fn the_change_of_an_operation_holds_a_value_if_and_only_if_the_operation_does() {
    let red = |detail: &str| format!("{SEMANTIC_FILE}: lint-4: /twin: /change/value: {detail}");
    // A member added: the value is the change's.
    let missing = r#"{ "op": "member-added", "file": "recipes/golden/neg.json", "at": "/header" }"#;
    let run = operation_twins(
        "value-missing",
        ADD_EXTRA,
        "envelope/reject-member-added.json",
        &with_extra,
        missing,
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [red(
            "the operation `member-added` holds a value, and the change names none"
        )]
    );
    // The operations that hold none.
    let removed = r#"{ "op": "member-removed", "file": "recipes/golden/neg.json", "at": "/signatures/0/signature", "value": 1 }"#;
    let run = operation_twins(
        "value-extra-removed",
        REMOVE_SIGNATURE,
        "envelope/reject-entry-member-removed.json",
        &without_signature,
        removed,
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [red(
            "the operation `member-removed` holds no value, and the change names one"
        )]
    );
    let repeated = r#"{ "op": "member-repeated", "file": "recipes/golden/neg.json", "at": "/signatures/0", "value": 1 }"#;
    let run = operation_twins(
        "value-extra-repeated",
        REPEAT_ENTRY,
        "envelope/reject-member-added.json",
        &with_entry_repeated,
        repeated,
        BOTH_FOLLOWS,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [red(
            "the operation `member-repeated` holds no value, and the change names one"
        )]
    );
}

#[test]
fn a_member_added_to_a_nested_container_is_bound_to_a_refusal_at_that_container() {
    let bundle = |name: &str, at: &str, member: &str, fixture: &str| {
        let mini = with_recipes(name);
        let operation = format!(
            r#"{{ "op": "member-added", "at": "{at}", "name": "{member}", "value": "1" }}"#
        );
        bundle_over(
            &mini,
            "bounded",
            "org-a/profile",
            Some((&operation, fixture)),
        );
        let prefix = "conformance/recipes/golden/bounded.json: lint-8: /fixture: ";
        mini.check()
            .stdout
            .lines()
            .filter(|line| line.starts_with(prefix))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let nested = "bundle/reject-envelope-member-added.json";
    let root = "bundle/reject-member-added.json";
    // The profile of the bundle, the fixture that adds `protected` to it.
    assert_eq!(
        bundle("nested-bound", "/profile", "protected", nested),
        Vec::<String>::new()
    );
    assert_eq!(
        bundle("root-bound", "", "root_document", root),
        Vec::<String>::new()
    );
    // The kind of object: the bundle itself against a fixture of a nested envelope, and the converse.
    assert_eq!(bundle("nested-unbound", "", "protected", nested).len(), 1);
    assert_eq!(
        bundle("nested-unbound-converse", "/profile", "root_document", root).len(),
        1
    );
    // The member: a name the fixture does not add, at the right kind of object.
    let lines = bundle("nested-other-name", "/profile", "header", nested);
    assert_eq!(lines.len(), 1, "{lines:#?}");
}

// #126: the malformed root of a bundle.

const SLOT_FORM_ROOT: &str = r#"{ "op": "slot-form", "at": "/root" }"#;

/// The fingerprint of the root of `org-a`'s bundle.
fn root_fingerprint(mini: &Mini) -> String {
    let text = mini.read("conformance/recipes/org-a/bundle.json");
    let start = text.find("\"literal\": \"").expect("a root literal") + 12;
    text[start..start + 96].to_string()
}

/// The recipe `golden/<name>` over the bundle of `org-a`, its root slot
/// holding `literal` and, when given, `form`; the `slot-form` operation
/// of the root when `operation`.
fn root_bundle(mini: &Mini, name: &str, literal: &str, form: Option<&str>, operation: bool) {
    let fingerprint = root_fingerprint(mini);
    let text = mini
        .read("conformance/recipes/org-a/bundle.json")
        .replace("  \"permutation_of\": \"org-a/bundle-reversed\",\n", "")
        .replace(
            &format!("\"literal\": \"{fingerprint}\","),
            &match form {
                Some(form) => format!("\"literal\": \"{literal}\", \"form\": \"{form}\","),
                None => format!("\"literal\": \"{literal}\","),
            },
        );
    let text = if operation {
        text.replacen(
            "\"template\": \"bundle/1\",",
            &format!(
                "\"template\": \"bundle/1\", {}",
                free(SLOT_FORM_ROOT, "bundle/reject-root.json")
            ),
            1,
        )
    } else {
        text
    };
    mini.write(&format!("conformance/recipes/golden/{name}.json"), &text);
}

fn root_findings(mini: &Mini, name: &str, rule: &str) -> Vec<String> {
    let prefix = format!("conformance/recipes/golden/{name}.json: {rule}: ");
    mini.check()
        .stdout
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_string)
        .collect()
}

fn form_of(form: &str, fingerprint: &str) -> String {
    match form {
        "uppercase" => fingerprint.to_ascii_uppercase(),
        "one-short" => fingerprint[..95].to_string(),
        _ => format!("{}g", &fingerprint[..95]),
    }
}

#[test]
fn the_three_forms_of_a_malformed_root_are_computed_from_the_fingerprint() {
    for form in ["uppercase", "one-short", "non-hex"] {
        let mini = with_recipes(&format!("root-{form}"));
        let literal = form_of(form, &root_fingerprint(&mini));
        root_bundle(&mini, "malformed", &literal, Some(form), true);
        assert_eq!(
            root_findings(&mini, "malformed", "lint-8"),
            Vec::<String>::new(),
            "{form}"
        );
    }
}

#[test]
fn a_malformed_root_is_red_when_the_form_the_operation_and_the_literal_do_not_agree() {
    let file = "conformance/recipes/golden/malformed.json";
    let red = |detail: String| format!("{file}: lint-8: /fill/root: {detail}");
    let mini = with_recipes("root-red");
    let fingerprint = root_fingerprint(&mini);
    let upper = form_of("uppercase", &fingerprint);
    // A form no `slot-form` operation names.
    root_bundle(&mini, "malformed", &upper, Some("uppercase"), false);
    assert!(
        root_findings(&mini, "malformed", "lint-8").contains(&red(
            "the root slot holds the form `uppercase`, and no `slot-form` operation names it"
                .to_string()
        ))
    );
    // A `slot-form` at the root without a form.
    root_bundle(&mini, "malformed", &upper, None, true);
    assert!(root_findings(&mini, "malformed", "lint-8").contains(&red("a `slot-form` operation names the root slot, and the slot holds no `form`: a malformed root is a form of the fingerprint, computed, never a literal written".to_string())));
    // The form over the fingerprint as it is.
    root_bundle(&mini, "malformed", &fingerprint, Some("uppercase"), true);
    let lines = root_findings(&mini, "malformed", "lint-8");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("is not the `uppercase` form of the fingerprint"))
    );
    assert!(
        lines.contains(&red(
            "a `slot-form` operation names a segment of the slot's own form".to_string()
        )),
        "{lines:#?}"
    );
    // The fingerprint of another root, in capitals.
    let other = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../conformance/payloads/roots/test-root-2.json"),
    )
    .expect("the second test root");
    let other = sha384_hex(&mini, &other).to_ascii_uppercase();
    root_bundle(&mini, "malformed", &other, Some("uppercase"), true);
    assert!(
        root_findings(&mini, "malformed", "lint-8")
            .iter()
            .any(|line| line.contains("is not the `uppercase` form of the fingerprint"))
    );
    // Another form than the literal shows.
    root_bundle(&mini, "malformed", &upper, Some("one-short"), true);
    assert!(
        root_findings(&mini, "malformed", "lint-8")
            .iter()
            .any(|line| line.contains("is not the `one-short` form of the fingerprint"))
    );
    // A word that is no form: the schema of the recipe refuses it.
    root_bundle(&mini, "malformed", &upper, Some("lowercase"), true);
    assert!(
        root_findings(&mini, "malformed", "lint-8")
            .iter()
            .any(|line| line.contains("/fill/root: `oneOf`")),
        "{:#?}",
        root_findings(&mini, "malformed", "lint-8")
    );
}

#[test]
fn a_form_on_a_slot_that_is_no_root_is_red() {
    let mini = with_recipes("form-elsewhere");
    mini.edit(
        "conformance/recipes/golden/envelope.json",
        "\"clear\": \"payloads/golden/envelope.json\"",
        "\"clear\": \"payloads/golden/envelope.json\", \"form\": \"uppercase\"",
    );
    let lines = mini.check().stdout;
    assert!(
        lines.lines().any(|line| line
            .starts_with("conformance/recipes/golden/envelope.json: lint-8: /fill/payload")),
        "{lines}"
    );
}

/// The vectors `accepted` and `bad-scheme` assemble `golden/btwin`, the
/// valid bundle; `semantic` assembles `golden/bneg`, the bundle whose root is
/// `literal` under `form`, its root slot named by `slot-form`.
fn root_twins(name: &str, literal: &dyn Fn(&str) -> String, form: Option<&str>) -> Mini {
    let mini = bundle_twins(
        name,
        None,
        r#"{ "op": "slot-form", "file": "recipes/golden/bneg.json", "at": "/root" }"#,
    );
    root_bundle(
        &mini,
        "bneg",
        &literal(&root_fingerprint(&mini)),
        form,
        true,
    );
    mini.edit(
        "conformance/recipes/golden/btwin.json",
        "\"recipe\": \"golden/one\"",
        "\"recipe\": \"org-a/profile\"",
    );
    mini
}

#[test]
fn the_twin_of_a_malformed_root_differs_by_its_form_and_the_literal_it_computes() {
    let mini = root_twins(
        "root-twin",
        &|fingerprint| form_of("uppercase", fingerprint),
        Some("uppercase"),
    );
    let run = mini.check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn a_malformed_root_whose_parts_are_not_the_twins_is_red() {
    let mini = root_twins(
        "root-twin-parts",
        &|fingerprint| form_of("uppercase", fingerprint),
        Some("uppercase"),
    );
    let root = mini.read("conformance/payloads/roots/test-root-1.json");
    mini.write("conformance/payloads/roots/test-root-1-copy.json", &root);
    mini.edit(
        "conformance/recipes/golden/bneg.json",
        "\"file\": \"payloads/roots/test-root-1.json\"",
        "\"file\": \"payloads/roots/test-root-1-copy.json\"",
    );
    let run = mini.check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: /change/at: the root slot `/root` differs from the twin's beyond its `form` and the literal it computes: `parts` and `derivation` are the twin's")),
        "{}",
        run.stdout
    );
}

#[test]
fn a_malformed_root_without_its_form_has_no_twin_that_differs_by_it() {
    let mini = root_twins(
        "root-twin-no-form",
        &|fingerprint| form_of("uppercase", fingerprint),
        None,
    );
    let run = mini.check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: /change/at: the root slot `/root` holds the form in the negative, and the twin's holds none")),
        "{}",
        run.stdout
    );
}

#[test]
fn an_invalid_half_is_the_signature_replaced_by_another_of_its_length_and_nothing_else() {
    let replaced = |edit: &dyn Fn(&Mini)| {
        let mini = segment_twins("invalid-half", false);
        edit(&mini);
        rule4_of(&mini.check(), SEMANTIC_FILE)
    };
    let slot = "conformance/recipes/golden/one-negative.json";
    // As the generator makes it: the same declaration, `fails`, a signature of the same length.
    assert_eq!(replaced(&|_| {}), Vec::<String>::new());
    // Another algorithm declared for the replaced slot.
    let lines = replaced(&|mini| mini.edit(slot, "\"alg\": \"ML-DSA-87\"", "\"alg\": \"ES384\""));
    assert_eq!(
        lines,
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: the declaration of the signature slot `/signatures/0/signature` differs from the twin's beyond `expect`"
        )]
    );
    // `fails` over the bytes of the twin's signature: nothing is replaced.
    let lines = replaced(&|mini| {
        mini.edit(slot, "segments/golden/flipped.b64u", &golden_signature());
    });
    assert!(
        lines.contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: /change/at: `/signatures/0/signature` is no slot whose segment tells `golden/one-negative` from `golden/one`")),
        "{lines:#?}"
    );
}

// #126: a literal replaced.

const KIND_OTHER: &str =
    r#"{ "op": "literal-replaced", "at": "/bundle", "value": "\"equipage.bundle/2\"" }"#;
const REJECT_KIND: &str = "bundle/reject-kind.json";

/// The findings of lint rules 8 about the operation or the fixture of
/// `golden/<name>`, a bundle over `org-a`'s holding `operation`.
fn literal_findings(name: &str, operation: &str, fixture: &str) -> Vec<String> {
    let mini = with_recipes(name);
    bundle_over(
        &mini,
        "literal",
        "org-a/profile",
        Some((operation, fixture)),
    );
    root_findings(&mini, "literal", "lint-8")
}

#[test]
fn a_literal_replaced_names_the_literal_of_a_template_and_its_reject_fixture() {
    assert_eq!(
        literal_findings("literal-ok", KIND_OTHER, REJECT_KIND),
        Vec::<String>::new()
    );
}

#[test]
fn a_literal_replaced_names_nothing_but_a_member_the_template_fixes_as_a_literal() {
    let at =
        |at: &str| format!(r#"{{ "op": "literal-replaced", "at": "{at}", "value": "\"x\"" }}"#);
    let red = |detail: &str| {
        format!("conformance/recipes/golden/literal.json: lint-8: /operation/at: {detail}")
    };
    // A slot, a nested container, an absent member, and a place of no member.
    let lines = literal_findings("literal-slot", &at("/root"), REJECT_KIND);
    assert!(lines.contains(&red("`/root` names a slot: a literal replaced names a member the template fixes as a literal")), "{lines:#?}");
    let lines = literal_findings("literal-nested", &at("/profile"), REJECT_KIND);
    assert!(lines.contains(&red("`/profile` names a nested container or entries: a literal replaced names a member the template fixes as a literal")), "{lines:#?}");
    let lines = literal_findings("literal-absent", &at("/nothing"), REJECT_KIND);
    assert!(lines.contains(&red("`/nothing` names no member of the template: a literal replaced names a member the template fixes as a literal")), "{lines:#?}");
    let lines = literal_findings("literal-deep", &at("/profile/payload"), REJECT_KIND);
    assert!(lines.contains(&red("`/profile/payload` names no member of the template: a literal replaced names a member the template fixes as a literal")), "{lines:#?}");
}

#[test]
fn a_template_without_such_a_literal_has_no_literal_replaced() {
    let mini = with_recipes("literal-envelope");
    let header = golden_header(&mini, "equipage-profile-v1+json");
    one_entry(
        &mini,
        "bound",
        &header,
        &golden_signature(),
        "\"verifies\"",
        &free(
            r#"{ "op": "literal-replaced", "at": "/bundle", "value": "\"x\"" }"#,
            "envelope/reject-member-added.json",
        ),
    );
    let lines = root_findings(&mini, "bound", "lint-8");
    assert!(
        lines.contains(&"conformance/recipes/golden/bound.json: lint-8: /operation/at: `/bundle` names no member of the template: a literal replaced names a member the template fixes as a literal".to_string()),
        "{lines:#?}"
    );
}

#[test]
fn the_reject_fixture_of_a_literal_replaced_is_refused_by_a_constant_at_that_literal() {
    let bound = |name: &str, fixture: &str| {
        literal_findings(name, KIND_OTHER, fixture)
            .into_iter()
            .filter(|line| line.contains("/fixture: "))
            .count()
    };
    // Another keyword, another place.
    assert_eq!(
        bound("literal-fixture-keyword", "bundle/reject-member-added.json"),
        1
    );
    assert_eq!(bound("literal-fixture-place", "bundle/reject-root.json"), 1);
    assert_eq!(
        bound("literal-fixture-accept", "bundle/reject-kind.json"),
        0
    );
}

/// The vectors `accepted` and `bad-scheme` assemble `golden/btwin`, the
/// bundle; `semantic` assembles `golden/bneg`, the same bundle whose literal
/// `bundle` is replaced.
fn literal_twins(name: &str, change: &str, operation: &str) -> Mini {
    let mini = bundle_twins(name, None, change);
    bundle_over(&mini, "btwin", "golden/one", None);
    bundle_over(&mini, "bneg", "golden/one", Some((operation, REJECT_KIND)));
    mini
}

#[test]
fn the_twin_of_a_literal_replaced_is_the_operation_with_the_value_it_gives() {
    let change = |value: &str| {
        format!(
            r#"{{ "op": "literal-replaced", "file": "recipes/golden/bneg.json", "at": "/bundle"{value} }}"#
        )
    };
    let run = literal_twins(
        "literal-twin",
        &change(r#", "value": "equipage.bundle/2""#),
        KIND_OTHER,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let red = |detail: &str| format!("{SEMANTIC_FILE}: lint-4: /twin: /change/value: {detail}");
    // Another value, none.
    let run = literal_twins(
        "literal-twin-other",
        &change(r#", "value": "equipage.bundle/3""#),
        KIND_OTHER,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [red("the value the change gives is not the operation's")]
    );
    let run = literal_twins("literal-twin-none", &change(""), KIND_OTHER).check();
    assert_eq!(
        twin_findings(&run),
        [red(
            "the operation `literal-replaced` holds a value, and the change names none"
        )]
    );
    // Another place.
    let run = literal_twins(
        "literal-twin-place",
        r#"{ "op": "literal-replaced", "file": "recipes/golden/bneg.json", "at": "/root", "value": "equipage.bundle/2" }"#,
        KIND_OTHER,
    )
    .check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: /change/at: the operation names `/bundle` from the top recipe, and the change names `/root`")),
        "{}",
        run.stdout
    );
}

#[test]
fn the_sibling_of_a_literal_replaced_holds_the_same_operation() {
    let mini = with_recipes("literal-sibling");
    for file in [
        ORG_A_BUNDLE,
        "conformance/recipes/org-a/bundle-reversed.json",
    ] {
        mini.edit(
            file,
            "\"template\": \"bundle/1\",",
            &format!(
                "\"template\": \"bundle/1\", {}",
                free(KIND_OTHER, REJECT_KIND)
            ),
        );
    }
    let run = mini.check();
    assert_eq!(
        rule7_of(&run, ORG_A_BUNDLE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    mini.edit(
        "conformance/recipes/org-a/bundle-reversed.json",
        "equipage.bundle/2",
        "equipage.bundle/3",
    );
    let run = mini.check();
    assert!(
        rule7_of(&run, ORG_A_BUNDLE).iter().any(|line| line.contains("/permutation_of: the operations of `org-a/bundle-reversed`")),
        "{}",
        run.stdout
    );
}

#[test]
fn the_literal_replaced_is_what_the_recipe_assembles() {
    let mini = with_recipes("literal-assembled");
    let operation =
        r#"{ "op": "literal-replaced", "at": "/bundle", "value": "\"equipage.bundle/22\"" }"#;
    bundle_over(
        &mini,
        "literal",
        "org-a/profile",
        Some((operation, REJECT_KIND)),
    );
    // The bundle of `org-a` is 51 886 bytes; the literal is one byte longer.
    mini.edit(
        ACCEPTED_FILE,
        "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
        &format!(
            "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"golden/literal\", \"sha384\": \"{}\", \"len\": 51887 }} }}",
            "0".repeat(96)
        ),
    );
    let lines: Vec<String> = mini
        .check()
        .stdout
        .lines()
        .filter(|line| line.starts_with(&format!("{ACCEPTED_FILE}: lint-8: ")))
        .map(str::to_string)
        .collect();
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].contains("/input/key/sha384: `golden/literal` assembles bytes of SHA-384"),
        "{lines:#?}"
    );
}

#[test]
fn a_fixture_refused_by_another_keyword_at_the_literal_is_no_reject_fixture_of_it() {
    let mini = with_recipes("literal-keyword");
    mini.edit(
        "crates/equipage-contract/schemas/bundle.schema.json",
        "\"const\": \"equipage.bundle/1\"",
        "\"type\": \"string\", \"pattern\": \"^equipage[.]bundle/1$\"",
    );
    bundle_over(
        &mini,
        "literal",
        "org-a/profile",
        Some((KIND_OTHER, REJECT_KIND)),
    );
    let lines = root_findings(&mini, "literal", "lint-8");
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(lines[0].contains("is bound to a refusal by `const` or `enum` at the slot the operation names, and the schema refuses it by `pattern` at `/bundle`"), "{lines:#?}");
}

// #126, the first review round: the value of a segment of another form, the
// twin side of a kept signature, a literal replaced by itself.

/// How a segment of another form is made from the strict one.
type SegmentMaker = Box<dyn Fn(&str) -> String>;

/// A payload whose segment holds a `_` or a `-` and has unused bits
/// (`len % 3 == 1`).
fn form_payload() -> Vec<u8> {
    let mut bytes = br#"{"schema":"equipage.profile/1","note":"???????"}"#.to_vec();
    while bytes.len() % 3 != 1 {
        bytes.push(b' ');
    }
    bytes
}

/// `golden/one` and `golden/neg` hold the payload `form_payload`; `neg`'s
/// payload segment is `make` of the strict one; `slot-form` names `/payload`.
fn payload_form(name: &str, make: &dyn Fn(&str) -> String) -> Mini {
    let operation = r#"{ "op": "slot-form", "at": "/payload" }"#;
    let change = r#"{ "op": "slot-form", "file": "recipes/golden/neg.json", "at": "/payload" }"#;
    let mini = operation_twins(
        name,
        operation,
        "envelope/reject-unused-bits.json",
        &|_, valid| valid.to_string(),
        change,
        BOTH_FOLLOWS,
    );
    let bytes = form_payload();
    let strict = b64u(&bytes);
    mini.write(
        "conformance/payloads/golden/forms.json",
        std::str::from_utf8(&bytes).expect("ASCII"),
    );
    mini.write("conformance/segments/golden/forms-neg.b64u", &make(&strict));
    mini.edit(
        "conformance/recipes/golden/one.json",
        "payloads/golden/envelope.json",
        "payloads/golden/forms.json",
    );
    mini.edit(
        NEG_FILE,
        r#""clear": "payloads/golden/envelope.json""#,
        r#""segment": "segments/golden/forms-neg.b64u", "clear": "payloads/golden/forms.json""#,
    );
    mini
}

fn value_findings(mini: &Mini) -> (Vec<String>, Vec<String>) {
    let run = mini.check();
    let twin = twin_findings(&run)
        .into_iter()
        .filter(|line| {
            line.contains("another value") || line.contains("no value the lint can read")
        })
        .collect();
    (twin, rule8_of(&run, NEG_FILE))
}

#[test]
fn each_form_of_a_segment_holds_the_value_of_the_twins_with_the_same_clear_file() {
    let strict = b64u(&form_payload());
    assert!(strict.contains('_') || strict.contains('-'), "{strict}");
    assert_eq!(strict.len() % 4, 2, "{strict}");
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let forms: [(&str, SegmentMaker); 5] = [
        ("padding", Box::new(|segment| format!("{segment}=="))),
        (
            "white space",
            Box::new(|segment| format!("{} {}", &segment[..10], &segment[10..])),
        ),
        (
            "line break",
            Box::new(|segment| format!("{}\\n{}", &segment[..10], &segment[10..])),
        ),
        (
            "alphabet",
            Box::new(|segment| segment.replace('_', "/").replace('-', "+")),
        ),
        (
            "unused bits",
            Box::new(move |segment| {
                let last = segment.chars().last().expect("a segment");
                let value = alphabet.find(last).expect("a base64url character");
                let flipped = alphabet.chars().nth(value ^ 1).expect("a character");
                format!("{}{flipped}", &segment[..segment.len() - 1])
            }),
        ),
    ];
    for (name, make) in forms {
        let mini = payload_form(&format!("form-{}", name.replace(' ', "-")), &*make);
        let (twin, rule8) = value_findings(&mini);
        assert_eq!(twin, Vec::<String>::new(), "{name}");
        assert_eq!(rule8, Vec::<String>::new(), "{name}");
    }
}

#[test]
fn a_slot_form_hides_no_change_of_value() {
    // The segment is padded and its clear file is another file: each side holds
    // its own value, and the twin's is not the negative's.
    let mini = payload_form("form-hole", &|segment| format!("{segment}=="));
    let other = b"{\"schema\":\"equipage.profile/1\",\"other\":1}  ";
    let other_text = String::from_utf8(other.to_vec()).expect("ASCII");
    mini.write("conformance/payloads/golden/other-forms.json", &other_text);
    mini.write(
        "conformance/segments/golden/forms-neg.b64u",
        &format!("{}==", b64u(other_text.as_bytes())),
    );
    mini.edit(
        NEG_FILE,
        "\"clear\": \"payloads/golden/forms.json\"",
        "\"clear\": \"payloads/golden/other-forms.json\"",
    );
    let (twin, rule8) = value_findings(&mini);
    assert_eq!(rule8, Vec::<String>::new());
    assert_eq!(
        twin,
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: the segment at `/payload` holds another value than the twin's under its form: a `slot-form` changes the form of a slot, never what it holds"
        )]
    );
}

#[test]
fn a_segment_that_holds_no_value_the_lint_can_read_is_red() {
    let mini = payload_form("form-unreadable", &|_| "@@@@".to_string());
    let (twin, rule8) = value_findings(&mini);
    assert_eq!(
        rule8,
        ["conformance/recipes/golden/neg.json: lint-8: /fill/payload: the payload segment of another form holds no value the lint can read: removing white space, the escapes `\\n`, `\\r` and `\\t` and the padding, and reading `+` and `/` as `-` and `_`, what is left is no base64url (a raw control character is no JSON text)".to_string()]
    );
    assert_eq!(
        twin,
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: the segment at `/payload` of `golden/neg` or of `golden/one` holds no value the lint can read: a `slot-form` slot is compared by the value it holds"
        )]
    );
}

#[test]
fn a_signature_slot_of_another_form_holds_the_twins_signature() {
    let operation = r#"{ "op": "slot-form", "at": "/signatures/0/signature" }"#;
    let change = r#"{ "op": "slot-form", "file": "recipes/golden/neg.json", "at": "/signatures/0/signature" }"#;
    let build = |name: &str, segment: String| {
        let mini = operation_twins(
            name,
            operation,
            "envelope/reject-padding.json",
            &|_, valid| valid.to_string(),
            change,
            BOTH_FOLLOWS,
        );
        mini.write("conformance/segments/golden/signature-form.b64u", &segment);
        mini.edit(
            NEG_FILE,
            &golden_signature(),
            "segments/golden/signature-form.b64u",
        );
        mini
    };
    let signature = String::new()
        + &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../conformance")
                .join(golden_signature()),
        )
        .expect("the signature");
    let (twin, _) = value_findings(&build("signature-padded", format!("{signature}=")));
    assert_eq!(twin, Vec::<String>::new());
    // Another signature under that form.
    let mut other = signature.clone().into_bytes();
    other[100] = if other[100] == b'A' { b'B' } else { b'A' };
    let (twin, _) = value_findings(&build(
        "signature-other",
        format!("{}=", String::from_utf8(other).expect("ASCII")),
    ));
    assert_eq!(
        twin,
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: the segment at `/signatures/0/signature` holds another value than the twin's under its form: a `slot-form` changes the form of a slot, never what it holds"
        )]
    );
}

#[test]
fn a_valid_twin_declares_verifies_where_a_signature_is_kept() {
    let mini = kept_twins("kept-valid-twin-fails", &typ_snapshot, "\"fails\"", None);
    mini.edit(
        "conformance/recipes/golden/one.json",
        "\"expect\": \"verifies\"",
        "\"expect\": \"fails\"",
    );
    let run = mini.check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the signature slot at `/signatures/0/signature` is kept over the changed `/signatures/0/protected` and is no declared dependent of it: the twin is valid and does not declare `verifies`"
        )]
    );
}

/// The input member of a recipe assembled by a vector of the miniature.
fn assembling(mini: &Mini, recipe: &str, assembled: &str) -> String {
    format!(
        "\"input\": {{ \"endpoint\": \"https://a.example/v1\", \"key\": {{ \"assemble\": \"golden/{recipe}\", \"sha384\": \"{}\", \"len\": {} }} }}",
        sha384_hex(mini, assembled.as_bytes()),
        assembled.len()
    )
}

#[test]
fn an_order_vector_and_its_negative_twin_own_one_kept_signature() {
    let mini = with_recipes("order-kept");
    let header = golden_header(&mini, "equipage-profile-v1+json");
    let valid = one_entry(
        &mini,
        "one",
        &header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    let broken = one_entry(
        &mini,
        "neg",
        &typ_snapshot(&header),
        &golden_signature(),
        "\"fails\"",
        "",
    );
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    mini.edit(ACCEPTED_FILE, old, &assembling(&mini, "one", &valid));
    mini.edit(BAD_FILE, old, &assembling(&mini, "one", &valid));
    mini.edit(SEMANTIC_FILE, old, &assembling(&mini, "neg", &broken));
    with_order(&mini);
    // `semantic` is the kept signature, `bad-scheme` the fault of the
    // environment, `both` the two.
    mini.edit(ORDER_FILE, old, &assembling(&mini, "neg", &broken));
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    let protected = r#"{ "op": "segment-replaced", "file": "recipes/golden/neg.json", "at": "/signatures/0/protected" }"#;
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(r#""change": {protected}, "follows": {BOTH_FOLLOWS}"#),
    );
    mini.edit(
        ORDER_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(r#""change": {protected}, "follows": {BOTH_FOLLOWS}"#),
    );
    with_order_of_environment(&mini);
    let run = mini.check();
    assert_eq!(
        rule4_of(&run, ORDER_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    // The recipe both vectors assemble holds a header its key does not sign for:
    // each owns the kept signature, and neither is a foreign vector.
    assert_eq!(
        rule8_of(&run, NEG_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn a_negative_twin_may_hold_the_kept_signature_it_already_fails() {
    let mini = with_recipes("order-twin-fails");
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    let other = b"{\"schema\":\"equipage.profile/1\"}";
    mini.write(
        "conformance/payloads/golden/other.json",
        std::str::from_utf8(other).expect("ASCII"),
    );
    let payload = r#""payload": { "clear": "payloads/golden/envelope.json" }"#;
    let replaced = r#""payload": { "clear": "payloads/golden/other.json" }"#;
    let valid = halves(&mini, "one", &["ml-dsa-87:verifies"], "");
    let swap = |assembled: &str| assembled.replacen(&golden_payload(&mini), &b64u(other), 1);
    let t1 = halves(&mini, "t1", &["ml-dsa-87:fails+typ"], "");
    let t2 = swap(&halves(&mini, "t2", &["ml-dsa-87:fails"], ""));
    let v = swap(&halves(&mini, "v", &["ml-dsa-87:fails+typ"], ""));
    for recipe in ["t2", "v"] {
        mini.edit(
            &format!("conformance/recipes/golden/{recipe}.json"),
            payload,
            replaced,
        );
    }
    mini.edit(ACCEPTED_FILE, old, &assembling(&mini, "one", &valid));
    mini.edit(SEMANTIC_FILE, old, &assembling(&mini, "t1", &t1));
    mini.edit(BAD_FILE, old, &assembling(&mini, "t2", &t2));
    with_order(&mini);
    mini.edit(ORDER_FILE, old, &assembling(&mini, "v", &v));
    for file in [SEMANTIC_FILE, ORDER_FILE] {
        mini.edit(file, "\"environment\": { \"LANG\": \"unset\" },", "");
    }
    // Faults of a signed input: the vectors are semantic, their clear file the good one.
    let bad_clear = r#"{ "file": "payloads/endpoint-bad.json", "schema": "urn:mini:contract:endpoint", "fails_at": "/endpoint" }"#;
    let good_clear =
        r#"{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }"#;
    for file in [BAD_FILE, ORDER_FILE] {
        mini.edit(file, bad_clear, good_clear);
        mini.edit(file, "\"layer\": \"schema\"", "\"layer\": \"semantic\"");
    }
    let change = |recipe: &str, at: &str| {
        format!(
            r#"{{ "op": "segment-replaced", "file": "recipes/golden/{recipe}.json", "at": "{at}" }}"#
        )
    };
    let both = BOTH_FOLLOWS;
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(
            r#""change": {}, "follows": {both}"#,
            change("t1", "/signatures/0/protected")
        ),
    );
    mini.edit(
        BAD_FILE,
        r#""change": { "op": "member-set", "file": "payloads/endpoint-bad.json", "at": "/endpoint", "value": "a-b.example" }, "follows": []"#,
        &format!(r#""change": {}, "follows": {both}"#, change("t2", "/payload")),
    );
    // `both`: the protected header of `bad-scheme`'s recipe, the payload of `semantic`'s.
    mini.edit(
        ORDER_FILE,
        r#"{ "of": "endpoint/basic/bad-scheme", "change": { "op": "member-added", "at": "/environment" }, "follows": [] }"#,
        &format!(r#"{{ "of": "endpoint/basic/bad-scheme", "change": {}, "follows": {both} }}"#, change("v", "/signatures/0/protected")),
    );
    mini.edit(
        ORDER_FILE,
        r#"{ "of": "endpoint/basic/semantic", "change": { "op": "member-set", "file": "payloads/endpoint-bad.json", "at": "/endpoint" }, "follows": [] }"#,
        &format!(r#"{{ "of": "endpoint/basic/semantic", "change": {}, "follows": {both} }}"#, change("v", "/payload")),
    );
    let run = mini.check();
    assert_eq!(
        rule4_of(&run, ORDER_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn a_literal_replaced_by_itself_changes_nothing_and_is_refused() {
    let red = "conformance/recipes/golden/literal.json: lint-8: /operation/value: ";
    for (name, value) in [
        ("literal-same", r#""\"equipage.bundle/1\"""#),
        ("literal-same-escaped", r#""\"equipage.bundle\\u002f1\"""#),
    ] {
        let operation =
            format!(r#"{{ "op": "literal-replaced", "at": "/bundle", "value": {value} }}"#);
        let lines: Vec<String> = literal_findings(name, &operation, REJECT_KIND)
            .into_iter()
            .filter(|line| line.contains("/operation/value: "))
            .collect();
        assert_eq!(lines.len(), 1, "{name}: {lines:#?}");
        assert!(
            lines[0].starts_with(red)
                && lines[0].contains(
                    "is the literal the template fixes at `/bundle`: a literal replaced changes it"
                ),
            "{lines:#?}"
        );
    }
}

#[test]
fn the_value_of_an_operation_is_exactly_one_json_value() {
    let member = |name: &str, value: &str| {
        let mini = with_recipes(name);
        let header = golden_header(&mini, "equipage-profile-v1+json");
        let operation =
            format!(r#"{{ "op": "member-added", "at": "", "name": "header", "value": {value} }}"#);
        one_entry(
            &mini,
            "bound",
            &header,
            &golden_signature(),
            "\"verifies\"",
            &free(&operation, "envelope/reject-member-added.json"),
        );
        root_findings(&mini, "bound", "lint-8")
    };
    let literal = |name: &str, value: &str| {
        let operation =
            format!(r#"{{ "op": "literal-replaced", "at": "/bundle", "value": {value} }}"#);
        literal_findings(name, &operation, REJECT_KIND)
    };
    let is_red = |lines: &[String]| {
        lines.iter().any(|line| {
            line.contains("/operation/value: `") && line.contains("is not one JSON value")
        })
    };
    for (what, value) in [
        ("bare word", r#""x""#),
        ("two values", r#""1 2""#),
        ("no text", r#""\"\" x""#),
    ] {
        let lines = member(&format!("value-member-{}", what.replace(' ', "-")), value);
        assert!(is_red(&lines), "member-added, {what}: {lines:#?}");
        let lines = literal(&format!("value-literal-{}", what.replace(' ', "-")), value);
        assert!(is_red(&lines), "literal-replaced, {what}: {lines:#?}");
    }
    assert!(!is_red(&member("value-member-ok", r#""{\"a\":[1,null]}""#)));
    assert!(!is_red(&literal(
        "value-literal-ok",
        r#""\"equipage.bundle/2\"""#
    )));
}

#[test]
fn the_fixture_of_a_literal_replaced_holds_the_operations_value_at_the_member() {
    let bound = |name: &str, value: &str| {
        let operation =
            format!(r#"{{ "op": "literal-replaced", "at": "/bundle", "value": "{value}" }}"#);
        literal_findings(name, &operation, REJECT_KIND)
            .into_iter()
            .filter(|line| line.contains("/fixture: "))
            .collect::<Vec<_>>()
    };
    // `bundle/reject-kind.json` holds "equipage.bundle/2".
    assert_eq!(
        bound("fixture-value-same", "\\\"equipage.bundle/2\\\""),
        Vec::<String>::new()
    );
    let lines = bound("fixture-value-other", "\\\"equipage.bundle/3\\\"");
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].contains("the fixture holds another value at `/bundle` than the operation's"),
        "{lines:#?}"
    );
}

#[test]
fn the_entry_removed_leaves_as_many_items_as_the_fixture_that_empties_the_array() {
    // The recipe holds two entries: removing one leaves one, the fixture holds none.
    let two = |name: &str| {
        let mini = with_recipes(name);
        halves(
            &mini,
            "bound",
            &["ml-dsa-87:verifies", "es384:verifies"],
            &free(
                r#"{ "op": "member-removed", "at": "/signatures/0" }"#,
                "envelope/reject-signatures-empty.json",
            ),
        );
        root_findings(&mini, "bound", "lint-8")
    };
    let lines = two("removed-of-two");
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(lines[0].contains("/fixture: `format/fixtures/envelope/reject-signatures-empty.json` is no reject fixture of the operation"), "{lines:#?}");
}

#[test]
fn a_member_added_that_the_object_holds_is_a_member_repeated_and_is_refused() {
    let mini = with_recipes("added-twice");
    let header = golden_header(&mini, "equipage-profile-v1+json");
    let operation = r#"{ "op": "member-added", "at": "", "name": "payload", "value": "1" }"#;
    one_entry(
        &mini,
        "bound",
        &header,
        &golden_signature(),
        "\"verifies\"",
        &free(operation, "envelope/reject-member-added.json"),
    );
    let lines = root_findings(&mini, "bound", "lint-8");
    assert!(
        lines.contains(&"conformance/recipes/golden/bound.json: lint-8: /operation: `member-added` at `` adds `payload`, which the object holds already: that is a member repeated".to_string()),
        "{lines:#?}"
    );
}

/// The bundle `golden/removed` of `org-a`'s over single-entry envelopes
/// for its delegation and its profile, its snapshot (two distinct entries)
/// removed when `remove`.
fn snapshot_removed(mini: &Mini, name: &str, remove: bool) {
    let header = golden_header(mini, "equipage-profile-v1+json");
    one_entry(
        mini,
        "single",
        &header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    let operation = (
        r#"{ "op": "member-removed", "at": "/snapshot" }"#,
        "bundle/reject-member-removed.json",
    );
    bundle_over(mini, name, "golden/single", remove.then_some(operation));
    let file = format!("conformance/recipes/golden/{name}.json");
    mini.edit(
        &file,
        "\"recipe\": \"org-a/delegation\"",
        "\"recipe\": \"golden/single\"",
    );
}

#[test]
fn the_entries_of_a_removed_nested_container_ask_no_sibling() {
    let file = "conformance/recipes/golden/removed.json";
    let mini = with_recipes("snapshot-removed");
    snapshot_removed(&mini, "removed", true);
    // A vector that assembles it asks no sibling either.
    mini.edit(
        ACCEPTED_FILE,
        "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
        &assembling(&mini, "removed", "x"),
    );
    let run = mini.check();
    assert_eq!(rule7_of(&run, file), Vec::<String>::new());
    assert_eq!(rule7_of(&run, ACCEPTED_FILE), Vec::<String>::new());
    // The same bundle with its snapshot: two distinct entries ask a sibling.
    let mini = with_recipes("snapshot-kept");
    snapshot_removed(&mini, "removed", false);
    let lines = rule7_of(&mini.check(), file);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].contains("signature entries and no `permutation_of`"),
        "{lines:#?}"
    );
}

// #126, the fourth review round.

#[test]
fn an_array_changes_by_its_items_and_never_by_a_member_set_of_the_whole_array() {
    let red = |at: &str| {
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: `{at}` is an array on both sides: an array changes by its items, `item-added`, `item-removed`, or a `member-set` of one item"
        )
    };
    let set = |at: &str| format!(r#"{{ "op": "member-set", "at": "{at}" }}"#);
    // Two items become three others: no single change.
    let run = item_twins(
        "set-array",
        r#"["a", "b"]"#,
        r#"["x", "y", "z"]"#,
        &set("/input/table/signers"),
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [red("/input/table/signers")],
        "{}",
        run.stdout
    );
    // One item set, an array turned into a string.
    let run = item_twins(
        "set-item",
        r#"["a", "b"]"#,
        r#"["a", "c"]"#,
        &set("/input/table/signers/1"),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let run = item_twins(
        "set-string",
        r#"["a"]"#,
        r#""x""#,
        &set("/input/table/signers"),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn a_signer_added_at_the_start_of_a_delegation_table_establishes_no_organisation() {
    let a = table_signer("org-a-signer-1");
    let b = table_signer("org-b-signer-1");
    let change = r#"{ "op": "item-added", "at": "/input/table/signers/0" }"#;
    let run = table_vectors(
        "table-added-first",
        DELEGATION_HEAD,
        &table_of(std::slice::from_ref(&a), 1),
        &table_of(&[b, a], 1),
        change,
    )
    .check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

/// `accepted` assembles `golden/one` over the payload `twin`, `semantic`
/// `golden/neg` over the payload `negative`, the signature kept and declared
/// `fails`; `change` is `semantic`'s change, in the clear file of `neg`.
fn payload_items(name: &str, twin: &str, negative: &str, change: &str) -> Mini {
    let document =
        |array: &str| format!("{{\"schema\":\"equipage.profile/1\",\"must_understand\":{array}}}");
    payload_documents(name, &document(twin), &document(negative), change)
}

/// As [`payload_items`], the two documents given whole.
fn payload_documents(name: &str, twin: &str, negative: &str, change: &str) -> Mini {
    let mini = with_recipes(name);
    let header = golden_header(&mini, "equipage-profile-v1+json");
    let valid = one_entry(
        &mini,
        "one",
        &header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    let broken = one_entry(&mini, "neg", &header, &golden_signature(), "\"fails\"", "");
    let golden = golden_payload(&mini);
    let mut assembled = Vec::new();
    for (recipe, text, file, whole) in [
        ("one", twin, "twin-items", &valid),
        ("neg", negative, "neg-items", &broken),
    ] {
        let document = text.to_string();
        mini.write(
            &format!("conformance/payloads/golden/{file}.json"),
            &document,
        );
        mini.edit(
            &format!("conformance/recipes/golden/{recipe}.json"),
            r#""payload": { "clear": "payloads/golden/envelope.json" }"#,
            &format!(r#""payload": {{ "clear": "payloads/golden/{file}.json" }}"#),
        );
        assembled.push(whole.replacen(&golden, &b64u(document.as_bytes()), 1));
    }
    let old = "\"input\": { \"endpoint\": \"https://a.example/v1\" }";
    mini.edit(ACCEPTED_FILE, old, &assembling(&mini, "one", &assembled[0]));
    mini.edit(BAD_FILE, old, &assembling(&mini, "one", &assembled[0]));
    mini.edit(SEMANTIC_FILE, old, &assembling(&mini, "neg", &assembled[1]));
    mini.edit(
        SEMANTIC_FILE,
        r#""change": { "op": "member-added", "at": "/environment" }, "follows": []"#,
        &format!(
            r#""change": {change}, "follows": ["payload-reencoded", "digest-recomputed", "length-updated"]"#
        ),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini
}

#[test]
fn an_item_of_a_clear_payload_of_a_recipe_is_added_or_removed_by_the_item_words() {
    let change = |op: &str, at: &str| {
        format!(r#"{{ "op": "{op}", "file": "payloads/golden/neg-items.json", "at": "{at}" }}"#)
    };
    let run = payload_items(
        "payload-item-added",
        "[]",
        r#"["urn:example:feature"]"#,
        &change("item-added", "/must_understand/0"),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let removed = r#"{ "op": "item-removed", "file": "payloads/golden/neg-items.json", "at": "/must_understand/0" }"#;
    let run = payload_items(
        "payload-item-removed",
        r#"["urn:example:feature"]"#,
        "[]",
        removed,
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    // A moved item is no item added.
    let run = payload_items(
        "payload-item-moved",
        r#"["a", "b"]"#,
        r#"["b", "a", "c"]"#,
        &change("item-added", "/must_understand/2"),
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the clear payloads `payloads/golden/neg-items.json` and `payloads/golden/twin-items.json` do not differ by the declared `item-added` at `/must_understand/2` alone"
        )]
    );
    // A member set of the whole array, here too, is refused.
    let set = r#"{ "op": "member-set", "file": "payloads/golden/neg-items.json", "at": "/must_understand" }"#;
    let run = payload_items("payload-array-set", r#"["a"]"#, r#"["b", "c"]"#, set).check();
    assert!(
        twin_findings(&run)
            .iter()
            .any(|line| line.contains("is an array on both sides")),
        "{}",
        run.stdout
    );
}

#[test]
fn the_sibling_count_is_that_of_the_entries_that_remain() {
    let mini = with_recipes("remaining-count");
    let header = golden_header(&mini, "equipage-profile-v1+json");
    one_entry(
        &mini,
        "single",
        &header,
        &golden_signature(),
        "\"verifies\"",
        "",
    );
    // A profile whose only entry is removed, a snapshot removed: one entry remains.
    one_entry(
        &mini,
        "emptied",
        &header,
        &golden_signature(),
        "\"verifies\"",
        &free(
            r#"{ "op": "member-removed", "at": "/signatures/0" }"#,
            "envelope/reject-signatures-empty.json",
        ),
    );
    let operation = (
        r#"{ "op": "member-removed", "at": "/snapshot" }"#,
        "bundle/reject-member-removed.json",
    );
    bundle_over(&mini, "removed", "golden/emptied", Some(operation));
    let file = "conformance/recipes/golden/removed.json";
    mini.edit(
        file,
        "\"recipe\": \"org-a/delegation\"",
        "\"recipe\": \"golden/single\"",
    );
    mini.edit(
        file,
        "\"template\": \"bundle/1\",",
        "\"template\": \"bundle/1\", \"permutation_of\": \"golden/removed-reversed\",",
    );
    let lines = rule7_of(&mini.check(), file);
    assert!(
        lines.contains(&format!(
            "{file}: lint-7: /permutation_of: a recipe of 1 signature entry has no other order"
        )),
        "{lines:#?}"
    );
}

#[test]
fn the_vector_that_assembles_a_recipe_counts_the_entries_that_remain() {
    let mini = with_recipes("remaining-vector");
    bundle_over(
        &mini,
        "removed",
        "org-a/profile",
        Some((
            r#"{ "op": "member-removed", "at": "/snapshot" }"#,
            "bundle/reject-member-removed.json",
        )),
    );
    mini.edit(
        ACCEPTED_FILE,
        "\"input\": { \"endpoint\": \"https://a.example/v1\" }",
        &assembling(&mini, "removed", "x"),
    );
    let lines = rule7_of(&mini.check(), ACCEPTED_FILE);
    // The delegation and the profile of `org-a` hold four entries each; the snapshot's two are gone.
    assert_eq!(
        lines,
        [format!(
            "{ACCEPTED_FILE}: lint-7: an assembled input holds 8 signature entries and it names no `permutation_of`: every fixture of two entries or more has its sibling in the other order"
        )]
    );
}

const PROFILE_DOCUMENT: &str =
    r#"{"schema":"equipage.profile/1","version":1,"must_understand":[]}"#;

#[test]
fn the_clear_payload_of_a_recipe_holds_no_other_difference_than_the_change() {
    let change = |op: &str, at: &str, value: &str| {
        format!(
            r#"{{ "op": "{op}", "file": "payloads/golden/neg-items.json", "at": "{at}"{value} }}"#
        )
    };
    let neg = |version: u32, array: &str| {
        format!(
            r#"{{"schema":"equipage.profile/1","version":{version},"must_understand":{array}}}"#
        )
    };
    // An item added that also changes the version.
    let run = payload_documents(
        "payload-also-version",
        PROFILE_DOCUMENT,
        &neg(2, r#"["urn:example:feature"]"#),
        &change("item-added", "/must_understand/0", ""),
    )
    .check();
    assert!(
        twin_findings(&run).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: the clear payloads `payloads/golden/neg-items.json` and `payloads/golden/twin-items.json` differ at `/version`, outside the declared `item-added` at `/must_understand/0`: a second difference")),
        "{}",
        run.stdout
    );
    // The same item added, nothing else: accepted, with its value.
    let run = payload_documents(
        "payload-only-item",
        PROFILE_DOCUMENT,
        &neg(1, r#"["urn:example:feature"]"#),
        &change(
            "item-added",
            "/must_understand/0",
            r#", "value": "urn:example:feature""#,
        ),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    // The value declared is the value the negative holds.
    let run = payload_documents(
        "payload-item-value",
        PROFILE_DOCUMENT,
        &neg(1, r#"["urn:example:feature"]"#),
        &change(
            "item-added",
            "/must_understand/0",
            r#", "value": "urn:example:other""#,
        ),
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/value: the vector holds another value at `/must_understand/0`"
        )]
    );
    let run = payload_documents(
        "payload-set-value",
        PROFILE_DOCUMENT,
        &neg(2, "[]"),
        &change("member-set", "/version", ", \"value\": 3"),
    )
    .check();
    assert!(
        twin_findings(&run).contains(&format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/value: the vector holds another value at `/version`"
        )),
        "{}",
        run.stdout
    );
    let run = payload_documents(
        "payload-removed-value",
        &neg(1, r#"["urn:example:feature"]"#),
        &neg(1, "[]"),
        &change(
            "item-removed",
            "/must_understand/0",
            ", \"value\": \"urn:example:feature\"",
        ),
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/value: an item removed has no value"
        )]
    );
}

#[test]
fn a_clear_file_is_named_once_by_a_vector() {
    let mini = Mini::new("clear-twice");
    let good =
        r#"{ "file": "payloads/endpoint-good.json", "schema": "urn:mini:contract:endpoint" }"#;
    for file in [ACCEPTED_FILE, SEMANTIC_FILE] {
        mini.edit(file, good, &format!("{good}, {good}"));
    }
    let run = mini.check();
    assert!(
        rule4_of(&run, SEMANTIC_FILE).contains(&format!("{SEMANTIC_FILE}: lint-4: /twin: `clear` of `vector` names `payloads/endpoint-good.json` twice: a clear file is named once")),
        "{}",
        run.stdout
    );
}

#[test]
fn the_members_of_a_clear_payload_are_named_by_their_pointer_tokens_decoded() {
    let change = |at: &str| {
        format!(
            r#"{{ "op": "member-added", "file": "payloads/golden/neg-items.json", "at": "{at}" }}"#
        )
    };
    // `~1` is a `/` and `~0` a `~`, in the last token as in the others.
    let twin = r#"{"schema":"equipage.profile/1","policy":{"enforced":{}}}"#;
    let run = payload_documents(
        "pointer-slash",
        twin,
        r#"{"schema":"equipage.profile/1","policy":{"enforced":{"x/y":1}}}"#,
        &change("/policy/enforced/x~1y"),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    let run = payload_documents(
        "pointer-tilde",
        twin,
        r#"{"schema":"equipage.profile/1","policy":{"enforced":{}},"a~b":1}"#,
        &change("/a~0b"),
    )
    .check();
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
}

#[test]
fn siblings_that_share_a_recipe_whose_signatures_are_removed_hold_the_entries_that_remain() {
    let mini = with_recipes("shared-removed");
    // An envelope of two distinct entries whose `signatures` the recipe takes away.
    halves(
        &mini,
        "gone",
        &["ml-dsa-87:verifies", "es384:verifies"],
        &free(
            r#"{ "op": "member-removed", "at": "/signatures" }"#,
            "envelope/reject-member-removed.json",
        ),
    );
    for (name, suffix) in [("x", ""), ("x-reversed", "-reversed")] {
        let text = mini
            .read(&format!("conformance/recipes/org-a/bundle{suffix}.json"))
            .replace(
                &format!("\"recipe\": \"org-a/profile{suffix}\""),
                "\"recipe\": \"golden/gone\"",
            )
            .replace("org-a/bundle-reversed", "golden/x-reversed")
            .replace("\"org-a/bundle\"", "\"golden/x\"");
        mini.write(&format!("conformance/recipes/golden/{name}.json"), &text);
    }
    let run = mini.check();
    for name in ["x", "x-reversed"] {
        let file = format!("conformance/recipes/golden/{name}.json");
        assert_eq!(
            rule7_of(&run, &file),
            Vec::<String>::new(),
            "{}",
            run.stdout
        );
    }
}

#[test]
fn a_clear_file_changed_holds_no_other_difference_than_the_change() {
    let change =
        r#"{ "op": "item-added", "file": "payloads/list-negative.json", "at": "/items/1" }"#;
    let mini = list_twins("list-also-version", r#"["a"]"#, r#"["a", "b"]"#, change);
    mini.edit(
        "crates/equipage-contract/schemas/list.schema.json",
        "\"additionalProperties\": false,",
        "\"additionalProperties\": true,",
    );
    mini.write(
        "conformance/payloads/list-twin.json",
        "{ \"items\": [\"a\"], \"version\": 1 }\n",
    );
    mini.write(
        "conformance/payloads/list-negative.json",
        "{ \"items\": [\"a\", \"b\"], \"version\": 2 }\n",
    );
    let run = mini.check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: `payloads/list-negative.json` /version: a second difference from `endpoint/basic/accepted`, outside the declared change and its dependents"
        )],
        "{}",
        run.stdout
    );
}

/// The findings of `pair` over the negative `sound`, then over the same with
/// a second difference of bytes alone: a space, a member name escaped, two
/// members in the other order, the last line end left out.
fn in_other_bytes(sound: &str, pair: impl Fn(&str) -> Mini) -> (Vec<String>, Vec<Vec<String>>) {
    let judged = |negative: &str| twin_findings(&pair(negative).check());
    let others = [
        (r#""x": 1"#, r#""x":  1"#),
        (r#""x""#, r#""\u0078""#),
        (r#""x": 1, "y": 2"#, r#""y": 2, "x": 1"#),
        ("}\n", "}"),
    ]
    .map(|(from, to)| {
        assert_eq!(sound.matches(from).count(), 1, "{sound}: `{from}`");
        judged(&sound.replace(from, to))
    });
    (judged(sound), others.to_vec())
}

/// Each word of a change in a clear file, its place, the twin's document and
/// the negative's.
const CLEAR_CHANGES: [(&str, &str, &str, &str); 5] = [
    (
        "member-set",
        "/version",
        r#"{ "version": 1, "items": ["a"], "x": 1, "y": 2 }"#,
        r#"{ "version": 200, "items": ["a"], "x": 1, "y": 2 }"#,
    ),
    (
        "member-added",
        "/note",
        r#"{ "items": ["a"], "x": 1, "y": 2 }"#,
        r#"{ "items": ["a"], "note": 0, "x": 1, "y": 2 }"#,
    ),
    (
        "member-removed",
        "/version",
        r#"{ "version": 1, "items": ["a"], "x": 1, "y": 2 }"#,
        r#"{ "items": ["a"], "x": 1, "y": 2 }"#,
    ),
    (
        "item-added",
        "/items/2",
        r#"{ "items": ["a", "b"], "x": 1, "y": 2 }"#,
        r#"{ "items": ["a", "b", "c"], "x": 1, "y": 2 }"#,
    ),
    (
        "item-removed",
        "/items/0",
        r#"{ "items": ["first", "b"], "x": 1, "y": 2 }"#,
        r#"{ "items": ["b"], "x": 1, "y": 2 }"#,
    ),
];

#[test]
fn a_clear_file_changed_holds_no_other_byte_than_the_change() {
    for (op, at, twin, negative) in CLEAR_CHANGES {
        let change =
            format!(r#"{{ "op": "{op}", "file": "payloads/list-negative.json", "at": "{at}" }}"#);
        let (sound, others) = in_other_bytes(&format!("{negative}\n"), |negative| {
            let mini = list_twins("list-other-bytes", "[]", "[]", &change);
            mini.edit(
                "crates/equipage-contract/schemas/list.schema.json",
                "\"additionalProperties\": false,",
                "\"additionalProperties\": true,",
            );
            mini.write("conformance/payloads/list-twin.json", &format!("{twin}\n"));
            mini.write("conformance/payloads/list-negative.json", negative);
            mini
        });
        assert_eq!(sound, Vec::<String>::new(), "{op}");
        for found in others {
            assert_eq!(
                found,
                [format!(
                    "{SEMANTIC_FILE}: lint-4: /twin: /clear/0: `payloads/list-negative.json` and `payloads/list-twin.json` of `endpoint/basic/accepted` hold the same members in other bytes outside the declared change and its dependents: a second difference"
                )],
                "{op}"
            );
        }
    }
}

#[test]
fn the_clear_payload_of_a_recipe_holds_no_other_byte_than_the_change() {
    for (op, at, twin, negative) in CLEAR_CHANGES {
        let change = format!(
            r#"{{ "op": "{op}", "file": "payloads/golden/neg-items.json", "at": "{at}" }}"#
        );
        let (sound, others) = in_other_bytes(&format!("{negative}\n"), |negative| {
            payload_documents(
                "payload-other-bytes",
                &format!("{twin}\n"),
                negative,
                &change,
            )
        });
        assert_eq!(sound, Vec::<String>::new(), "{op}");
        for found in others {
            assert_eq!(
                found,
                [format!(
                    "{SEMANTIC_FILE}: lint-4: /twin: the clear payloads `payloads/golden/neg-items.json` and `payloads/golden/twin-items.json` hold the same members in other bytes outside the declared change and its dependents: a second difference"
                )],
                "{op}"
            );
        }
    }
}

// Lint rule 9 on the vectors of `cli.surface` (#52).

/// A miniature that holds the operation schemas of `cli.surface` of the
/// repository and one vector of it, a version positive of its one build.
fn cli_mini(name: &str, expect: &str, input: &str) -> Mini {
    let mini = Mini::new(name);
    for dependency in [
        "conformance/format/host-operations.schema.json",
        "conformance/format/operations/state/import",
        "crates/equipage-contract/schemas",
    ] {
        copy_into(&mini, dependency);
    }
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for part in ["input", "expect"] {
        let file = format!("conformance/format/operations/cli.surface/{part}.schema.json");
        mini.write(
            &file,
            &fs::read_to_string(repository.join(&file)).expect("a schema of cli.surface"),
        );
    }
    mini.write(
        "conformance/vectors/cli.surface/version/test-root-1.json",
        &format!(
            "{{\n  \"vector_format\": 1, \"id\": \"cli.surface/version/test-root-1\", \"kind\": \"positive\",\n  \"operation\": \"cli.surface\", \"layer\": \"semantic\",\n  \"rules\": [\"0001#3.2\"], \"coverage\": [], \"provisional\": null, \"requires\": [],\n  \"build\": \"test-root-1\", \"seen_red\": null, \"mutations\": [],\n  \"input\": {input},\n  \"expect\": {expect}\n}}\n"
        ),
    );
    mini
}

const CLI_VERSION: &str = r#"{ "outcome": "version", "root": "test", "root_fingerprint": "72a5db4f7547ff202236a5fcafc59305b2498f1eeb7579061e4e1e68ae2dd9d728309f2f12c8a0b5be04c5bef1783615", "snapshot_not_before": "2026-11-01T00:00:00Z" }"#;
const CLI_INPUT: &str = r#"{ "arguments": ["version", "--json"] }"#;
const CLI_VECTOR: &str = "conformance/vectors/cli.surface/version/test-root-1.json";

#[test]
fn a_vector_of_cli_surface_that_announces_its_build_passes() {
    let run = cli_mini("cli-clean", CLI_VERSION, CLI_INPUT).check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_argument_list_in_a_vector_of_another_operation_is_red() {
    let mini = Mini::new("arguments-elsewhere");
    // The input schema of the miniature admits the member, so that rule 9
    // alone stands between the vector and acceptance.
    mini.edit(
        "conformance/format/operations/endpoint.canonical/input.schema.json",
        "\"label\": {",
        "\"arguments\": { \"$comment\": \"0007#3.2 A command line.\", \"type\": \"array\" },\n    \"label\": {",
    );
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "\"endpoint\": \"https://b.example\" }",
        "\"endpoint\": \"https://b.example\", \"arguments\": [\"version\"] }",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /input/arguments: an argument list in a vector of `endpoint.canonical`: only `cli.surface` holds arguments"
    );
}

#[test]
fn a_descriptor_number_written_twice_is_red() {
    let mini = cli_mini(
        "descriptor-twice",
        CLI_VERSION,
        r#"{ "arguments": ["version", "--json"], "descriptors": [{ "fd": 3, "closed": true }, { "fd": 3, "applied": { "b64u": "" } }] }"#,
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{CLI_VECTOR}: lint-9: /input/descriptors/1/fd: the descriptor 3 is written twice: a number names one descriptor"
        )
    );
}

#[test]
fn a_version_expectation_off_the_fingerprint_of_its_build_is_red() {
    let other = CLI_VERSION.replace("72a5db4f", "82a5db4f");
    let mini = cli_mini("version-fingerprint", &other, CLI_INPUT);
    assert_eq!(
        one(&mini.check()),
        format!(
            "{CLI_VECTOR}: lint-9: /expect/root_fingerprint: `82a5db4f7547ff202236a5fcafc59305b2498f1eeb7579061e4e1e68ae2dd9d728309f2f12c8a0b5be04c5bef1783615`, where the entry `test-root-1` of build.json pins `72a5db4f7547ff202236a5fcafc59305b2498f1eeb7579061e4e1e68ae2dd9d728309f2f12c8a0b5be04c5bef1783615`: the test binary of a build announces that build's"
        )
    );
}

#[test]
fn a_version_expectation_off_the_floor_of_its_build_is_red() {
    let other = CLI_VERSION.replace("2026-11-01T00:00:00Z", "2026-11-02T00:00:00Z");
    let mini = cli_mini("version-floor", &other, CLI_INPUT);
    assert_eq!(
        one(&mini.check()),
        format!(
            "{CLI_VECTOR}: lint-9: /expect/snapshot_not_before: `2026-11-02T00:00:00Z`, where the entry `test-root-1` of build.json pins `2026-11-01T00:00:00Z`: the test binary of a build announces that build's"
        )
    );
}

const CLI_STEPS: &str = "conformance/vectors/cli.surface/version/steps.json";

/// Writes beside the vector of a `cli_mini` a vector of steps.
fn cli_steps(mini: &Mini, steps: &str) {
    mini.write(
        CLI_STEPS,
        &format!(
            "{{\n  \"vector_format\": 1, \"id\": \"cli.surface/version/steps\", \"kind\": \"positive\",\n  \"operation\": \"cli.surface\", \"layer\": \"semantic\",\n  \"rules\": [\"0001#3.2\"], \"coverage\": [], \"provisional\": null, \"requires\": [],\n  \"build\": \"test-root-1\", \"seen_red\": null, \"mutations\": [],\n  \"steps\": {steps}\n}}\n"
        ),
    );
}

#[test]
fn a_step_of_cli_surface_that_announces_its_build_passes() {
    let mini = cli_mini("cli-steps-clean", CLI_VERSION, CLI_INPUT);
    cli_steps(
        &mini,
        &format!(
            r#"[{{ "operation": "cli.surface", "input": {CLI_INPUT}, "expect": {CLI_VERSION} }}]"#
        ),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_version_expectation_of_a_step_off_the_fingerprint_of_its_build_is_red() {
    let mini = cli_mini("step-version-fingerprint", CLI_VERSION, CLI_INPUT);
    let other = CLI_VERSION.replace("72a5db4f", "82a5db4f");
    cli_steps(
        &mini,
        &format!(r#"[{{ "operation": "cli.surface", "input": {CLI_INPUT}, "expect": {other} }}]"#),
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{CLI_STEPS}: lint-9: /steps/0/expect/root_fingerprint: `82a5db4f7547ff202236a5fcafc59305b2498f1eeb7579061e4e1e68ae2dd9d728309f2f12c8a0b5be04c5bef1783615`, where the entry `test-root-1` of build.json pins `72a5db4f7547ff202236a5fcafc59305b2498f1eeb7579061e4e1e68ae2dd9d728309f2f12c8a0b5be04c5bef1783615`: the test binary of a build announces that build's"
        )
    );
}

#[test]
fn an_argument_list_in_a_step_of_another_operation_is_red() {
    let mini = cli_mini("arguments-in-a-step", CLI_VERSION, CLI_INPUT);
    // The input schema of the other operation admits the member, so that
    // rule 9 alone stands between the step and acceptance; the vector's
    // own operation is cli.surface, so that only the step's names the
    // operation that receives the list.
    mini.edit(
        "conformance/format/operations/endpoint.canonical/input.schema.json",
        "\"label\": {",
        "\"arguments\": { \"$comment\": \"0007#3.2 A command line.\", \"type\": \"array\" },\n    \"label\": {",
    );
    cli_steps(
        &mini,
        &format!(
            r#"[{{ "operation": "cli.surface", "input": {CLI_INPUT}, "expect": {CLI_VERSION} }}, {{ "operation": "endpoint.canonical", "input": {{ "endpoint": "https://a.example", "arguments": ["version"] }}, "expect": {{ "outcome": "refused" }} }}]"#
        ),
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{CLI_STEPS}: lint-9: /steps/1/input/arguments: an argument list in a vector of `endpoint.canonical`: only `cli.surface` holds arguments"
        )
    );
}

#[test]
fn an_empty_argument_list_in_a_vector_of_another_operation_is_red() {
    let mini = Mini::new("empty-arguments-elsewhere");
    mini.edit(
        "conformance/format/operations/endpoint.canonical/input.schema.json",
        "\"label\": {",
        "\"arguments\": { \"$comment\": \"0007#3.2 A command line.\", \"type\": \"array\" },\n    \"label\": {",
    );
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "\"endpoint\": \"https://b.example\" }",
        "\"endpoint\": \"https://b.example\", \"arguments\": [] }",
    );
    assert_eq!(
        one(&mini.check()),
        "conformance/vectors/endpoint.canonical/basic/provisional.json: lint-9: /input/arguments: an argument list in a vector of `endpoint.canonical`: only `cli.surface` holds arguments"
    );
}

#[test]
fn a_descriptor_number_written_again_after_another_is_red() {
    let mini = cli_mini(
        "descriptor-again",
        CLI_VERSION,
        r#"{ "arguments": ["version", "--json"], "descriptors": [{ "fd": 3, "closed": true }, { "fd": 4, "closed": true }, { "fd": 3, "closed": true }] }"#,
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{CLI_VECTOR}: lint-9: /input/descriptors/2/fd: the descriptor 3 is written twice: a number names one descriptor"
        )
    );
}

#[test]
fn a_record_carried_as_b64u_that_no_clear_file_holds_is_red() {
    // `eyJhIjoxfQ` is `{"a":1}`: one JSON object at `applied`, a record
    // no schema would judge.
    let mini = cli_mini(
        "record-as-b64u",
        CLI_VERSION,
        r#"{ "arguments": ["version", "--json"], "descriptors": [{ "fd": 3, "applied": { "b64u": "eyJhIjoxfQ" } }] }"#,
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{CLI_VECTOR}: lint-9: /input/descriptors/0/applied/b64u: the bytes are one JSON object, a record at `applied`, and no file `clear` names with `urn:equipage:contract:applied-record:1` holds them, the JSON whitespace around each set aside: a record stands at `applied` as the bytes of a file its schema judges"
        )
    );
}

#[test]
fn bytes_at_applied_that_are_no_json_object_need_no_clear_file() {
    // `bm90IGpzb24` is `not json`, and `WzFd` is `[1]`: no record.
    for bytes in ["bm90IGpzb24", "WzFd", ""] {
        let mini = cli_mini(
            "no-record-as-b64u",
            CLI_VERSION,
            &format!(
                r#"{{ "arguments": ["version", "--json"], "descriptors": [{{ "fd": 3, "applied": {{ "b64u": "{bytes}" }} }}] }}"#
            ),
        );
        let run = mini.check();
        assert_eq!(run.code, Some(0), "{bytes}: {}{}", run.stdout, run.stderr);
    }
}

#[test]
fn a_descriptor_file_named_with_another_schema_is_red() {
    let mini = cli_mini(
        "descriptor-file-schema",
        CLI_VERSION,
        r#"{ "arguments": ["version", "--json"], "descriptors": [{ "fd": 3, "applied": { "file": "payloads/endpoint-good.json" } }] }"#,
    );
    mini.edit(
        CLI_VECTOR,
        "\"input\": ",
        "\"clear\": [{ \"file\": \"payloads/endpoint-good.json\", \"schema\": \"urn:mini:contract:endpoint\" }],\n  \"input\": ",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!(
            "{CLI_VECTOR}: lint-9: /input/descriptors/0/applied/file: `payloads/endpoint-good.json` is the `applied` a tool hands back, which `clear` names with `urn:mini:contract:endpoint`: it is judged by `urn:equipage:contract:applied-record:1`"
        )),
        "{lines:#?}"
    );
}

// Lint rule 4 on the twins of a command line (#52): an option and its
// value are one field.

const CLI_NEGATIVE: &str = "conformance/vectors/cli.surface/version/option.json";
const CLI_USAGE: &str = r#"{ "outcome": "refused", "code": "usage_invalid", "document": null, "signer": null, "detail": null }"#;

/// A `cli_mini` whose positive holds the argument list `twin`, and a
/// negative beside it holding `negative`, twinned with the positive by
/// `change`.
fn option_twins(name: &str, twin: &str, negative: &str, change: &str) -> Mini {
    let mini = cli_mini(name, CLI_VERSION, &format!(r#"{{ "arguments": {twin} }}"#));
    mini.write(
        CLI_NEGATIVE,
        &format!(
            "{{\n  \"vector_format\": 1, \"id\": \"cli.surface/version/option\", \"kind\": \"negative\",\n  \"operation\": \"cli.surface\", \"layer\": \"semantic\",\n  \"rules\": [\"0001#3.4\"], \"coverage\": [], \"provisional\": null, \"requires\": [],\n  \"build\": \"test-root-1\", \"seen_red\": null, \"mutations\": [],\n  \"input\": {{ \"arguments\": {negative} }},\n  \"expect\": {CLI_USAGE},\n  \"twin\": {{ \"of\": \"cli.surface/version/test-root-1\", \"change\": {change}, \"follows\": [] }}\n}}\n"
        ),
    );
    mini
}

/// The findings of lint rule 4 on the negative of an `option_twins`.
fn option_findings(run: &Run) -> Vec<String> {
    let prefix = format!("{CLI_NEGATIVE}: lint-4: ");
    run.stdout
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_string)
        .collect()
}

fn option_red(text: &str) -> String {
    format!("{CLI_NEGATIVE}: lint-4: /twin: {text}")
}

fn option_not_it(op: &str, at: &str) -> String {
    option_red(&format!(
        "the declared change `{op}` at `{at}` is not what tells the vector from `cli.surface/version/test-root-1` there"
    ))
}

const WITH_ROOT: &str = r#"["version", "--json", "--root", "r.json"]"#;
const WITHOUT_ROOT: &str = r#"["version", "--json"]"#;

#[test]
fn an_option_added_with_its_value_passes_as_one_field() {
    let run = option_twins(
        "option-added",
        WITHOUT_ROOT,
        WITH_ROOT,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["--root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn an_option_removed_with_its_value_passes_as_one_field() {
    let run = option_twins(
        "option-removed",
        WITH_ROOT,
        WITHOUT_ROOT,
        r#"{ "op": "option-removed", "at": "/input/arguments/2", "value": ["--root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn an_option_set_to_a_unit_of_another_length_passes_as_one_field() {
    let run = option_twins(
        "option-set",
        WITH_ROOT,
        r#"["version", "--json", "--root=r.json"]"#,
        r#"{ "op": "option-set", "at": "/input/arguments/2", "value": ["--root=r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn an_option_moved_with_its_value_passes_as_one_field() {
    let run = option_twins(
        "option-moved",
        WITH_ROOT,
        r#"["version", "--root", "r.json", "--json"]"#,
        r#"{ "op": "option-moved", "at": "/input/arguments/1", "from": 2, "value": ["--root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn an_option_added_in_a_step_of_cli_surface_passes_as_one_field() {
    let mini = cli_mini("option-step", CLI_VERSION, CLI_INPUT);
    cli_steps(
        &mini,
        &format!(
            r#"[{{ "operation": "cli.surface", "input": {CLI_INPUT}, "expect": {CLI_VERSION} }}]"#
        ),
    );
    mini.write(
        CLI_NEGATIVE,
        &format!(
            "{{\n  \"vector_format\": 1, \"id\": \"cli.surface/version/option\", \"kind\": \"negative\",\n  \"operation\": \"cli.surface\", \"layer\": \"semantic\",\n  \"rules\": [\"0001#3.4\"], \"coverage\": [], \"provisional\": null, \"requires\": [],\n  \"build\": \"test-root-1\", \"seen_red\": null, \"mutations\": [],\n  \"steps\": [{{ \"operation\": \"cli.surface\", \"input\": {{ \"arguments\": {WITH_ROOT} }}, \"expect\": {CLI_USAGE} }}],\n  \"twin\": {{ \"of\": \"cli.surface/version/steps\", \"change\": {{ \"op\": \"option-added\", \"at\": \"/steps/0/input/arguments/2\", \"value\": [\"--root\", \"r.json\"] }}, \"follows\": [] }}\n}}\n"
        ),
    );
    let run = mini.check();
    assert_eq!(
        option_findings(&run),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn an_option_declared_at_another_index_is_red() {
    let run = option_twins(
        "option-wrong-index",
        WITHOUT_ROOT,
        WITH_ROOT,
        r#"{ "op": "option-added", "at": "/input/arguments/1", "value": ["--root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_not_it("option-added", "/input/arguments/1")]
    );
}

#[test]
fn an_option_removed_that_the_twin_does_not_hold_there_is_red() {
    let run = option_twins(
        "option-wrong-unit",
        WITH_ROOT,
        WITHOUT_ROOT,
        r#"{ "op": "option-removed", "at": "/input/arguments/2", "value": ["--root", "other.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_not_it("option-removed", "/input/arguments/2")]
    );
}

#[test]
fn a_unit_of_three_tokens_is_red() {
    let run = option_twins(
        "option-three-tokens",
        WITHOUT_ROOT,
        r#"["version", "--json", "--root", "r.json", "x"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["--root", "r.json", "x"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            option_red(
                "/change/value: a unit of 3 token(s): an option and its value are one or two"
            ),
            option_not_it("option-added", "/input/arguments/2"),
        ]
    );
    let run = option_twins(
        "option-no-token",
        WITHOUT_ROOT,
        WITH_ROOT,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": [] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            option_red(
                "/change/value: a unit of 0 token(s): an option and its value are one or two"
            ),
            option_not_it("option-added", "/input/arguments/2"),
        ]
    );
}

#[test]
fn an_option_set_over_a_token_that_is_no_option_is_red() {
    let run = option_twins(
        "option-set-operand",
        r#"["version", "--json", "x"]"#,
        r#"["version", "--json", "--y"]"#,
        r#"{ "op": "option-set", "at": "/input/arguments/2", "value": ["--y"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_not_it("option-set", "/input/arguments/2")]
    );
}

#[test]
fn an_option_moved_to_its_own_place_is_red() {
    let run = option_twins(
        "option-moved-nowhere",
        WITH_ROOT,
        WITH_ROOT,
        r#"{ "op": "option-moved", "at": "/input/arguments/2", "from": 2, "value": ["--root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_not_it("option-moved", "/input/arguments/2")]
    );
}

#[test]
fn a_unit_whose_first_token_is_no_option_is_red() {
    let run = option_twins(
        "option-no-dashes",
        WITHOUT_ROOT,
        r#"["version", "--json", "root", "r.json"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            option_red(
                "/change/value: the first token `root` does not begin with `--`: a unit is an option and its value"
            ),
            option_not_it("option-added", "/input/arguments/2"),
        ]
    );
}

#[test]
fn a_unit_of_two_options_is_red() {
    let run = option_twins(
        "option-two-options",
        WITHOUT_ROOT,
        r#"["version", "--json", "--root", "--key"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["--root", "--key"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            option_red(
                "/change/value: the second token `--key` begins with `--`: two options are two fields"
            ),
            option_not_it("option-added", "/input/arguments/2"),
        ]
    );
}

#[test]
fn an_option_change_outside_the_arguments_of_cli_surface_is_red() {
    // A vector of another operation, at an array of its input: an option
    // is a field of an argument list alone.
    let run = item_twins(
        "option-elsewhere",
        r#"["a"]"#,
        r#"["a", "--x"]"#,
        r#"{ "op": "option-added", "at": "/input/table/signers/1", "value": ["--x"] }"#,
    )
    .check();
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: `/input/table/signers/1`: `option-added` changes the argument list of `cli.surface` alone, at `/input/arguments/<index>` of a vector or of a step of `cli.surface`"
        )],
        "{}",
        run.stdout
    );
    // In a vector of cli.surface, at another place than its argument list.
    let run = option_twins(
        "option-off-the-list",
        WITHOUT_ROOT,
        WITHOUT_ROOT,
        r#"{ "op": "option-added", "at": "/input/time/0", "value": ["--x"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_red(
            "/change/at: `/input/time/0`: `option-added` changes the argument list of `cli.surface` alone, at `/input/arguments/<index>` of a vector or of a step of `cli.surface`"
        )]
    );
}

#[test]
fn two_differences_under_one_option_change_are_red() {
    let run = option_twins(
        "option-two-differences",
        WITHOUT_ROOT,
        r#"["version", "--json", "--root", "r.json", "--key"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["--root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_not_it("option-added", "/input/arguments/2")]
    );
}

// Lint rule 4 on the twins of a command line (#52): one field is a whole
// unit (record 0007, section 3, rule 2, row `twin`).

fn not_whole(start: usize, side: &str) -> String {
    option_red(&format!(
        "/change/value: the unit of one token at {start} of {side} is followed by a value: one field is a whole unit, an option with its value"
    ))
}

fn item_holds_option(op: &str, at: &str, side: &str, option: &str) -> String {
    option_red(&format!(
        "/change: `{op}` at `{at}`: {side} holds there the option `{option}`, whose value follows: an option with its value changes by an operation of a command line"
    ))
}

#[test]
fn a_lone_option_at_the_end_removed_alone_passes() {
    let run = option_twins(
        "whole-lone-option",
        r#"["version", "--json", "--root"]"#,
        WITHOUT_ROOT,
        r#"{ "op": "option-removed", "at": "/input/arguments/2", "value": ["--root"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

#[test]
fn an_option_removed_without_the_value_that_follows_it_is_red() {
    let run = option_twins(
        "whole-removed-leaves-value",
        WITH_ROOT,
        r#"["version", "--json", "r.json"]"#,
        r#"{ "op": "option-removed", "at": "/input/arguments/2", "value": ["--root"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            not_whole(2, "the twin"),
            option_not_it("option-removed", "/input/arguments/2")
        ]
    );
}

#[test]
fn an_option_moved_off_the_value_that_follows_it_is_red() {
    let run = option_twins(
        "whole-moved-off-value",
        WITH_ROOT,
        r#"["version", "--root", "--json", "r.json"]"#,
        r#"{ "op": "option-moved", "at": "/input/arguments/1", "from": 2, "value": ["--root"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            not_whole(2, "the twin"),
            option_not_it("option-moved", "/input/arguments/1")
        ]
    );
}

#[test]
fn an_option_moved_in_front_of_a_value_is_red() {
    let run = option_twins(
        "whole-moved-onto-value",
        r#"["version", "x", "--root"]"#,
        r#"["version", "--root", "x"]"#,
        r#"{ "op": "option-moved", "at": "/input/arguments/1", "from": 2, "value": ["--root"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            not_whole(1, "the vector"),
            option_not_it("option-moved", "/input/arguments/1")
        ]
    );
}

#[test]
fn an_option_set_that_leaves_the_old_value_behind_is_red() {
    let run = option_twins(
        "whole-set-leaves-value",
        WITH_ROOT,
        r#"["version", "--json", "--y", "r.json"]"#,
        r#"{ "op": "option-set", "at": "/input/arguments/2", "value": ["--y"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            not_whole(2, "the twin"),
            option_not_it("option-set", "/input/arguments/2")
        ]
    );
}

#[test]
fn an_option_set_whose_new_unit_takes_a_value_is_red() {
    let run = option_twins(
        "whole-set-takes-value",
        r#"["version", "--json", "--root", "r.json", "x"]"#,
        r#"["version", "--json", "--y", "x"]"#,
        r#"{ "op": "option-set", "at": "/input/arguments/2", "value": ["--y"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            not_whole(2, "the vector"),
            option_not_it("option-set", "/input/arguments/2")
        ]
    );
}

#[test]
fn a_double_dash_taken_for_an_option_is_red() {
    let run = option_twins(
        "whole-double-dash",
        WITHOUT_ROOT,
        r#"["version", "--json", "--", "x"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["--", "x"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            option_red(
                "/change/value: the first token is `--`, which ends the options: `--` alone is no option and begins no unit"
            ),
            option_not_it("option-added", "/input/arguments/2"),
        ]
    );
}

#[test]
fn an_option_added_alone_in_front_of_an_operand_is_red() {
    let run = option_twins(
        "whole-added-swallows",
        r#"["version", "--json", "x"]"#,
        r#"["version", "--json", "--y", "x"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["--y"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            not_whole(2, "the vector"),
            option_not_it("option-added", "/input/arguments/2")
        ]
    );
}

#[test]
fn a_unit_put_between_an_option_and_its_value_is_red() {
    let run = option_twins(
        "whole-put-between",
        WITH_ROOT,
        r#"["version", "--json", "--root", "--y", "1", "r.json"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/3", "value": ["--y", "1"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            option_red(
                "/change/value: the unit is put at 3, between an option and its value: one field is a whole unit"
            ),
            option_not_it("option-added", "/input/arguments/3"),
        ]
    );
}

#[test]
fn a_unit_taken_from_between_an_option_and_its_value_is_red() {
    let run = option_twins(
        "whole-taken-between",
        r#"["version", "--json", "--root", "--y", "1", "r.json"]"#,
        WITH_ROOT,
        r#"{ "op": "option-removed", "at": "/input/arguments/3", "value": ["--y", "1"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            option_red(
                "/change/value: the unit is taken at 3, between an option and its value: one field is a whole unit"
            ),
            option_not_it("option-removed", "/input/arguments/3"),
        ]
    );
}

#[test]
fn a_unit_moved_from_or_to_between_an_option_and_its_value_is_red() {
    for (name, twin, negative, at, from, verb, place) in [
        (
            "whole-moved-from-between",
            r#"["version", "--root", "--y", "1", "r.json"]"#,
            r#"["version", "--y", "1", "--root", "r.json"]"#,
            1,
            2,
            "taken",
            2,
        ),
        (
            "whole-moved-to-between",
            r#"["version", "--y", "1", "--root", "r.json"]"#,
            r#"["version", "--root", "--y", "1", "r.json"]"#,
            2,
            1,
            "put",
            2,
        ),
    ] {
        let run = option_twins(
            name,
            twin,
            negative,
            &format!(
                r#"{{ "op": "option-moved", "at": "/input/arguments/{at}", "from": {from}, "value": ["--y", "1"] }}"#
            ),
        )
        .check();
        assert_eq!(
            option_findings(&run),
            [
                option_red(&format!(
                    "/change/value: the unit is {verb} at {place}, between an option and its value: one field is a whole unit"
                )),
                option_not_it("option-moved", &format!("/input/arguments/{at}")),
            ],
            "{name}"
        );
    }
}

#[test]
fn an_item_removed_that_is_an_option_with_its_value_is_red() {
    let run = option_twins(
        "whole-item-removed",
        WITH_ROOT,
        r#"["version", "--json", "r.json"]"#,
        r#"{ "op": "item-removed", "at": "/input/arguments/2" }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [item_holds_option(
            "item-removed",
            "/input/arguments/2",
            "the twin",
            "--root"
        )]
    );
}

#[test]
fn an_item_added_that_is_an_option_with_its_value_is_red() {
    let run = option_twins(
        "whole-item-added",
        r#"["version", "--json", "r.json"]"#,
        WITH_ROOT,
        r#"{ "op": "item-added", "at": "/input/arguments/2", "value": "--root" }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [item_holds_option(
            "item-added",
            "/input/arguments/2",
            "the vector",
            "--root"
        )]
    );
}

#[test]
fn an_item_set_over_or_to_an_option_with_its_value_is_red() {
    for (name, twin, negative, value, side, option) in [
        (
            "whole-item-set-from",
            r#"["version", "--json", "--key", "r.json"]"#,
            r#"["version", "--json", "x", "r.json"]"#,
            "x",
            "the twin",
            "--key",
        ),
        (
            "whole-item-set-to",
            r#"["version", "--json", "x", "r.json"]"#,
            WITH_ROOT,
            "--root",
            "the vector",
            "--root",
        ),
    ] {
        let run = option_twins(
            name,
            twin,
            negative,
            &format!(r#"{{ "op": "member-set", "at": "/input/arguments/2", "value": "{value}" }}"#),
        )
        .check();
        assert_eq!(
            option_findings(&run),
            [item_holds_option(
                "member-set",
                "/input/arguments/2",
                side,
                option
            )],
            "{name}"
        );
    }
}

#[test]
fn an_item_change_of_a_lone_token_or_of_a_value_passes() {
    for (name, twin, negative, change) in [
        (
            "whole-item-lone",
            r#"["version", "--json", "--x"]"#,
            WITHOUT_ROOT,
            r#"{ "op": "item-removed", "at": "/input/arguments/2" }"#,
        ),
        (
            "whole-item-value",
            WITH_ROOT,
            r#"["version", "--json", "--root", "s.json"]"#,
            r#"{ "op": "member-set", "at": "/input/arguments/3", "value": "s.json" }"#,
        ),
        (
            "whole-item-double-dash",
            r#"["version", "x"]"#,
            r#"["version", "--", "x"]"#,
            r#"{ "op": "item-added", "at": "/input/arguments/1", "value": "--" }"#,
        ),
    ] {
        let run = option_twins(name, twin, negative, change).check();
        assert_eq!(
            option_findings(&run),
            Vec::<String>::new(),
            "{name}: {}",
            run.stdout
        );
    }
}

#[test]
fn an_option_moved_whose_value_changes_on_the_way_is_red() {
    let run = option_twins(
        "option-moved-new-value",
        WITH_ROOT,
        r#"["version", "--root", "s.json", "--json"]"#,
        r#"{ "op": "option-moved", "at": "/input/arguments/1", "from": 2, "value": ["--root", "s.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_not_it("option-moved", "/input/arguments/1")]
    );
}

#[test]
fn an_option_change_beside_a_difference_outside_the_arguments_is_red() {
    let run = option_twins(
        "option-and-descriptor",
        WITHOUT_ROOT,
        r#"["version", "--json", "--root", "r.json"], "descriptors": [{ "fd": 3, "closed": true }]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["--root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_red(
            "/input/descriptors: a second difference from `cli.surface/version/test-root-1`, outside the declared change and its dependents"
        )]
    );
}

#[test]
fn an_option_index_written_with_a_leading_zero_is_red() {
    let run = option_twins(
        "option-index-zero",
        WITHOUT_ROOT,
        WITH_ROOT,
        r#"{ "op": "option-added", "at": "/input/arguments/02", "value": ["--root", "r.json"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [option_red(
            "/change/at: `/input/arguments/02`: `option-added` changes the argument list of `cli.surface` alone, at `/input/arguments/<index>` of a vector or of a step of `cli.surface`"
        )]
    );
}

#[test]
fn a_unit_whose_first_token_has_one_dash_is_red() {
    let run = option_twins(
        "option-one-dash",
        WITHOUT_ROOT,
        r#"["version", "--json", "-k", "example"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["-k", "example"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        [
            option_red(
                "/change/value: the first token `-k` does not begin with `--`: a unit is an option and its value"
            ),
            option_not_it("option-added", "/input/arguments/2"),
        ]
    );
}

#[test]
fn a_value_that_is_one_dash_passes() {
    // `-` names standard input in a command line: a value, not an option.
    let run = option_twins(
        "option-dash-value",
        WITHOUT_ROOT,
        r#"["version", "--json", "--key", "-"]"#,
        r#"{ "op": "option-added", "at": "/input/arguments/2", "value": ["--key", "-"] }"#,
    )
    .check();
    assert_eq!(
        option_findings(&run),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
}

// Lint rule 9 on a record a carrier role holds (#52).

#[test]
fn a_record_carried_as_b64u_one_byte_off_its_clear_file_is_red() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bytes = fs::read(repository.join("conformance/wire/fixtures/applied-record/accept.json"))
        .expect("the applied-record fixture");
    let text = String::from_utf8(bytes.clone()).expect("UTF-8");
    let off = text.replacen("example-org", "example-orh", 1).into_bytes();
    assert_eq!(off.len(), bytes.len(), "the same length");
    for (name, held, findings) in [
        ("record-same-bytes", &bytes, 0),
        ("record-same-length", &off, 1),
    ] {
        let b64u = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(held);
        let mini = cli_mini(
            name,
            CLI_VERSION,
            &format!(
                r#"{{ "arguments": ["version", "--json"], "descriptors": [{{ "fd": 3, "applied": {{ "b64u": "{b64u}" }} }}] }}"#
            ),
        );
        with_applied_schemas(&mini);
        mini.edit(
            CLI_VECTOR,
            "\"input\": ",
            "\"clear\": [{ \"file\": \"payloads/applied.json\", \"schema\": \"urn:equipage:contract:applied-record:1\" }],\n  \"input\": ",
        );
        let run = mini.check();
        let lines: Vec<String> = run
            .stdout
            .lines()
            .filter(|line| line.contains(": lint-9: "))
            .map(str::to_string)
            .collect();
        assert_eq!(
            lines.len(),
            findings,
            "{name}: {}{}",
            run.stdout,
            run.stderr
        );
        if findings == 1 {
            assert_eq!(
                lines[0],
                format!(
                    "{CLI_VECTOR}: lint-9: /input/descriptors/0/applied/b64u: the bytes are one JSON object, a record at `applied`, and no file `clear` names with `urn:equipage:contract:applied-record:1` holds them, the JSON whitespace around each set aside: a record stands at `applied` as the bytes of a file its schema judges"
                )
            );
        }
    }
}

// Lint rule 9 on a record carried as `repeat`, and on the JSON whitespace
// around a carried record: the reader reads one JSON text (#136, 0002
// rule 5.7).

/// The bytes of the repository's applied record, which
/// `with_applied_schemas` writes as `payloads/applied.json`.
fn applied_record_bytes() -> Vec<u8> {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::read(repository.join("conformance/wire/fixtures/applied-record/accept.json"))
        .expect("the applied-record fixture")
}

/// A `cli.surface` miniature whose descriptor 3 holds `applied`, with
/// `payloads/applied.json` named in `clear`, measured at the bound of
/// the descriptor when `applied` is a `repeat`; its lint findings.
fn carried_record_findings(name: &str, applied: &str) -> Vec<String> {
    carried_record_findings_at(name, applied, "payloads/applied.json", "semantic", None)
}

/// The same miniature with `file` named in `clear`, the vector at
/// `layer`, and `payloads/applied.json` rewritten as `payload` when given.
fn carried_record_findings_at(
    name: &str,
    applied: &str,
    file: &str,
    layer: &str,
    payload: Option<&str>,
) -> Vec<String> {
    let mini = cli_mini(
        name,
        CLI_VERSION,
        &format!(
            r#"{{ "arguments": ["version", "--json"], "descriptors": [{{ "fd": 3, "applied": {applied} }}] }}"#
        ),
    );
    with_applied_schemas(&mini);
    if let Some(payload) = payload {
        mini.write("conformance/payloads/applied.json", payload);
    }
    mini.edit(
        CLI_VECTOR,
        "\"layer\": \"semantic\"",
        &format!("\"layer\": \"{layer}\""),
    );
    let bound = if applied.contains("\"repeat\"") {
        "\"bound\": { \"constant\": \"applied_record_descriptor_max_bytes\", \"offset\": 0, \"at\": \"/input/descriptors/0/applied\" },\n  "
    } else {
        ""
    };
    mini.edit(
        CLI_VECTOR,
        "\"input\": ",
        &format!(
            "{bound}\"clear\": [{{ \"file\": \"{file}\", \"schema\": \"urn:equipage:contract:applied-record:1\" }}],\n  \"input\": "
        ),
    );
    let run = mini.check();
    assert!(
        run.code == Some(0) || run.code == Some(1),
        "{name}: {}{}",
        run.stdout,
        run.stderr
    );
    run.stdout
        .lines()
        .filter(|line| line.contains(": lint-"))
        .map(str::to_string)
        .collect()
}

/// `applied` as a `repeat` of `unit` up to the bound of the descriptor,
/// `record` as its head, or as its tail when `leading`.
fn padded(record: &[u8], unit: &str, leading: bool) -> String {
    let b64u = |bytes: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let count = 262_144 - record.len();
    let place = if leading { "tail" } else { "head" };
    format!(
        r#"{{ "repeat": {{ "{place}": "{}", "unit": "{}", "count": {count} }} }}"#,
        b64u(record),
        b64u(unit.as_bytes())
    )
}

#[test]
fn a_record_carried_as_repeat_names_its_clear_file_with_its_whitespace_set_aside() {
    let record = applied_record_bytes();
    for (name, unit, leading) in [
        ("record-padded-after", " ", false),
        ("record-padded-after-lf", "\n", false),
        ("record-padded-before", " ", true),
    ] {
        let findings = carried_record_findings(name, &padded(&record, unit, leading));
        assert!(findings.is_empty(), "{name}: {findings:#?}");
    }
}

#[test]
fn a_record_carried_as_repeat_one_byte_off_its_clear_file_is_red() {
    let text = String::from_utf8(applied_record_bytes()).expect("UTF-8");
    let off = text.replacen("example-org", "example-orh", 1).into_bytes();
    // The record as the head, then as the tail of the repeat.
    for (name, leading) in [
        ("record-off-padded-after", false),
        ("record-off-padded-before", true),
    ] {
        let findings = carried_record_findings(name, &padded(&off, " ", leading));
        assert_eq!(
            findings,
            [format!(
                "{CLI_VECTOR}: lint-9: /input/descriptors/0/applied/repeat: the bytes are one JSON object, a record at `applied`, and no file `clear` names with `urn:equipage:contract:applied-record:1` holds them, the JSON whitespace around each set aside: a record stands at `applied` as the bytes of a file its schema judges"
            )],
            "{name}"
        );
    }
}

#[test]
fn the_clear_file_of_a_carried_record_is_judged_at_every_layer() {
    // The rejected fixture fails the applied-record schema at `/root`.
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let record = fs::read(
        repository.join("conformance/wire/fixtures/applied-record/reject-root-short.json"),
    )
    .expect("the rejected applied-record fixture");
    let b64u = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&record);
    for (form, applied) in [
        ("b64u", format!(r#"{{ "b64u": "{b64u}" }}"#)),
        ("repeat", padded(&record, " ", false)),
    ] {
        for layer in ["bytes", "semantic"] {
            let name = format!("record-failing-{form}-{layer}");
            let findings = carried_record_findings_at(
                &name,
                &applied,
                "payloads/applied-root-short.json",
                layer,
                None,
            );
            assert!(
                findings.iter().any(|line| line.starts_with(&format!(
                    "{CLI_VECTOR}: lint-3: /clear/0: `payloads/applied-root-short.json` fails `urn:equipage:contract:applied-record:1`"
                ))),
                "{name}: {findings:#?}"
            );
            assert!(
                !findings.iter().any(|line| line.contains(": lint-9: ")),
                "{name}: {findings:#?}"
            );
        }
    }
}

#[test]
fn the_clear_file_of_a_carried_record_fails_at_its_place_in_a_negative() {
    // A negative or an order vector whose carried record names a clear
    // file that fails at its declared `fails_at`, the rejected fixture
    // failing at `/root`: lint rule 3 accepts it at every layer, as it
    // accepts a `file` input.
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let record = fs::read(
        repository.join("conformance/wire/fixtures/applied-record/reject-root-short.json"),
    )
    .expect("the rejected applied-record fixture");
    let b64u = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&record);
    let refusal = r#"{ "outcome": "refused", "code": "applied_record_invalid", "document": null, "signer": null, "detail": null }"#;
    for (form, applied) in [
        ("b64u", format!(r#"{{ "b64u": "{b64u}" }}"#)),
        ("repeat", padded(&record, " ", false)),
    ] {
        for (kind, layer) in [
            ("negative", "bytes"),
            ("negative", "semantic"),
            ("order", "semantic"),
        ] {
            let name = format!("record-{kind}-{form}-{layer}");
            let mini = cli_mini(
                &name,
                refusal,
                &format!(
                    r#"{{ "arguments": ["version", "--json"], "descriptors": [{{ "fd": 3, "applied": {applied} }}] }}"#
                ),
            );
            with_applied_schemas(&mini);
            mini.edit(
                CLI_VECTOR,
                "\"kind\": \"positive\"",
                &format!("\"kind\": \"{kind}\""),
            );
            mini.edit(
                CLI_VECTOR,
                "\"layer\": \"semantic\"",
                &format!("\"layer\": \"{layer}\""),
            );
            let bound = if form == "repeat" {
                "\"bound\": { \"constant\": \"applied_record_descriptor_max_bytes\", \"offset\": 0, \"at\": \"/input/descriptors/0/applied\" },\n  "
            } else {
                ""
            };
            mini.edit(
                CLI_VECTOR,
                "\"input\": ",
                &format!(
                    "{bound}\"clear\": [{{ \"file\": \"payloads/applied-root-short.json\", \"schema\": \"urn:equipage:contract:applied-record:1\", \"fails_at\": \"/root\" }}],\n  \"input\": "
                ),
            );
            let run = mini.check();
            assert!(
                run.code == Some(0) || run.code == Some(1),
                "{name}: {}{}",
                run.stdout,
                run.stderr
            );
            let judged: Vec<&str> = run
                .stdout
                .lines()
                .filter(|line| line.contains(": lint-3: ") || line.contains(": lint-9: "))
                .collect();
            assert!(judged.is_empty(), "{name}: {}{}", run.stdout, run.stderr);
        }
    }
}

#[test]
fn the_clear_file_of_a_carried_record_is_read_with_its_whitespace_set_aside() {
    let b64u = |bytes: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let record = String::from_utf8(applied_record_bytes()).expect("UTF-8");
    let compact = record.trim_end_matches(['\n', '\r', '\t', ' ']);
    for (name, payload) in [
        ("file-padded-before", format!(" \t{compact}")),
        ("file-tab-after", format!("{compact}\t")),
        ("file-all-around", format!("\r\n {compact} \t\r\n")),
    ] {
        let findings = carried_record_findings_at(
            name,
            &format!(r#"{{ "b64u": "{}" }}"#, b64u(compact.as_bytes())),
            "payloads/applied.json",
            "semantic",
            Some(&payload),
        );
        assert!(findings.is_empty(), "{name}: {findings:#?}");
    }
}

#[test]
fn a_record_carried_as_b64u_names_its_clear_file_with_its_whitespace_set_aside() {
    // Each of the four whitespace bytes of RFC 8259, before the record,
    // after it, or both.
    let b64u = |bytes: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let record = applied_record_bytes();
    for (name, before, after, findings) in [
        ("record-crlf-after", "", "\r\n", 0),
        ("record-tab-space-before", "\t ", "", 0),
        ("record-all-around", " \n", "\t\r", 0),
    ] {
        let held = [before.as_bytes(), &record, after.as_bytes()].concat();
        let found = carried_record_findings(name, &format!(r#"{{ "b64u": "{}" }}"#, b64u(&held)));
        assert_eq!(found.len(), findings, "{name}: {found:#?}");
    }
}

// The template of a generation file (record 0007, section 2, rules 1 and
// 6, as the owner's answer on the plan of #142 amends them): `generation/1`
// nests a bundle as the strict base64url of its assembled bytes, derives
// `bundle_sha384` from those bytes and each trust digest from its source.

const GENERATION: &str = "conformance/recipes/org-a/generation.json";
const GENERATION_REVERSED: &str = "conformance/recipes/org-a/generation-reversed.json";

/// The library of a miniature, as the lint loads it: its format and
/// contract schemas, its templates and recipes.
fn library_of(mini: &Mini) -> equipage_conformance::recipes::Library {
    use equipage_conformance::reader::{Role, read_file};
    let conformance = mini.root.join("conformance");
    let mut documents = Vec::new();
    for folder in [
        mini.root.join("conformance/format"),
        mini.root.join("crates/equipage-contract/schemas"),
    ] {
        for entry in fs::read_dir(&folder).expect("a schema folder") {
            let path = entry.expect("an entry").path();
            if path.to_string_lossy().ends_with(".schema.json") {
                let document = read_file(&path, Role::Schema).expect("a schema that reads");
                documents.push((path.to_string_lossy().into_owned(), document));
            }
        }
    }
    let (registry, _) = equipage_conformance::schema::Registry::load(documents);
    let mut found = std::collections::BTreeSet::new();
    let mut pending = vec![conformance.clone()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path
                    .strip_prefix(&conformance)
                    .expect("under conformance/")
                    .to_string_lossy()
                    .into_owned();
                found.insert(relative);
            }
        }
    }
    let mut violations = Vec::new();
    let library =
        equipage_conformance::recipes::load(&conformance, &found, &registry, &mut violations);
    assert!(violations.is_empty(), "{violations:#?}");
    library
}

/// The bytes the recipe `id` of a miniature assembles.
fn assembled_bytes(mini: &Mini, id: &str) -> Vec<u8> {
    let built = library_of(mini).build(&mini.root.join("conformance"), id);
    assert!(built.findings.is_empty(), "{:#?}", built.findings);
    built
        .assembled()
        .expect("a recipe that assembles")
        .as_bytes()
        .to_vec()
}

/// The fill of a generation of `org-a` over `bundle`, its digest `digest`,
/// `writer` its writer and `trust` the members of its trust object.
fn generation_recipe(
    sibling: &str,
    bundle: &str,
    digest: &str,
    trust: &str,
    writer: &str,
) -> String {
    format!(
        r#"{{ "recipe_format": 1, "template": "generation/1", "permutation_of": "{sibling}", "fill": {{
  "root": {{ "literal": "{MINI_ROOT_SHA384}", "derivation": "root-fingerprint", "parts": [{{ "file": "payloads/roots/test-root-1.json" }}] }},
  "org": {{ "text": "org-a" }},
  "bundle": {{ "recipe": "{bundle}" }},
  "bundle_sha384": {{ "literal": "{digest}" }},
  "trust": {{ {trust} }},
  "writer": {{ "text": "{writer}" }}
}} }}
"#
    )
}

/// The trust members of `org-a`'s generation, each digest from its own
/// payload.
fn generation_trust(mini: &Mini) -> String {
    let digest = |kind: &str| {
        sha384_hex(
            mini,
            mini.read(&format!("conformance/payloads/org-a/{kind}.json"))
                .as_bytes(),
        )
    };
    format!(
        r#""delegation_version": {{ "integer": 4 }}, "profile_version": {{ "integer": 12 }}, "snapshot_version": {{ "integer": 9 }}, "delegation_sha384": {{ "literal": "{}", "source": "own" }}, "profile_sha384": {{ "literal": "{}", "source": "own" }}, "snapshot_sha384": {{ "literal": "{}", "source": "own" }}"#,
        digest("delegation"),
        digest("profile"),
        digest("snapshot")
    )
}

/// The recipe miniature with the generation of `org-a` and its sibling,
/// `writer` their writer, every digest computed from its source.
fn with_generation(name: &str, writer: &str) -> Mini {
    generation_over(with_recipes(name), writer)
}

fn generation_over(mini: Mini, writer: &str) -> Mini {
    let trust = generation_trust(&mini);
    for (path, sibling, bundle) in [
        (GENERATION, "org-a/generation-reversed", "org-a/bundle"),
        (
            GENERATION_REVERSED,
            "org-a/generation",
            "org-a/bundle-reversed",
        ),
    ] {
        let digest = sha384_hex(&mini, &assembled_bytes(&mini, bundle));
        mini.write(
            path,
            &generation_recipe(sibling, bundle, &digest, &trust, writer),
        );
    }
    mini
}

/// The path of the generation of `org` under the first test root, from
/// the scratch directory of `root`.
fn generation_path(root: &str, org: &str) -> String {
    let prefix = if root == "HOME" { ".local/state/" } else { "" };
    format!("{prefix}equipage/roots/{MINI_ROOT_SHA384}/orgs/{org}/generation.json")
}

/// The byte input that assembles the recipe `id`, its digest and length
/// computed from the bytes the library assembles.
fn generation_content(mini: &Mini, id: &str) -> String {
    let bytes = assembled_bytes(mini, id);
    format!(
        r#"{{ "assemble": "{id}", "sha384": "{}", "len": {} }}"#,
        sha384_hex(mini, &bytes),
        bytes.len()
    )
}

#[test]
fn a_generation_recipe_reproduces_its_fixture_and_its_digests_pass() {
    let run = with_generation("generation", "equipage-host-std 0.0.0").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(
        run.stderr.contains("; 3 template(s), 12 recipe(s), 24 signature entr(y/ies), 12 sibling(s) in the other order, "),
        "{}",
        run.stderr
    );
}

#[test]
fn a_generation_nests_its_bundle_bytes_and_their_digest() {
    let mini = with_generation("generation-nests", "equipage-host-std 0.0.0");
    let bundle = assembled_bytes(&mini, "org-a/bundle");
    let generation = String::from_utf8(assembled_bytes(&mini, "org-a/generation")).expect("UTF-8");
    let member = format!(r#","bundle":"{}","bundle_sha384":""#, b64u(&bundle));
    assert!(generation.contains(&member), "{generation}");
    let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(
            generation
                .split(r#""bundle":""#)
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .expect("the bundle member"),
        )
        .expect("strict base64url");
    assert_eq!(decoded, bundle);
    assert!(generation.contains(&format!(
        r#""bundle_sha384":"{}""#,
        sha384_hex(&mini, &bundle)
    )));
}

#[test]
fn a_bundle_sha384_off_the_nested_bytes_is_red() {
    let mini = with_generation("generation-bundle-digest", "w");
    let text = mini.read("conformance/recipes/org-a/bundle.json");
    let over_text = sha384_hex(&mini, text.as_bytes());
    let held = sha384_hex(&mini, &assembled_bytes(&mini, "org-a/bundle"));
    mini.edit(GENERATION, &held, &over_text);
    assert_eq!(
        one(&mini.check()),
        format!(
            "{GENERATION}: lint-8: /fill/bundle_sha384: the digest `{over_text}` is not the SHA-384 `{held}` of the bytes `org-a/bundle` assembles (record 0007, section 2, rule 6)"
        )
    );
}

#[test]
fn a_trust_digest_off_its_source_is_red() {
    let mini = with_generation("generation-trust-digest", "w");
    let delegation = sha384_hex(
        &mini,
        mini.read("conformance/payloads/org-a/delegation.json")
            .as_bytes(),
    );
    let profile = sha384_hex(
        &mini,
        mini.read("conformance/payloads/org-a/profile.json")
            .as_bytes(),
    );
    for path in [GENERATION, GENERATION_REVERSED] {
        mini.edit(
            path,
            &format!(r#""profile_sha384": {{ "literal": "{profile}""#),
            &format!(r#""profile_sha384": {{ "literal": "{delegation}""#),
        );
    }
    let detail = format!(
        "lint-8: /fill/trust/profile_sha384: the digest `{delegation}` is not the SHA-384 `{profile}` of the profile payload `payloads/org-a/profile.json` (record 0007, section 2, rule 6)"
    );
    assert_eq!(
        red(&mini.check()),
        [
            format!("{GENERATION_REVERSED}: {detail}"),
            format!("{GENERATION}: {detail}")
        ]
    );
}

#[test]
fn a_payload_source_that_equals_the_own_is_red() {
    let mini = with_generation("generation-source-own", "w");
    for path in [GENERATION, GENERATION_REVERSED] {
        mini.edit(
            path,
            r#""source": "own" }, "snapshot_sha384""#,
            r#""source": { "payload": "payloads/org-a/profile.json" } }, "snapshot_sha384""#,
        );
    }
    let detail = "lint-8: /fill/trust/profile_sha384: the payload `payloads/org-a/profile.json` is the profile payload of the encoded bundle: that source is `own`";
    assert_eq!(
        red(&mini.check()),
        [
            format!("{GENERATION_REVERSED}: {detail}"),
            format!("{GENERATION}: {detail}")
        ]
    );
}

#[test]
fn a_trust_digest_without_source_is_red() {
    let mini = with_generation("generation-source-absent", "w");
    let text = mini.read(GENERATION);
    let at = text
        .find(r#""snapshot_sha384""#)
        .expect("the snapshot digest");
    let source = text[at..].find(r#", "source": "own""#).expect("its source") + at;
    mini.write(
        GENERATION,
        &format!(
            "{}{}",
            &text[..source],
            &text[source + r#", "source": "own""#.len()..]
        ),
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{GENERATION}: lint-8: /fill/trust/snapshot_sha384: the digest of the snapshot payload names no `source`: it is written, `own` or a payload file, never implicit"
        )
    );
}

#[test]
fn a_writer_of_65_bytes_in_33_scalars_is_red() {
    let writer = "é".repeat(33);
    let mini = with_generation("generation-writer-bytes", &writer);
    let detail = "lint-8: /fill/writer: the text is written in 66 bytes, over its bound of 64 (record 0006, section 3)";
    assert_eq!(
        red(&mini.check()),
        [
            format!("{GENERATION_REVERSED}: {detail}"),
            format!("{GENERATION}: {detail}")
        ]
    );
}

#[test]
fn a_writer_with_a_quote_is_escaped() {
    let mini = with_generation("generation-writer-escaped", r#"a\"b\\c\u0001"#);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    let generation = String::from_utf8(assembled_bytes(&mini, "org-a/generation")).expect("UTF-8");
    assert!(
        generation.ends_with(r#","writer":"a\"b\\c\u0001"}"#),
        "{generation}"
    );
}

#[test]
fn a_generation_view_outside_its_schema_is_red() {
    let mini = with_generation("generation-view", "w");
    for path in [GENERATION, GENERATION_REVERSED] {
        mini.edit(
            path,
            r#""org": { "text": "org-a" }"#,
            r#""org": { "text": "Org-A" }"#,
        );
    }
    let detail = "lint-8: the document the recipe writes fails `urn:equipage:contract:generation-file:1` at `/org`: `pattern`: the string does not match `^[a-z0-9]([a-z0-9-]*[a-z0-9])?$`";
    assert_eq!(
        red(&mini.check()),
        [
            format!("{GENERATION_REVERSED}: {detail}"),
            format!("{GENERATION}: {detail}")
        ]
    );
}

// The content of a tree entry by its form, and its key (record 0007,
// section 3, rule 2, rows "Bytes" and "Tree and environment", as the owner's
// answer on the plan of #142 amends them): lint rule 1.

const LONE: &str = "conformance/vectors/endpoint.canonical/basic/p.json";

/// A lone vector whose environment is `environment` and whose starting
/// tree holds `entries`.
fn tree_vector(mini: &Mini, environment: &str, entries: &str) {
    lone_vector(
        mini,
        &format!(
            r#""environment": {environment},
  "tree": [ {entries} ],
  "input": {{ "endpoint": "https://a.example/v1" }}, "expect": {{ "outcome": "accepted" }}"#
        ),
    );
}

#[test]
fn a_tree_of_empty_files_and_directories_under_the_base_passes() {
    let mini = Mini::new("tree-clean");
    let lock = generation_path("HOME", "org-a").replace("generation.json", "lock");
    tree_vector(
        &mini,
        r#"{ "HOME": "scratch", "XDG_STATE_HOME": "unset" }"#,
        &format!(
            r#"{{ "root": "HOME", "path": ".", "type": "directory", "mode": "0770" }}, {{ "root": "HOME", "path": ".local", "type": "directory", "mode": "0700" }}, {{ "root": "HOME", "path": "{lock}", "type": "file", "mode": "0600", "content": {{ "empty": true }} }}"#
        ),
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn b64u_in_a_tree_entry_of_an_ignored_name_is_red() {
    let mini = Mini::new("tree-b64u");
    tree_vector(
        &mini,
        r#"{ "HOME": "scratch" }"#,
        r#"{ "root": "HOME", "path": "notes.txt", "type": "file", "mode": "0600", "content": { "b64u": "AAAA" } }"#,
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{LONE}: lint-1: /tree/0: `oneOf`: the value matches 0 of the 3 branches, not one (0 more through `unset`)"
        )
    );
}

#[test]
fn a_file_at_a_lock_key_is_red() {
    let mini = Mini::new("tree-file-lock");
    copy_into(
        &mini,
        "crates/equipage-contract/schemas/generation-file.schema.json",
    );
    mini.write("conformance/payloads/state/seed.json", "{}\n");
    let lock = generation_path("HOME", "org-a").replace("generation.json", "lock");
    tree_vector(
        &mini,
        r#"{ "HOME": "scratch" }"#,
        &format!(
            r#"{{ "root": "HOME", "path": "{lock}", "type": "file", "mode": "0600", "content": {{ "file": "payloads/state/seed.json" }} }}"#
        ),
    );
    mini.edit(
        LONE,
        "\"mutations\": [],",
        "\"mutations\": [], \"clear\": [{ \"file\": \"payloads/state/seed.json\", \"schema\": \"urn:equipage:contract:generation-file:1\" }],",
    );
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!(
            "{LONE}: lint-1: /tree/0/content/file: `HOME` and `{lock}` are no generation or orphan key under the base: a seed stands there alone, and any other file is `empty`"
        )),
        "{lines:#?}"
    );
}

#[test]
fn two_entries_of_one_key_are_red() {
    let mini = Mini::new("tree-one-key");
    tree_vector(
        &mini,
        r#"{ "HOME": "scratch", "XDG_STATE_HOME": "scratch" }"#,
        r#"{ "root": "HOME", "path": "equipage", "type": "directory", "mode": "0700" }, { "root": "XDG_STATE_HOME", "path": "equipage", "type": "directory", "mode": "0700" }, { "root": "HOME", "path": "equipage", "type": "file", "mode": "0600", "content": { "empty": true } }"#,
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{LONE}: lint-1: /tree/2/path: `HOME` and `equipage` are the key of an entry before it: two entries of one tree never name one file"
        )
    );
}

#[test]
fn an_entry_under_a_variable_that_is_not_scratch_is_red() {
    let mini = Mini::new("tree-root-scratch");
    tree_vector(
        &mini,
        r#"{ "HOME": "scratch", "XDG_STATE_HOME": "relative" }"#,
        r#"{ "root": "XDG_STATE_HOME", "path": "equipage", "type": "directory", "mode": "0700" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{LONE}: lint-1: /tree/0/root: `XDG_STATE_HOME` is `relative` in the environment: an entry lies under a variable whose value is `scratch`"
        )
    );
}

#[test]
fn an_entry_below_a_file_is_red() {
    let mini = Mini::new("tree-below-file");
    tree_vector(
        &mini,
        r#"{ "HOME": "scratch" }"#,
        r#"{ "root": "HOME", "path": "a", "type": "file", "mode": "0600", "content": { "empty": true } }, { "root": "HOME", "path": "a/b", "type": "directory", "mode": "0700" }"#,
    );
    assert_eq!(
        one(&mini.check()),
        format!("{LONE}: lint-1: /tree/1/path: `a/b` lies below `a`, a file of the same root")
    );
}

/// The recipe miniature with the generation of `org-a`, whose expected
/// tree, the output of a lone vector, holds `content` at its generation
/// key.
fn expected_generation(mini: &Mini, content: &str) {
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    lone_vector(
        mini,
        &format!(
            r#""environment": {{ "HOME": "scratch" }},
  "input": {{ "endpoint": "https://a.example/v1" }}, "expect": {{ "outcome": "accepted", "tree": [ {{ "root": "HOME", "path": "{}", "type": "file", "mode": "0600", "content": {content} }} ] }}"#,
            generation_path("HOME", "org-a")
        ),
    );
}

#[test]
fn an_expected_generation_the_tree_before_does_not_hold_is_red() {
    // The endpoint operation is not a writer.
    let mini = with_generation("tree-generation", "w");
    let content = generation_content(&mini, "org-a/generation");
    expected_generation(&mini, &content);
    assert_eq!(
        one(&mini.check()),
        format!(
            "{LONE}: lint-9: /expect/tree: the entry `HOME` `{}` is in no entry of the empty tree: this entry must be preserved",
            generation_path("HOME", "org-a")
        )
    );
}

#[test]
fn a_recipe_of_another_template_in_a_tree_is_red() {
    let mini = with_generation("tree-envelope", "w");
    let golden = golden_content(&mini);
    expected_generation(&mini, &golden);
    let lines = red(&mini.check());
    let line = format!(
        "{LONE}: lint-1: /expect/tree/0/content/assemble: `golden/envelope` fills `envelope/1`: a tree holds a generation file assembled from `generation/1` alone"
    );
    assert!(lines.contains(&line), "{lines:#?}");
}

#[test]
fn a_pinned_generation_recipe_is_red() {
    // Pinned outside any tree: the golden envelope alone pins its bytes.
    let mini = with_generation("pinned-generation", "w");
    let bytes = assembled_bytes(&mini, "org-a/generation");
    mini.write(
        "conformance/keys/test/golden/generation.bytes",
        std::str::from_utf8(&bytes).expect("UTF-8"),
    );
    mini.edit(
        GENERATION,
        "\"template\": \"generation/1\",",
        "\"template\": \"generation/1\", \"pinned\": \"keys/test/golden/generation.bytes\",",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{GENERATION}: lint-8: /pinned: `golden/envelope` is the one recipe that pins its bytes"
        )
    );
}

#[test]
fn a_pinned_envelope_nested_in_a_tree_is_red() {
    // The golden envelope, pinned by right, reached by a generation in a
    // tree through the bundle it fills.
    let mini = with_generation("pinned-nested", "w");
    for (bundle, profile, sibling) in [
        ("bundle", "golden/envelope", "bundle-golden-reversed"),
        (
            "bundle-reversed",
            "golden/envelope-reversed",
            "bundle-golden",
        ),
    ] {
        let text = mini.read(&format!("conformance/recipes/org-a/{bundle}.json"));
        let profile_at = text.find("\"profile\"").expect("the profile");
        let start = profile_at
            + text[profile_at..]
                .find("\"recipe\": \"")
                .expect("its recipe")
            + 11;
        let end = start + text[start..].find('"').expect("its end");
        let text = format!("{}{profile}{}", &text[..start], &text[end..]);
        let text = text.replacen(
            &format!(
                "\"permutation_of\": \"org-a/{}\"",
                if bundle == "bundle" {
                    "bundle-reversed"
                } else {
                    "bundle"
                }
            ),
            &format!("\"permutation_of\": \"org-a/{sibling}\""),
            1,
        );
        mini.write(
            &format!(
                "conformance/recipes/org-a/{}.json",
                bundle.replace("bundle", "bundle-golden")
            ),
            &text,
        );
    }
    let trust = generation_trust(&mini);
    for (name, sibling, bundle) in [
        (
            "generation-golden",
            "org-a/generation-golden-reversed",
            "org-a/bundle-golden",
        ),
        (
            "generation-golden-reversed",
            "org-a/generation-golden",
            "org-a/bundle-golden-reversed",
        ),
    ] {
        let digest = sha384_hex(&mini, &assembled_bytes(&mini, bundle));
        mini.write(
            &format!("conformance/recipes/org-a/{name}.json"),
            &generation_recipe(sibling, bundle, &digest, &trust, "w")
                .replace("\"source\": \"own\" }, \"snapshot_sha384\"", "\"source\": { \"payload\": \"payloads/golden/envelope.json\" } }, \"snapshot_sha384\""),
        );
    }
    let content = generation_content(&mini, "org-a/generation-golden");
    expected_generation(&mini, &content);
    let lines = red(&mini.check());
    assert!(
        lines.contains(&format!("{LONE}: lint-1: /expect/tree/0/content/assemble: `org-a/generation-golden` reaches `golden/envelope`, which holds `pinned`: every recipe a tree reaches is standard and unpinned")),
        "{lines:#?}"
    );
}

// The recipe of an expected tree (#121), witnessed on the tree path itself:
// a generation recipe at a generation key of an expected tree, the vector's
// own or a step's. The tests above witness the same rules on the byte place
// `held` of an expectation; these keep the tree path seen red.

/// The expected tree, at the generation key of `org-a`, holding `content`.
fn generation_tree(content: &str) -> String {
    format!(
        r#"[ {{ "root": "HOME", "path": "{}", "type": "file", "mode": "0600", "content": {content} }} ]"#,
        generation_path("HOME", "org-a")
    )
}

/// The members of a vector of `form` ([`EXPECT_TREE_FORMS`]) whose input
/// is `input` and whose starting and expected trees hold `content` unchanged.
fn tree_operation(form: &str, input: &str, outcome: &str, content: &str) -> String {
    let expect = format!(
        r#"{{ "outcome": "{outcome}", "tree": {} }}"#,
        generation_tree(content)
    );
    let operation = if form == "steps" {
        format!(
            r#""steps": [ {{ "operation": "endpoint.canonical", "input": {input}, "expect": {expect} }} ]"#
        )
    } else {
        format!("\"input\": {input},\n  \"expect\": {expect}")
    };
    format!(
        "\"environment\": {{ \"HOME\": \"scratch\" }},\n  \"tree\": {},\n  {operation}",
        generation_tree(content)
    )
}

/// Writes `<form>.json`, a positive vector whose expected tree holds
/// `content` at the generation key of `org-a`.
fn generation_tree_vector(mini: &Mini, form: &str, content: &str) {
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    mini.write(
        &format!("{VECTOR_DIR}/{form}.json"),
        &vector(
            form,
            "positive",
            "semantic",
            "null",
            &format!(
                "\"mutations\": [],\n  {}",
                tree_operation(
                    form,
                    r#"{ "endpoint": "https://a.example/v1" }"#,
                    "accepted",
                    content
                )
            ),
        ),
    );
}

#[test]
fn a_generation_left_in_place_is_held_to_its_bytes_beside_its_sibling() {
    // Ten signature entries in the starting tree: the sibling holds the
    // sibling generation, before and after, in either form; the digest and
    // length hold, and the two `expect` differ at that content alone.
    for (form, _) in EXPECT_TREE_FORMS {
        let mini = with_generation(&format!("tree-121-valid-{form}"), "w");
        let mine = generation_content(&mini, "org-a/generation");
        let theirs = generation_content(&mini, "org-a/generation-reversed");
        generation_tree_siblings(&mini, form, &mine, &theirs);
        let run = mini.check();
        assert_eq!(run.code, Some(0), "{form}: {}{}", run.stdout, run.stderr);
    }
}

#[test]
fn an_expected_tree_that_names_no_generation_recipe_is_red() {
    let zeros = "0".repeat(96);
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = with_generation(&format!("tree-121-no-recipe-{form}"), "w");
        generation_tree_vector(
            &mini,
            form,
            &format!(r#"{{ "assemble": "no-such-recipe", "sha384": "{zeros}", "len": 60 }}"#),
        );
        let lines = red(&mini.check());
        let line = format!(
            "{VECTOR_DIR}/{form}.json: lint-8: {prefix}/expect/tree/0/content/assemble: `no-such-recipe` is no recipe"
        );
        assert!(lines.contains(&line), "{lines:#?}");
    }
}

#[test]
fn an_expected_tree_off_its_generation_length_or_digest_is_red() {
    let zeros = "0".repeat(96);
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = with_generation(&format!("tree-121-length-{form}"), "w");
        let content = generation_content(&mini, "org-a/generation");
        let len = assembled_bytes(&mini, "org-a/generation").len();
        generation_tree_vector(
            &mini,
            form,
            &content.replace(&format!("\"len\": {len}"), &format!("\"len\": {}", len + 1)),
        );
        let lines = red(&mini.check());
        let line = format!(
            "{VECTOR_DIR}/{form}.json: lint-8: {prefix}/expect/tree/0/content/len: `org-a/generation` assembles {len} bytes"
        );
        assert!(lines.contains(&line), "{lines:#?}");
        let mini = with_generation(&format!("tree-121-digest-{form}"), "w");
        let digest = sha384_hex(&mini, &assembled_bytes(&mini, "org-a/generation"));
        generation_tree_vector(&mini, form, &content.replace(&digest, &zeros));
        let lines = red(&mini.check());
        let line = format!(
            "{VECTOR_DIR}/{form}.json: lint-8: {prefix}/expect/tree/0/content/sha384: `org-a/generation` assembles bytes of SHA-384 `{digest}`"
        );
        assert!(lines.contains(&line), "{lines:#?}");
    }
}

/// Writes `pair.json` and `pair-reversed.json`, siblings in the other order
/// by their golden key, whose expected trees hold `mine` and `theirs`.
fn generation_tree_siblings(mini: &Mini, form: &str, mine: &str, theirs: &str) {
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let golden = golden_content(mini);
    let reversed = reversed_golden_key(mini);
    for (name, other, key, content) in [
        ("pair", "pair-reversed", &golden, mine),
        ("pair-reversed", "pair", &reversed, theirs),
    ] {
        let input = format!(r#"{{ "endpoint": "https://a.example/v1", "key": {key} }}"#);
        mini.write(
            &format!("{VECTOR_DIR}/{name}.json"),
            &vector(
                name,
                "positive",
                "semantic",
                "null",
                &format!(
                    "\"mutations\": [],\n  {},\n  \"permutation_of\": \"endpoint/basic/{other}\"",
                    tree_operation(form, &input, "accepted", content)
                ),
            ),
        );
    }
}

#[test]
fn siblings_that_expect_the_same_generation_in_their_tree_are_red() {
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = with_generation(&format!("tree-121-same-{form}"), "w");
        let content = generation_content(&mini, "org-a/generation");
        generation_tree_siblings(&mini, form, &content, &content);
        let lines = red(&mini.check());
        for name in ["pair-reversed", "pair"] {
            let line = format!(
                "{VECTOR_DIR}/{name}.json: lint-7: /permutation_of: at `{prefix}/expect/tree/0/content`, `org-a/generation` holds 10 signature entries, and the sibling's `org-a/generation` is not its sibling in the other order"
            );
            assert!(lines.contains(&line), "{form}: {lines:#?}");
        }
    }
}

#[test]
fn siblings_whose_generations_differ_in_mode_are_red() {
    // Each leaves its own generation in place, in the other order; the
    // entries' modes differ, which no order of an input changes.
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = with_generation(&format!("tree-121-paired-{form}"), "w");
        let mine = generation_content(&mini, "org-a/generation");
        let theirs = generation_content(&mini, "org-a/generation-reversed");
        generation_tree_siblings(&mini, form, &mine, &theirs);
        let file = format!("{VECTOR_DIR}/pair-reversed.json");
        mini.write(
            &file,
            &mini
                .read(&file)
                .replace("\"mode\": \"0600\"", "\"mode\": \"0666\""),
        );
        let key = generation_path("HOME", "org-a");
        assert_eq!(
            red(&mini.check()),
            [("pair-reversed", "pair"), ("pair", "pair-reversed")].map(|(name, other)| format!(
                "{VECTOR_DIR}/{name}.json: lint-7: /permutation_of: `endpoint/basic/{other}` holds another `expect` at `{prefix}/expect/tree`: the entry `HOME` `{key}` differs in its type, mode or link target"
            )),
            "{form}"
        );
    }
}

#[test]
fn siblings_whose_expected_trees_hold_a_generation_and_an_empty_file_are_red() {
    for (form, _) in EXPECT_TREE_FORMS {
        let mini = with_generation(&format!("tree-121-places-{form}"), "w");
        let content = generation_content(&mini, "org-a/generation");
        generation_tree_siblings(&mini, form, &content, r#"{ "empty": true }"#);
        let places: Vec<String> = red(&mini.check())
            .into_iter()
            .filter(|line| line.contains("at other places"))
            .collect();
        assert_eq!(
            places,
            [("pair-reversed", "pair"), ("pair", "pair-reversed")].map(|(name, other)| format!(
                "{VECTOR_DIR}/{name}.json: lint-7: /permutation_of: `endpoint/basic/{other}` assembles its recipes at other places: a sibling assembles at the same places"
            )),
            "{form}"
        );
    }
}

/// The findings of `org-a/profile`, signed by `org-a-signer-1`, once that
/// key is held for `endpoint/basic/semantic`.
fn held_profile_lines(mini: &Mini) -> Vec<String> {
    mini.edit(
        "conformance/keys/test/manifest.json",
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": null,"#,
        r#"{ "id": "org-a-signer-1", "issuer": { "org": "org-a" }, "held_for": "endpoint/basic/semantic","#,
    );
    red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with("conformance/recipes/org-a/profile.json: "))
        .collect()
}

/// `semantic.json` with the environment and an expected tree holding the
/// generation of `org-a`.
fn semantic_with_generation_tree(mini: &Mini) -> String {
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let tree = generation_tree(&generation_content(mini, "org-a/generation"));
    mini.edit(
        SEMANTIC_FILE,
        "\"environment\": { \"LANG\": \"unset\" }",
        "\"environment\": { \"LANG\": \"unset\", \"HOME\": \"scratch\" }",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"expect\": { \"outcome\": \"refused\" }",
        &format!("\"expect\": {{ \"outcome\": \"refused\", \"tree\": {tree} }}"),
    );
    tree
}

#[test]
fn a_held_key_in_the_expected_generation_tree_of_its_negative_alone_is_red() {
    let mini = with_generation("tree-121-held", "w");
    semantic_with_generation_tree(&mini);
    let lines = held_profile_lines(&mini);
    assert!(!lines.is_empty());
    assert!(
        lines.iter().all(|line| line.ends_with("`org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `org-a/profile` is no recipe that vector or its sibling in the other order assembles")),
        "{lines:#?}"
    );
}

#[test]
fn a_held_key_in_the_expected_generation_tree_of_another_vector_is_red() {
    let mini = with_generation("tree-121-held-foreign", "w");
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    let tree = generation_tree(&generation_content(&mini, "org-a/generation"));
    // `provisional`, a vector the key is not held for, expects the
    // generation in its tree.
    mini.edit(
        &format!("{VECTOR_DIR}/provisional.json"),
        "\"expect\": { \"outcome\": \"accepted\", \"canonical\": \"unset\" }",
        &format!("\"environment\": {{ \"HOME\": \"scratch\" }}, \"expect\": {{ \"outcome\": \"accepted\", \"canonical\": \"unset\", \"tree\": {tree} }}"),
    );
    let lines = held_profile_lines(&mini);
    for entry in [0, 1] {
        let line = format!(
            "conformance/recipes/org-a/profile.json: lint-8: /fill/signatures/{entry}/signature: `org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `endpoint/basic/provisional` assembles `org-a/profile` too"
        );
        assert!(lines.contains(&line), "{lines:#?}");
    }
}

#[test]
fn a_held_key_in_the_expected_generation_trees_of_its_negative_and_its_sibling_alone_is_red() {
    let mini = with_generation("tree-121-held-siblings", "w");
    let tree = semantic_with_generation_tree(&mini);
    mini.edit(
        SEMANTIC_FILE,
        "\"seen_red\": null,",
        "\"seen_red\": null, \"permutation_of\": \"endpoint/basic/pair-reversed\",",
    );
    mini.write(
        &format!("{VECTOR_DIR}/pair-reversed.json"),
        &vector(
            "pair-reversed",
            "positive",
            "semantic",
            "null",
            &format!(
                "\"mutations\": [],\n  \"environment\": {{ \"HOME\": \"scratch\" }},\n  \"input\": {{ \"endpoint\": \"https://a.example/v1\" }},\n  \"expect\": {{ \"outcome\": \"accepted\", \"tree\": {tree} }},\n  \"permutation_of\": \"endpoint/basic/semantic\""
            ),
        ),
    );
    let lines = held_profile_lines(&mini);
    assert!(!lines.is_empty());
    assert!(
        lines.iter().all(|line| line.ends_with("`org-a-signer-1` is held for `endpoint/basic/semantic` alone, and `org-a/profile` is no recipe that vector or its sibling in the other order assembles")),
        "{lines:#?}"
    );
}

#[test]
fn a_bound_at_an_expected_tree_is_red() {
    for (form, prefix) in EXPECT_TREE_FORMS {
        let mini = with_generation(&format!("tree-121-bound-{form}"), "w");
        let content = generation_content(&mini, "org-a/generation");
        generation_tree_vector(&mini, form, &content);
        let at = format!("{prefix}/expect/tree/0/content");
        mini.edit(
            &format!("{VECTOR_DIR}/{form}.json"),
            "\"mutations\": [],",
            &format!("\"mutations\": [],\n  \"bound\": {{ \"constant\": \"generation_writer_max_bytes\", \"offset\": 0, \"at\": \"{at}\" }},"),
        );
        mini.edit(
            &format!("{VECTOR_DIR}/{form}.json"),
            "\"kind\": \"positive\"",
            "\"kind\": \"limit\"",
        );
        // Lint rule 12 measures the assembled place against the constant
        // too; rule 9 alone says a bound never names an expectation.
        let line = format!(
            "{VECTOR_DIR}/{form}.json: lint-9: /bound/at: `{at}` is no place of the input of the vector or of a step, and no padded generation file of the starting tree"
        );
        let lines = red(&mini.check());
        assert!(lines.contains(&line), "{lines:#?}");
    }
}

// `bundle_sha384` derived from the bytes a recipe assembles (record 0007,
// section 2, rule 6, as the owner's answer on the plan of #142 amends it):
// a read carries the stored bundle's digest at `/expect/generation`.

const READ_FILE: &str = "conformance/vectors/state.read/digest/read.json";

const READ_REVERSED: &str = "conformance/vectors/state.read/digest/read-reversed.json";

/// The recipe miniature with the generation of `org-a`, the schemas a
/// vector of `state/read` reaches, and `read.json`, a read whose starting
/// and expected trees hold that generation and whose expectation is
/// `expect` (with `TREE` for that tree) besides `members`; and
/// `read-reversed.json`, its sibling in the other order, which holds the
/// sibling generation and the digest of its bundle where `read` holds the
/// digest of the generation's.
fn with_read(name: &str, expect: &str, members: &str) -> Mini {
    with_read_form(name, expect, members, false)
}

/// `with_read`, the read as one step of each sibling when `step`: the
/// vector keeps its operation, and the step holds the input and the
/// expectation.
fn with_read_form(name: &str, expect: &str, members: &str, step: bool) -> Mini {
    let mini = with_generation(name, "w");
    copy_into(&mini, "conformance/format/host-operations.schema.json");
    copy_into(&mini, "conformance/format/operations/state/read");
    copy_into(&mini, "crates/equipage-contract/schemas");
    let forward = sha384_hex(&mini, &assembled_bytes(&mini, "org-a/bundle"));
    let backward = sha384_hex(&mini, &assembled_bytes(&mini, "org-a/bundle-reversed"));
    for (file, id, other, recipe) in [
        (READ_FILE, "read", "read-reversed", "org-a/generation"),
        (
            READ_REVERSED,
            "read-reversed",
            "read",
            "org-a/generation-reversed",
        ),
    ] {
        let tree = generation_tree(&generation_content(&mini, recipe));
        let mut expect = expect.replace("TREE", &tree);
        if id == "read-reversed" {
            expect = expect.replace(&forward, &backward);
        }
        let input =
            r#"{ "organisation": "org-a", "applied": null, "time": "2027-01-01T00:00:00Z" }"#;
        let run = if step {
            format!(
                r#""steps": [ {{ "operation": "state/read", "input": {input}, "expect": {expect} }} ]"#
            )
        } else {
            format!(
                r#""input": {input},
  "expect": {expect}"#
            )
        };
        mini.write(
            file,
            &format!(
                r#"{{
  "vector_format": 1, "id": "state.read/digest/{id}", "kind": "positive",
  "operation": "state/read", "layer": "state",
  "rules": ["0006#6.2"], "coverage": [], "provisional": null, "requires": ["time"],
  "build": "test-root-1", "seen_red": null, "mutations": [],
  "environment": {{ "HOME": "scratch" }},
  "tree": {tree},
  {run},
  "permutation_of": "state.read/digest/{other}"{members}
}}
"#
            ),
        );
    }
    mini
}

// A stored generation brought to its bound by spaces (record 0007, section
// 3, rule 2, row "Bytes", as the owner's answer on the plan of #60 amends
// it).

const OVER_FILE: &str = "conformance/vectors/state.read/digest/over.json";
const OVER_REVERSED: &str = "conformance/vectors/state.read/digest/over-reversed.json";
const OVER_SHARD: &str = "conformance/mutations/state/read/size.json";

/// The content of the generation `recipe` followed by `spaces` spaces.
fn padded_content(mini: &Mini, recipe: &str, spaces: usize) -> String {
    let mut bytes = assembled_bytes(mini, recipe);
    bytes.resize(bytes.len() + spaces, b' ');
    format!(
        r#"{{ "assemble": "{recipe}", "sha384": "{}", "len": {}, "padding": {spaces} }}"#,
        sha384_hex(mini, &bytes),
        bytes.len()
    )
}

/// The spaces that bring the generation `recipe` to its bound.
fn spaces_to_bound(mini: &Mini, recipe: &str) -> usize {
    262_144 - assembled_bytes(mini, recipe).len()
}

/// The read miniature with its generation at the bound, in both orders, and
/// `over`, its negative one space above, in both orders too.
fn with_sizes(name: &str) -> Mini {
    let digest = nested_digest(&format!("{name}-digest"));
    let probe = with_generation(&format!("{name}-probe"), "w");
    let mini = with_read(name, &read_expect(&probe, &digest), DERIVED_NESTED);
    for (file, over, order, other) in [
        (READ_FILE, OVER_FILE, "", "-reversed"),
        (READ_REVERSED, OVER_REVERSED, "-reversed", ""),
    ] {
        let recipe = format!("org-a/generation{order}");
        let spaces = spaces_to_bound(&mini, &recipe);
        let bound = |offset: usize| {
            format!(
                "\"mutations\": [],\n  \"bound\": {{ \"constant\": \"generation_file_max_bytes\", \"offset\": {offset}, \"at\": \"/tree/0/content\" }},"
            )
        };
        let plain = mini.read(file);
        let held = generation_content(&mini, &recipe);
        assert_eq!(plain.matches(&held).count(), 2);
        mini.write(
            file,
            &plain
                .replace(&held, &padded_content(&mini, &recipe, spaces))
                .replacen("\"mutations\": [],", &bound(0), 1),
        );
        let (start, rest) = plain.split_once("\"expect\": ").expect("an expectation");
        let (_, tail) = rest
            .split_once(",\n  \"permutation_of\"")
            .expect("a sibling");
        let (_, derived) = tail.split_once('"').expect("the sibling's name");
        assert!(derived.contains("\"derived\""), "{derived}");
        let tree = generation_tree(&held);
        let refused = format!(
            r#"{{ "outcome": "refused", "code": "document_too_large", "document": null, "signer": null, "detail": null, "tree": {tree} }}"#
        );
        let negative = format!(
            r#"{start}"expect": {refused},
  "permutation_of": "state.read/digest/over{other}",
  "twin": {{ "of": "state.read/digest/read{order}", "change": {{ "op": "member-set", "at": "/tree/0/content/padding", "value": {} }}, "follows": ["digest-recomputed", "length-updated"] }}
}}
"#,
            spaces + 1
        );
        mini.write(
            over,
            &negative
                .replace(&held, &padded_content(&mini, &recipe, spaces + 1))
                .replacen(
                    &format!("\"id\": \"state.read/digest/read{order}\""),
                    &format!("\"id\": \"state.read/digest/over{order}\""),
                    1,
                )
                .replacen("\"kind\": \"positive\"", "\"kind\": \"negative\"", 1)
                .replacen(
                    "\"mutations\": [],",
                    &bound(1).replacen("[]", "[\"M-mini-size\"]", 1),
                    1,
                ),
        );
    }
    mini.write(
        OVER_SHARD,
        r#"{ "mutations_format": 1, "entries": [
  { "id": "M-mini-size", "record_mutation": null, "forbidden": "a file read past its bound", "reddens": ["state.read/digest/over", "state.read/digest/over-reversed"] }
] }
"#,
    );
    mini
}

/// The findings on `file` once `edit` has rewritten each of `files`.
fn size_lines(
    name: &str,
    files: &[&str],
    file: &str,
    edit: impl Fn(&Mini, &str) -> String,
) -> Vec<String> {
    let mini = with_sizes(name);
    for path in files {
        let text = edit(&mini, &mini.read(path));
        mini.write(path, &text);
    }
    red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with(&format!("{file}: ")))
        .collect()
}

#[test]
fn a_generation_padded_to_its_bound_beside_one_space_more_passes() {
    let run = with_sizes("size-bound").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains("4 bound(s) measured"), "{}", run.stderr);
}

#[test]
fn the_digest_and_the_length_of_a_padded_generation_hold_its_spaces() {
    let mini = with_sizes("size-spaces");
    let bytes = assembled_bytes(&mini, "org-a/generation");
    let digest = sha384_hex(&mini, &bytes);
    let lines = size_lines("size-spaces-off", &[READ_FILE], READ_FILE, |mini, text| {
        let spaces = spaces_to_bound(mini, "org-a/generation");
        let padded = padded_content(mini, "org-a/generation", spaces);
        text.replace(
            &padded,
            &format!(
                r#"{{ "assemble": "org-a/generation", "sha384": "{digest}", "len": {}, "padding": {spaces} }}"#,
                bytes.len()
            ),
        )
    });
    for at in ["/tree/0/content", "/expect/tree/0/content"] {
        for start in [
            format!(
                "{READ_FILE}: lint-8: {at}/len: `org-a/generation` assembles 262144 bytes, its padding of "
            ),
            format!(
                "{READ_FILE}: lint-8: {at}/sha384: `org-a/generation` assembles bytes of SHA-384 "
            ),
        ] {
            assert!(
                lines.iter().any(|line| line.starts_with(&start)),
                "{start}: {lines:#?}"
            );
        }
    }
}

#[test]
fn a_padding_off_the_measured_entry_is_red() {
    let unbound = |_: &Mini, text: &str| {
        let start = text.find("\n  \"bound\"").expect("a bound");
        let end = start + 1 + text[start + 1..].find('\n').expect("a line");
        format!("{}{}", &text[..start], &text[end..])
    };
    let lines = size_lines("size-unbound", &[READ_FILE], READ_FILE, unbound);
    assert_eq!(
        lines,
        [format!(
            "{READ_FILE}: lint-1: /tree/0/content/padding: a generation file is padded only at the entry the vector's `bound` measures, and the vector declares no `bound`"
        )]
    );
}

#[test]
fn a_padding_at_a_file_no_reader_opens_is_red() {
    // The bound is the one of a stored generation: an orphan and a file of
    // another name are never read, whatever their size.
    for (case, name) in [("orphan", "generation.json.tmp"), ("foreign", "other.json")] {
        let lines = size_lines(
            &format!("size-{case}"),
            &[READ_FILE],
            READ_FILE,
            |_, text| text.replace("/generation.json\"", &format!("/{name}\"")),
        );
        let line = format!(
            "{READ_FILE}: lint-9: /bound/at: `/tree/0/content` is no place of the input of the vector or of a step, and no padded generation file of the starting tree"
        );
        assert!(lines.contains(&line), "{case}: {lines:#?}");
    }
}

#[test]
fn a_bound_at_a_generation_without_padding_is_red() {
    let lines = size_lines("size-plain", &[READ_FILE], READ_FILE, |mini, text| {
        let spaces = spaces_to_bound(mini, "org-a/generation");
        text.replace(
            &padded_content(mini, "org-a/generation", spaces),
            &generation_content(mini, "org-a/generation"),
        )
    });
    let line = format!(
        "{READ_FILE}: lint-9: /bound/at: `/tree/0/content` is no place of the input of the vector or of a step, and no padded generation file of the starting tree"
    );
    assert!(lines.contains(&line), "{lines:#?}");
}

#[test]
fn a_bound_at_a_padded_generation_of_an_expected_tree_is_red() {
    // An expectation is compared, never built: the padding it holds measures
    // nothing, and that of the starting tree stands at no measured entry.
    let lines = size_lines("size-expected-bound", &[READ_FILE], READ_FILE, |_, text| {
        text.replace(
            "\"at\": \"/tree/0/content\"",
            "\"at\": \"/expect/tree/0/content\"",
        )
    });
    assert_eq!(
        lines,
        [
            format!(
                "{READ_FILE}: lint-1: /tree/0/content/padding: a generation file is padded only at the entry the vector's `bound` measures, which is `/expect/tree/0/content`"
            ),
            format!(
                "{READ_FILE}: lint-9: /bound/at: `/expect/tree/0/content` is no place of the input of the vector or of a step, and no padded generation file of the starting tree"
            ),
        ]
    );
}

#[test]
fn a_padding_that_leaves_an_expected_tree_is_red() {
    let lines = size_lines("size-expected", &[READ_FILE], READ_FILE, |mini, text| {
        let spaces = spaces_to_bound(mini, "org-a/generation");
        let (start, end) = text.split_once("\"expect\"").expect("an expectation");
        format!(
            "{start}\"expect\"{}",
            end.replace(
                &padded_content(mini, "org-a/generation", spaces),
                &generation_content(mini, "org-a/generation"),
            )
        )
    });
    assert!(
        lines.iter().any(|line| line.starts_with(&format!(
            "{READ_FILE}: lint-9: /expect/tree: the entry `HOME` "
        )) && line
            .ends_with("is not the entry of the same key in /tree: this entry must be preserved")),
        "{lines:#?}"
    );
}

#[test]
fn two_orders_padded_by_other_counts_are_red() {
    let lines = size_lines("size-orders", &[OVER_REVERSED], OVER_FILE, |mini, text| {
        let spaces = spaces_to_bound(mini, "org-a/generation-reversed");
        text.replace(
            &padded_content(mini, "org-a/generation-reversed", spaces + 1),
            &padded_content(mini, "org-a/generation-reversed", spaces + 2),
        )
    });
    assert_eq!(
        lines,
        ["/expect/tree/0/content", "/tree/0/content"].map(|at| format!(
            "{OVER_FILE}: lint-7: /permutation_of: at `{at}`, `state.read/digest/over-reversed` pads its generation by another count: the two orders of one file have one size"
        ))
    );
}

#[test]
fn two_orders_of_a_replaced_generation_padded_by_other_counts_are_red() {
    // The publication replaces the padded generation: no expected tree holds
    // a count.
    let mini = publication_pair(
        "size-orders-replaced",
        "published",
        false,
        "GlberfoLO",
        "GlberfoLO",
    );
    for (file, recipe, spaces) in [
        (IMPORT_FILE, "org-a/generation", 1),
        (IMPORT_REVERSED, "org-a/generation-reversed", 2),
    ] {
        let text = mini.read(file);
        let (start, expected) = text.split_once("\"expect\": ").expect("an expectation");
        let held = generation_content(&mini, recipe);
        assert_eq!(start.matches(&held).count(), 1);
        let padded = start.replace(&held, &padded_content(&mini, recipe, spaces));
        let offset = (assembled_bytes(&mini, recipe).len() + spaces) as i64 - 262_144;
        let bound = format!(
            "\"mutations\": [],\n  \"bound\": {{ \"constant\": \"generation_file_max_bytes\", \"offset\": {offset}, \"at\": \"/tree/0/content\" }},"
        );
        mini.write(
            file,
            &format!(
                "{}\"expect\": {expected}",
                padded.replacen("\"mutations\": [],", &bound, 1)
            ),
        );
    }
    assert_eq!(
        red(&mini.check()),
        [
            (IMPORT_REVERSED, "unchanged"),
            (IMPORT_FILE, "unchanged-reversed"),
        ]
        .map(|(file, other)| format!(
            "{file}: lint-7: /permutation_of: at `/tree/0/content`, `state.import/unchanged/{other}` pads its generation by another count: the two orders of one file have one size"
        ))
    );
}

#[test]
fn a_twin_of_a_padded_generation_changes_the_count_alone() {
    let mini = with_sizes("size-follows");
    let twin = "\"follows\": [\"digest-recomputed\", \"length-updated\"]";
    for (follows, missing) in [
        ("\"follows\": [\"length-updated\"]", "sha384"),
        ("\"follows\": [\"digest-recomputed\"]", "len"),
    ] {
        mini.edit(OVER_FILE, twin, follows);
        assert_eq!(
            one(&mini.check()),
            format!(
                "{OVER_FILE}: lint-4: /twin: /tree/0/content/{missing}: a dependent neither recomputable nor declared in `follows`"
            )
        );
        mini.edit(OVER_FILE, follows, twin);
    }
    // The other order under the same twin: the recipe is a second difference.
    let lines = size_lines("size-recipe", &[OVER_FILE], OVER_FILE, |_, text| {
        text.replace(
            "\"of\": \"state.read/digest/read\"",
            "\"of\": \"state.read/digest/read-reversed\"",
        )
    });
    let line = format!(
        "{OVER_FILE}: lint-4: /twin: /tree/0/content/assemble: a second difference from `state.read/digest/read-reversed`, outside the declared change and its dependents"
    );
    assert_eq!(lines, [line]);
}

#[test]
fn a_padding_beside_another_change_is_red() {
    // The change is the time of the read, and the padding moves with it: the
    // digest and the length follow a change of the padding alone.
    let mut lines = size_lines("size-beside", &[OVER_FILE], OVER_FILE, |_, text| {
        let start = text
            .find("\"at\": \"/tree/0/content/padding\"")
            .expect("a change");
        let end = start + text[start..].find('}').expect("its end");
        format!(
            "{}\"at\": \"/input/time\", \"value\": \"2027-01-02T00:00:00Z\" {}",
            &text[..start],
            &text[end..]
        )
        .replace("2027-01-01T00:00:00Z", "2027-01-02T00:00:00Z")
    });
    // The sibling keeps its time, which lint rule 7 names.
    lines.retain(|line| line.contains("lint-4"));
    assert_eq!(
        lines,
        [
            format!(
                "{OVER_FILE}: lint-4: /twin: /tree/0/content/len: `length-updated` is declared, and an assembled input changes only with a change of the recipe share, which this change is not: a second difference"
            ),
            format!(
                "{OVER_FILE}: lint-4: /twin: /tree/0/content/padding: a second difference from `state.read/digest/read`, outside the declared change and its dependents"
            ),
            format!(
                "{OVER_FILE}: lint-4: /twin: /tree/0/content/sha384: `digest-recomputed` is declared, and an assembled input changes only with a change of the recipe share, which this change is not: a second difference"
            ),
        ]
    );
}

#[test]
fn a_padding_added_to_a_twin_without_one_is_red() {
    // The twin holds the generation as it assembles: its size is no bound's,
    // and the count is no change of one member.
    let mini = with_sizes("size-added");
    for (file, recipe) in [
        (READ_FILE, "org-a/generation"),
        (READ_REVERSED, "org-a/generation-reversed"),
    ] {
        let text = mini.read(file);
        let start = text.find("\n  \"bound\"").expect("a bound");
        let end = start + 1 + text[start + 1..].find('\n').expect("a line");
        let spaces = spaces_to_bound(&mini, recipe);
        mini.write(
            file,
            &format!("{}{}", &text[..start], &text[end..]).replace(
                &padded_content(&mini, recipe, spaces),
                &generation_content(&mini, recipe),
            ),
        );
    }
    for file in [OVER_FILE, OVER_REVERSED] {
        mini.edit(file, "\"op\": \"member-set\"", "\"op\": \"member-added\"");
    }
    let lines = red(&mini.check());
    for file in [OVER_FILE, OVER_REVERSED] {
        for (kind, place) in [("digest-recomputed", "sha384"), ("length-updated", "len")] {
            let line = format!(
                "{file}: lint-4: /twin: /tree/0/content/{place}: `{kind}` is declared, and an assembled input changes only with a change of the recipe share, which this change is not: a second difference"
            );
            assert!(lines.contains(&line), "{lines:#?}");
        }
    }
}

/// The expectation of a read of the generation of `org-a`, its hint
/// `digest`.
fn read_expect(mini: &Mini, digest: &str) -> String {
    let payload = |kind: &str| {
        sha384_hex(
            mini,
            mini.read(&format!("conformance/payloads/org-a/{kind}.json"))
                .as_bytes(),
        )
    };
    format!(
        r#"{{ "outcome": "read", "read": "present", "generation": {{ "bundle_sha384": "{digest}", "position": {{ "delegation_version": 4, "profile_version": 12, "snapshot_version": 9, "delegation_sha384": "{}", "profile_sha384": "{}", "snapshot_sha384": "{}" }} }}, "tree": TREE }}"#,
        payload("delegation"),
        payload("profile"),
        payload("snapshot")
    )
}

const DERIVED_NESTED: &str = r#",
  "derived": [{ "derivation": "bundle-sha384", "at": "/expect/generation/bundle_sha384", "parts": [{ "assembled": "/tree/0/content", "nested": "/bundle" }] }]"#;

/// The one finding on `read.json`; its sibling `read-reversed.json` holds
/// the same fault.
fn one_of_read(mini: &Mini) -> String {
    let lines: Vec<String> = red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with(READ_FILE))
        .collect();
    assert_eq!(lines.len(), 1, "{lines:#?}");
    lines[0].clone()
}

/// The SHA-384 of the bundle the generation of `org-a` nests.
fn nested_digest(name: &str) -> String {
    let mini = with_generation(name, "w");
    sha384_hex(&mini, &assembled_bytes(&mini, "org-a/bundle"))
}

#[test]
fn a_bundle_digest_derived_from_a_nested_bundle_passes() {
    let digest = nested_digest("read-digest-scratch");
    let probe = with_generation("read-digest-probe", "w");
    let expect = read_expect(&probe, &digest);
    let mini = with_read("read-digest", &expect, DERIVED_NESTED);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_bundle_digest_over_the_recipe_text_is_red() {
    let probe = with_generation("read-digest-text-probe", "w");
    let text = sha384_hex(
        &probe,
        probe
            .read("conformance/recipes/org-a/bundle.json")
            .as_bytes(),
    );
    let held = sha384_hex(&probe, &assembled_bytes(&probe, "org-a/bundle"));
    let mini = with_read(
        "read-digest-text",
        &read_expect(&probe, &text),
        DERIVED_NESTED,
    );
    let lines: Vec<String> = red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with(READ_FILE))
        .collect();
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].starts_with(&format!(
            "{READ_FILE}: lint-8: /expect/generation/bundle_sha384: "
        )),
        "{lines:#?}"
    );
    assert!(lines[0].contains(&held), "{lines:#?}");
}

#[test]
fn an_assembled_part_off_a_bundle_is_red() {
    let digest = nested_digest("read-digest-off-scratch");
    let probe = with_generation("read-digest-off-probe", "w");
    let mini = with_read(
        "read-digest-off",
        &read_expect(&probe, &digest),
        &DERIVED_NESTED.replace(r#", "nested": "/bundle""#, ""),
    );
    let lines = red(&mini.check());
    assert!(lines.contains(&format!("{READ_FILE}: lint-8: /derived/0: /parts/0: `org-a/generation` fills `generation/1`: the digest of a bundle is taken over a `bundle/1`")),"{lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with(&format!("{READ_FILE}: lint-7:"))
                && line.contains("nested at `/bundle`")),
        "{lines:?}"
    );
}

#[test]
fn a_read_that_types_its_digest_is_red() {
    let digest = nested_digest("read-typed-scratch");
    let probe = with_generation("read-typed-probe", "w");
    let mini = with_read("read-typed", &read_expect(&probe, &digest), "");
    assert_eq!(
        one_of_read(&mini),
        format!(
            "{READ_FILE}: lint-8: a vector of `state/read` declares the derivation `bundle-sha384` of its literal at `/expect/generation/bundle_sha384`"
        )
    );
}

// The list of the organisations (record 0006, section 6, point 7): its
// expectation holds one digest per entry that was read, each derived from
// the generation of the organisation that entry names (record 0007, section
// 3, rule 2, row `permutation_of`, as the owner's answers on #173 amend it).

const LIST_FILE: &str = "conformance/vectors/state.list/digest/list.json";
const LIST_REVERSED: &str = "conformance/vectors/state.list/digest/list-reversed.json";

/// The derivation of the digest at entry `entry`, from the file at `tree`.
fn list_derived(entry: usize, tree: usize) -> String {
    format!(
        r#"{{ "derivation": "bundle-sha384", "at": "/expect/organisations/{entry}/generation/bundle_sha384", "parts": [{{ "assembled": "/tree/{tree}/content", "nested": "/bundle" }}] }}"#
    )
}

/// The recipe miniature with `list.json` and its sibling in the other
/// order: a list over a tree that holds a generation under `org-b`, then
/// the same bytes under `org-a`. The two digests are equal,
/// so only the place each is derived from tells the organisations apart.
fn with_list(name: &str, derived: &[String]) -> Mini {
    let mini = with_generation(name, "w");
    copy_into(&mini, "conformance/format/host-operations.schema.json");
    copy_into(&mini, "conformance/format/operations/state/list");
    copy_into(&mini, "crates/equipage-contract/schemas");
    for (file, id, other, order) in [
        (LIST_FILE, "list", "list-reversed", ""),
        (LIST_REVERSED, "list-reversed", "list", "-reversed"),
    ] {
        let digest = sha384_hex(
            &mini,
            &assembled_bytes(&mini, &format!("org-a/bundle{order}")),
        );
        let read = read_expect(&mini, &digest);
        let generation = read
            .split_once(r#""generation": "#)
            .and_then(|(_, rest)| rest.split_once(r#", "tree""#))
            .expect("the generation of a read")
            .0;
        let entry = |org: &str| {
            format!(
                r#"{{ "org": "{org}", "name": "{org}", "email_domains": [], "matrix_servers": [], "generation": {generation}, "validity": {{ "state": "valid", "cause": null, "valid_until": "2027-02-02T00:00:00Z" }}, "refusal": null }}"#
            )
        };
        let held = generation_tree(&generation_content(
            &mini,
            &format!("org-a/generation{order}"),
        ));
        let held = held
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .trim();
        let tree = format!(
            "[ {}, {held} ]",
            held.replace("/orgs/org-a/", "/orgs/org-b/")
        );
        mini.write(
            file,
            &format!(
                r#"{{
  "vector_format": 1, "id": "state.list/digest/{id}", "kind": "positive",
  "operation": "state/list", "layer": "state",
  "rules": ["0006#6.7"], "coverage": [], "provisional": null, "requires": ["time"],
  "build": "test-root-1", "seen_red": null, "mutations": [],
  "environment": {{ "HOME": "scratch" }},
  "tree": {tree},
  "input": {{ "time": "2027-01-01T00:00:00Z" }},
  "expect": {{ "outcome": "listed", "organisations": [ {}, {} ], "tree": {tree} }},
  "permutation_of": "state.list/digest/{other}",
  "derived": [ {} ]
}}
"#,
                entry("org-a"),
                entry("org-b"),
                derived.join(", ")
            ),
        );
    }
    mini
}

/// The findings on `list.json`; its sibling holds the same faults.
fn of_list(mini: &Mini) -> Vec<String> {
    let found: Vec<String> = red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with(LIST_FILE))
        .collect();
    assert!(!found.is_empty(), "nothing on {LIST_FILE}");
    found
}

#[test]
fn a_list_that_derives_the_digest_of_each_organisation_passes() {
    let run = with_list("list", &[list_derived(0, 1), list_derived(1, 0)]).check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_list_that_crosses_the_generations_of_two_organisations_is_red() {
    let mini = with_list("list-crossed", &[list_derived(0, 0), list_derived(1, 1)]);
    assert_eq!(
        of_list(&mini),
        [(0, 1), (1, 0)].map(|(entry, tree)| format!(
            "{LIST_FILE}: lint-7: /expect/organisations/{entry}/generation/bundle_sha384: the stored bundle's digest is derived from `/tree/{tree}/content`, the generation of the tree before the operation at its target, nested at `/bundle`"
        ))
    );
}

#[test]
fn a_list_that_types_the_digest_of_one_entry_is_red() {
    for (name, kept, typed) in [
        ("list-types-first", list_derived(1, 0), 0),
        ("list-types-second", list_derived(0, 1), 1),
    ] {
        assert_eq!(
            of_list(&with_list(name, &[kept])),
            [format!(
                "{LIST_FILE}: lint-8: a vector of `state/list` declares the derivation `bundle-sha384` of its literal at `/expect/organisations/{typed}/generation/bundle_sha384`"
            )]
        );
    }
}

#[test]
fn a_list_entry_with_no_generation_in_the_tree_is_red() {
    let mini = with_list("list-unheld", &[list_derived(0, 1), list_derived(1, 0)]);
    for file in [LIST_FILE, LIST_REVERSED] {
        mini.edit(file, r#""org": "org-b""#, r#""org": "org-c""#);
    }
    let found = of_list(&mini);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("lint-7: /expect/organisations/1/generation/bundle_sha384: ")
            && found[0].contains("holds 0 generation(s) of the root of the build for `org-c`"),
        "{found:#?}"
    );
}

/// No schema states the order of a list, and a digest derived twice from
/// the one generation of an organisation is right each time.
#[test]
fn a_list_out_of_order_or_with_an_organisation_twice_is_red() {
    for (name, second, stands, derived) in [
        (
            "list-twice",
            "org-a",
            "`org-a` stands after `org-a`",
            [list_derived(0, 1), list_derived(1, 1)],
        ),
        (
            "list-unordered",
            "org--z",
            "`org--z` stands after `org-a`",
            [list_derived(0, 1), list_derived(1, 0)],
        ),
    ] {
        let mini = with_list(name, &derived);
        for file in [LIST_FILE, LIST_REVERSED] {
            mini.edit(file, r#""org": "org-b""#, &format!(r#""org": "{second}""#));
            let text = mini.read(file);
            mini.write(
                file,
                &text.replace(
                    "/orgs/org-b/",
                    &format!(
                        "/orgs/{}/",
                        if second == "org-a" { "org-b" } else { second }
                    ),
                ),
            );
        }
        assert_eq!(
            of_list(&mini),
            [format!(
                "{LIST_FILE}: lint-9: /expect/organisations/1/org: {stands}: a list gives each organisation once, in the byte order of the identifiers"
            )]
        );
    }
}

/// A refused entry holds no digest, and a list that holds one is a
/// negative: as a positive, nothing would show what the refusal comes from.
#[test]
fn a_positive_list_with_a_refused_entry_is_red() {
    let mini = with_list("list-refused", &[list_derived(0, 1)]);
    for file in [LIST_FILE, LIST_REVERSED] {
        let text = mini.read(file);
        let (before, entry) = text
            .split_once(r#"{ "org": "org-b""#)
            .expect("the entry of org-b");
        let (_, after) = entry
            .split_once(r#""refusal": null }"#)
            .expect("its refusal");
        mini.write(file, &format!(r#"{before}{{ "org": "org-b", "name": null, "email_domains": null, "matrix_servers": null, "generation": null, "validity": null, "refusal": {{ "code": "state_corrupt", "document": null, "signer": null, "detail": null }} }}{after}"#));
    }
    assert_eq!(
        of_list(&mini),
        [format!(
            "{LIST_FILE}: lint-4: /expect/organisations/1/refusal: a positive vector lists no refused organisation: a negative proves the refusal by its twin, the list where that entry is sound"
        )]
    );
}

// Lint rule 8 at a step (record 0007, section 3, rule 2, row `steps`):
// the expectation of a step carries the same members as the vector's own,
// and the literal it holds is declared and recomputed at the step's place.

/// The place of the hint in the one step of the step form.
const STEP_HINT: &str = "/steps/0/expect/generation/bundle_sha384";

fn typed_at_the_step(file: &str) -> String {
    format!(
        "{file}: lint-8: a vector of `state/read` declares the derivation `bundle-sha384` of its literal at `{STEP_HINT}`"
    )
}

#[test]
fn a_read_in_a_step_that_types_its_digest_is_red() {
    let digest = nested_digest("read-typed-step-scratch");
    let probe = with_generation("read-typed-step-probe", "w");
    let mini = with_read_form("read-typed-step", &read_expect(&probe, &digest), "", true);
    assert_eq!(one_of_read(&mini), typed_at_the_step(READ_FILE));
}

#[test]
fn siblings_in_a_step_that_expect_each_others_digest_are_red() {
    // `read` stores the forward bundle and expects the digest of the
    // reversed one; `read-reversed` the other way round: no faithful reader
    // answers either.
    let probe = with_generation("read-swapped-step-probe", "w");
    let backward = sha384_hex(&probe, &assembled_bytes(&probe, "org-a/bundle-reversed"));
    let mini = with_read_form(
        "read-swapped-step",
        &read_expect(&probe, &backward),
        "",
        true,
    );
    let forward = sha384_hex(&mini, &assembled_bytes(&mini, "org-a/bundle"));
    mini.write(
        READ_REVERSED,
        &mini.read(READ_REVERSED).replace(&backward, &forward),
    );
    let lines = red(&mini.check());
    for file in [READ_FILE, READ_REVERSED] {
        assert!(
            lines.contains(&typed_at_the_step(file)),
            "{file}: {lines:#?}"
        );
    }
}

#[test]
fn a_read_in_a_step_is_derived_at_the_place_of_the_step() {
    // The declaration names the vector's own expectation, which the step
    // form has not: the step's literal stays undeclared.
    let digest = nested_digest("read-elsewhere-step-scratch");
    let probe = with_generation("read-elsewhere-step-probe", "w");
    let mini = with_read_form(
        "read-elsewhere-step",
        &read_expect(&probe, &digest),
        DERIVED_NESTED,
        true,
    );
    let lines: Vec<String> = red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with(READ_FILE))
        .collect();
    assert!(lines.contains(&typed_at_the_step(READ_FILE)), "{lines:#?}");
}

#[test]
fn a_read_in_a_step_with_its_digest_derived_passes() {
    let digest = nested_digest("read-derived-step-scratch");
    let probe = with_generation("read-derived-step-probe", "w");
    let mini = with_read_form(
        "read-derived-step",
        &read_expect(&probe, &digest),
        &DERIVED_NESTED.replace(
            "/expect/generation/bundle_sha384\", \"parts\"",
            "/steps/0/expect/generation/bundle_sha384\", \"parts\"",
        ),
        true,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_digest_derived_at_a_step_is_recomputed_over_the_assembled_bytes() {
    let probe = with_generation("read-text-step-probe", "w");
    let text = sha384_hex(
        &probe,
        probe
            .read("conformance/recipes/org-a/bundle.json")
            .as_bytes(),
    );
    let mini = with_read_form(
        "read-text-step",
        &read_expect(&probe, &text),
        &DERIVED_NESTED.replace(
            "/expect/generation/bundle_sha384\", \"parts\"",
            "/steps/0/expect/generation/bundle_sha384\", \"parts\"",
        ),
        true,
    );
    let lines: Vec<String> = red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with(READ_FILE))
        .collect();
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].starts_with(&format!("{READ_FILE}: lint-8: {STEP_HINT}: ")),
        "{lines:#?}"
    );
}

#[test]
fn a_refusal_needs_no_digest() {
    let mini = with_read(
        "read-refused",
        r#"{ "outcome": "refused", "code": "state_corrupt", "document": null, "signer": null, "detail": null, "tree": TREE }"#,
        "",
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

// What an answer derives from the generation it read (lint rule 8,
// `answers.rs`): the position beside a carried digest, what the resolved
// view repeats of it, a slug, a compiled root. No vector declares them.

/// The findings of lint rule 8 on the first of two siblings once `from` is
/// `to` in both. The position of a published generation has another judge
/// beside it, lint rule 9, which reads the file written.
fn restated(mini: &Mini, files: [&str; 2], from: &str, to: &str) -> Vec<String> {
    for file in files {
        mini.edit(file, from, to);
    }
    let mut lines = lines_of(mini, files[0]);
    lines.retain(|line| line.contains(": lint-8: "));
    for file in files {
        mini.edit(file, to, from);
    }
    lines
}

/// The digest of the payload `kind` of `org-a`.
fn payload_sha384(mini: &Mini, kind: &str) -> String {
    let file = format!("conformance/payloads/org-a/{kind}.json");
    sha384_hex(mini, mini.read(&file).as_bytes())
}

/// Each member of the position at `at`, falsified alone, is the one finding
/// of its answer; `source` is where the generation it read stands.
fn each_member_of_the_position_is_judged(mini: &Mini, files: [&str; 2], at: &str, source: &str) {
    publication_green(mini, "the sound answer");
    for (kind, version) in [("delegation", 4), ("profile", 12), ("snapshot", 9)] {
        assert_eq!(
            restated(
                mini,
                files,
                &format!(r#""{kind}_version": {version}"#),
                &format!(r#""{kind}_version": 77"#)
            ),
            [format!(
                "{}: lint-8: {at}/{kind}_version: 77 is not {version}, the version of the {kind} `{source}` holds",
                files[0]
            )]
        );
        let digest = payload_sha384(mini, kind);
        let other = "7".repeat(96);
        assert_eq!(
            restated(
                mini,
                files,
                &format!(r#""{kind}_sha384": "{digest}""#),
                &format!(r#""{kind}_sha384": "{other}""#)
            ),
            [format!(
                "{}: lint-8: {at}/{kind}_sha384: `{other}` is not `{digest}`, the digest of the {kind} `{source}` holds",
                files[0]
            )]
        );
    }
}

#[test]
fn a_read_that_misstates_the_position_it_read_is_red() {
    let digest = nested_digest("answers-read-digest");
    let probe = with_generation("answers-read-probe", "w");
    let mini = with_read(
        "answers-read",
        &read_expect(&probe, &digest),
        DERIVED_NESTED,
    );
    each_member_of_the_position_is_judged(
        &mini,
        [READ_FILE, READ_REVERSED],
        "/expect/generation/position",
        "/tree/0/content",
    );
}

#[test]
fn a_step_that_misstates_the_position_it_read_is_red_at_its_place() {
    let digest = nested_digest("answers-step-digest");
    let probe = with_generation("answers-step-probe", "w");
    let derived = DERIVED_NESTED.replace("\"/expect", "\"/steps/0/expect");
    let mini = with_read_form(
        "answers-step",
        &read_expect(&probe, &digest),
        &derived,
        true,
    );
    each_member_of_the_position_is_judged(
        &mini,
        [READ_FILE, READ_REVERSED],
        "/steps/0/expect/generation/position",
        "/tree/0/content",
    );
}

#[test]
fn an_import_answers_the_position_of_the_bundle_it_published() {
    each_member_of_the_position_is_judged(
        &with_publication("answers-import", "published", false),
        [IMPORT_FILE, IMPORT_REVERSED],
        "/expect/generation/position",
        "/input/bundle",
    );
}

#[test]
fn an_import_that_changes_nothing_answers_the_position_stored() {
    each_member_of_the_position_is_judged(
        &with_unchanged("answers-unchanged", "/tree/1/content"),
        [IMPORT_FILE, IMPORT_REVERSED],
        "/expect/generation/position",
        "/tree/1/content",
    );
}

#[test]
fn a_publication_through_another_operation_answers_its_position() {
    for (operation, member) in [
        ("bind", "bundle"),
        ("cli.surface", "stdin"),
        ("verify/bundle", "bundle"),
    ] {
        each_member_of_the_position_is_judged(
            &indirect_publication(operation, "published", true),
            [IMPORT_FILE, IMPORT_REVERSED],
            "/steps/0/expect/publication/generation/position",
            &format!("/steps/0/input/{member}"),
        );
    }
}

#[test]
fn a_read_after_a_publication_answers_the_position_that_was_published() {
    for operation in ["bind", "cli.surface", "verify/bundle"] {
        for version in [9, 77] {
            let mini = indirect_publication(operation, "published", true);
            copy_into(&mini, "conformance/format/operations/state/read");
            for (file, order, _) in PUBLICATION_ORDERS {
                let content = generation_content(&mini, &format!("org-a/generation{order}"));
                let digest = sha384_hex(
                    &mini,
                    &assembled_bytes(&mini, &format!("org-a/bundle{order}")),
                );
                let read = read_expect(&mini, &digest)
                    .replace("TREE", &publication_tree(&content, "GberfoLO"))
                    .replace(
                        r#""snapshot_version": 9"#,
                        &format!(r#""snapshot_version": {version}"#),
                    );
                mini.edit(
                    file,
                    " } ],\n  \"permutation_of\"",
                    &format!(
                        r#" }}, {{ "operation": "state/read", "input": {{ "organisation": "org-a", "applied": null, "time": "2027-01-01T00:00:00Z" }}, "expect": {read} }} ],
  "permutation_of""#
                    ),
                );
                mini.edit(
                    file,
                    "\"derived\": [",
                    r#""derived": [{ "derivation": "bundle-sha384", "at": "/steps/1/expect/generation/bundle_sha384", "parts": [{ "assembled": "/steps/0/expect/publication/tree/0/content", "nested": "/bundle" }] }, "#,
                );
            }
            if version == 9 {
                publication_green(&mini, operation);
                continue;
            }
            assert_eq!(
                lines_of(&mini, IMPORT_FILE),
                [format!(
                    "{IMPORT_FILE}: lint-8: /steps/1/expect/generation/position/snapshot_version: 77 is not 9, the version of the snapshot `/steps/0/expect/publication/tree/0/content` holds"
                )],
                "{operation}"
            );
        }
    }
}

#[test]
fn each_entry_of_a_list_answers_its_own_position() {
    let derived = |entry: usize| {
        format!(
            r#"{{ "derivation": "bundle-sha384", "at": "/expect/organisations/{entry}/generation/bundle_sha384", "parts": [{{ "assembled": "/tree/{}/content", "nested": "/bundle" }}] }}"#,
            1 - entry
        )
    };
    let mini = with_list("answers-list", &[derived(0), derived(1)]);
    let second = |to: u32| {
        for file in [LIST_FILE, LIST_REVERSED] {
            let text = mini.read(file);
            let (first, last) = text
                .split_once(r#""org": "org-b""#)
                .expect("the second entry");
            let last = if to == 9 {
                last.replace(r#""snapshot_version": 77"#, r#""snapshot_version": 9"#)
            } else {
                last.replace(r#""snapshot_version": 9"#, r#""snapshot_version": 77"#)
            };
            mini.write(file, &format!("{first}\"org\": \"org-b\"{last}"));
        }
    };
    publication_green(&mini, "two sound entries");
    second(77);
    assert_eq!(
        lines_of(&mini, LIST_FILE),
        [format!(
            "{LIST_FILE}: lint-8: /expect/organisations/1/generation/position/snapshot_version: 77 is not 9, the version of the snapshot `/tree/0/content` holds"
        )]
    );
}

/// The two siblings of an answer of `operation` over the stored generation
/// of `org-a`: `expect` gives the answer for the digest of the stored
/// bundle, and `carrier` is where it holds that digest.
fn with_answer(
    mini: &Mini,
    operation: &str,
    input: &str,
    expect: &dyn Fn(&str, &str) -> String,
    carrier: &str,
) -> [String; 2] {
    copy_into(mini, "conformance/format/host-operations.schema.json");
    copy_into(mini, &format!("conformance/format/operations/{operation}"));
    copy_into(mini, "crates/equipage-contract/schemas");
    let name = operation.replace('/', ".");
    let clear = if input.contains(RECORD_FILE) {
        format!(
            "\n  \"clear\": [{{ \"file\": \"{RECORD_FILE}\", \"schema\": \"{RECORD_SCHEMA}\" }}],"
        )
    } else {
        String::new()
    };
    [("answer", "answer-reversed", ""), ("answer-reversed", "answer", "-reversed")].map(
        |(id, other, order)| {
            let digest = sha384_hex(mini, &assembled_bytes(mini, &format!("org-a/bundle{order}")));
            let tree = generation_tree(&generation_content(
                mini,
                &format!("org-a/generation{order}"),
            ));
            let file = format!("conformance/vectors/{name}/answers/{id}.json");
            mini.write(
                &file,
                &format!(
                    r#"{{
  "vector_format": 1, "id": "{name}/answers/{id}", "kind": "positive",
  "operation": "{operation}", "layer": "state",
  "rules": ["0002#5.7"], "coverage": [], "provisional": null, "requires": ["time"],
  "build": "test-root-1", "seen_red": null, "mutations": [],
  "environment": {{ "HOME": "scratch" }},{clear}
  "tree": {tree},
  "input": {input},
  "expect": {},
  "permutation_of": "{name}/answers/{other}",
  "derived": [{{ "derivation": "bundle-sha384", "at": "/expect{carrier}", "parts": [{{ "assembled": "/tree/0/content", "nested": "/bundle" }}] }}]
}}
"#,
                    expect(&digest, &tree)
                ),
            );
            file
        },
    )
}

/// A resolved view of the generation of `org-a`.
fn with_view(name: &str) -> (Mini, [String; 2]) {
    let mini = with_generation(name, "w");
    let position = position_of(&mini);
    let profile = payload_sha384(&mini, "profile");
    let slug = &sha384_hex(&mini, b"org-a\0llm-main")[..20];
    let files = with_answer(
        &mini,
        "resolve",
        r#"{ "organisation": "org-a", "time": "2027-01-01T00:00:00Z" }"#,
        &|digest, _| {
            format!(
                r#"{{ "outcome": "resolved", "view": {{ "schema": "equipage.resolved/1", "organisation": {{ "id": "org-a", "name": "Organisation A" }}, "profile": {{ "delegation_version": 4, "version": 12, "sha384": "{profile}" }}, "validity": {ADMIT_VERDICT}, "generation": {{ "bundle_sha384": "{digest}", "position": {position} }}, "resources": [ {{ "id": "llm-main", "slug": "{slug}", "capability": {{ "id": "llm.gateway", "v": 1 }}, "label": "Model gateway", "endpoint": {{ "origin": "https://gateway.org-a.example", "root": "https://gateway.org-a.example/llm", "openai_v1": "https://gateway.org-a.example/llm/v1" }}, "network": "public", "auth": [ {{ "kind": "typed-key" }} ], "notice": null }} ], "models": [], "roles": {{}}, "aliases": [], "notices": [], "consents_required": [ {{ "root": "{MINI_ROOT_SHA384}", "organisation": {{ "id": "org-a", "name": "Organisation A" }}, "resource": "llm-main", "destination": "https://gateway.org-a.example/llm", "network": "public", "notice": null }} ], "reports": [] }} }}"#
            )
        },
        "/view/generation/bundle_sha384",
    );
    (mini, files)
}

#[test]
fn a_view_that_misstates_what_it_derives_is_red() {
    let (mini, files) = with_view("answers-view");
    let files = [files[0].as_str(), files[1].as_str()];
    publication_green(&mini, "the sound view");
    let profile = payload_sha384(&mini, "profile");
    let slug = sha384_hex(&mini, b"org-a\0llm-main")[..20].to_string();
    let (digest, short, root) = ("7".repeat(96), "7".repeat(20), "7".repeat(96));
    let view = format!("{}: lint-8: /expect/view", files[0]);
    let held = "`/tree/0/content` holds";
    for (from, to, finding) in [
        (
            r#""profile": { "delegation_version": 4"#.to_string(),
            r#""profile": { "delegation_version": 77"#.to_string(),
            format!(
                "{view}/profile/delegation_version: 77 is not 4, the version of the delegation {held}"
            ),
        ),
        (
            r#""version": 12,"#.to_string(),
            r#""version": 77,"#.to_string(),
            format!("{view}/profile/version: 77 is not 12, the version of the profile {held}"),
        ),
        (
            format!(r#""sha384": "{profile}" }}, "validity""#),
            format!(r#""sha384": "{digest}" }}, "validity""#),
            format!(
                "{view}/profile/sha384: `{digest}` is not `{profile}`, the digest of the profile {held}"
            ),
        ),
        (
            format!(r#""slug": "{slug}""#),
            format!(r#""slug": "{short}""#),
            format!(
                "{view}/resources/0/slug: `{short}` is not `{slug}`, the slug of `llm-main` in `org-a` (0003#17)"
            ),
        ),
        (
            r#""snapshot_version": 9"#.to_string(),
            r#""snapshot_version": 77"#.to_string(),
            format!(
                "{view}/generation/position/snapshot_version: 77 is not 9, the version of the snapshot {held}"
            ),
        ),
        (
            format!(r#""root": "{MINI_ROOT_SHA384}""#),
            format!(r#""root": "{root}""#),
            format!(
                "{view}/consents_required/0/root: `{root}` is not `{MINI_ROOT_SHA384}`, the root the build pins"
            ),
        ),
    ] {
        assert_eq!(restated(&mini, files, &from, &to), [finding]);
    }
}

/// A verdict on the record `payloads/applied.json`, answered refreshed.
fn with_verdict(name: &str) -> (Mini, [String; 2]) {
    let mini = with_generation(name, "w");
    mini.write(
        &format!("conformance/{RECORD_FILE}"),
        &admit_record("org-a", &"1".repeat(96)),
    );
    let files = with_answer(
        &mini,
        "state/verdict",
        r#"{ "organisation": "org-a", "applied": { "file": "payloads/applied.json" }, "time": "2027-01-01T00:00:00Z" }"#,
        &|digest, tree| {
            format!(
                r#"{{ "outcome": "judged", "validity": {ADMIT_VERDICT}, "applied_verdict": {ADMIT_VERDICT}, "applied": {}, "tree": {tree} }}"#,
                admit_record("org-a", digest)
            )
        },
        "/applied/bundle_sha384",
    );
    (mini, files)
}

#[test]
fn a_verdict_answers_the_record_it_was_handed_but_what_it_refreshes() {
    let (mini, files) = with_verdict("answers-verdict");
    let files = [files[0].as_str(), files[1].as_str()];
    publication_green(&mini, "a record refreshed at its hint");
    for (from, to) in [
        (
            r#""valid_until":"2027-01-21T10:00:00Z","bundle_sha384""#,
            r#""valid_until":"2027-01-20T10:00:00Z","bundle_sha384""#,
        ),
        (
            r#""binding":{"answer":"verified","anchor":{"kind":"email_domain","value":"example.org"}}"#,
            r#""binding":{"answer":"declared"}"#,
        ),
    ] {
        for file in files {
            mini.edit(file, from, to);
        }
        publication_green(&mini, to);
        for file in files {
            mini.edit(file, to, from);
        }
    }
    let refreshes =
        "which a verdict refreshes at `binding`, `bundle_sha384`, `valid_until` alone (0002#5.7)";
    for (from, to, at) in [
        (
            r#""snapshot_version":9"#,
            r#""snapshot_version":10"#,
            "/position/snapshot_version",
        ),
        (
            r#""profile_expires_at":"2027-03-01T00:00:00Z""#,
            r#""profile_expires_at":"2027-03-02T00:00:00Z""#,
            "/profile_expires_at",
        ),
        (
            r#""network":"public""#,
            r#""network":"private""#,
            "/resources/0/network",
        ),
    ] {
        assert_eq!(
            restated(&mini, files, from, to),
            [format!(
                "{}: lint-8: /expect/applied{at}: differs from the record of the input, {refreshes}",
                files[0]
            )]
        );
    }
}

#[test]
fn an_entry_admitted_without_a_verdict_holds_the_root_of_the_build() {
    const FILE: &str = "conformance/vectors/admit/answers/no-verdict.json";
    let mini = with_admit_schemas("answers-entry");
    let write = |root: &str| {
        let of = |text: String| text.replace(MINI_ROOT_SHA384, root);
        mini.write(
            &format!("conformance/{RECORD_FILE}"),
            &of(admit_record("org-a", &"1".repeat(96))),
        );
        mini.write(
            FILE,
            &format!(
                r#"{{
  "vector_format": 1, "id": "admit/answers/no-verdict", "kind": "positive",
  "operation": "admit", "layer": "state",
  "rules": ["0003#41"], "coverage": [], "provisional": null, "requires": ["time"],
  "build": "test-root-1", "seen_red": null, "mutations": [],
  "environment": {{ "HOME": "scratch" }},
  "tree": [],
  "clear": [{{ "file": "{RECORD_FILE}", "schema": "{RECORD_SCHEMA}" }}],
  "input": {ADMIT_INPUT},
  "expect": {{ "outcome": "admitted", "destination": {}, "applied_verdict": null, "applied": null, "entry": {} }}
}}
"#,
                admit_destination("org-a"),
                of(admit_entry("org-a"))
            ),
        );
    };
    write(MINI_ROOT_SHA384);
    publication_green(&mini, "an admission on the record alone");
    let other = "7".repeat(96);
    write(&other);
    assert_eq!(
        lines_of(&mini, FILE),
        [format!(
            "{FILE}: lint-8: /expect/entry/root: `{other}` is not `{MINI_ROOT_SHA384}`, the root the build pins"
        )]
    );
}

/// The places of `files[0]` where another root than the build's is reported
/// once the applied record the answer holds names another everywhere.
fn places_of_another_root(mini: &Mini, files: [&str; 2]) -> Vec<String> {
    let other = "7".repeat(96);
    for file in files {
        let text = mini.read(file);
        let (before, after) = text.split_once("\"expect\"").expect("an expectation");
        let (expect, rest) = after
            .split_once("\"permutation_of\"")
            .expect("a sibling after it");
        // The entry of an admission has its own judge, lint rule 9, and the
        // path of a stored generation names the root too: both stay.
        let at = expect.find("\"entry\": ").unwrap_or(expect.len());
        let (record, entry) = expect.split_at(at);
        let record = record.replace(
            &format!("\"root\":\"{MINI_ROOT_SHA384}\""),
            &format!("\"root\":\"{other}\""),
        );
        mini.write(
            file,
            &format!("{before}\"expect\"{record}{entry}\"permutation_of\"{rest}"),
        );
    }
    let end = format!(": `{other}` is not `{MINI_ROOT_SHA384}`, the root the build pins");
    lines_of(mini, files[0])
        .iter()
        .filter_map(|line| line.split_once("lint-8: ")?.1.strip_suffix(&end))
        .map(str::to_string)
        .collect()
}

#[test]
fn a_record_answered_holds_the_root_of_the_build() {
    let record = ["/expect/applied/resources/0/root", "/expect/applied/root"];
    let (mini, files) = with_verdict("answers-root-verdict");
    assert_eq!(
        places_of_another_root(&mini, [&files[0], &files[1]]),
        record
    );

    let mini = with_admit_pair(
        "answers-root-admit",
        "org-a",
        &|digest| admit_record("org-a", digest),
        "/tree/0/content",
        false,
    );
    publication_green(&mini, "a sound admission");
    assert_eq!(
        places_of_another_root(&mini, [ADMIT_FILE, ADMIT_REVERSED]),
        record
    );

    let mini = with_generation("answers-root-apply", "w");
    let position = position_of(&mini);
    let compact = position.replace(": ", ":").replace(", ", ",");
    let compact = compact.replace("{ ", "{").replace(" }", "}");
    let files = with_answer(
        &mini,
        "state/apply",
        &format!(
            r#"{{ "organisation": "org-a", "position": {position}, "identity": {{ "kind": "absent" }}, "applied": null, "time": "2027-01-01T00:00:00Z" }}"#
        ),
        &|digest, tree| {
            let record = admit_record("org-a", digest);
            let (before, rest) = record.split_once(r#""position":"#).expect("a position");
            let (_, after) = rest.split_once("},").expect("its end");
            format!(
                r#"{{ "outcome": "applied", "applied": {before}"position":{compact},{after}, "tree": {tree} }}"#
            )
        },
        "/applied/bundle_sha384",
    );
    let files = [files[0].as_str(), files[1].as_str()];
    publication_green(&mini, "a sound apply");
    assert_eq!(
        restated(
            &mini,
            files,
            r#""snapshot_version":9"#,
            r#""snapshot_version":77"#
        ),
        [format!(
            "{}: lint-8: /expect/applied/position/snapshot_version: 77 is not 9, the version of the snapshot `/tree/0/content` holds",
            files[0]
        )]
    );
    assert_eq!(places_of_another_root(&mini, files), record);
}

// A twin under another build (record 0007, section 3, rule 2, row `twin`,
// and clause 7 of rule 8, as the owner's answer on the plan review of #59
// amends them): lint rule 4.

/// The miniature with the second test root in `build.json`, its floor
/// `floor`, and `semantic` turned into the negative of `accepted` under
/// that build.
fn with_build_twin(name: &str, floor: &str) -> Mini {
    let mini = Mini::new(name);
    copy_into(&mini, "conformance/payloads/roots/test-root-2.json");
    let second = sha384_hex(
        &mini,
        mini.read("conformance/payloads/roots/test-root-2.json")
            .as_bytes(),
    );
    mini.write(
        "conformance/build.json",
        &format!("{{ \"build_format\": 1, \"entries\": {{ \"test-root-1\": {{ \"root\": \"payloads/roots/test-root-1.json\", \"fingerprint\": \"{MINI_ROOT_SHA384}\", \"snapshot_not_before\": \"2026-11-01T00:00:00Z\" }}, \"test-root-2\": {{ \"root\": \"payloads/roots/test-root-2.json\", \"fingerprint\": \"{second}\", \"snapshot_not_before\": \"{floor}\" }} }} }}\n"),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"build\": \"test-root-1\"",
        "\"build\": \"test-root-2\"",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\n  \"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"change\": { \"op\": \"member-added\", \"at\": \"/environment\" }",
        "\"change\": { \"op\": \"member-set\", \"at\": \"/build\", \"value\": \"test-root-2\" }",
    );
    mini
}

#[test]
fn a_twin_under_another_build_of_the_same_floor_passes() {
    let run = with_build_twin("build-twin", "2026-11-01T00:00:00Z").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_twin_under_another_build_of_another_floor_is_red() {
    assert_eq!(
        one(&with_build_twin("build-twin-floor", "2026-12-01T00:00:00Z").check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: `test-root-2` pins the floor `2026-12-01T00:00:00Z` and `test-root-1` the floor `2026-11-01T00:00:00Z`: a twin under another build keeps the floor"
        )
    );
}

#[test]
fn a_twin_under_another_build_that_differs_elsewhere_is_red() {
    let mini = with_build_twin("build-twin-elsewhere", "2026-11-01T00:00:00Z");
    mini.edit(
        SEMANTIC_FILE,
        "\"endpoint\": \"https://a.example/v1\"",
        "\"endpoint\": \"https://a.example/v2\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: the vector differs from its twin elsewhere than `/build`: a second difference"
        )
    );
}

#[test]
fn a_twin_under_the_same_root_is_red() {
    let mini = Mini::new("build-twin-same-root");
    mini.write(
        "conformance/build.json",
        &format!("{{ \"build_format\": 1, \"entries\": {{ \"test-root-1\": {{ \"root\": \"payloads/roots/test-root-1.json\", \"fingerprint\": \"{MINI_ROOT_SHA384}\", \"snapshot_not_before\": \"2026-11-01T00:00:00Z\" }}, \"test-root-1b\": {{ \"root\": \"payloads/roots/test-root-1.json\", \"fingerprint\": \"{MINI_ROOT_SHA384}\", \"snapshot_not_before\": \"2026-11-01T00:00:00Z\" }} }} }}\n"),
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"build\": \"test-root-1\"",
        "\"build\": \"test-root-1b\"",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\n  \"environment\": { \"LANG\": \"unset\" },",
        "",
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"change\": { \"op\": \"member-added\", \"at\": \"/environment\" }",
        "\"change\": { \"op\": \"member-set\", \"at\": \"/build\", \"value\": \"test-root-1b\" }",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/at: `test-root-1b` and `test-root-1` pin one root: a twin under another build is under another root"
        )
    );
}

// Strict-file refusals (record 0007, section 2, rule 7, and section 3,
// rule 2, rows "Bytes" and `twin`, as the owner's answer on the plan of
// #142 amends them): a seed, the hand-written generation file of a refusal
// before the bundle is authenticated, beside its twin, the assembled
// generation at the same key, through the dependent `bundle-withheld`.

const SEED_SCHEMA: &str = "urn:equipage:contract:generation-file:1";

/// The generation miniature with the second test root in build.json, and
/// two positives, `gen` and `gen-reversed`, siblings in the other order,
/// whose starting trees hold the generation of `org-a` and its sibling.
fn with_seeds(name: &str) -> Mini {
    let mini = with_generation(name, "w");
    copy_into(&mini, "conformance/payloads/roots/test-root-2.json");
    let second = sha384_hex(
        &mini,
        mini.read("conformance/payloads/roots/test-root-2.json")
            .as_bytes(),
    );
    mini.write(
        "conformance/build.json",
        &format!("{{ \"build_format\": 1, \"entries\": {{ \"test-root-1\": {{ \"root\": \"payloads/roots/test-root-1.json\", \"fingerprint\": \"{MINI_ROOT_SHA384}\", \"snapshot_not_before\": \"2026-11-01T00:00:00Z\" }}, \"test-root-2\": {{ \"root\": \"payloads/roots/test-root-2.json\", \"fingerprint\": \"{second}\", \"snapshot_not_before\": \"2026-11-01T00:00:00Z\" }} }} }}\n"),
    );
    for (id, other, recipe) in [
        ("gen", "gen-reversed", "org-a/generation"),
        ("gen-reversed", "gen", "org-a/generation-reversed"),
    ] {
        let content = generation_content(&mini, recipe);
        mini.write(
            &format!("{VECTOR_DIR}/{id}.json"),
            &vector(
                id,
                "positive",
                "semantic",
                "null",
                &format!(
                    "\"mutations\": [],\n  {},\n  \"permutation_of\": \"endpoint/basic/{other}\"",
                    seed_members(&content)
                ),
            ),
        );
    }
    mini
}

/// The members a runner hands the operation, the starting tree holding
/// `content` at the generation key of `org-a`, and the outcome accepted.
fn seed_members(content: &str) -> String {
    format!(
        r#""environment": {{ "HOME": "scratch" }},
  "tree": [ {{ "root": "HOME", "path": "{}", "type": "file", "mode": "0600", "content": {content} }} ],
  "input": {{ "endpoint": "https://a.example/v1" }},
  "expect": {{ "outcome": "accepted", "canonical": "https://a.example/v1" }}"#,
        generation_path("HOME", "org-a")
    )
}

/// The canonical seed of the twin `gen`: the generation of `org-a` as it
/// assembles, its bundle the placeholder `AAAA` and its digest that of
/// three zero bytes.
fn seed_text(mini: &Mini) -> String {
    let generation = String::from_utf8(assembled_bytes(mini, "org-a/generation")).expect("UTF-8");
    let bundle = assembled_bytes(mini, "org-a/bundle");
    generation.replacen(&b64u(&bundle), "AAAA", 1).replacen(
        &sha384_hex(mini, &bundle),
        &sha384_hex(mini, &[0, 0, 0]),
        1,
    )
}

/// One negative of the seed share: its name, the seed's bytes, the edit
/// of its content (`""` for none), the place the seed fails its schema at,
/// and the change of its twin `gen`.
struct SeedRow {
    id: String,
    bytes: Vec<u8>,
    edit: String,
    fails_at: Option<String>,
    change: String,
}

impl SeedRow {
    /// A row whose seed differs from the canonical one by `change` of the
    /// seed itself.
    fn set(id: &str, bytes: String, fails_at: Option<&str>, change: &str) -> Self {
        SeedRow {
            id: id.to_string(),
            bytes: bytes.into_bytes(),
            edit: String::new(),
            fails_at: fails_at.map(str::to_string),
            change: change.replace("SEED", &format!("payloads/state/{id}.json")),
        }
    }

    /// A row whose seed is the canonical one with an edit of `class`.
    fn edit(
        id: &str,
        seed: &str,
        class: &str,
        member: Option<&str>,
        at: usize,
        insert: &[u8],
    ) -> Self {
        let member = member
            .map(|member| format!(r#", "member": "{member}""#))
            .unwrap_or_default();
        let hex: String = insert.iter().map(|byte| format!("{byte:02x}")).collect();
        SeedRow {
            id: id.to_string(),
            bytes: seed.as_bytes().to_vec(),
            edit: format!(
                r#", "edit": {{ "class": "{class}"{member}, "at": {at}, "remove": 0, "insert": "{hex}" }}"#
            ),
            fails_at: None,
            change: r#"{ "op": "member-added", "at": "/tree/0/content/edit" }"#.to_string(),
        }
    }
}

/// Writes each row as a negative of `gen`, its seed under
/// `payloads/state/`, and the mutation shard with one entry per row.
fn seed_negatives(mini: &Mini, rows: &[SeedRow]) {
    let mut entries = vec![
        r#"  { "id": "M-mini-dash-accepted", "record_mutation": null, "forbidden": "a dash accepted in a label", "reddens": ["endpoint/basic/bad-scheme"] }"#.to_string(),
        r#"  { "id": "M-mini-environment-ignored", "record_mutation": null, "forbidden": "the environment ignored", "reddens": ["endpoint/basic/semantic"] }"#.to_string(),
    ];
    for row in rows {
        let file = format!("payloads/state/{}.json", row.id);
        let full = mini.root.join("conformance").join(&file);
        fs::create_dir_all(full.parent().expect("a parent")).expect("directories");
        fs::write(&full, &row.bytes).expect("the seed written");
        let fails_at = row
            .fails_at
            .as_ref()
            .map(|at| format!(r#", "fails_at": "{at}""#))
            .unwrap_or_default();
        let content = format!(r#"{{ "file": "{file}"{} }}"#, row.edit);
        let mut members = seed_members(&content).replace(
            r#""expect": { "outcome": "accepted", "canonical": "https://a.example/v1" }"#,
            r#""expect": { "outcome": "refused" }"#,
        );
        members.push_str(&format!(
            ",\n  \"clear\": [{{ \"file\": \"{file}\", \"schema\": \"{SEED_SCHEMA}\"{fails_at} }}],\n  \"twin\": {{ \"of\": \"endpoint/basic/gen\", \"change\": {}, \"follows\": [\"bundle-withheld\"] }}",
            row.change
        ));
        mini.write(
            &format!("{VECTOR_DIR}/{}.json", row.id),
            &vector(
                &row.id,
                "negative",
                "semantic",
                "null",
                &format!("\"mutations\": [\"M-mini-{}\"],\n  {members}", row.id),
            ),
        );
        entries.push(format!(
            r#"  {{ "id": "M-mini-{}", "record_mutation": null, "forbidden": "the seed {} read", "reddens": ["endpoint/basic/{}"] }}"#,
            row.id, row.id, row.id
        ));
    }
    mini.write(
        MUTATION_SHARD,
        &format!(
            "{{ \"mutations_format\": 1, \"entries\": [\n{}\n] }}\n",
            entries.join(",\n")
        ),
    );
}

/// The text of `trust` in a canonical seed.
fn trust_text(seed: &str) -> &str {
    let start = seed.find(r#""trust":"#).expect("trust") + r#""trust":"#.len();
    let end = seed.find(r#","writer""#).expect("writer");
    &seed[start..end]
}

/// The object `text`, whose members hold no nested object, as the array of
/// its values.
fn values_of(text: &str) -> String {
    let inner = text
        .strip_prefix('{')
        .and_then(|text| text.strip_suffix('}'))
        .expect("an object");
    let values: Vec<&str> = inner
        .split(',')
        .map(|member| member.split_once(':').expect("a member").1)
        .collect();
    format!("[{}]", values.join(","))
}

/// The `trust` of a canonical seed as the array of its six values.
fn positional_trust(seed: &str) -> String {
    values_of(trust_text(seed))
}

/// A canonical seed as the array of its seven values, `trust` an object.
fn positional_seed(seed: &str) -> String {
    let trust = trust_text(seed);
    values_of(&seed.replacen(trust, "0", 1)).replacen(",0,", &format!(",{trust},"), 1)
}

/// The row whose seed holds `value` at `at`, the whole document or `trust`.
fn positional_row(id: &str, seed: &str, at: &str, value: &str) -> SeedRow {
    let bytes = if at.is_empty() {
        value.to_string()
    } else {
        seed_with(seed, trust_text(seed), value)
    };
    SeedRow::set(
        id,
        bytes,
        Some(at),
        &format!(r#"{{ "op": "member-set", "file": "SEED", "at": "{at}", "value": {value} }}"#),
    )
}

/// The canonical seed with `from` replaced by `to`, once.
fn seed_with(seed: &str, from: &str, to: &str) -> String {
    assert_eq!(seed.matches(from).count(), 1, "{from}");
    seed.replacen(from, to, 1)
}

/// The rows A to L of the plan of #142 and the lone surrogate, each a
/// negative of `gen` with one fault.
fn strict_file_rows(mini: &Mini) -> Vec<SeedRow> {
    let seed = seed_text(mini);
    let digest = |bytes: &[u8]| sha384_hex(mini, bytes);
    let three = digest(&[0, 0, 0]);
    let quote = seed.len() - 2;
    let second = sha384_hex(
        mini,
        mini.read("conformance/payloads/roots/test-root-2.json")
            .as_bytes(),
    );
    let profile = sha384_hex(
        mini,
        mini.read("conformance/payloads/org-a/profile.json")
            .as_bytes(),
    );
    let set = |at: &str, value: &str| {
        format!(r#"{{ "op": "member-set", "file": "SEED", "at": "{at}", "value": {value} }}"#)
    };
    let removed =
        |at: &str| format!(r#"{{ "op": "member-removed", "file": "SEED", "at": "{at}" }}"#);
    let added = |at: &str, value: &str| {
        format!(r#"{{ "op": "member-added", "file": "SEED", "at": "{at}", "value": {value} }}"#)
    };
    let org_end = seed.find(r#""org":"org-a""#).expect("org") + r#""org":"org-a""#.len();
    let format_end = r#"{"state_format":1"#.len();
    assert!(seed.starts_with(r#"{"state_format":1,"#), "{seed}");
    let mut rows = vec![
        SeedRow::edit("d-fraction", &seed, "fraction", None, format_end, b".0"),
        SeedRow::edit("d-exponent", &seed, "exponent", None, format_end, b"e0"),
        positional_row("b-positional", &seed, "", &positional_seed(&seed)),
        positional_row(
            "e-trust-positional",
            &seed,
            "/trust",
            &positional_trust(&seed),
        ),
        SeedRow::edit("a-bom", &seed, "bom", None, 0, &[0xEF, 0xBB, 0xBF]),
        SeedRow::edit("a-utf8", &seed, "invalid-utf8", None, quote, &[0xFF]),
        SeedRow::edit(
            "a-trailing",
            &seed,
            "trailing-null",
            None,
            seed.len(),
            b" null",
        ),
        SeedRow::edit(
            "r3-surrogate",
            &seed,
            "lone-surrogate",
            None,
            quote,
            b"\\ud800",
        ),
        SeedRow::edit(
            "f-duplicate",
            &seed,
            "duplicate",
            Some("/org"),
            org_end,
            br#","org":"org-a""#,
        ),
        SeedRow::set("b-array", "[]".to_string(), Some(""), &set("", "[]")),
        SeedRow::set("b-null", "null".to_string(), Some(""), &set("", "null")),
        SeedRow::set(
            "c-format",
            seed_with(&seed, r#""state_format":1"#, r#""state_format":2"#),
            Some("/state_format"),
            &set("/state_format", "2"),
        ),
        SeedRow::set(
            "d-string",
            seed_with(&seed, r#""state_format":1"#, r#""state_format":"1""#),
            Some("/state_format"),
            &set("/state_format", "\"1\""),
        ),
        SeedRow::set(
            "d-absent",
            seed_with(&seed, r#""state_format":1,"#, ""),
            Some(""),
            &removed("/state_format"),
        ),
        SeedRow::set(
            "e-org",
            seed_with(&seed, r#","org":"org-a""#, ""),
            Some(""),
            &removed("/org"),
        ),
        SeedRow::set(
            "e-trust",
            seed_with(
                &seed,
                &seed[seed.find(r#","trust":"#).expect("trust")
                    ..seed.find(r#","writer""#).expect("writer")],
                "",
            ),
            Some(""),
            &removed("/trust"),
        ),
        SeedRow::set(
            "e-bundle",
            seed_with(&seed, r#","bundle":"AAAA""#, ""),
            Some(""),
            &removed("/bundle"),
        ),
        SeedRow::set(
            "e-unknown",
            format!("{},\"x-unknown\":null}}", &seed[..seed.len() - 1]),
            Some("/x-unknown"),
            &added("/x-unknown", "null"),
        ),
        SeedRow::set(
            "e-trust-unknown",
            seed_with(&seed, r#"},"writer""#, r#","x-unknown":0},"writer""#),
            Some("/trust/x-unknown"),
            &added("/trust/x-unknown", "0"),
        ),
        SeedRow::set(
            "e-trust-array",
            seed_with(
                &seed,
                &seed[seed.find(r#""trust":"#).expect("trust")
                    ..seed.find(r#","writer""#).expect("writer")],
                r#""trust":[]"#,
            ),
            Some("/trust"),
            &set("/trust", "[]"),
        ),
        SeedRow::set(
            "g-bundle",
            seed_with(&seed, r#""bundle":"AAAA""#, r#""bundle":42"#),
            Some("/bundle"),
            &set("/bundle", "42"),
        ),
        SeedRow::set(
            "g-writer",
            seed_with(&seed, r#""writer":"w""#, r#""writer":true"#),
            Some("/writer"),
            &set("/writer", "true"),
        ),
        SeedRow::set(
            "g-digest",
            seed_with(
                &seed,
                &format!(r#""profile_sha384":"{profile}""#),
                r#""profile_sha384":null"#,
            ),
            Some("/trust/profile_sha384"),
            &set("/trust/profile_sha384", "null"),
        ),
        SeedRow::set(
            "h-version",
            seed_with(&seed, r#""profile_version":12"#, r#""profile_version":0"#),
            Some("/trust/profile_version"),
            &set("/trust/profile_version", "0"),
        ),
        SeedRow::set(
            "h-uppercase",
            seed_with(&seed, &three, &three.to_ascii_uppercase()),
            Some("/bundle_sha384"),
            &set(
                "/bundle_sha384",
                &format!("\"{}\"", three.to_ascii_uppercase()),
            ),
        ),
        SeedRow::set(
            "h-org",
            seed_with(&seed, r#""org":"org-a""#, r#""org":"ORG-A""#),
            Some("/org"),
            &set("/org", "\"ORG-A\""),
        ),
        SeedRow::set(
            "h-writer",
            seed_with(
                &seed,
                r#""writer":"w""#,
                &format!(r#""writer":"{}""#, "w".repeat(65)),
            ),
            Some("/writer"),
            &set("/writer", &format!("\"{}\"", "w".repeat(65))),
        ),
        SeedRow::set(
            "i-writer",
            seed_with(
                &seed,
                r#""writer":"w""#,
                &format!(r#""writer":"{}""#, "é".repeat(33)),
            ),
            None,
            &set("/writer", &format!("\"{}\"", "é".repeat(33))),
        ),
        SeedRow::set(
            "j-root",
            seed_with(&seed, MINI_ROOT_SHA384, &second),
            None,
            &set("/root", &format!("\"{second}\"")),
        ),
        SeedRow::set(
            "j-org",
            seed_with(&seed, r#""org":"org-a""#, r#""org":"org-b""#),
            None,
            &set("/org", "\"org-b\""),
        ),
        SeedRow::set(
            "l-digest",
            seed_with(&seed, &three, &digest(&[0])),
            None,
            &set("/bundle_sha384", &format!("\"{}\"", digest(&[0]))),
        ),
    ];
    for (position, (form, preimage)) in [
        ("AA==", &[0u8][..]),
        ("AA AA", &[0, 0, 0][..]),
        ("AA\\nAA", &[0, 0, 0][..]),
        ("fn5+", &[0x7e, 0x7e, 0x7e][..]),
        ("AB", &[0][..]),
        ("AAB", &[0, 0][..]),
    ]
    .into_iter()
    .enumerate()
    {
        let bytes = seed_with(
            &seed,
            r#""bundle":"AAAA""#,
            &format!(r#""bundle":"{form}""#),
        );
        let bytes = seed_with(&bytes, &three, &digest(preimage));
        rows.push(SeedRow::set(
            &format!("k-form-{position}"),
            bytes,
            Some("/bundle"),
            &set("/bundle", &format!("\"{form}\"")),
        ));
    }
    rows
}

#[test]
fn every_strict_file_row_is_a_seed_beside_its_assembled_twin() {
    let mini = with_seeds("seed-rows");
    let rows = strict_file_rows(&mini);
    seed_negatives(&mini, &rows);
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

/// The seed miniature with the one negative `row`; the finding lines of
/// its check.
fn seed_lines(name: &str, row: impl FnOnce(&Mini, &str) -> SeedRow) -> Vec<String> {
    let mini = with_seeds(name);
    let seed = seed_text(&mini);
    let row = row(&mini, &seed);
    seed_negatives(&mini, &[row]);
    red(&mini.check())
}

/// The line of lint rule 8 or 4 on the seed of the negative `id`.
fn seed_line(id: &str, rule: &str, detail: &str) -> String {
    format!("{VECTOR_DIR}/{id}.json: {rule}: /tree/0/content: {detail}")
}

#[test]
fn a_seed_leaf_outside_its_closed_source_is_red() {
    // An ES384 signature segment, as the value of the unknown member, then
    // as its name: neither is a closed source.
    let path = segments::for_signer(
        "org-a/delegation",
        "test-root-1-root-1",
        "ES384",
        "signature",
    );
    let segment = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../conformance")
            .join(path),
    )
    .expect("a segment of the repository")
    .trim()
    .to_string();
    let lines = seed_lines("seed-leaf-value", |_, seed| {
        SeedRow::set(
            "s",
            format!("{},\"x-unknown\":\"{segment}\"}}", &seed[..seed.len() - 1]),
            Some("/x-unknown"),
            &format!(
                r#"{{ "op": "member-added", "file": "SEED", "at": "/x-unknown", "value": "{segment}" }}"#
            ),
        )
    });
    let line = seed_line(
        "s",
        "lint-8",
        "the seed `payloads/state/s.json` /x-unknown: the value is outside the closed source of the member: a seed holds a placeholder, a value its twin's recipe gives, a form of one, or a closed atom",
    );
    assert!(lines.contains(&line), "{lines:#?}");
    let lines = seed_lines("seed-leaf-name", |_, seed| {
        SeedRow::set(
            "s",
            format!("{},\"{segment}\":null}}", &seed[..seed.len() - 1]),
            Some(&format!("/{segment}")),
            &format!(
                r#"{{ "op": "member-added", "file": "SEED", "at": "/{segment}", "value": null }}"#
            ),
        )
    });
    let line = seed_line(
        "s",
        "lint-8",
        &format!(
            "the seed `payloads/state/s.json` /{segment}: `{segment}` is no member of a generation file, and an unknown member is named `x-unknown`"
        ),
    );
    assert!(lines.contains(&line), "{lines:#?}");
}

#[test]
fn a_seed_not_in_canonical_form_is_red() {
    let lines = seed_lines("seed-canonical", |_, seed| {
        SeedRow::set(
            "s",
            seed_with(seed, r#""org":"org-a""#, r#""org": "org-b""#),
            None,
            r#"{ "op": "member-set", "file": "SEED", "at": "/org", "value": "org-b" }"#,
        )
    });
    assert_eq!(
        lines,
        [seed_line(
            "s",
            "lint-8",
            "the seed `payloads/state/s.json` is not in its canonical form: compact, members in the template's order and `x-unknown` last, no byte around the value"
        )]
    );
}

#[test]
fn a_positional_seed_off_its_values_is_red() {
    // Two versions of `trust` in each other's place: every value is closed,
    // and the array is not the one of the twin.
    let lines = seed_lines("seed-positional-order", |_, seed| {
        let value = positional_trust(seed).replacen("[4,12,", "[12,4,", 1);
        positional_row("s", seed, "/trust", &value)
    });
    assert_eq!(
        lines,
        [format!(
            "{VECTOR_DIR}/s.json: lint-4: /twin: /change/value: the value at `/trust` is no closed atom and no closed form of the member its twin's recipe gives"
        )]
    );
    // The same two versions in the array of the whole document.
    let lines = seed_lines("seed-positional-document", |_, seed| {
        let value = positional_seed(seed).replacen(
            r#""delegation_version":4,"profile_version":12"#,
            r#""delegation_version":12,"profile_version":4"#,
            1,
        );
        positional_row("s", seed, "", &value)
    });
    assert_eq!(
        lines,
        [format!(
            "{VECTOR_DIR}/s.json: lint-4: /twin: /change/value: the value at `` is no closed atom and no closed form of the member its twin's recipe gives"
        )]
    );
    // The whole document again, `root` and `bundle_sha384` exchanged:
    // each is a digest, and none is closed at the other's place.
    let lines = seed_lines("seed-positional-leaf", |mini, seed| {
        let digest = sha384_hex(mini, &[0, 0, 0]);
        let value = positional_seed(seed)
            .replacen(MINI_ROOT_SHA384, "ROOT", 1)
            .replacen(&digest, MINI_ROOT_SHA384, 1)
            .replacen("ROOT", &digest, 1);
        positional_row("s", seed, "", &value)
    });
    for place in ["/root", "/bundle_sha384"] {
        let line = seed_line(
            "s",
            "lint-8",
            &format!(
                "the seed `payloads/state/s.json` {place}: the value is outside the closed source of the member: a seed holds a placeholder, a value its twin's recipe gives, a form of one, or a closed atom"
            ),
        );
        assert!(lines.contains(&line), "{lines:#?}");
    }
    // An eighth value has no name, so nothing says what it may hold.
    let lines = seed_lines("seed-positional-eighth", |_, seed| {
        let value = positional_seed(seed);
        let value = format!("{},\"x\"]", &value[..value.len() - 1]);
        positional_row("s", seed, "", &value)
    });
    let line = seed_line(
        "s",
        "lint-8",
        "the seed `payloads/state/s.json` the seed is no object, no array of its seven values and no closed atom: `null`, `true`, `0`, `42`, `\"\"`, `\"x\"`, `[]` or `{}`",
    );
    assert!(lines.contains(&line), "{lines:#?}");
}

#[test]
fn a_positional_seed_keeps_trust_in_the_template_s_order() {
    let lines = seed_lines("seed-positional-canonical", |_, seed| {
        let trust = trust_text(seed);
        let turned = trust
            .replacen(r#"{"delegation_version":4,"#, "{", 1)
            .replacen('}', r#","delegation_version":4}"#, 1);
        let value = positional_seed(&seed_with(seed, trust, &turned));
        positional_row("s", seed, "", &value)
    });
    let line = seed_line(
        "s",
        "lint-8",
        "the seed `payloads/state/s.json` is not in its canonical form: compact, members in the template's order and `x-unknown` last, no byte around the value",
    );
    assert!(lines.contains(&line), "{lines:#?}");
}

// An order vector between two seeds (record 0007, section 3, rule 2, row
// `twin`, as the owner's answer on the plan of #60 amends it): its file
// holds the fault of each twin and no other.

/// The negatives `rows` and the order vector `both`, whose seed `file` holds
/// `bytes`, with `edit` beside it (`""` for none); its two twins are
/// `twins`, each an identifier and the change that tells `both` from it.
fn with_order_of_seeds(
    mini: &Mini,
    rows: &[SeedRow],
    (file, bytes, edit): (&str, &str, &str),
    fails_at: Option<&str>,
    twins: [(&str, &str); 2],
) {
    seed_negatives(mini, rows);
    let full = mini.root.join("conformance").join(file);
    fs::write(&full, bytes).expect("the seed written");
    let fails_at = fails_at
        .map(|at| format!(r#", "fails_at": "{at}""#))
        .unwrap_or_default();
    let mut members = seed_members(&format!(r#"{{ "file": "{file}"{edit} }}"#)).replace(
        r#""expect": { "outcome": "accepted", "canonical": "https://a.example/v1" }"#,
        r#""expect": { "outcome": "refused" }"#,
    );
    let twins: Vec<String> = twins
        .iter()
        .map(|(of, change)| {
            format!(
                r#"{{ "of": "endpoint/basic/{of}", "change": {}, "follows": [] }}"#,
                change.replace("SEED", file)
            )
        })
        .collect();
    members.push_str(&format!(
        ",\n  \"clear\": [{{ \"file\": \"{file}\", \"schema\": \"{SEED_SCHEMA}\"{fails_at} }}],\n  \"twin\": [{}]",
        twins.join(", ")
    ));
    mini.write(
        ORDER_FILE,
        &vector(
            "both",
            "order",
            "semantic",
            "null",
            &format!("\"mutations\": [\"M-mini-both\"],\n  {members}"),
        ),
    );
    mini.edit(
        MUTATION_SHARD,
        "\n] }",
        ",\n  { \"id\": \"M-mini-both\", \"record_mutation\": null, \"forbidden\": \"the format read last\", \"reddens\": [\"endpoint/basic/both\"] }\n] }",
    );
}

/// The two rows of a format after the build's and of an unknown member.
fn format_and_unknown(seed: &str) -> [SeedRow; 2] {
    [
        SeedRow::set(
            "later",
            seed_with(seed, r#""state_format":1"#, r#""state_format":2"#),
            Some("/state_format"),
            &set_change("/state_format", "2"),
        ),
        SeedRow::set(
            "unknown",
            format!("{},\"x-unknown\":null}}", &seed[..seed.len() - 1]),
            Some("/x-unknown"),
            &added_change("/x-unknown", "null"),
        ),
    ]
}

fn set_change(at: &str, value: &str) -> String {
    format!(r#"{{ "op": "member-set", "file": "SEED", "at": "{at}", "value": {value} }}"#)
}

fn added_change(at: &str, value: &str) -> String {
    format!(r#"{{ "op": "member-added", "file": "SEED", "at": "{at}", "value": {value} }}"#)
}

/// A seed of a later format that holds an unknown member.
fn both_faults(seed: &str) -> String {
    let later = seed_with(seed, r#""state_format":1"#, r#""state_format":2"#);
    format!("{},\"x-unknown\":null}}", &later[..later.len() - 1])
}

const BOTH: &str = "payloads/state/both.json";

/// The miniature whose order vector holds `bytes` and declares `fails_at`,
/// its twins `later` and `unknown`.
fn format_before_unknown(name: &str, bytes: impl Fn(&str) -> String, fails_at: &str) -> Mini {
    let mini = with_seeds(name);
    let seed = seed_text(&mini);
    with_order_of_seeds(
        &mini,
        &format_and_unknown(&seed),
        (BOTH, &bytes(&seed), ""),
        Some(fails_at),
        [
            ("later", &added_change("/x-unknown", "null")),
            ("unknown", &set_change("/state_format", "2")),
        ],
    );
    mini
}

#[test]
fn an_order_vector_between_two_seeds_passes() {
    for fails_at in ["/state_format", "/x-unknown"] {
        let run = format_before_unknown("order-seeds", both_faults, fails_at).check();
        assert_eq!(
            run.code,
            Some(0),
            "{fails_at}: {}{}",
            run.stdout,
            run.stderr
        );
    }
}

/// The miniature whose order vector holds a later format and the values of
/// the member at `at` by position, the whole file at `""`.
fn format_and_position(name: &str, at: &str) -> Mini {
    let mini = with_seeds(name);
    let seed = seed_text(&mini);
    let later = seed_with(&seed, r#""state_format":1"#, r#""state_format":2"#);
    let values = |seed: &str| match at {
        "" => positional_seed(seed),
        _ => positional_trust(seed),
    };
    let both = match at {
        "" => positional_seed(&later),
        _ => seed_with(&later, trust_text(&seed), &values(&seed)),
    };
    let [row, _] = format_and_unknown(&seed);
    with_order_of_seeds(
        &mini,
        &[row, positional_row("position", &seed, at, &values(&seed))],
        (BOTH, &both, ""),
        Some(at),
        [
            ("later", &set_change(at, &values(&later))),
            ("position", &set_change("/state_format", "2")),
        ],
    );
    mini
}

#[test]
fn an_order_vector_of_a_format_and_a_trust_by_position_passes() {
    let run = format_and_position("order-seed-trust", "/trust").check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_order_vector_of_a_seed_written_whole_by_position_is_red() {
    // The array fails its schema whole, so no second member shows its fault;
    // an edit has no member to stand beside.
    assert_eq!(
        red(&format_and_position("order-seed-whole", "").check()),
        [format!(
            "{ORDER_FILE}: lint-3: /tree/0/content: the seed `{BOTH}` fails its schema at ``, and its twins declare that theirs fail at ``, `/state_format`: the seed of an order vector holds the fault of each twin and no other"
        )]
    );
    let mini = with_seeds("order-seed-whole-edit");
    let seed = seed_text(&mini);
    let values = positional_seed(&seed);
    let mark = SeedRow::edit("mark", &seed, "bom", None, 0, &[0xEF, 0xBB, 0xBF]);
    let (edit, added) = (mark.edit.clone(), mark.change.clone());
    with_order_of_seeds(
        &mini,
        &[positional_row("position", &seed, "", &values), mark],
        ("payloads/state/position.json", &values, &edit),
        Some(""),
        [("position", &added), ("mark", &set_change("", &values))],
    );
    assert_eq!(
        red(&mini.check()),
        [format!(
            "{ORDER_FILE}: lint-4: /twin/1: /change/at: `` names no member and no item: only the seed of a negative changes whole"
        )]
    );
}

#[test]
fn an_order_vector_of_a_member_and_an_edit_passes() {
    // Two twins, the later format and a byte order mark on the canonical
    // seed: the vector is the file of the first with the edit of the second.
    let mini = with_seeds("order-seed-edit");
    let seed = seed_text(&mini);
    let [later, _] = format_and_unknown(&seed);
    let bytes = String::from_utf8(later.bytes.clone()).expect("UTF-8");
    let mark = SeedRow::edit("mark", &seed, "bom", None, 0, &[0xEF, 0xBB, 0xBF]);
    let edit = mark.edit.clone();
    with_order_of_seeds(
        &mini,
        &[later, mark],
        ("payloads/state/later.json", &bytes, &edit),
        Some("/state_format"),
        [
            (
                "later",
                r#"{ "op": "member-added", "at": "/tree/0/content/edit" }"#,
            ),
            ("mark", &set_change("/state_format", "2")),
        ],
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn the_seed_of_an_order_vector_with_a_third_fault_is_red() {
    let third = |seed: &str| seed_with(&both_faults(seed), r#""writer":"w""#, r#""writer":true"#);
    assert_eq!(
        one(&format_before_unknown("order-seed-third", third, "/state_format").check()),
        format!(
            "{ORDER_FILE}: lint-3: /tree/0/content: the seed `{BOTH}` fails its schema at `/state_format`, `/writer`, `/x-unknown`, and its twins declare that theirs fail at `/state_format`, `/x-unknown`: the seed of an order vector holds the fault of each twin and no other"
        )
    );
}

#[test]
fn the_seed_of_an_order_vector_with_one_fault_is_red() {
    let one_fault = |seed: &str| seed_with(seed, r#""state_format":1"#, r#""state_format":2"#);
    assert_eq!(
        one(&format_before_unknown("order-seed-one", one_fault, "/state_format").check()),
        format!(
            "{ORDER_FILE}: lint-3: /tree/0/content: the seed `{BOTH}` fails its schema at `/state_format`, and its twins declare that theirs fail at `/state_format`, `/x-unknown`: the seed of an order vector holds the fault of each twin and no other"
        )
    );
}

#[test]
fn the_seed_of_an_order_vector_that_fails_off_its_declared_place_is_red() {
    assert_eq!(
        one(&format_before_unknown("order-seed-place", both_faults, "/writer").check()),
        format!(
            "{ORDER_FILE}: lint-3: /tree/0/content: the seed `{BOTH}` fails its schema at `/state_format`, `/x-unknown`, and its `fails_at` names another place"
        )
    );
}

#[test]
fn an_order_vector_of_seeds_that_takes_the_faults_away_is_red() {
    // Two faults no schema sees: the root of another build and another
    // organisation. The vector holds neither, and differs from each twin at
    // the place of that twin's own fault.
    let mini = with_seeds("order-seed-neither");
    let seed = seed_text(&mini);
    let second = sha384_hex(
        &mini,
        mini.read("conformance/payloads/roots/test-root-2.json")
            .as_bytes(),
    );
    let quoted = |text: &str| format!("\"{text}\"");
    let rows = [
        SeedRow::set(
            "root",
            seed_with(&seed, MINI_ROOT_SHA384, &second),
            None,
            &set_change("/root", &quoted(&second)),
        ),
        SeedRow::set(
            "org",
            seed_with(&seed, r#""org":"org-a""#, r#""org":"org-b""#),
            None,
            &set_change("/org", &quoted("org-b")),
        ),
    ];
    with_order_of_seeds(
        &mini,
        &rows,
        (BOTH, &seed, ""),
        None,
        [
            ("root", &set_change("/root", &quoted(MINI_ROOT_SHA384))),
            ("org", &set_change("/org", &quoted("org-a"))),
        ],
    );
    assert_eq!(
        red(&mini.check()),
        [("0", "org"), ("1", "root")].map(|(position, other)| format!(
            "{ORDER_FILE}: lint-4: /twin/{position}/change/at: not the place `endpoint/basic/{other}` differs from its own twin at: between two files, an order vector differs from one twin by the fault of the other"
        ))
    );
}

/// The entries of `clear` for the seeds `names` under `payloads/state/`.
fn clear_of(names: &[&str]) -> String {
    let entries: Vec<String> = names
        .iter()
        .map(|name| {
            format!(r#"{{ "file": "payloads/state/{name}.json", "schema": "{SEED_SCHEMA}" }}"#)
        })
        .collect();
    format!("\"clear\": [{}]", entries.join(", "))
}

#[test]
fn an_order_vector_judged_against_a_file_its_twin_does_not_hold_is_red() {
    // The vector holds neither fault. Each twin names in `clear`, at the
    // place of the vector's seed, a file no tree holds, one member away from
    // that seed at the place the change declares.
    let mini = with_seeds("order-seed-decoy");
    let seed = seed_text(&mini);
    let second = sha384_hex(
        &mini,
        mini.read("conformance/payloads/roots/test-root-2.json")
            .as_bytes(),
    );
    let quoted = |text: &str| format!("\"{text}\"");
    let other_root = seed_with(&seed, MINI_ROOT_SHA384, &second);
    let other_org = |org: &str| {
        seed_with(
            &seed,
            r#""org":"org-a""#,
            &format!(r#""org":{}"#, quoted(org)),
        )
    };
    let rows = [
        SeedRow::set(
            "root",
            other_root.clone(),
            None,
            &set_change("/root", &quoted(&second)),
        ),
        SeedRow::set(
            "org",
            other_org("org-b"),
            None,
            &set_change("/org", &quoted("org-b")),
        ),
    ];
    with_order_of_seeds(
        &mini,
        &rows,
        (BOTH, &seed, ""),
        None,
        [
            ("root", &set_change("/org", &quoted("org-a"))),
            ("org", &set_change("/root", &quoted(MINI_ROOT_SHA384))),
        ],
    );
    mini.write(
        "conformance/payloads/state/far-org.json",
        &other_org("org-c"),
    );
    mini.write("conformance/payloads/state/far-root.json", &other_root);
    let path = |id: &str| format!("{VECTOR_DIR}/{id}.json");
    for order in ["", "-reversed"] {
        let gen_file = path(&format!("gen{order}"));
        let copy = mini
            .read(&gen_file)
            .replace("endpoint/basic/gen", "endpoint/basic/bis");
        for (file, text, names) in [
            (gen_file.clone(), mini.read(&gen_file), ["far-org", "org"]),
            (path(&format!("bis{order}")), copy, ["far-root", "root"]),
        ] {
            let clear = format!("\"mutations\": [],\n  {},", clear_of(&names));
            mini.write(&file, &text.replacen("\"mutations\": [],", &clear, 1));
        }
    }
    mini.edit(
        &path("root"),
        &clear_of(&["root"]),
        &clear_of(&["far-org", "root", "org"]),
    );
    mini.edit(
        &path("org"),
        &clear_of(&["org"]),
        &clear_of(&["far-root", "root", "org"]),
    );
    mini.edit(
        &path("org"),
        r#""of": "endpoint/basic/gen""#,
        r#""of": "endpoint/basic/bis""#,
    );
    mini.edit(
        ORDER_FILE,
        &clear_of(&["both"]),
        &clear_of(&["both", "root", "org"]),
    );
    assert_eq!(
        red(&mini.check()),
        [("0", "root", "far-org"), ("1", "org", "far-root")].map(|(position, twin, far)| format!(
            "{ORDER_FILE}: lint-4: /twin/{position}: /clear/0: `{BOTH}` faces `payloads/state/{far}.json` in `clear` of `endpoint/basic/{twin}`, which holds `payloads/state/{twin}.json` at /tree/0/content/file: the change is judged between the two seeds a runner writes there"
        ))
    );
}

/// Moves the generation of `org-a` of each vector `ids` to its orphan
/// temporary file.
fn into_an_orphan(mini: &Mini, ids: &[&str]) {
    for id in ids {
        mini.edit(
            &format!("{VECTOR_DIR}/{id}.json"),
            "/generation.json\"",
            "/generation.json.tmp\"",
        );
    }
}

fn unread_seed(id: &str, twin: &str) -> String {
    format!(
        "{VECTOR_DIR}/{id}.json: lint-4: {twin}: /change: the seed at `/tree/0/content` is an orphan's: no reader opens it, and its change tells nothing from the twin"
    )
}

#[test]
fn a_change_of_a_seed_in_an_orphan_is_red() {
    // A reader opens `generation.json` and never its temporary file.
    let mini = format_before_unknown("orphan-order", both_faults, "/state_format");
    into_an_orphan(&mini, &["gen", "gen-reversed", "later", "unknown", "both"]);
    assert_eq!(
        red(&mini.check()),
        [
            unread_seed("both", "/twin/0"),
            unread_seed("both", "/twin/1"),
            unread_seed("later", "/twin"),
            unread_seed("unknown", "/twin"),
        ]
    );
    // An edit names the entry, not the file.
    let mini = with_seeds("orphan-edit");
    let seed = seed_text(&mini);
    let mark = SeedRow::edit("mark", &seed, "bom", None, 0, &[0xEF, 0xBB, 0xBF]);
    seed_negatives(&mini, &[mark]);
    into_an_orphan(&mini, &["gen", "gen-reversed", "mark"]);
    assert_eq!(red(&mini.check()), [unread_seed("mark", "/twin")]);
}

#[test]
fn a_change_in_a_file_no_input_holds_is_red() {
    // The negative hands the operation what its valid twin hands it, and
    // expects a refusal: the change it declares is in a file nobody reads.
    let mini = with_seeds("stray-change");
    let seed = seed_text(&mini);
    seed_negatives(&mini, &[]);
    mini.write("conformance/payloads/state/near.json", &seed);
    mini.write(
        "conformance/payloads/state/far.json",
        &seed_with(&seed, r#""org":"org-a""#, r#""org":"org-b""#),
    );
    let path = |id: &str, order: &str| format!("{VECTOR_DIR}/{id}{order}.json");
    let with_clear = |text: &str, mutations: &str, name: &str| {
        text.replacen(
            "\"mutations\": [],",
            &format!("\"mutations\": [{mutations}],\n  {},", clear_of(&[name])),
            1,
        )
    };
    let orders = [("", "-reversed"), ("-reversed", "")];
    for (order, other) in orders {
        let text = mini.read(&path("gen", order));
        let twin = format!(
            r#""permutation_of": "endpoint/basic/stray{other}",
  "twin": {{ "of": "endpoint/basic/gen{order}", "change": {{ "op": "member-set", "file": "payloads/state/far.json", "at": "/org", "value": "org-b" }}, "follows": [] }}"#
        );
        mini.write(
            &path("stray", order),
            &with_clear(&text, "\"M-mini-stray\"", "far")
                .replacen(
                    &format!("\"id\": \"endpoint/basic/gen{order}\""),
                    &format!("\"id\": \"endpoint/basic/stray{order}\""),
                    1,
                )
                .replacen("\"kind\": \"positive\"", "\"kind\": \"negative\"", 1)
                .replace(
                    r#""expect": { "outcome": "accepted", "canonical": "https://a.example/v1" }"#,
                    r#""expect": { "outcome": "refused" }"#,
                )
                .replace(
                    &format!("\"permutation_of\": \"endpoint/basic/gen{other}\""),
                    &twin,
                ),
        );
        mini.write(&path("gen", order), &with_clear(&text, "", "near"));
    }
    mini.edit(
        MUTATION_SHARD,
        "\n] }",
        ",\n  { \"id\": \"M-mini-stray\", \"record_mutation\": null, \"forbidden\": \"a file nobody reads\", \"reddens\": [\"endpoint/basic/stray\", \"endpoint/basic/stray-reversed\"] }\n] }",
    );
    let mut lines = red(&mini.check());
    lines.sort();
    assert_eq!(
        lines,
        ["-reversed", ""].map(|order| format!(
            "{}: lint-4: /twin: /change/file: a runner hands the operation what `endpoint/basic/gen{order}` hands it: the change of `payloads/state/far.json` reaches no input",
            path("stray", order)
        ))
    );
}

#[test]
fn a_negative_between_two_seeds_is_red() {
    // Only an order vector stands between two seeds: a negative's twin is a
    // valid file, which is assembled and authenticated, never a seed.
    let mini = with_seeds("negative-seeds");
    let seed = seed_text(&mini);
    mini.write("conformance/payloads/state/plain.json", &seed);
    mini.write(
        &format!("{VECTOR_DIR}/plain.json"),
        &vector(
            "plain",
            "positive",
            "semantic",
            "null",
            &format!(
                "\"mutations\": [],\n  {},\n  \"clear\": [{{ \"file\": \"payloads/state/plain.json\", \"schema\": \"{SEED_SCHEMA}\" }}]",
                seed_members(r#"{ "file": "payloads/state/plain.json" }"#)
            ),
        ),
    );
    seed_negatives(
        &mini,
        &[SeedRow::set(
            "s",
            seed_with(&seed, r#""org":"org-a""#, r#""org":"org-b""#),
            None,
            &set_change("/org", "\"org-b\""),
        )],
    );
    mini.edit(
        &format!("{VECTOR_DIR}/s.json"),
        "\"of\": \"endpoint/basic/gen\"",
        "\"of\": \"endpoint/basic/plain\"",
    );
    mini.edit(
        &format!("{VECTOR_DIR}/s.json"),
        "\"follows\": [\"bundle-withheld\"]",
        "\"follows\": []",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{VECTOR_DIR}/s.json: lint-4: /twin: /tree/0/content/file: a second difference from `endpoint/basic/plain`, outside the declared change and its dependents"
        )
    );
}

#[test]
fn a_placeholder_outside_p_is_red() {
    // Four zero bytes: no placeholder; the edit leaves the seed the view.
    let lines = seed_lines("seed-placeholder", |mini, seed| {
        let bytes = seed_with(seed, r#""bundle":"AAAA""#, r#""bundle":"AAAAAA""#);
        let bytes = seed_with(
            &bytes,
            &sha384_hex(mini, &[0, 0, 0]),
            &sha384_hex(mini, &[0, 0, 0, 0]),
        );
        SeedRow::edit("s", &bytes, "bom", None, 0, &[0xEF, 0xBB, 0xBF])
    });
    let line = seed_line(
        "s",
        "lint-8",
        "the seed `payloads/state/s.json` /bundle: the value is outside the closed source of the member: a seed holds a placeholder, a value its twin's recipe gives, a form of one, or a closed atom",
    );
    assert!(lines.contains(&line), "{lines:#?}");
}

#[test]
fn a_non_string_digest_beside_an_edit_is_red() {
    let lines = seed_lines("seed-second-digest", |mini, seed| {
        let digest = sha384_hex(mini, &[0, 0, 0]);
        let bytes = seed_with(seed, &format!("\"{digest}\""), "null");
        let mut row = SeedRow::edit("s", &bytes, "bom", None, 0, &[0xEF, 0xBB, 0xBF]);
        row.fails_at = Some("/bundle_sha384".to_string());
        row
    });
    assert_eq!(
        lines,
        [format!(
            "{VECTOR_DIR}/s.json: lint-4: /twin: `payloads/state/s.json` /bundle_sha384: expected the placeholder's digest as a string"
        )]
    );
}

#[test]
fn a_k_form_beside_another_change_is_red() {
    let mini = with_seeds("seed-second-fault");
    let seed = seed_with(
        &seed_text(&mini),
        r#""bundle":"AAAA""#,
        r#""bundle":"AA==""#,
    );
    let seed = seed_with(
        &seed,
        &sha384_hex(&mini, &[0, 0, 0]),
        &sha384_hex(&mini, &[0]),
    );
    let org = SeedRow::set(
        "org",
        seed_with(&seed, r#""org":"org-a""#, r#""org":"org-b""#),
        Some("/bundle"),
        r#"{ "op": "member-set", "file": "SEED", "at": "/org", "value": "org-b" }"#,
    );
    let mut bom = SeedRow::edit("bom", &seed, "bom", None, 0, &[0xEF, 0xBB, 0xBF]);
    bom.fails_at = Some("/bundle".to_string());
    seed_negatives(&mini, &[org, bom]);
    let lines = red(&mini.check());
    for id in ["org", "bom"] {
        let line = format!(
            "{VECTOR_DIR}/{id}.json: lint-4: /twin: `payloads/state/{id}.json` /bundle: only a placeholder may accompany a change elsewhere"
        );
        assert!(lines.contains(&line), "{lines:#?}");
    }
}

#[test]
fn a_k_form_off_its_placeholder_is_red() {
    // `AB` stands for one zero byte; the digest is that of three.
    let lines = seed_lines("seed-k-form", |_, seed| {
        SeedRow::set(
            "s",
            seed_with(seed, r#""bundle":"AAAA""#, r#""bundle":"AB""#),
            Some("/bundle"),
            r#"{ "op": "member-set", "file": "SEED", "at": "/bundle", "value": "AB" }"#,
        )
    });
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].starts_with(&format!(
            "{VECTOR_DIR}/s.json: lint-4: /twin: `payloads/state/s.json` /bundle_sha384: "
        )),
        "{lines:#?}"
    );
    assert!(
        lines[0].ends_with("is not the digest of the placeholder its `bundle` stands for"),
        "{lines:#?}"
    );
}

#[test]
fn bundle_withheld_on_a_non_generation_entry_is_red() {
    let mini = with_seeds("seed-empty-twin");
    mini.write(
        &format!("{VECTOR_DIR}/plain.json"),
        &vector(
            "plain",
            "positive",
            "semantic",
            "null",
            &format!(
                "\"mutations\": [],\n  {}",
                seed_members(r#"{ "empty": true }"#)
            ),
        ),
    );
    let seed = seed_text(&mini);
    seed_negatives(
        &mini,
        &[SeedRow::edit(
            "s",
            &seed,
            "bom",
            None,
            0,
            &[0xEF, 0xBB, 0xBF],
        )],
    );
    mini.edit(
        &format!("{VECTOR_DIR}/s.json"),
        "\"of\": \"endpoint/basic/gen\"",
        "\"of\": \"endpoint/basic/plain\"",
    );
    assert_eq!(
        one(&mini.check()),
        format!(
            "{VECTOR_DIR}/s.json: lint-4: /twin: `bundle-withheld`: `/tree/0/content` is no seed in the vector, or no assembled generation in the twin: the dependent stands between a seed and its assembled generation file"
        )
    );
}

#[test]
fn an_edit_whose_bytes_are_not_its_class_is_red() {
    // The witness repeats `org` with another value: `,"org":"org-b"` for
    // `,"org":"org-a"`.
    let mut end = 0;
    let lines = seed_lines("seed-edit-bytes", |_, seed| {
        end = seed.find(r#""org":"org-a""#).expect("org") + r#""org":"org-a""#.len();
        SeedRow::edit(
            "s",
            seed,
            "duplicate",
            Some("/org"),
            end,
            br#","org":"org-b""#,
        )
    });
    let insert: String = br#","org":"org-a""#.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(
        lines,
        [seed_line(
            "s",
            "lint-4",
            &format!(
                "/edit: `duplicate` inserts `{insert}` at {end}, removing 0 byte(s), in the canonical seed `payloads/state/s.json`: the edit declares other bytes"
            )
        )]
    );
}

#[test]
fn a_declared_edit_the_seed_does_not_hold_is_red() {
    // The seed holds a byte order mark, and the change declares a null after
    // the value.
    let lines = seed_lines("seed-edit-declared", |_, seed| {
        let held = SeedRow::edit("s", seed, "bom", None, 0, &[0xEF, 0xBB, 0xBF]);
        let change = format!(
            r#"{{ "op": "member-added", "at": "/tree/0/content/edit", "value": {{ "class": "trailing-null", "at": {}, "remove": 0, "insert": "206e756c6c" }} }}"#,
            seed.len()
        );
        SeedRow { change, ..held }
    });
    assert_eq!(
        lines,
        [format!(
            "{VECTOR_DIR}/s.json: lint-4: /twin: /change/value: the vector holds another value at `/tree/0/content/edit`"
        )]
    );
}

#[test]
fn a_view_that_differs_twice_from_its_twin_is_red() {
    let lines = seed_lines("seed-twice", |_, seed| {
        let bytes = seed_with(seed, r#""org":"org-a""#, r#""org":"org-b""#);
        SeedRow::set(
            "s",
            seed_with(&bytes, r#""writer":"w""#, r#""writer":"x""#),
            None,
            r#"{ "op": "member-set", "file": "SEED", "at": "/org", "value": "org-b" }"#,
        )
    });
    assert_eq!(
        lines,
        [format!(
            "{VECTOR_DIR}/s.json: lint-4: /twin: `payloads/state/s.json` /writer: the seed differs from the clear view of `org-a/generation` outside the declared change, `bundle` and `bundle_sha384`: a second difference"
        )]
    );
}

/// The seed miniature with `generation-m` and its sibling, the generation
/// of `org-a` with `member` of its fill set to `value`, and the negatives
/// `m` and `m-reversed`, siblings in the other order, each the twin of
/// `gen` or `gen-reversed` by a recipe member set at `at`.
fn with_recipe_member_set(name: &str, from: &str, to: &str, at: &str, value: &str) -> Mini {
    generation_negatives(name, |mini, recipe, sibling, path| {
        let text = mini.read(&format!("conformance/recipes/org-a/{recipe}.json"));
        let text = text.replacen(from, to, 1).replacen(
            &format!("\"permutation_of\": \"org-a/{sibling}\""),
            &format!("\"permutation_of\": \"org-a/{sibling}-m\""),
            1,
        );
        mini.write(&format!("conformance/{path}"), &text);
        format!(r#"{{ "op": "member-set", "file": "{path}", "at": "{at}", "value": {value} }}"#)
    })
}

/// Write the changed generation and declare its one change in both orders.
fn generation_negatives(name: &str, prepare: impl Fn(&Mini, &str, &str, &str) -> String) -> Mini {
    let mini = with_seeds(name);
    let mut entries = Vec::new();
    for (id, other, recipe, sibling, twin) in [
        (
            "m",
            "m-reversed",
            "generation",
            "generation-reversed",
            "gen",
        ),
        (
            "m-reversed",
            "m",
            "generation-reversed",
            "generation",
            "gen-reversed",
        ),
    ] {
        let path = format!("recipes/org-a/{recipe}-m.json");
        let change = prepare(&mini, recipe, sibling, &path);
        let content = generation_content(&mini, &format!("org-a/{recipe}-m"));
        let members = seed_members(&content).replace(
            r#""expect": { "outcome": "accepted", "canonical": "https://a.example/v1" }"#,
            r#""expect": { "outcome": "refused" }"#,
        );
        mini.write(
            &format!("{VECTOR_DIR}/{id}.json"),
            &vector(
                id,
                "negative",
                "semantic",
                "null",
                &format!(
                    "\"mutations\": [\"M-mini-{id}\"],\n  {members},\n  \"permutation_of\": \"endpoint/basic/{other}\",\n  \"twin\": {{ \"of\": \"endpoint/basic/{twin}\", \"change\": {change}, \"follows\": [\"digest-recomputed\"] }}"
                ),
            ),
        );
        entries.push(format!(
            r#"  {{ "id": "M-mini-{id}", "record_mutation": null, "forbidden": "the generation of {id} accepted", "reddens": ["endpoint/basic/{id}"] }}"#
        ));
    }
    mini.write(
        MUTATION_SHARD,
        &format!(
            "{{ \"mutations_format\": 1, \"entries\": [\n  {{ \"id\": \"M-mini-dash-accepted\", \"record_mutation\": null, \"forbidden\": \"a dash accepted in a label\", \"reddens\": [\"endpoint/basic/bad-scheme\"] }},\n  {{ \"id\": \"M-mini-environment-ignored\", \"record_mutation\": null, \"forbidden\": \"the environment ignored\", \"reddens\": [\"endpoint/basic/semantic\"] }},\n{}\n] }}\n",
            entries.join(",\n")
        ),
    );
    mini
}

#[test]
fn a_generation_writer_is_not_a_segment() {
    let mini = generation_negatives("writer-not-segment", |mini, recipe, sibling, path| {
        let source = mini.read(&format!("conformance/recipes/org-a/{recipe}.json"));
        let text = source
            .replace(
                r#""writer": { "text": "w" }"#,
                r#""writer": { "text": "x" }"#,
            )
            .replace(
                &format!("\"org-a/{sibling}\""),
                &format!("\"org-a/{sibling}-m\""),
            );
        mini.write(&format!("conformance/{path}"), &text);
        format!(r#"{{ "op": "segment-replaced", "file": "{path}", "at": "/writer" }}"#)
    });
    let lines = red(&mini.check());
    for (id, recipe) in [("m", "generation"), ("m-reversed", "generation-reversed")] {
        let line = format!(
            "{VECTOR_DIR}/{id}.json: lint-4: /twin: /change/at: `/writer` is no slot whose segment tells `org-a/{recipe}-m` from `org-a/{recipe}`"
        );
        assert!(lines.contains(&line), "{lines:#?}");
    }
}

#[test]
fn a_nested_signature_change_recomputes_the_stored_bundle_digest() {
    let mini = generation_negatives("seed-row-n", |mini, recipe, sibling, path| {
        let (order, other, index) = if recipe == "generation" {
            ("", "-reversed", 1)
        } else {
            ("-reversed", "", 0)
        };
        let original = segments::for_signer(
            "org-a/snapshot",
            "test-root-1-snapshot-1",
            "ES384",
            "signature",
        );
        let altered = "segments/org-a/snapshot/signature.test-root-1-snapshot-1x.es384.b64u";
        let text = mini.read(&format!("conformance/{original}"));
        let first = if text.starts_with('A') { "B" } else { "A" };
        mini.write(
            &format!("conformance/{altered}"),
            &format!("{first}{}", &text.trim_end()[1..]),
        );
        for kind in ["snapshot", "bundle"] {
            let text = mini
                .read(&format!("conformance/recipes/org-a/{kind}{order}.json"))
                .replacen(
                    &format!("\"org-a/{kind}{other}\""),
                    &format!("\"org-a/{kind}-n{other}\""),
                    1,
                );
            let text = if kind == "snapshot" {
                let (prefix, rest) = text.split_once(&original).expect("the signature segment");
                format!(
                    "{prefix}{altered}{}",
                    rest.replacen(r#""expect": "verifies""#, r#""expect": "fails""#, 1)
                )
            } else {
                text.replace("org-a/snapshot", "org-a/snapshot-n")
            };
            mini.write(
                &format!("conformance/recipes/org-a/{kind}-n{order}.json"),
                &text,
            );
        }
        let bundle = format!("org-a/bundle-n{order}");
        let digest = sha384_hex(mini, &assembled_bytes(mini, &bundle));
        mini.write(
            &format!("conformance/{path}"),
            &generation_recipe(
                &format!("org-a/{sibling}-m"),
                &bundle,
                &digest,
                &generation_trust(mini),
                "w",
            ),
        );
        format!(
            r#"{{ "op": "segment-replaced", "file": "{path}", "at": "/bundle/snapshot/signatures/{index}/signature" }}"#
        )
    });
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_trust_refused_after_authentication_is_a_recipe_member_set() {
    let mini = with_recipe_member_set(
        "seed-row-m",
        r#""profile_version": { "integer": 12 }"#,
        r#""profile_version": { "integer": 13 }"#,
        "/fill/trust/profile_version/integer",
        "13",
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_recipe_member_set_off_an_integer_or_a_source_is_red() {
    let mini = with_recipe_member_set(
        "seed-row-m-text",
        r#""writer": { "text": "w" }"#,
        r#""writer": { "text": "x" }"#,
        "/fill/writer/text",
        "\"x\"",
    );
    let lines = red(&mini.check());
    let line = |id: &str, recipe: &str| {
        format!(
            "{VECTOR_DIR}/{id}.json: lint-4: /twin: /change/at: `/fill/writer/text` names no `integer` of a version slot and no `source` of a trust digest of `org-a/{recipe}-m`: a member set in a generation recipe changes one of those"
        )
    };
    assert_eq!(
        lines,
        [
            line("m-reversed", "generation-reversed"),
            line("m", "generation")
        ]
    );
}

// Files left in place, the tree carried across steps (record 0007, section
// 3, rule 2, row "Tree and environment", as the owner's answer on the plan
// of #142 amends it): lint rule 9's rewrite guard.

#[test]
fn an_expectation_that_rewrites_or_drops_an_entry_is_red() {
    // The tree before holds the generation of `org-a` at mode 0600 and a
    // lock; the expected tree holds it at 0640 and drops the lock.
    let mini = with_generation("rewrite-guard", "w");
    let content = generation_content(&mini, "org-a/generation");
    let key = generation_path("HOME", "org-a");
    let lock = key.replace("generation.json", "lock");
    let entry = |mode: &str| {
        format!(
            r#"{{ "root": "HOME", "path": "{key}", "type": "file", "mode": "{mode}", "content": {content} }}"#
        )
    };
    mini.write(
        "conformance/format/operations/endpoint.canonical/expect.schema.json",
        EXPECT_WITH_BYTES,
    );
    lone_vector(
        &mini,
        &format!(
            r#""environment": {{ "HOME": "scratch" }},
  "tree": [ {}, {{ "root": "HOME", "path": "{lock}", "type": "file", "mode": "0600", "content": {{ "empty": true }} }} ],
  "input": {{ "endpoint": "https://a.example/v1" }}, "expect": {{ "outcome": "accepted", "tree": [ {} ] }}"#,
            entry("0600"),
            entry("0640")
        ),
    );
    let lines = red(&mini.check());
    for line in [
        format!(
            "{LONE}: lint-9: /expect/tree: the entry `HOME` `{key}` is not the entry of the same key in /tree: this entry must be preserved"
        ),
        format!(
            "{LONE}: lint-9: /expect/tree: the entry `HOME` `{lock}` of /tree is missing: this entry must be preserved"
        ),
    ] {
        assert!(lines.contains(&line), "{lines:#?}");
    }
}

// The stored bundle of two siblings in the other order (record 0007,
// section 3, rule 2, row `permutation_of`, as the owner's answer on the
// plan of #142 amends it): lint rule 7.

#[test]
fn a_hint_derived_from_another_place_than_the_tree_before_is_red() {
    // The expected tree holds the same bytes as the tree before: the value
    // is right, the place is not.
    let digest = nested_digest("read-provenance-scratch");
    let probe = with_generation("read-provenance-probe", "w");
    let mini = with_read(
        "read-provenance",
        &read_expect(&probe, &digest),
        &DERIVED_NESTED.replace("\"/tree/0/content\"", "\"/expect/tree/0/content\""),
    );
    assert_eq!(
        one_of_read(&mini),
        format!(
            "{READ_FILE}: lint-7: /expect/generation/bundle_sha384: the stored bundle's digest is derived from `/tree/0/content`, the generation of the tree before the operation at its target, nested at `/bundle`"
        )
    );
}

#[test]
fn a_hint_derived_from_another_organisations_generation_is_red() {
    // `org-b`'s key holds the same generation, first in the tree: equal
    // values, another target.
    let digest = nested_digest("read-org-scratch");
    let probe = with_generation("read-org-probe", "w");
    let mini = with_read("read-org", &read_expect(&probe, &digest), DERIVED_NESTED);
    for file in [READ_FILE, READ_REVERSED] {
        let text = mini.read(file);
        let entry_start = text.find("[ { \"root\": \"HOME\"").expect("a tree") + 2;
        let entry_end = entry_start + text[entry_start..].find(" } ]").expect("its end") + 2;
        let entry = text[entry_start..entry_end].to_string();
        let other = entry.replace("/orgs/org-a/", "/orgs/org-b/");
        mini.write(
            file,
            &text.replace(&format!("[ {entry} ]"), &format!("[ {other}, {entry} ]")),
        );
    }
    assert_eq!(
        one_of_read(&mini),
        format!(
            "{READ_FILE}: lint-7: /expect/generation/bundle_sha384: the stored bundle's digest is derived from `/tree/1/content`, the generation of the tree before the operation at its target, nested at `/bundle`"
        )
    );
}

#[test]
fn siblings_whose_operations_differ_in_a_member_are_red() {
    // Two member-added at the top of the envelope, whose values differ:
    // the complete descriptor tells them apart.
    let mini = with_recipes("sibling-op-name");
    for (file, at, value) in [(PROFILE, "", "1"), (PROFILE_REVERSED, "", "2")] {
        mini.edit(
            file,
            "  \"template\": \"envelope/1\",\n",
            &format!(
                "  \"template\": \"envelope/1\",\n  \"operation\": {{ \"op\": \"member-added\", \"at\": \"{at}\", \"name\": \"header\", \"value\": \"{value}\" }},\n  \"fixture\": \"format/fixtures/envelope/reject-member-added.json\",\n"
            ),
        );
    }
    let run = mini.check();
    assert!(
        rule7_of(&run, PROFILE).contains(&format!(
            "{PROFILE}: lint-7: /permutation_of: the operations of `org-a/profile-reversed`, with those of the recipes it reaches, are not those of `org-a/profile` with each entry they name in its new place, and the same fixtures"
        )),
        "{}",
        run.stdout
    );
}

// The target of the stored bundle's digest (record 0007, section 3, rule
// 2, row `permutation_of`, as the owner's answer on the plan of #142
// amends it): lint rule 7 finds the tree before every operation, an
// `admit` and a step included, and the organisation the carrier names.

const ADMIT_FILE: &str = "conformance/vectors/admit/digest/admit.json";
const ADMIT_REVERSED: &str = "conformance/vectors/admit/digest/admit-reversed.json";
const IMPORT_FILE: &str = "conformance/vectors/state.import/unchanged/unchanged.json";
const IMPORT_REVERSED: &str = "conformance/vectors/state.import/unchanged/unchanged-reversed.json";
const RECORD_FILE: &str = "payloads/applied.json";
const RECORD_SCHEMA: &str = "urn:equipage:contract:applied-record:1";
const ADMIT_VERDICT: &str =
    r#"{"state":"valid","cause":null,"valid_until":"2027-01-21T10:00:00Z"}"#;
const ADMIT_INPUT: &str = r#"{ "applied": { "file": "payloads/applied.json" }, "resource": "llm-main", "identity": { "kind": "absent" }, "time": "2027-01-01T00:00:00Z" }"#;

/// The lines of the lint's findings on `file`.
fn lines_of(mini: &Mini, file: &str) -> Vec<String> {
    red(&mini.check())
        .into_iter()
        .filter(|line| line.starts_with(file))
        .collect()
}

/// The miniature with the schemas `admit` reads.
fn with_admit_schemas(name: &str) -> Mini {
    let mini = with_generation(name, "w");
    copy_into(&mini, "conformance/format/host-operations.schema.json");
    copy_into(&mini, "conformance/format/operations/admit");
    copy_into(&mini, "crates/equipage-contract/schemas");
    mini
}

/// The applied record of `org`, its hint `hint`, as a compact JSON text.
fn admit_record(org: &str, hint: &str) -> String {
    r#"{"applied_format":1,"root":"ROOT","org":"ORG","position":{"delegation_version":4,"profile_version":12,"snapshot_version":9,"delegation_sha384":"24ee8acf185308fbf21d2057fed602c7c65ce3b4f78a4f679090f2bc3a01b390b35dbe243d82021faa198f57f2e36d93","profile_sha384":"071a5b10d12b77f319fe0fad6eff2d1514d4c3176453fed626b1890ce22382810550b739c5564c188e04a5d0727aa8a4","snapshot_sha384":"126e77b1906108df2b057cf95730291e6ef3615d41cb4db36cb1118045e388e6545a8bf10851339bc6dc0a0270da7eb6"},"delegation_expires_at":"2027-06-01T00:00:00Z","profile_expires_at":"2027-03-01T00:00:00Z","resources":[{"root":"ROOT","organisation":{"id":"ORG","name":"Example Organisation"},"resource":"llm-main","destination":"https://llm.example.org/gateway","network":"public","notice":{"id":"llm-content","version":3}}],"binding":{"answer":"verified","anchor":{"kind":"email_domain","value":"example.org"}},"valid_until":"2027-01-21T10:00:00Z","bundle_sha384":"HINT"}"#
        .replace("ROOT", MINI_ROOT_SHA384)
        .replace("ORG", org)
        .replace("HINT", hint)
}

/// The destination of an admission of `org`.
fn admit_destination(org: &str) -> String {
    r#"{"organisation":{"id":"ORG","name":"Example Organisation"},"resource":"llm-main","endpoint":{"origin":"https://llm.example.org","root":"https://llm.example.org/gateway","openai_v1":"https://llm.example.org/gateway/v1"},"network":"public","valid_until":"2027-01-21T10:00:00Z"}"#
        .replace("ORG", org)
}

/// The entry of the record of `org` for its one resource.
fn admit_entry(org: &str) -> String {
    let record = admit_record(org, "");
    let (_, rest) = record.split_once(r#""resources":["#).expect("resources");
    let (entry, _) = rest.split_once(r#"],"binding""#).expect("their end");
    entry.to_string()
}

/// The two siblings in the other order of an `admit` of the record of
/// `org` (its own hint, the clear file `payloads/applied.json`): `admit`
/// stores `org-a/generation` and `admit-reversed`
/// `org-a/generation-reversed`. Each expects the refreshed record that
/// `expected` gives for the digest of its stored bundle. With `before`, a
/// read of `org-a` is a step before the admit; the admit's hint is derived
/// from the entry at `assembled` in both.
fn with_admit_pair(
    name: &str,
    org: &str,
    expected: &dyn Fn(&str) -> String,
    assembled: &str,
    before: bool,
) -> Mini {
    let probe = with_generation("admit-pair-probe", "w");
    let forward = sha384_hex(&probe, &assembled_bytes(&probe, "org-a/bundle"));
    let backward = sha384_hex(&probe, &assembled_bytes(&probe, "org-a/bundle-reversed"));
    let mini = with_admit_schemas(name);
    if before {
        copy_into(&mini, "conformance/format/operations/state/read");
    }
    mini.write(
        &format!("conformance/{RECORD_FILE}"),
        &admit_record(org, &"1".repeat(96)),
    );
    for (file, id, other, recipe, digest) in [
        (
            ADMIT_FILE,
            "admit",
            "admit-reversed",
            "org-a/generation",
            forward,
        ),
        (
            ADMIT_REVERSED,
            "admit-reversed",
            "admit",
            "org-a/generation-reversed",
            backward,
        ),
    ] {
        let tree = generation_tree(&generation_content(&mini, recipe));
        let admitted = format!(
            r#"{{ "outcome": "admitted", "destination": {}, "applied_verdict": {ADMIT_VERDICT}, "applied": {}, "entry": {} }}"#,
            admit_destination(org),
            expected(&digest),
            admit_entry(org)
        );
        let (run, at, read) = if before {
            let read = read_expect(&probe, &digest).replace("TREE", &tree);
            (
                format!(
                    r#""steps": [ {{ "operation": "state/read", "input": {{ "organisation": "org-a", "applied": null, "time": "2027-01-01T00:00:00Z" }}, "expect": {read} }}, {{ "operation": "admit", "input": {ADMIT_INPUT}, "expect": {admitted} }} ]"#
                ),
                "/steps/1/expect/applied/bundle_sha384",
                r#"{ "derivation": "bundle-sha384", "at": "/steps/0/expect/generation/bundle_sha384", "parts": [{ "assembled": "/tree/0/content", "nested": "/bundle" }] }, "#,
            )
        } else {
            (
                format!(
                    r#""input": {ADMIT_INPUT},
  "expect": {admitted}"#
                ),
                "/expect/applied/bundle_sha384",
                "",
            )
        };
        mini.write(
            file,
            &format!(
                r#"{{
  "vector_format": 1, "id": "admit/digest/{id}", "kind": "positive",
  "operation": "admit", "layer": "state",
  "rules": ["0003#41"], "coverage": [], "provisional": null, "requires": ["time"],
  "build": "test-root-1", "seen_red": null, "mutations": [],
  "environment": {{ "HOME": "scratch" }},
  "tree": {tree},
  {run},
  "clear": [{{ "file": "{RECORD_FILE}", "schema": "{RECORD_SCHEMA}" }}],
  "permutation_of": "admit/digest/{other}",
  "derived": [ {read}{{ "derivation": "bundle-sha384", "at": "{at}", "parts": [{{ "assembled": "{assembled}", "nested": "/bundle" }}] }}]
}}
"#
            ),
        );
    }
    mini
}

/// The position of the generation of `org-a`.
fn position_of(mini: &Mini) -> String {
    let payload = |kind: &str| {
        sha384_hex(
            mini,
            mini.read(&format!("conformance/payloads/org-a/{kind}.json"))
                .as_bytes(),
        )
    };
    format!(
        r#"{{ "delegation_version": 4, "profile_version": 12, "snapshot_version": 9, "delegation_sha384": "{}", "profile_sha384": "{}", "snapshot_sha384": "{}" }}"#,
        payload("delegation"),
        payload("profile"),
        payload("snapshot")
    )
}

/// Keys in the order requested: base, equipage, roots, fingerprint, orgs,
/// lock, organisation, generation and temporary file. F is another org's
/// generation, l the directory above the base, x a file in its place. A
/// different order changes the pointers, not the keys.
fn publication_tree(content: &str, entries: &str) -> String {
    let root = format!(".local/state/equipage/roots/{MINI_ROOT_SHA384}");
    let generation = generation_path("HOME", "org-a");
    let mut tree = Vec::new();
    for key in entries.chars() {
        let path = match key {
            'l' | 'x' => ".local".to_string(),
            'b' => ".local/state".to_string(),
            'e' => ".local/state/equipage".to_string(),
            'r' => ".local/state/equipage/roots".to_string(),
            'f' => root.clone(),
            'o' => format!("{root}/orgs"),
            'L' => format!("{root}/lock"),
            'O' => format!("{root}/orgs/org-a"),
            'G' => generation.clone(),
            'T' => format!("{generation}.tmp"),
            'F' => generation.replace("/org-a/", "/org-b/"),
            _ => panic!("unknown publication key {key}"),
        };
        let file = match key {
            'G' | 'F' => Some(content),
            'L' | 'T' | 'x' => Some(r#"{ "empty": true }"#),
            _ => None,
        };
        tree.push(if let Some(bytes) = file {
            format!(r#"{{ "root": "HOME", "path": "{path}", "type": "file", "mode": "0600", "content": {bytes} }}"#)
        } else {
            format!(r#"{{ "root": "HOME", "path": "{path}", "type": "directory", "mode": "0700" }}"#)
        });
    }
    format!("[ {} ]", tree.join(", "))
}

fn publication_answer(mini: &Mini, outcome: &str, digest: &str, tree: &str, first: bool) -> String {
    if matches!(outcome, "published" | "unchanged") {
        return format!(
            r#"{{ "outcome": "{outcome}", "generation": {{ "bundle_sha384": "{digest}", "position": {} }}, "validity": {{ "state": "valid", "cause": null, "valid_until": "2027-02-02T00:00:00Z" }}, "first_import": {first}, "binding": {{ "answer": "verified", "anchor": {{ "kind": "email_domain", "value": "example.org" }} }}, "tree": {tree} }}"#,
            position_of(mini)
        );
    }
    let (code, detail) = match outcome {
        "2" | "3" | "6" | "7" | "8" => (
            "state_io",
            format!(
                r#"{{ "step": {outcome}, "uncertain": {} }}"#,
                outcome == "8"
            ),
        ),
        code => (code, "null".to_string()),
    };
    format!(
        r#"{{ "outcome": "refused", "code": "{code}", "document": null, "signer": null, "detail": {detail}, "tree": {tree} }}"#
    )
}

fn publication_pair(name: &str, outcome: &str, stepped: bool, before: &str, after: &str) -> Mini {
    publication_over(with_generation(name, "w"), outcome, stepped, before, after)
}

fn publication_over(mini: Mini, outcome: &str, stepped: bool, before: &str, after: &str) -> Mini {
    copy_into(&mini, "conformance/format/host-operations.schema.json");
    copy_into(&mini, "conformance/format/operations/state/import");
    copy_into(&mini, "crates/equipage-contract/schemas");
    for (file, id, other, order) in [
        (IMPORT_FILE, "unchanged", "unchanged-reversed", ""),
        (
            IMPORT_REVERSED,
            "unchanged-reversed",
            "unchanged",
            "-reversed",
        ),
    ] {
        let recipe = format!("org-a/bundle{order}");
        let bytes = assembled_bytes(&mini, &recipe);
        let held = sha384_hex(&mini, &bytes);
        let content = generation_content(&mini, &format!("org-a/generation{order}"));
        let tree = publication_tree(&content, before);
        let expect = publication_answer(
            &mini,
            outcome,
            &held,
            &publication_tree(&content, after),
            !before.contains('G'),
        );
        let input = format!(
            r#"{{ "bundle": {{ "assemble": "{recipe}", "sha384": "{held}", "len": {} }}, "identity": {{ "kind": "absent" }}, "applied": null, "time": "2027-01-01T00:00:00Z" }}"#,
            bytes.len()
        );
        let (prefix, run) = if stepped {
            (
                "/steps/0",
                format!(
                    r#""steps": [ {{ "operation": "state/import", "input": {input}, "expect": {expect} }} ]"#
                ),
            )
        } else {
            ("", format!("\"input\": {input},\n  \"expect\": {expect}"))
        };
        let part = match outcome {
            "published" => format!(r#"{{ "assembled": "{prefix}/input/bundle" }}"#),
            "unchanged" => format!(
                r#"{{ "assembled": "/tree/{}/content", "nested": "/bundle" }}"#,
                before.find('G').unwrap()
            ),
            _ => String::new(),
        };
        let derived = if part.is_empty() {
            String::new()
        } else {
            format!(
                r#",
  "derived": [{{ "derivation": "bundle-sha384", "at": "{prefix}/expect/generation/bundle_sha384", "parts": [{part}] }}]"#
            )
        };
        mini.write(
            file,
            &format!(
                r#"{{
  "vector_format": 1, "id": "state.import/unchanged/{id}", "kind": "positive",
  "operation": "state/import", "layer": "state",
  "rules": ["0006#7"], "coverage": [], "provisional": null, "requires": ["time"],
  "build": "test-root-1", "seen_red": null, "mutations": [],
  "environment": {{ "HOME": "scratch" }},
  "tree": {tree},
  {run},
  "permutation_of": "state.import/unchanged/{other}"{derived}
}}
"#
            ),
        );
    }
    mini
}

fn with_publication(name: &str, outcome: &str, stepped: bool) -> Mini {
    publication_pair(name, outcome, stepped, "b", "GberfoLO")
}

fn with_unchanged(name: &str, assembled: &str) -> Mini {
    let mini = publication_pair(name, "unchanged", false, "FGberfoLOT", "FGberfoLOT");
    if assembled != "/tree/1/content" {
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            mini.edit(file, "/tree/1/content", assembled);
        }
    }
    mini
}

fn publication_green(mini: &Mini, case: &str) {
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{case}: {}{}", run.stdout, run.stderr);
}

fn publication_red(mini: &Mini, rule: &str, detail: &str) {
    let lines = red(&mini.check());
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with(&format!("{file}: lint-{rule}"))
                    && line.contains(detail)),
            "{rule}, {detail}: {lines:#?}"
        );
    }
}

#[test]
fn publication_effects_follow_the_reached_step_standalone_and_in_a_sequence() {
    for stepped in [false, true] {
        for (outcome, before, after) in [
            ("bundle_invalid", "", ""),
            ("2", "b", "ber"),
            ("3", "b", "berfo"),
            ("3", "b", "berfoL"),
            ("state_locked", "b", "berfoL"),
            ("state_corrupt", "berfoOGT", "TGOberfoL"),
            ("unchanged", "GberfoOT", "TberfoLOG"),
            ("6", "b", "berfoL"),
            ("6", "b", "berfoLO"),
            ("6", "GberfoLOT", "GberfoLOT"),
            ("6", "GberfoLOT", "GberfoLO"),
            ("7", "b", "berfoL"),
            ("7", "b", "berfoLO"),
            ("7", "GberfoLOT", "GberfoLO"),
            ("8", "b", "GberfoLO"),
            ("published", "b", "GberfoLO"),
        ] {
            let case = format!("publication-{outcome}-{before}-{after}-{stepped}");
            let mini = publication_pair(&case, outcome, stepped, before, after);
            publication_green(&mini, &case);
        }
    }
}

// The base under HOME that does not exist (record 0006, section 7, step 2, as
// the owner's answer R8 amends it).

#[test]
fn publication_creates_the_missing_path_of_the_base() {
    std::thread::scope(|scope| {
        for (outcome, before, after) in [
            // A refusal of step 1 leaves nothing.
            ("bundle_invalid", "", ""),
            // Step 2 stops at any directory of the path, or before the first.
            ("2", "", ""),
            ("2", "", "l"),
            ("2", "l", "l"),
            ("2", "l", "lb"),
            ("2", "", "lbe"),
            // A file in the place of the directory above the base.
            ("2", "x", "x"),
            // The base is judged once it is created.
            ("state_dir_untrusted", "", "lb"),
            ("3", "", "lberfo"),
            ("state_locked", "", "lberfoL"),
            ("published", "", "GlberfoLO"),
            ("published", "l", "GlberfoLO"),
        ] {
            scope.spawn(move || {
                let case = format!("publication-base-{outcome}-{before}-{after}");
                let mini = publication_pair(&case, outcome, false, before, after);
                publication_green(&mini, &case);
            });
        }
    });
}

#[test]
fn publication_rejects_a_base_created_otherwise() {
    std::thread::scope(|scope| {
        for (name, outcome, before, after, key) in [
            // Step 1 creates nothing.
            ("step-1", "bundle_invalid", "", "l", ".local`"),
            // Every directory of the path is listed, from the top.
            ("no-parent", "published", "", "GberfoLO", ".local`"),
            ("no-base", "published", "", "GlerfoLO", ".local/state`"),
            ("no-parent-2", "2", "", "b", ".local`"),
            // A file above the base stops step 2, and no later step runs.
            (
                "file",
                "3",
                "x",
                "x",
                ".local` (before: /tree): expected a directory above the base",
            ),
            // A stored entry says that its directories exist.
            (
                "stored",
                "state_locked",
                "FL",
                "FLlberfo",
                ".local` (before: /tree): an existing directory is required above stored entries",
            ),
            // The base is judged once it is created.
            ("untrusted", "state_dir_untrusted", "", "", ".local`"),
            (
                "untrusted-half",
                "state_dir_untrusted",
                "",
                "l",
                ".local/state`",
            ),
            // A base refused stops step 2 before the protocol's directories.
            (
                "untrusted-below",
                "state_dir_untrusted",
                "",
                "lbe",
                ".local/state/equipage` is in no entry of",
            ),
            (
                "untrusted-lock",
                "state_dir_untrusted",
                "",
                "lberfoL",
                ".local/state/equipage` is in no entry of",
            ),
            (
                "untrusted-file",
                "state_dir_untrusted",
                "x",
                "x",
                ".local` (before: /tree): expected a directory above the base",
            ),
        ] {
            scope.spawn(move || {
                let case = format!("publication-base-off-{name}");
                let mini = publication_pair(&case, outcome, false, before, after);
                publication_red(&mini, "9: /expect/tree:", key);
            });
        }
    });
}

#[test]
fn a_new_generation_with_a_padding_is_red() {
    let mini = with_publication("publication-padded", "published", false);
    for (file, recipe) in [
        (IMPORT_FILE, "org-a/generation"),
        (IMPORT_REVERSED, "org-a/generation-reversed"),
    ] {
        mini.edit(
            file,
            &generation_content(&mini, recipe),
            &padded_content(&mini, recipe, 1),
        );
    }
    publication_red(
        &mini,
        "9: /expect/tree:",
        "/content/padding: a new generation is written without padding",
    );
}

#[test]
fn publication_creates_the_path_of_the_base_with_mode_0700_and_keeps_what_exists() {
    let entry = |mode: &str| format!(r#""path": ".local", "type": "directory", "mode": "{mode}""#);
    let edited = |name: &str, before: &str, modes: [&str; 2]| {
        let mini = publication_pair(name, "published", false, before, "GlberfoLO");
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            let text = mini.read(file);
            let (start, end) = text.split_once("\"expect\"").expect("an expectation");
            mini.write(
                file,
                &format!(
                    "{}\"expect\"{}",
                    start.replace(&entry("0700"), &entry(modes[0])),
                    end.replace(&entry("0700"), &entry(modes[1]))
                ),
            );
        }
        mini
    };
    publication_red(
        &edited("publication-base-mode", "", ["0700", "0755"]),
        "9: /expect/tree:",
        ".local` (before: /tree): a new directory requires type directory and mode 0700",
    );
    // An existing directory above the base: its mode is neither judged nor
    // changed.
    publication_green(
        &edited("publication-base-kept", "l", ["0777", "0777"]),
        "an open directory above the base",
    );
    publication_red(
        &edited("publication-base-changed", "l", ["0777", "0700"]),
        "9: /expect/tree:",
        "`HOME` `.local` is not the entry of the same key in /tree",
    );
}

#[test]
fn publication_rejects_an_effect_outside_the_reached_step() {
    for (outcome, before, after, key) in [
        ("bundle_invalid", "b", "be", "/equipage`"),
        ("2", "b", "br", "/equipage"),
        ("2", "b", "berfoL", "/lock`"),
        ("3", "b", "berf", "/orgs`"),
        ("3", "b", "berfoLO", "/orgs/org-a`"),
        ("state_locked", "b", "berfoLO", "/orgs/org-a`"),
        (
            "state_corrupt",
            "berfoLOGT",
            "berfoLOG",
            "generation.json.tmp`",
        ),
        ("unchanged", "GberfoOT", "GberfoOT", "/lock`"),
        ("unchanged", "GberfoLOT", "GberfoLO", "generation.json.tmp`"),
        ("6", "b", "berfoLOT", "generation.json.tmp`"),
        ("6", "GberfoLO", "berfoLO", "generation.json`"),
        ("7", "GberfoLOT", "GberfoLOT", "generation.json.tmp`"),
        ("7", "b", "GberfoLO", "generation.json`"),
        ("8", "b", "berfoLO", "generation.json`"),
        ("8", "b", "GberfoLOT", "generation.json.tmp`"),
        ("published", "", "GerfoLO", ".local/state`"),
        ("published", "b", "GbefoLO", "/roots`"),
        ("published", "b", "GberfoO", "/lock`"),
        ("published", "b", "GberfoL", "/orgs/org-a`"),
        ("published", "b", "berfoLO", "generation.json`"),
        ("published", "b", "GberfoLOT", "generation.json.tmp`"),
        ("published", "bF", "GberfoLO", "/org-b/generation.json`"),
    ] {
        let mini = publication_pair("publication-off", outcome, true, before, after);
        publication_red(&mini, "9: /steps/0/expect/tree:", key);
    }
}

#[test]
fn publication_requires_exact_creation_modes_and_an_empty_lock() {
    for (path, from, to, detail) in [
        (
            "/equipage",
            r#""directory", "mode": "0700""#,
            r#""directory", "mode": "0750""#,
            "0700",
        ),
        (
            "/orgs/org-a",
            r#""directory", "mode": "0700""#,
            r#""directory", "mode": "0750""#,
            "0700",
        ),
        (
            "/lock",
            r#""file", "mode": "0600""#,
            r#""file", "mode": "0640""#,
            "0600",
        ),
        (
            "/generation.json",
            r#""file", "mode": "0600""#,
            r#""file", "mode": "0640""#,
            "0600",
        ),
        (
            "/lock",
            r#""file", "mode": "0600", "content": { "empty": true }"#,
            r#""directory", "mode": "0700""#,
            "/lock`",
        ),
    ] {
        let mini = with_publication("publication-mode", "published", false);
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            let entry = |fields: &str| format!(r#"{path}", "type": {fields}"#);
            mini.edit(file, &entry(from), &entry(to));
        }
        publication_red(&mini, "9: /expect/tree:", detail);
    }
}

#[test]
fn publication_preserves_the_permanent_lock_and_the_other_scratch_root() {
    let mini = publication_pair("publication-lock", "published", false, "berfoL", "GberfoLO");
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        let text = mini.read(file).replace(r#""HOME": "scratch""#, r#""HOME": "scratch", "XDG_STATE_HOME": "scratch""#)
            .replace(r#""root": "HOME""#, r#""root": "XDG_STATE_HOME""#)
            .replace(".local/state/", "").replace(".local/state", ".")
            .replace(r#""tree": [ "#, r#""tree": [ { "root": "HOME", "path": "foreign", "type": "directory", "mode": "0770" }, "#);
        mini.write(file, &text);
    }
    publication_green(&mini, "XDG overrides HOME");
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        let text = mini.read(file).replacen("0770", "0700", 1).replacen(
            r#"lock", "type": "file", "mode": "0600""#,
            r#"lock", "type": "file", "mode": "0400""#,
            1,
        );
        mini.write(file, &text);
    }
    for key in ["`HOME` `foreign`", "/lock`"] {
        publication_red(&mini, "9: /expect/tree:", key);
    }
}

#[test]
fn publication_uncertainty_is_exclusive_to_the_visible_failed_flush() {
    for step in ["2", "3", "6", "7", "8"] {
        let after = if step == "8" {
            "GberfoLO"
        } else if step == "2" {
            "berfo"
        } else {
            "berfoL"
        };
        let mini = publication_pair("publication-uncertain", step, false, "b", after);
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            mini.edit(
                file,
                &format!(r#""uncertain": {}"#, step == "8"),
                &format!(r#""uncertain": {}"#, step != "8"),
            );
        }
        publication_red(&mini, "9:", "uncertain");
    }
}

#[test]
fn publication_carrier_names_the_incoming_assembly_even_when_the_output_nests_it() {
    for (stepped, prefix) in [(false, ""), (true, "/steps/0")] {
        let mini = with_publication("publication-provenance", "published", stepped);
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            mini.edit(
                file,
                &format!(r#""assembled": "{prefix}/input/bundle""#),
                &format!(r#""assembled": "{prefix}/expect/tree/0/content", "nested": "/bundle""#),
            );
        }
        publication_red(
            &mini,
            &format!("7: {prefix}/expect/generation/bundle_sha384: the published bundle"),
            &format!("{prefix}/input/bundle"),
        );
    }
}

const PUBLICATION_ORDERS: [(&str, &str, &str); 2] = [
    (IMPORT_FILE, "", "-reversed"),
    (IMPORT_REVERSED, "-reversed", ""),
];

#[test]
fn publication_replaces_the_old_order_and_unchanged_keeps_it() {
    for outcome in ["published", "8", "unchanged"] {
        let after = if outcome == "unchanged" {
            "GberfoLOT"
        } else {
            "GberfoLO"
        };
        let mini = publication_pair("publication-replace", outcome, false, "GberfoLOT", after);
        for (file, order, other) in PUBLICATION_ORDERS {
            let new = generation_content(&mini, &format!("org-a/generation{order}"));
            let old = generation_content(&mini, &format!("org-a/generation{other}"));
            let mut text = mini.read(file).replacen(&new, &old, 1);
            if outcome == "unchanged" {
                let digest = |suffix: &str| {
                    sha384_hex(
                        &mini,
                        &assembled_bytes(&mini, &format!("org-a/bundle{suffix}")),
                    )
                };
                text = text.replace(&new, &old).replace(
                    &format!(r#""bundle_sha384": "{}""#, digest(order)),
                    &format!(r#""bundle_sha384": "{}""#, digest(other)),
                );
            }
            mini.write(file, &text);
        }
        publication_green(&mini, outcome);
        if outcome != "unchanged" {
            for (file, order, other) in PUBLICATION_ORDERS {
                let new = generation_content(&mini, &format!("org-a/generation{order}"));
                let old = generation_content(&mini, &format!("org-a/generation{other}"));
                mini.edit(file, &new, &old);
            }
            publication_red(&mini, "9: /expect/tree:", "incoming bundle");
        }
    }
}

#[test]
fn publication_requires_the_generation_at_its_target_and_the_declared_position() {
    for (from, to, detail) in [
        (
            "/orgs/org-a/generation.json",
            "/orgs/org-b/generation.json",
            "/org-b/generation.json`",
        ),
        (MINI_ROOT_SHA384, &"0".repeat(96)[..], "generation.json`"),
        (
            r#""profile_version": 12"#,
            r#""profile_version": 13"#,
            "position",
        ),
    ] {
        let mini = with_publication("publication-target", "published", false);
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            mini.write(file, &mini.read(file).replacen(from, to, 1));
        }
        publication_red(&mini, "9:", detail);
    }
}

#[test]
fn publication_checks_the_new_generation_even_without_a_success_carrier() {
    for field in ["root", "org", "delegation", "profile", "snapshot"] {
        let mini = with_publication("publication-fill", "8", false);
        let (from, to, detail) = if field == "root" {
            (MINI_ROOT_SHA384.to_string(), "0".repeat(96), "/fill/root:")
        } else if field == "org" {
            (
                r#""text": "org-a""#.to_string(),
                r#""text": "org-b""#.to_string(),
                "/fill/org:",
            )
        } else {
            let payload = mini.read(&format!("conformance/payloads/org-a/{field}.json"));
            let borrowed = format!("{payload}\n");
            mini.write(
                &format!("conformance/payloads/other-{field}.json"),
                &borrowed,
            );
            let own = sha384_hex(&mini, payload.as_bytes());
            let other = sha384_hex(&mini, borrowed.as_bytes());
            (
                format!(r#""literal": "{own}", "source": "own""#),
                format!(
                    r#""literal": "{other}", "source": {{ "payload": "payloads/other-{field}.json" }}"#
                ),
                "own",
            )
        };
        for (file, order, _) in PUBLICATION_ORDERS {
            let recipe = format!("org-a/generation{order}");
            let before = generation_content(&mini, &recipe);
            mini.edit(&format!("conformance/recipes/{recipe}.json"), &from, &to);
            mini.edit(file, &before, &generation_content(&mini, &recipe));
        }
        publication_red(&mini, "9: /expect/tree:", detail);
    }
}

#[test]
fn publication_rejects_an_output_only_reversal_and_different_sibling_metadata() {
    let mini = with_publication("publication-output-only", "8", false);
    let input = |order: &str| generation_content(&mini, &format!("org-a/bundle{order}"));
    mini.edit(IMPORT_REVERSED, &input("-reversed"), &input(""));
    publication_red(&mini, "7:", "no input of");
    let mini = with_publication("publication-meta", "published", true);
    mini.edit(
        IMPORT_REVERSED,
        r#"generation.json", "type": "file", "mode": "0600""#,
        r#"generation.json", "type": "file", "mode": "0400""#,
    );
    publication_red(&mini, "7:", "differs in its type, mode or link target");
}

#[test]
fn publication_targets_the_delegation_identifier_even_before_a_generation_exists() {
    for (n, outcome) in [(63, "6"), (64, "6"), (64, "bundle_invalid")] {
        let after = if outcome == "6" { "berfoLO" } else { "b" };
        let mini = publication_pair("publication-identifier", outcome, false, "b", after);
        let org = "a".repeat(n);
        let payload = "conformance/payloads/org-a/delegation.json";
        mini.edit(payload, r#""org": "org-a""#, &format!(r#""org": "{org}""#));
        for (file, order, other) in PUBLICATION_ORDERS {
            let bundle = format!("org-a/bundle{order}");
            let digest = sha384_hex(&mini, &assembled_bytes(&mini, &bundle));
            mini.write(
                &format!("conformance/recipes/org-a/generation{order}.json"),
                &generation_recipe(
                    &format!("org-a/generation{other}"),
                    &bundle,
                    &digest,
                    &generation_trust(&mini),
                    "w",
                ),
            );
            let input = generation_content(&mini, &bundle);
            let text = mini.read(file);
            let (start, rest) = text.split_once(r#""bundle": "#).unwrap();
            let (_, end) = rest.split_once(r#", "identity": "#).unwrap();
            let new = format!(r#"{start}"bundle": {input}, "identity": {end}"#);
            mini.write(
                file,
                &new.replace("/orgs/org-a\"", &format!("/orgs/{org}\"")),
            );
        }
        if n == 64 && outcome == "6" {
            publication_red(&mini, "9:", "target");
        } else {
            publication_green(&mini, outcome);
        }
    }
}

#[test]
fn publication_state_tree_discriminates_writer_and_reader() {
    let mini = with_publication("publication-state-tree", "published", true);
    copy_into(&mini, "conformance/format/operations/state/tree");
    copy_into(&mini, "conformance/format/operations/state/read");
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        mini.write(file, &mini.read(file).replace("state/import", "state/tree"));
    }
    publication_green(&mini, "state/tree import");
    let mini = with_read_form(
        "publication-reader",
        r#"{ "outcome": "refused", "code": "state_corrupt", "document": null, "signer": null, "detail": null, "tree": TREE }"#,
        "",
        true,
    );
    copy_into(&mini, "conformance/format/operations/state/tree");
    copy_into(&mini, "conformance/format/operations/state/import");
    for file in [READ_FILE, READ_REVERSED] {
        mini.write(file, &mini.read(file).replace("state/read", "state/tree"));
    }
    publication_green(&mini, "state/tree read");
    for (file, order) in [(READ_FILE, ""), (READ_REVERSED, "-reversed")] {
        let content = generation_content(&mini, &format!("org-a/generation{order}"));
        mini.write(
            file,
            &mini.read(file).replacen(
                &generation_tree(&content),
                &publication_tree(&content, "Gb"),
                1,
            ),
        );
    }
    let lines = red(&mini.check());
    assert!(
        lines
            .iter()
            .any(|line| line.contains("lint-9: /steps/0/expect/tree:")
                && line.contains(".local/state`")),
        "{lines:#?}"
    );
}

/// The flush failed after the rename. Admission has no tree of its own;
/// both its refreshed record and the read see step zero's new generation.
/// The final import finds the read's tree, not the equal bytes of step zero.
fn publication_after_flush_failure() -> Mini {
    let mini = with_publication("publication-after-flush", "8", true);
    copy_into(&mini, "conformance/format/operations/admit");
    copy_into(&mini, "conformance/format/operations/state/read");
    mini.write(
        &format!("conformance/{RECORD_FILE}"),
        &admit_record("org-a", &"1".repeat(96)),
    );
    for (file, order, _) in PUBLICATION_ORDERS {
        let digest = sha384_hex(
            &mini,
            &assembled_bytes(&mini, &format!("org-a/bundle{order}")),
        );
        let tree = publication_tree(
            &generation_content(&mini, &format!("org-a/generation{order}")),
            "GberfoLO",
        );
        let read = read_expect(&mini, &digest).replace("TREE", &tree);
        let unchanged = publication_answer(&mini, "unchanged", &digest, &tree, false);
        let text = mini.read(file);
        let input = text
            .split_once(r#""input": "#)
            .unwrap()
            .1
            .split_once(r#", "expect": "#)
            .unwrap()
            .0;
        let derived = |step: usize, carrier: &str, from: usize| {
            format!(
                r#"{{ "derivation": "bundle-sha384", "at": "/steps/{step}/expect/{carrier}/bundle_sha384", "parts": [{{ "assembled": "/steps/{from}/expect/tree/0/content", "nested": "/bundle" }}] }}"#
            )
        };
        mini.edit(file, " } ],\n  \"permutation_of\"", &format!(r#" }},
    {{ "operation": "admit", "input": {ADMIT_INPUT}, "expect": {{ "outcome": "admitted", "destination": {}, "applied_verdict": {ADMIT_VERDICT}, "applied": {}, "entry": {} }} }},
    {{ "operation": "state/read", "input": {{ "organisation": "org-a", "applied": null, "time": "2027-01-01T00:00:00Z" }}, "expect": {read} }},
    {{ "operation": "state/import", "input": {input}, "expect": {unchanged} }} ],
  "clear": [{{ "file": "{RECORD_FILE}", "schema": "{RECORD_SCHEMA}" }}],
  "derived": [{}, {}, {}],
  "permutation_of""#, admit_destination("org-a"), admit_record("org-a", &digest), admit_entry("org-a"), derived(1, "applied", 0), derived(2, "generation", 0), derived(3, "generation", 2)));
    }
    mini
}

#[test]
fn publication_after_a_failed_flush_is_visible_to_admit_read_and_unchanged() {
    let mini = publication_after_flush_failure();
    publication_green(&mini, "step 8 then admit, read and unchanged");
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        mini.edit(
            file,
            "/steps/2/expect/tree/0/content",
            "/steps/0/expect/tree/0/content",
        );
    }
    publication_red(
        &mini,
        "7: /steps/3/expect/generation/bundle_sha384:",
        "/steps/2/expect/tree/0/content",
    );
}

#[test]
fn publication_does_not_exempt_a_later_rewrite_of_the_writer() {
    let mini = publication_after_flush_failure();
    for (file, order, other) in PUBLICATION_ORDERS {
        let recipe = format!("org-a/generation{order}");
        let alt = format!("org-a/alternate{order}");
        let changed = mini
            .read(&format!("conformance/recipes/{recipe}.json"))
            .replace(
                &format!("org-a/generation{other}"),
                &format!("org-a/alternate{other}"),
            )
            .replace(r#""text": "w""#, r#""text": "other""#);
        mini.write(&format!("conformance/recipes/{alt}.json"), &changed);
        let text = mini.read(file);
        let original = generation_content(&mini, &recipe);
        let (first, rest) = text.split_once(&original).unwrap();
        mini.write(
            file,
            &format!(
                "{first}{original}{}",
                rest.replace(&original, &generation_content(&mini, &alt))
            ),
        );
    }
    publication_red(
        &mini,
        "9: /steps/2/expect/tree:",
        "generation.json` is not the entry of the same key in /steps/0/expect/tree",
    );
}

#[test]
fn publication_checks_a_direct_carrier_without_a_sibling_declaration() {
    let mini = with_publication("publication-declaration", "published", false);
    for (file, _, _) in PUBLICATION_ORDERS {
        let text = mini.read(file);
        let (start, rest) = text.split_once("  \"permutation_of\":").unwrap();
        let (_, end) = rest.split_once('\n').unwrap();
        mini.write(file, &format!("{start}{end}"));
        mini.edit(
            file,
            r#""assembled": "/input/bundle""#,
            r#""assembled": "/input/bundle", "nested": "/bundle""#,
        );
    }
    publication_red(
        &mini,
        "7: /expect/generation/bundle_sha384:",
        "derived directly from `/input/bundle`",
    );
}

#[test]
fn publication_rejects_traversal_through_links_even_when_the_links_are_preserved() {
    for key in ["/equipage", "/orgs/org-a"] {
        let mini = publication_pair(
            "publication-link",
            "published",
            false,
            "berfoLO",
            "GberfoLO",
        );
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            let text = mini.read(file);
            let old = format!(r#"{key}", "type": "directory", "mode": "0700""#);
            assert_eq!(text.matches(&old).count(), 2);
            mini.write(
                file,
                &text.replace(
                    &old,
                    &format!(r#"{key}", "type": "symlink", "target": "elsewhere""#),
                ),
            );
        }
        publication_red(&mini, "9: /expect/tree:", "compatible directory");
    }
}

#[test]
fn publication_distinguishes_the_lock_content_from_the_generation() {
    for (key, detail) in [
        ("lock", "a new lock must be empty"),
        ("generation", "requires a generation/1 recipe"),
    ] {
        let mini = with_publication("publication-content", "8", false);
        for (file, order, _) in PUBLICATION_ORDERS {
            let content = generation_content(&mini, &format!("org-a/generation{order}"));
            let empty = r#"{ "empty": true }"#;
            if key == "lock" {
                mini.edit(file, empty, &content);
            } else {
                mini.edit(file, &content, empty);
            }
        }
        publication_red(&mini, "9: /expect/tree:", detail);
    }
}

#[test]
fn publication_siblings_compare_nested_operands_and_fixtures_at_the_generation() {
    for (from, to) in [
        (r#""value": "1""#, r#""value": "2""#),
        ("reject-member-added.json", "reject-signatures-empty.json"),
    ] {
        let mini = with_publication("publication-nested", "8", false);
        for path in [PROFILE, PROFILE_REVERSED] {
            mini.edit(
                path,
                "  \"template\": \"envelope/1\",\n",
                r#"  "template": "envelope/1",
  "operation": { "op": "member-added", "at": "", "name": "header", "value": "1" },
  "fixture": "format/fixtures/envelope/reject-member-added.json",
"#,
            );
        }
        let control = mini.check();
        assert!(
            rule7_of(&control, GENERATION).is_empty(),
            "{}",
            control.stdout
        );
        for (file, order, _) in PUBLICATION_ORDERS {
            assert!(
                red(&control).iter().any(|line| line
                    .starts_with(&format!("{file}: lint-1: /expect/tree/0/content/assemble:"))
                    && line.contains(&format!(
                        "reaches `org-a/profile{order}`, which holds `operation`"
                    ))),
                "{}",
                control.stdout
            );
        }
        mini.edit(PROFILE_REVERSED, from, to);
        let run = mini.check();
        assert!(
            rule7_of(&run, GENERATION).iter().any(|line| line
                .contains("/permutation_of: the operations of `org-a/generation-reversed`")),
            "{}",
            run.stdout
        );
    }
}

#[test]
fn an_admit_that_carries_a_digest_finds_the_tree_before_it() {
    let mini = with_admit_pair(
        "admit-common",
        "org-a",
        &|digest| admit_record("org-a", digest),
        "/tree/0/content",
        false,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_admit_whose_record_is_of_another_organisation_is_red() {
    // The tree holds a generation of `org-a` alone and the record is
    // `org-b`'s, which stored nothing: no generation of `org-b` holds the
    // bundle a refreshed record of `org-b` would name.
    let mini = with_admit_pair(
        "admit-other",
        "org-b",
        &|digest| admit_record("org-b", digest),
        "/tree/0/content",
        false,
    );
    for file in [ADMIT_FILE, ADMIT_REVERSED] {
        assert!(
            lines_of(&mini, file).contains(&format!(
                "{file}: lint-7: /expect/applied/bundle_sha384: the target of the stored bundle's digest cannot be told: `/tree` holds 0 generation(s) of the root of the build for `org-b`: the target of the carrier is one"
            )),
            "{file}: {:#?}",
            lines_of(&mini, file)
        );
    }
}

#[test]
fn an_admit_after_a_read_targets_the_tree_the_read_leaves() {
    let mini = with_admit_pair(
        "admit-after-read",
        "org-a",
        &|digest| admit_record("org-a", digest),
        "/steps/0/expect/tree/0/content",
        true,
    );
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_admit_after_a_read_derived_from_the_starting_tree_is_red() {
    // The starting tree holds the same bytes: the value is right, the
    // place is not the tree before the admit.
    let mini = with_admit_pair(
        "admit-after-read-off",
        "org-a",
        &|digest| admit_record("org-a", digest),
        "/tree/0/content",
        true,
    );
    for file in [ADMIT_FILE, ADMIT_REVERSED] {
        assert!(
            lines_of(&mini, file).contains(&format!(
                "{file}: lint-7: /steps/1/expect/applied/bundle_sha384: the stored bundle's digest is derived from `/steps/0/expect/tree/0/content`, the generation of the tree before the operation at its target, nested at `/bundle`"
            )),
            "{file}: {:#?}",
            lines_of(&mini, file)
        );
    }
}

#[test]
fn an_unchanged_import_targets_the_organisation_of_its_bundle() {
    // The tree holds a generation of `org-b` first: the bundle of `org-a`
    // names the generation its answer speaks of.
    let mini = with_unchanged("unchanged-org", "/tree/1/content");
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn an_unchanged_import_derived_from_another_organisations_generation_is_red() {
    let mini = with_unchanged("unchanged-org-off", "/tree/0/content");
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        assert!(
            lines_of(&mini, file).contains(&format!(
                "{file}: lint-7: /expect/generation/bundle_sha384: the stored bundle's digest is derived from `/tree/1/content`, the generation of the tree before the operation at its target, nested at `/bundle`"
            )),
            "{file}: {:#?}",
            lines_of(&mini, file)
        );
    }
}

#[test]
fn a_read_whose_organisation_is_no_identifier_and_holds_a_digest_is_red() {
    let digest = nested_digest("read-org-bad-scratch");
    let probe = with_generation("read-org-bad-probe", "w");
    let mini = with_read(
        "read-org-bad",
        &read_expect(&probe, &digest),
        DERIVED_NESTED,
    );
    for file in [READ_FILE, READ_REVERSED] {
        mini.write(
            file,
            &mini.read(file).replace(
                "\"organisation\": \"org-a\"",
                "\"organisation\": \"../org-a\"",
            ),
        );
    }
    assert!(
        lines_of(&mini, READ_FILE).contains(&format!(
            "{READ_FILE}: lint-7: /expect/generation/bundle_sha384: the target of the stored bundle's digest cannot be told: /input/organisation: `../org-a` is no organisation identifier"
        )),
        "{:#?}",
        lines_of(&mini, READ_FILE)
    );
}

#[test]
fn a_sibling_may_reorder_the_expected_tree() {
    let mini = with_read_form(
        "index",
        r#"{ "outcome": "refused", "code": "state_corrupt", "document": null, "signer": null, "detail": null, "tree": TREE }"#,
        "",
        true,
    );
    for (file, id) in [
        (READ_FILE, "org-a/generation"),
        (READ_REVERSED, "org-a/generation-reversed"),
    ] {
        let t = generation_tree(&generation_content(&mini, id));
        let d = r#"{ "root": "HOME", "path": ".", "type": "directory", "mode": "0770" }"#;
        let original = t.replace("[ ", &format!("[ {d}, "));
        let reordered = t.replace(" ]", &format!(", {d} ]"));
        let text = mini.read(file).replacen(&t, &original, 1);
        mini.write(
            file,
            &text.replace(
                &t,
                if file == READ_FILE {
                    &original
                } else {
                    &reordered
                },
            ),
        );
    }
    let run = mini.check();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}
#[test]
fn reordering_a_tree_is_not_reversing_its_signatures() {
    let mini = with_read_form(
        "swap",
        r#"{ "outcome": "refused", "code": "state_corrupt", "document": null, "signer": null, "detail": null, "tree": TREE }"#,
        "",
        true,
    );
    let a = generation_tree(&generation_content(&mini, "org-a/generation"));
    let b = generation_tree(&generation_content(&mini, "org-a/generation-reversed"));
    for (file, t, other) in [(READ_FILE, &a, &b), (READ_REVERSED, &b, &a)] {
        let both = format!("[{},{}]", &t[1..t.len() - 1], &other[1..other.len() - 1]);
        let both = if file == READ_FILE {
            both.replace(
                &other[1..other.len() - 1],
                &other[1..other.len() - 1].replace("/org-a/", "/org-b/"),
            )
        } else {
            both.replacen("/org-a/", "/org-b/", 1)
        };
        mini.write(file, &mini.read(file).replace(t, &both));
    }
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line.contains("no input of")),
        "{lines:#?}"
    );
}
#[test]
fn a_missing_tree_before_a_refused_admit_is_red() {
    let mini = with_admit_pair(
        "treeless",
        "org-a",
        &|d| admit_record("org-a", d),
        "/steps/0/expect/tree/0/content",
        true,
    );
    copy_into(&mini, "conformance/format/operations/endpoint.equal");
    for file in [ADMIT_FILE, ADMIT_REVERSED] {
        let text = mini.read(file);
        let first = text.split_once(", { \"operation\": \"admit\"").unwrap().0;
        let last = text
            .split_once("  \"clear\":")
            .unwrap()
            .1
            .split_once(",\n  \"derived\"")
            .unwrap()
            .0;
        let deriv = text
            .split_once("  \"derived\": [ ")
            .unwrap()
            .1
            .split_once(" }, { \"derivation\"")
            .unwrap()
            .0;
        mini.write(file,&format!(r#"{first}, {{ "operation": "endpoint.equal", "input": {{ "a": "https://a.example", "b": "https://a.example" }}, "expect": {{ "outcome": "compared", "equal": true }} }}, {{ "operation": "admit", "input": {ADMIT_INPUT}, "expect": {{ "outcome": "refused", "code": "state_corrupt", "document": null, "signer": null, "detail": null }} }} ],
  "clear":{last},
  "derived": [ {deriv} }} ]
}}"#));
    }
    let lines = red(&mini.check());
    assert!(
        lines
            .iter()
            .any(|line| line.contains("lint-9: /steps/1: `endpoint.equal` projects no tree")),
        "{lines:#?}"
    );
}

fn indirect_publication(operation: &str, outcome: &str, project: bool) -> Mini {
    indirect_over(
        with_publication("indirect-publication", outcome, true),
        operation,
        outcome,
        project,
    )
}

fn indirect_over(mini: Mini, operation: &str, outcome: &str, project: bool) -> Mini {
    copy_into(&mini, &format!("conformance/format/operations/{operation}"));
    for (file, order, _) in PUBLICATION_ORDERS {
        let text = mini.read(file);
        let (start, step) = text
            .split_once(r#""steps": [ { "operation": "state/import", "input": "#)
            .unwrap();
        let (input, rest) = step.split_once(r#", "expect": "#).unwrap();
        let (publication, end) = rest.split_once(" } ],\n").unwrap();
        let bundle = generation_content(&mini, &format!("org-a/bundle{order}"));
        let (operand, answer) = match operation {
            "verify/bundle" => (
                format!(r#"{{ "bundle": {bundle}, "time": "2027-01-01T00:00:00Z" }}"#),
                r#""outcome": "authentic", "org": "org-a", "versions": { "delegation": 4, "profile": 12, "snapshot": 9 }"#,
            ),
            "bind" => (
                input.to_string(),
                r#""outcome": "bound", "binding": { "answer": "verified", "anchor": { "kind": "email_domain", "value": "example.org" } }"#,
            ),
            "cli.surface" => (
                format!(
                    r#"{{ "arguments": ["org", "import", "-"], "stdin": {bundle}, "time": "2027-01-01T00:00:00Z" }}"#
                ),
                if outcome == "8" {
                    r#""outcome": "refused", "code": "state_io", "document": null, "signer": null, "detail": { "step": 8, "uncertain": true }"#
                } else {
                    r#""outcome": "published""#
                },
            ),
            _ => unreachable!(),
        };
        let mut end = end.replace("/expect/generation/", "/expect/publication/generation/");
        if operation == "cli.surface" {
            end = end.replace("/input/bundle", "/input/stdin");
        }
        let effect = if project {
            format!(r#", "publication": {publication}"#)
        } else {
            String::new()
        };
        mini.write(file,&format!(r#"{start}"steps": [ {{ "operation": "{operation}", "input": {operand}, "expect": {{ {answer}{effect} }} }} ],
{end}"#));
    }
    mini
}

fn stored_verification_refusal(operation: &str) {
    let mini = indirect_publication(operation, "8", true);
    for (file, order, _) in PUBLICATION_ORDERS {
        let content = generation_content(&mini, &format!("org-a/generation{order}"));
        let before = publication_tree(&content, "berfoOG");
        mini.edit(file, &publication_tree("", "b"), &before);
        mini.edit(
            file,
            &publication_answer(
                &mini,
                "8",
                "",
                &publication_tree(&content, "GberfoLO"),
                true,
            ),
            &publication_answer(
                &mini,
                "bundle_invalid",
                "",
                &publication_tree(&content, "berfoOGL"),
                true,
            ),
        );
    }
    publication_green(&mini, operation);
    for (file, order, _) in PUBLICATION_ORDERS {
        let content = generation_content(&mini, &format!("org-a/generation{order}"));
        mini.edit(
            file,
            &publication_tree(&content, "berfoOGL"),
            &publication_tree(&content, "berfoOG"),
        );
    }
    publication_red(&mini, "9:", "/lock`");
}

#[test]
fn publication_stored_refusal_after_authentication_requires_lock() {
    stored_verification_refusal("verify/bundle");
}

#[test]
fn publication_stored_refusal_after_binding_requires_lock() {
    stored_verification_refusal("bind");
}

#[test]
fn publication_stored_refusal_below_floor_can_precede_lock() {
    for code in [
        "bundle_invalid",
        "state_corrupt",
        "state_format_unsupported",
    ] {
        let mini = with_recipes("prelock-read");
        let snapshot = "conformance/payloads/org-a/snapshot.json";
        mini.edit(snapshot, r#""profile": 12"#, r#""profile": 13"#);
        let mini = publication_over(generation_over(mini, "w"), code, true, "berfoOG", "berfoOG");
        let mini = indirect_over(mini, "verify/bundle", code, true);
        publication_green(&mini, code);
    }
}

#[test]
fn publication_stored_refusal_direct_import_can_fail_before_lock() {
    let mini = publication_pair(
        "direct-refusal",
        "bundle_invalid",
        true,
        "berfoOG",
        "berfoOG",
    );
    publication_green(&mini, "step 1 despite a stored generation");
}

#[test]
fn publication_indirect_writers_project_the_import_separately() {
    for op in ["verify/bundle", "bind", "cli.surface"] {
        let mini = indirect_publication(op, "published", true);
        publication_green(&mini, op);
        let (from, to, rule, detail) = match op {
            "bind" => (
                r#""value": "example.org""#,
                r#""value": "other.example""#,
                "9:",
                "publication/binding",
            ),
            "cli.surface" => (
                "/input/stdin",
                "/input/bundle",
                "7:",
                "/steps/0/input/stdin",
            ),
            _ => (
                r#""profile": 12"#,
                r#""profile": 13"#,
                "9:",
                "publication/generation/position/profile_version",
            ),
        };
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            mini.write(file, &mini.read(file).replacen(from, to, 1));
        }
        publication_red(&mini, rule, detail);
    }
}

#[test]
fn publication_indirect_step_eight_is_visible_without_an_import_success() {
    for op in ["verify/bundle", "bind", "cli.surface"] {
        publication_green(&indirect_publication(op, "8", true), op);
        publication_red(
            &indirect_publication(op, "8", false),
            "9:",
            "/steps/0/expect/publication",
        );
    }
}

#[test]
fn publication_resolve_and_read_use_the_visible_generation() {
    for outcome in ["published", "8"] {
        let mini = with_publication("publication-resolve", outcome, true);
        for op in ["resolve", "state/read"] {
            copy_into(&mini, &format!("conformance/format/operations/{op}"));
        }
        for (file, order, _) in PUBLICATION_ORDERS {
            let digest = sha384_hex(
                &mini,
                &assembled_bytes(&mini, &format!("org-a/bundle{order}")),
            );
            let tree = publication_tree(
                &generation_content(&mini, &format!("org-a/generation{order}")),
                "GberfoLO",
            );
            let read = read_expect(&mini, &digest).replace("TREE", &tree);
            let position = position_of(&mini);
            let profile = sha384_hex(
                &mini,
                mini.read("conformance/payloads/org-a/profile.json")
                    .as_bytes(),
            );
            let view = format!(
                r#"{{ "schema": "equipage.resolved/1", "organisation": {{ "id": "org-a", "name": "Org A" }}, "profile": {{ "delegation_version": 4, "version": 12, "sha384": "{profile}" }}, "validity": {{ "state": "valid", "cause": null, "valid_until": "2027-02-02T00:00:00Z" }}, "generation": {{ "bundle_sha384": "{digest}", "position": {position} }}, "resources": [], "models": [], "roles": {{}}, "aliases": [], "notices": [], "consents_required": [], "reports": [] }}"#
            );
            let steps = format!(
                r#" }}, {{ "operation": "resolve", "input": {{ "organisation": "org-a", "time": "2027-01-01T00:00:00Z" }}, "expect": {{ "outcome": "resolved", "view": {view} }} }}, {{ "operation": "state/read", "input": {{ "organisation": "org-a", "applied": null, "time": "2027-01-01T00:00:00Z" }}, "expect": {read} }} ],"#
            );
            mini.edit(
                file,
                " } ],\n  \"permutation_of\"",
                &format!("{steps}\n  \"permutation_of\""),
            );
            let hints=["1/expect/view","2/expect"].map(|part|format!(r#"{{ "derivation": "bundle-sha384", "at": "/steps/{part}/generation/bundle_sha384", "parts": [{{ "assembled": "/steps/0/expect/tree/0/content", "nested": "/bundle" }}] }}"#)).join(", ");
            if outcome == "8" {
                mini.edit(file, "\n}\n", &format!(",\n  \"derived\": [{hints}]\n}}\n"));
            } else {
                mini.edit(file, "\"derived\": [", &format!("\"derived\": [{hints}, "));
            }
        }
        publication_green(&mini, outcome);
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            mini.write(
                file,
                &mini.read(file).replacen(
                    "/steps/0/expect/tree/0/content",
                    "/steps/2/expect/tree/0/content",
                    1,
                ),
            );
        }
        publication_red(&mini, "7:", "/steps/1/expect/view/generation/bundle_sha384");
    }
}

#[test]
fn publication_binary_verification_between_reads_carries_its_own_tree() {
    for later in [false, true] {
        let mini = indirect_publication("verify/bundle", "8", true);
        copy_into(&mini, "conformance/format/operations/state/read");
        for (file, order, _) in PUBLICATION_ORDERS {
            let base = publication_tree("", "b");
            let input =
                r#"{ "organisation": "org-a", "applied": null, "time": "2027-01-01T00:00:00Z" }"#;
            mini.edit(file,r#""steps": [ "#,&format!(r#""steps": [ {{ "operation": "state/read", "input": {input}, "expect": {{ "outcome": "read", "read": "absent", "generation": null, "tree": {base} }} }}, "#));
            if later {
                let tree = publication_tree(
                    &generation_content(&mini, &format!("org-a/generation{order}")),
                    "GberfoLO",
                );
                let digest = sha384_hex(
                    &mini,
                    &assembled_bytes(&mini, &format!("org-a/bundle{order}")),
                );
                let read = read_expect(&mini, &digest).replace("TREE", &tree);
                mini.edit(file," } ],\n  \"permutation_of\"",&format!(r#" }}, {{ "operation": "state/read", "input": {input}, "expect": {read} }} ],
  "derived": [{{ "derivation": "bundle-sha384", "at": "/steps/2/expect/generation/bundle_sha384", "parts": [{{ "assembled": "/steps/1/expect/publication/tree/0/content", "nested": "/bundle" }}] }}],
  "permutation_of""#));
            }
        }
        publication_green(&mini, "binary import after read");
        for file in [IMPORT_FILE, IMPORT_REVERSED] {
            mini.edit(file, r#""org": "org-a""#, r#""org": "org-b""#);
        }
        publication_red(&mini, "9:", "/steps/1/expect/org");
    }
}

#[test]
fn publication_late_refusals_require_the_chain_and_lock() {
    for code in [
        "state_locked",
        "state_lock_unsupported",
        "state_corrupt",
        "state_format_unsupported",
        "rollback",
        "version_fork",
    ] {
        let stored = matches!(code, "state_corrupt" | "state_format_unsupported");
        let before = if stored { "berfoOG" } else { "b" };
        let complete = if stored { "berfoOGL" } else { "berfoL" };
        publication_green(
            &publication_pair("late-complete", code, stored, before, complete),
            code,
        );
        let missing = if stored { before } else { "berf" };
        publication_red(
            &publication_pair("late-incomplete", code, stored, before, missing),
            "9:",
            "/lock`",
        );
    }
}

#[test]
fn publication_ignores_permissions_above_the_base_only() {
    let mini = with_publication("base-mode", "published", false);
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        let text = mini.read(file);
        let base = r#"{ "root": "HOME", "path": ".local/state", "#;
        assert_eq!(text.matches(base).count(), 2);
        mini.write(file,&text.replace(base,&format!(r#"{{ "root": "HOME", "path": ".", "type": "directory", "mode": "0775" }}, {{ "root": "HOME", "path": ".local", "type": "directory", "mode": "0775" }}, {base}"#)));
    }
    publication_green(&mini, "ancestors outside the base");
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        mini.write(
            file,
            &mini.read(file).replace(
                r#"".local/state", "type": "directory", "mode": "0700""#,
                r#"".local/state", "type": "directory", "mode": "0775""#,
            ),
        );
    }
    publication_red(
        &mini,
        "9:",
        ".local/state` (before: /tree): expected a compatible directory",
    );
}

#[test]
fn publication_projection_cli_reserved_empty() {
    let mini = indirect_publication("cli.surface", "published", true);
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        mini.edit(
            file,
            r#""HOME": "scratch""#,
            r#""HOME": "scratch", "EQUIPAGE_TEST": "empty""#,
        );
    }
    publication_red(&mini, "9:", "publication");
}
#[test]
fn publication_projection_verify_step8_version() {
    let mini = indirect_publication("verify/bundle", "8", true);
    for file in [IMPORT_FILE, IMPORT_REVERSED] {
        mini.edit(file, r#""profile": 12"#, r#""profile": 13"#);
    }
    publication_red(&mini, "9:", "profile");
}
#[test]
fn publication_projection_bound_and_identity_mismatch() {
    let mini = indirect_publication("bind", "8", true);
    for (file, order, _) in PUBLICATION_ORDERS {
        let tree = publication_tree(
            &generation_content(&mini, &format!("org-a/generation{order}")),
            "GberfoLO",
        );
        mini.edit(
            file,
            &publication_answer(&mini, "8", "", &tree, true),
            &publication_answer(
                &mini,
                "identity_mismatch",
                "",
                &publication_tree("", "b"),
                true,
            ),
        );
    }
    publication_red(&mini, "9:", "publication");
}

#[test]
fn publication_sibling_reordered_descriptor() {
    let mini = with_unchanged("rel144-reordered", "/tree/1/content");
    publication_green(&mini, "control");
    let id = "org-a/generation";
    let bytes = assembled_bytes(&mini, id);
    let reordered = format!(
        r#"{{ "len": {}, "assemble": "{id}", "sha384": "{}" }}"#,
        bytes.len(),
        sha384_hex(&mini, &bytes)
    );
    let original = generation_content(&mini, id);
    let text = mini.read(IMPORT_FILE);
    assert_eq!(text.matches(&original).count(), 4);
    mini.write(IMPORT_FILE, &text.replacen(&original, &reordered, 1));
    publication_green(&mini, "same content in a different member order");
}
#[test]
fn publication_sibling_different_time() {
    let mini = with_publication("rel144-time", "published", true);
    publication_green(&mini, "control");
    mini.edit(
        IMPORT_REVERSED,
        "2027-01-01T00:00:00Z",
        "2027-01-02T00:00:00Z",
    );
    publication_red(&mini, "7:", "time");
}

const APPLY_VALID: &str = "conformance/vectors/state.apply/probe/valid.json";
const APPLY_REVOKED: &str = "conformance/vectors/state.apply/probe/revoked.json";
const APPLY_FOLLOWS: &str =
    r#""follows": ["payload-reencoded", "digest-recomputed", "signatures-remade"]"#;

/// Applies of the golden generation and of one whose snapshot withdraws the
/// pair, each with its sibling: the second is the negative of the first, by
/// one member of the stored snapshot. The signatures made again are stand-ins,
/// which the lint never verifies.
fn with_revoked_apply(name: &str) -> Mini {
    let mini = with_generation(name, "w");
    for relative in [
        "conformance/format/host-operations.schema.json",
        "conformance/format/operations/state/apply",
        "conformance/payloads/applied/test-root-1.json",
        "crates/equipage-contract/schemas",
    ] {
        copy_into(&mini, relative);
    }
    let golden = mini.read("conformance/payloads/org-a/snapshot.json");
    let withdrawn = golden.replacen("\"delegation\": 4", "\"delegation\": 6", 1);
    assert_ne!(golden, withdrawn);
    let file = "payloads/org-a/snapshot-withdrawn.json";
    mini.write(&format!("conformance/{file}"), &withdrawn);
    let digest = |text: &str| sha384_hex(&mini, text.as_bytes());
    let (old, new) = (digest(&golden), digest(&withdrawn));
    for (order, other) in [("", "-reversed"), ("-reversed", "")] {
        let recipe = |id: &str| format!("conformance/recipes/org-a/{id}{order}.json");
        let sibling = |id: &str| format!(r#""permutation_of": "org-a/{id}{other}""#);
        let mut text = mini
            .read(&recipe("snapshot"))
            .replace("payloads/org-a/snapshot.json", file)
            .replace(&sibling("snapshot"), &sibling("snapshot-withdrawn"));
        let named: Vec<String> = text
            .split('"')
            .filter(|word| word.starts_with("segments/signature/"))
            .map(str::to_string)
            .collect();
        for segment in named {
            let bytes = mini.read(&format!("conformance/{segment}"));
            let first = if bytes.starts_with('A') { "B" } else { "A" };
            let made = format!(
                "segments/org-a/again-{}",
                segment.rsplit('/').next().expect("a name")
            );
            mini.write(
                &format!("conformance/{made}"),
                &format!("{first}{}", &bytes[1..]),
            );
            text = text.replace(&segment, &made);
        }
        mini.write(&recipe("snapshot-withdrawn"), &text);
        let text = mini
            .read(&recipe("bundle"))
            .replace(r#""org-a/snapshot"#, r#""org-a/snapshot-withdrawn"#)
            .replace(&sibling("bundle"), &sibling("bundle-withdrawn"));
        mini.write(&recipe("bundle-withdrawn"), &text);
        let bundle = format!("org-a/bundle-withdrawn{order}");
        mini.write(
            &recipe("generation-withdrawn"),
            &generation_recipe(
                &format!("org-a/generation-withdrawn{other}"),
                &bundle,
                &sha384_hex(&mini, &assembled_bytes(&mini, &bundle)),
                &generation_trust(&mini).replace(&old, &new),
                "w",
            ),
        );
    }
    let record = mini.read("conformance/payloads/applied/test-root-1.json");
    let golden_position = position_of(&mini);
    for (order, other) in [("", "-reversed"), ("-reversed", "")] {
        let held = sha384_hex(
            &mini,
            &assembled_bytes(&mini, &format!("org-a/bundle{order}")),
        );
        let (head, rest) = record.split_once(r#""position":"#).expect("a position");
        let (_, tail) = rest
            .split_once(r#","delegation_expires_at""#)
            .expect("its end");
        let (tail, _) = tail.rsplit_once(r#""bundle_sha384":""#).expect("the hint");
        let applied = format!(
            r#"{}"position":{golden_position},"delegation_expires_at"{tail}"bundle_sha384":"{held}"}}"#,
            head.replace("example-org", "org-a")
        );
        for (file, id, position, expect, twin) in [
            (
                APPLY_VALID,
                "valid",
                golden_position.clone(),
                format!(r#""outcome": "applied", "applied": {applied}"#),
                String::new(),
            ),
            (
                APPLY_REVOKED,
                "revoked",
                golden_position.replace(&old, &new),
                r#""outcome": "refused", "code": "revoked", "document": "snapshot", "signer": null, "detail": null"#.to_string(),
                format!(
                    r#"
  "twin": {{ "of": "state.apply/probe/valid{order}", "change": {{ "op": "member-set", "file": "{file}", "at": "/floor/delegation", "value": 6 }}, {APPLY_FOLLOWS} }},"#
                ),
            ),
        ] {
            let generation = if id == "valid" { "generation" } else { "generation-withdrawn" };
            let tree = publication_tree(
                &generation_content(&mini, &format!("org-a/{generation}{order}")),
                "berfoOGL",
            );
            let (kind, mutations, derived) = if id == "valid" {
                (
                    "positive",
                    "",
                    r#", "derived": [{ "derivation": "bundle-sha384", "at": "/expect/applied/bundle_sha384", "parts": [{ "assembled": "/tree/6/content", "nested": "/bundle" }] }]"#,
                )
            } else {
                ("negative", r#""M-revoked""#, "")
            };
            mini.write(
                &file.replace(".json", &format!("{order}.json")),
                &format!(
                    r#"{{
  "vector_format": 1, "id": "state.apply/probe/{id}{order}", "kind": "{kind}",
  "operation": "state/apply", "layer": "state",
  "rules": ["0002#6.3"], "coverage": [], "provisional": null, "requires": ["time"],
  "build": "test-root-1", "seen_red": null, "mutations": [{mutations}],
  "environment": {{ "HOME": "scratch" }},
  "tree": {tree},
  "input": {{ "organisation": "org-a", "identity": {{ "kind": "absent" }}, "applied": null, "position": {position}, "time": "2027-01-01T00:00:00Z" }},
  "expect": {{ {expect}, "tree": {tree} }},{twin}
  "permutation_of": "state.apply/probe/{id}{other}"{derived}
}}
"#
                ),
            );
        }
    }
    mini.write(
        "conformance/mutations/state/apply/probe.json",
        r#"{ "mutations_format": 1, "entries": [ { "id": "M-revoked", "record_mutation": null, "forbidden": "a revoked generation applied", "reddens": ["state.apply/probe/revoked", "state.apply/probe/revoked-reversed"] } ] }
"#,
    );
    mini
}

#[test]
fn the_digests_of_a_changed_stored_document_follow_it() {
    publication_green(&with_revoked_apply("apply-revoked"), "control");
}

#[test]
fn a_digest_of_a_stored_document_that_does_not_follow_it_is_red() {
    let mini = with_revoked_apply("apply-position");
    let position = |mini: &Mini, member: &str| {
        let text = mini.read(APPLY_REVOKED);
        let input = &text[text.find(r#""position""#).expect("the position")..];
        let at = input.find(member).expect("the member") + member.len() + 4;
        input[at..at + 96].to_string()
    };
    let (snapshot, profile) = (
        position(&mini, "snapshot_sha384"),
        position(&mini, "profile_sha384"),
    );
    // Neither the digest of the twin's document nor another digest is the
    // one the generation holds.
    let golden = sha384_hex(
        &mini,
        mini.read("conformance/payloads/org-a/snapshot.json")
            .as_bytes(),
    );
    for (name, from, to, member) in [
        (
            "other",
            snapshot.as_str(),
            "0".repeat(96),
            "snapshot_sha384",
        ),
        (
            "profile",
            profile.as_str(),
            "0".repeat(96),
            "profile_sha384",
        ),
    ] {
        let mini = with_revoked_apply(&format!("apply-{name}"));
        mini.edit(
            APPLY_REVOKED,
            &format!(r#""{member}": "{from}""#),
            &format!(r#""{member}": "{to}""#),
        );
        let lines = red(&mini.check());
        assert!(
            lines.iter().any(|line| line.starts_with(APPLY_REVOKED)
                && line.contains(&format!("/input/position/{member}: a second difference"))),
            "{name}: {lines:#?}"
        );
    }
    assert_ne!(snapshot, golden);
}

/// Rewrites both vectors of [`with_revoked_apply`], in both orders.
fn rewrite_applies(mini: &Mini, rewrite: &dyn Fn(&str, &str, &str) -> String) {
    for file in [APPLY_VALID, APPLY_REVOKED] {
        for order in ["", "-reversed"] {
            let path = file.replace(".json", &format!("{order}.json"));
            let text = mini.read(&path);
            let changed = rewrite(&text, file, order);
            assert_ne!(text, changed, "{path}");
            mini.write(&path, &changed);
        }
    }
}

fn red_position(mini: &Mini) {
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line.starts_with(APPLY_REVOKED)
            && line.contains("/input/position/snapshot_sha384: a second difference")),
        "{lines:#?}"
    );
}

/// The apply of `text` as the second step of a sequence, after an import of
/// `bundle` that answers `outcome` and leads from the tree `start` to `after`,
/// where the apply reads the generation at entry 6.
fn after_import(
    mini: &Mini,
    text: &str,
    (outcome, bundle, held): (&str, &str, &str),
    (tree, start, after): (&str, &str, &str),
) -> String {
    let (head, rest) = text.split_once("  \"input\": ").expect("an input");
    let (input, rest) = rest
        .split_once(",\n  \"expect\": ")
        .expect("an expectation");
    let (expect, tail) = rest.split_once("},\n").expect("its end");
    let position = &input[input.find(r#""position": "#).expect("a position") + 12..];
    let position = &position[..=position.find('}').expect("its end")];
    let digest = sha384_hex(mini, &assembled_bytes(mini, held));
    let import = publication_answer(mini, outcome, &digest, after, !start.contains("generation"))
        .replace(&position_of(mini), position);
    let part = if outcome == "published" {
        r#"{ "assembled": "/steps/0/input/bundle" }"#
    } else {
        r#"{ "assembled": "/tree/6/content", "nested": "/bundle" }"#
    };
    let derived = format!(
        r#"{{ "derivation": "bundle-sha384", "at": "/steps/0/expect/generation/bundle_sha384", "parts": [{part}] }}"#
    );
    let tail = tail
        .replace("/expect/applied/", "/steps/1/expect/applied/")
        .replace("\"/tree/6/content\"", "\"/steps/0/expect/tree/6/content\"");
    let tail = if tail.contains("\"derived\": [") {
        tail.replace("\"derived\": [", &format!("\"derived\": [{derived}, "))
    } else {
        format!(
            "{}, \"derived\": [{derived}]\n}}\n",
            tail.trim_end().trim_end_matches('}').trim_end()
        )
    };
    format!(
        r#"{}  "steps": [ {{ "operation": "state/import", "input": {{ "bundle": {}, "identity": {{ "kind": "absent" }}, "applied": null, "time": "2027-01-01T00:00:00Z" }}, "expect": {import} }}, {{ "operation": "state/apply", "input": {input}, "expect": {}}} }} ],
{tail}"#,
        head.replace(tree, start),
        generation_content(mini, bundle),
        expect.replace(tree, after),
    )
}

#[test]
fn the_previewed_position_follows_the_generation_an_earlier_step_published() {
    // The starting tree holds no generation: the import of the first step
    // publishes the one the apply of the second reads.
    let mini = with_revoked_apply("apply-steps");
    copy_into(&mini, "conformance/format/operations/state/import");
    rewrite_applies(&mini, &|text, file, order| {
        let suffix = if file == APPLY_VALID {
            ""
        } else {
            "-withdrawn"
        };
        let bundle = format!("org-a/bundle{suffix}{order}");
        let tree = publication_tree(
            &generation_content(&mini, &format!("org-a/generation{suffix}{order}")),
            "berfoOGL",
        );
        after_import(
            &mini,
            text,
            ("published", &bundle, &bundle),
            (&tree, &publication_tree("", "b"), &tree),
        )
    });
    publication_green(&mini, "an import, then an apply");
}

#[test]
fn the_position_of_a_changed_orphan_does_not_follow() {
    // The generation read is the same on both sides: the orphan beside it
    // changes, which no apply reads.
    let mini = with_revoked_apply("apply-orphan");
    rewrite_applies(&mini, &|text, file, order| {
        let content = |id: &str| generation_content(&mini, &format!("org-a/{id}{order}"));
        let changed = if file == APPLY_VALID {
            "generation"
        } else {
            "generation-withdrawn"
        };
        let read = publication_tree(&content("generation"), "berfoOGL");
        let orphan = publication_tree(&content(changed), "T")
            .replace(r#"{ "empty": true }"#, &content(changed));
        text.replace(
            &publication_tree(&content(changed), "berfoOGL"),
            &format!(
                "{}, {}",
                read.trim_end_matches(" ]"),
                orphan.trim_start_matches("[ ")
            ),
        )
    });
    red_position(&mini);
}

#[test]
fn the_position_of_a_document_the_change_does_not_name_does_not_follow() {
    // The same bundle is imported over the same generation, and one side
    // alone expects it published: each apply previews the generation it then
    // reads. The declared change is the one of an orphan of another
    // organisation, which explains neither.
    let mini = with_revoked_apply("apply-elsewhere");
    copy_into(&mini, "conformance/format/operations/state/import");
    rewrite_applies(&mini, &|text, file, order| {
        let (own, outcome, held) = if file == APPLY_VALID {
            ("generation", "unchanged", "bundle")
        } else {
            ("generation-withdrawn", "published", "bundle-withdrawn")
        };
        let content = |id: &str| generation_content(&mini, &format!("org-a/{id}{order}"));
        let elsewhere = publication_tree(&content(own), "F")
            .replace("/generation.json\"", "/generation.json.tmp\"");
        let beside = |tree: &str| {
            format!(
                "{}, {}",
                tree.trim_end_matches(" ]"),
                elsewhere.trim_start_matches("[ ")
            )
        };
        let tree = publication_tree(&content(own), "berfoOGL");
        after_import(
            &mini,
            text,
            (
                outcome,
                &format!("org-a/bundle-withdrawn{order}"),
                &format!("org-a/{held}{order}"),
            ),
            (
                &tree,
                &beside(&publication_tree(&content("generation"), "berfoOGL")),
                &beside(&tree),
            ),
        )
    });
    let lines = red(&mini.check());
    assert!(
        lines.iter().all(
            |line| line.starts_with("conformance/vectors/state.apply/probe/revoked")
                && line.contains("/steps/1/input/position/snapshot_sha384: a second difference")
        ),
        "{lines:#?}"
    );
}

#[test]
fn the_position_of_a_trust_digest_of_another_payload_does_not_follow() {
    // No stored document changes: the trust digest names another payload.
    let mini = with_revoked_apply("apply-trust-source");
    let digest = |file: &str| {
        sha384_hex(
            &mini,
            mini.read(&format!("conformance/payloads/org-a/{file}.json"))
                .as_bytes(),
        )
    };
    let (own, other) = (digest("snapshot"), digest("snapshot-withdrawn"));
    for (order, sibling) in [("", "-reversed"), ("-reversed", "")] {
        let text = mini.read(&format!("conformance/recipes/org-a/generation{order}.json"));
        let changed = text
            .replace(
                &format!(r#""permutation_of": "org-a/generation{sibling}""#),
                &format!(r#""permutation_of": "org-a/generation-withdrawn{sibling}""#),
            )
            .replace(
                &format!(r#""literal": "{own}", "source": "own""#),
                &format!(
                    r#""literal": "{other}", "source": {{ "payload": "payloads/org-a/snapshot-withdrawn.json" }}"#
                ),
            );
        assert_ne!(text, changed);
        mini.write(
            &format!("conformance/recipes/org-a/generation-withdrawn{order}.json"),
            &changed,
        );
        let path = APPLY_REVOKED.replace(".json", &format!("{order}.json"));
        let text = mini.read(&path);
        let (start, end) = (
            text.find(r#"  "twin": "#).expect("a twin"),
            text.find("\n  \"permutation_of\"").expect("its end"),
        );
        let content = generation_content(&mini, &format!("org-a/generation-withdrawn{order}"));
        let held = &text[text.find(r#""content": { "assemble""#).expect("a content")..];
        let held = &held[..held.find(" }").expect("its end") + 2];
        mini.write(
            &path,
            &format!(
                r#"{}  "twin": {{ "of": "state.apply/probe/valid{order}", "change": {{ "op": "member-set", "file": "recipes/org-a/generation-withdrawn{order}.json", "at": "/fill/trust/snapshot_sha384/source", "value": {{ "payload": "payloads/org-a/snapshot-withdrawn.json" }} }}, "follows": ["digest-recomputed"] }},{}"#,
                &text[..start],
                &text[end..]
            )
            .replace(held, &format!(r#""content": {content}"#)),
        );
    }
    red_position(&mini);
}

#[test]
fn the_followed_digests_are_declared() {
    let mini = with_revoked_apply("apply-follows");
    mini.edit(
        APPLY_REVOKED,
        APPLY_FOLLOWS,
        r#""follows": ["payload-reencoded", "signatures-remade"]"#,
    );
    let lines = red(&mini.check());
    for detail in [
        "`follows` does not declare `digest-recomputed`",
        "the digest slot at `/trust/snapshot_sha384` differs",
    ] {
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with(APPLY_REVOKED) && line.contains(detail)),
            "{detail}: {lines:#?}"
        );
    }
}

#[test]
fn a_trust_digest_of_another_document_does_not_follow() {
    // A trust digest names another payload file: a second difference, which
    // the change of the stored snapshot does not explain, even at the digest
    // of the snapshot itself.
    for (kind, from, to) in [
        ("profile", "\"version\": 12", "\"version\": 13"),
        ("snapshot", "\"version\": 9", "\"version\": 8"),
    ] {
        let mini = with_revoked_apply(&format!("apply-other-{kind}"));
        let other = format!("payloads/org-a/{kind}-other.json");
        let stored = if kind == "snapshot" {
            "conformance/payloads/org-a/snapshot-withdrawn.json"
        } else {
            "conformance/payloads/org-a/profile.json"
        };
        let own = mini.read(stored);
        let text = own.replacen(from, to, 1);
        assert_ne!(own, text);
        mini.write(&format!("conformance/{other}"), &text);
        for order in ["", "-reversed"] {
            mini.edit(
                &format!("conformance/recipes/org-a/generation-withdrawn{order}.json"),
                &format!(
                    r#""literal": "{}", "source": "own""#,
                    sha384_hex(&mini, own.as_bytes())
                ),
                &format!(
                    r#""literal": "{}", "source": {{ "payload": "{other}" }}"#,
                    sha384_hex(&mini, text.as_bytes())
                ),
            );
        }
        let lines = red(&mini.check());
        assert!(
            lines.iter().any(|line| line.starts_with(APPLY_REVOKED)
                && line.contains(&format!(
                    "the digest slot at `/trust/{kind}_sha384` differs"
                ))),
            "{kind}: {lines:#?}"
        );
    }
}

/// The `unchanged` import of a bundle followed by `suffix`, in both orders.
fn with_padded_import(name: &str, suffix: &str, fixture: &str) -> Mini {
    let mini = publication_pair(name, "unchanged", false, "berfoOGL", "berfoOGL");
    for (file, order, _) in PUBLICATION_ORDERS {
        let recipe = |id: &str| format!("conformance/recipes/org-a/{id}{order}.json");
        let text = mini
            .read(&recipe("bundle"))
            .replace(
                r#""permutation_of": "org-a/bundle"#,
                r#""permutation_of": "org-a/bundle-padded"#,
            )
            .replacen(
                r#""template": "bundle/1","#,
                &format!(
                    r#""template": "bundle/1", "operation": {{ "op": "bytes-appended", "text": "{suffix}" }},{fixture}"#
                ),
                1,
            );
        mini.write(&recipe("bundle-padded"), &text);
        let content = |id: &str| generation_content(&mini, &format!("org-a/{id}{order}"));
        mini.edit(
            file,
            &format!(r#""bundle": {}"#, content("bundle")),
            &format!(r#""bundle": {}"#, content("bundle-padded")),
        );
    }
    mini
}

#[test]
fn json_white_space_after_an_incoming_bundle_is_an_accepted_layout() {
    for (name, suffix) in [("space", " "), ("all", " \\t\\n\\r")] {
        publication_green(&with_padded_import(name, suffix, ""), name);
    }
}

#[test]
fn only_json_white_space_goes_without_a_reject_fixture() {
    let fixture = r#" "fixture": "format/fixtures/bundle/reject-kind.json","#;
    for (name, suffix, named, detail) in [
        (
            "nbsp",
            "\\u00a0",
            "",
            "`operation` and `fixture` go together",
        ),
        ("null", " null", "", "`operation` and `fixture` go together"),
        (
            "vertical",
            "\\u000b",
            "",
            "`operation` and `fixture` go together",
        ),
        (
            "named",
            " ",
            fixture,
            "JSON white space after a container is accepted",
        ),
    ] {
        let lines = red(&with_padded_import(name, suffix, named).check());
        assert!(
            lines.iter().any(|line| line
                .starts_with("conformance/recipes/org-a/bundle-padded.json: lint-8")
                && line.contains(detail)),
            "{name}: {lines:#?}"
        );
    }
}

#[test]
fn a_padded_container_keeps_the_rules_of_a_standard_one() {
    let mini = with_padded_import("padded-standard", " ", "");
    let envelope = mini.read(GOLDEN);
    let (head, rest) = envelope
        .split_once("\"signatures\": [")
        .expect("the entries");
    let tail = &rest[rest.rfind(']').expect("their end")..];
    mini.write(
        "conformance/recipes/golden/padded-empty.json",
        &format!("{head}\"signatures\": [{tail}")
            .replacen(
                "\"template\": \"envelope/1\",",
                r#""template": "envelope/1", "operation": { "op": "bytes-appended", "text": " " },"#,
                1,
            )
            .replacen("  \"permutation_of\": \"golden/envelope-reversed\",\n", "", 1),
    );
    let lines = red(&mini.check());
    let path = "conformance/recipes/golden/padded-empty.json: lint-8";
    for detail in [
        "0 entries, and the template asks",
        "is the one recipe that pins its bytes",
    ] {
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with(path) && line.contains(detail)),
            "{detail}: {lines:#?}"
        );
    }
}

#[test]
fn a_stored_generation_never_holds_a_padded_bundle() {
    let mini = with_padded_import("stored", " ", "");
    for (_, order, _) in PUBLICATION_ORDERS {
        mini.edit(
            &format!("conformance/recipes/org-a/generation{order}.json"),
            &format!(r#""recipe": "org-a/bundle{order}""#),
            &format!(r#""recipe": "org-a/bundle-padded{order}""#),
        );
    }
    let lines = red(&mini.check());
    assert!(
        lines.iter().any(|line| line.contains(
            "reaches `org-a/bundle-padded`, which holds `operation`: every recipe a tree reaches is standard"
        )),
        "{lines:#?}"
    );
}

// #162: the forms the `verify` vectors need.

const REJECT_EMPTY: &str = "envelope/reject-signatures-empty.json";
/// The smallest bundle and envelope the container schemas accept.
const SMALL_ENVELOPE: &str =
    r#"{ "payload": "e30", "signatures": [{ "protected": "e30", "signature": "AA" }] }"#;

fn small_bundle(profile: &str) -> String {
    format!(
        r#"{{ "bundle": "equipage.bundle/1", "root": "{}", "delegation": {SMALL_ENVELOPE}, "profile": {profile}, "snapshot": {SMALL_ENVELOPE} }}"#,
        "0".repeat(96)
    )
}

fn valued(at: &str, value: &str) -> String {
    format!(
        r#"{{ "op": "value-replaced", "at": "{at}", "value": "{}" }}"#,
        value.replace('"', "\\\"")
    )
}

/// The findings of lint rule 8 on an envelope of one entry that holds
/// `operation` and names `fixture`, written with the text `held` when given.
fn valued_findings(name: &str, operation: &str, fixture: &str, held: Option<&str>) -> Vec<String> {
    let mini = with_recipes(name);
    if let Some(held) = held {
        mini.write(&format!("conformance/format/fixtures/{fixture}"), held);
    }
    let header = golden_header(&mini, "equipage-profile-v1+json");
    one_entry(
        &mini,
        "bound",
        &header,
        &golden_signature(),
        "\"verifies\"",
        &free(operation, fixture),
    );
    root_findings(&mini, "bound", "lint-8")
}

#[test]
fn the_twin_of_a_value_replaced_is_the_operation_with_the_value_it_gives() {
    let emptied = |mini: &Mini, valid: &str| {
        let start = valid.find("\"signatures\":[").expect("entries") + 13;
        assert!(
            valid[start..].contains(&mini.read(&format!("conformance/{}", golden_signature())))
        );
        format!("{}[]}}", &valid[..start])
    };
    let change = |value: &str| {
        format!(
            r#"{{ "op": "value-replaced", "file": "recipes/golden/neg.json", "at": "/signatures"{value} }}"#
        )
    };
    let build = |name: &str, value: &str| {
        operation_twins(
            name,
            &valued("/signatures", "[]"),
            REJECT_EMPTY,
            &emptied,
            &change(value),
            BOTH_FOLLOWS,
        )
        .check()
    };
    let run = build("value-empty", r#", "value": []"#);
    assert_eq!(twin_findings(&run), Vec::<String>::new(), "{}", run.stdout);
    assert_eq!(
        rule8_of(&run, NEG_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    // The digest of the emptied bytes is the one the vector declares.
    assert_eq!(
        rule8_of(&run, SEMANTIC_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    let run = build("value-empty-other", r#", "value": {}"#);
    assert_eq!(
        twin_findings(&run),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/value: the value the change gives is not the operation's"
        )]
    );
}

#[test]
fn a_value_replaced_is_of_another_type_than_its_place_holds() {
    let ok = [
        (
            "/payload",
            "1",
            r#"{ "payload": 1, "signatures": [{ "protected": "e30", "signature": "AA" }] }"#,
        ),
        (
            "/signatures",
            "{}",
            r#"{ "payload": "e30", "signatures": {} }"#,
        ),
        (
            "/signatures",
            "[]",
            r#"{ "payload": "e30", "signatures": [] }"#,
        ),
        (
            "/signatures/0",
            "null",
            r#"{ "payload": "e30", "signatures": [null] }"#,
        ),
        (
            "/signatures/0/protected",
            "{}",
            r#"{ "payload": "e30", "signatures": [{ "protected": {}, "signature": "AA" }] }"#,
        ),
    ];
    for (position, (at, value, fixture)) in ok.iter().enumerate() {
        assert_eq!(
            valued_findings(
                &format!("value-ok-{position}"),
                &valued(at, value),
                "envelope/reject-valued.json",
                Some(fixture),
            ),
            Vec::<String>::new(),
            "{at} {value}"
        );
    }
    let same = [
        ("/payload", r#""AA""#),
        ("/signatures", "[1]"),
        ("/signatures/0", "{}"),
        ("/signatures/0/signature", r#""""#),
    ];
    for (position, (at, value)) in same.iter().enumerate() {
        let lines = valued_findings(
            &format!("value-same-{position}"),
            &valued(at, value),
            REJECT_EMPTY,
            None,
        );
        assert!(
            lines.contains(&format!("conformance/recipes/golden/bound.json: lint-8: /operation/value: `{value}` is of the type `{at}` holds already: a value replaced is of another type, or the empty array in the place of the entries")),
            "{lines:#?}"
        );
    }
    for (position, at) in ["", "/nothing", "/signatures/1", "/payload/x"]
        .iter()
        .enumerate()
    {
        let lines = valued_findings(
            &format!("value-place-{position}"),
            &valued(at, "1"),
            REJECT_EMPTY,
            None,
        );
        assert!(
            lines.contains(&format!("conformance/recipes/golden/bound.json: lint-8: /operation/at: `{at}` names no slot, no entry, no nested container and no array of entries: a value replaced names one of them")),
            "{lines:#?}"
        );
    }
    let lines = valued_findings(
        "value-no-json",
        &valued("/payload", "x"),
        REJECT_EMPTY,
        None,
    );
    assert!(
        lines
            .iter()
            .any(|line| line.contains("/operation/value: `x` is not one JSON value")),
        "{lines:#?}"
    );
}

#[test]
fn a_nested_container_is_replaced_by_a_value_that_is_no_object_and_a_literal_is_not() {
    let bundle = |name: &str, at: &str, value: &str| {
        let mini = with_recipes(name);
        mini.write(
            "conformance/format/fixtures/bundle/reject-profile-null.json",
            &small_bundle("null"),
        );
        bundle_over(
            &mini,
            "literal",
            "org-a/profile",
            Some((&valued(at, value), "bundle/reject-profile-null.json")),
        );
        root_findings(&mini, "literal", "lint-8")
    };
    assert_eq!(
        bundle("value-nested", "/profile", "null"),
        Vec::<String>::new()
    );
    let red = |detail: &str| format!("conformance/recipes/golden/literal.json: lint-8: {detail}");
    let lines = bundle("value-nested-object", "/profile", "{}");
    assert!(lines.contains(&red("/operation/value: `{}` is of the type `/profile` holds already: a value replaced is of another type, or the empty array in the place of the entries")), "{lines:#?}");
    // A literal of the skeleton has an operation of its own.
    let lines = bundle("value-literal", "/bundle", "1");
    assert!(lines.contains(&red("/operation/at: `/bundle` names no slot, no entry, no nested container and no array of entries: a value replaced names one of them")), "{lines:#?}");
}

#[test]
fn the_reject_fixture_of_a_value_replaced_holds_that_value_where_the_schema_refuses_it() {
    let bound = |name: &str, at: &str, value: &str, fixture: &str| {
        valued_findings(
            name,
            &valued(at, value),
            "envelope/reject-valued.json",
            Some(fixture),
        )
    };
    let start = "conformance/recipes/golden/bound.json: lint-8: /fixture: `format/fixtures/envelope/reject-valued.json` is no reject fixture of the operation: ";
    // The same place, another value of another type.
    assert_eq!(
        bound(
            "value-fixture-other",
            "/payload",
            "1",
            r#"{ "payload": null, "signatures": [{ "protected": "e30", "signature": "AA" }] }"#
        ),
        [format!(
            "{start}the fixture is refused at `/payload`, where it does not hold the value of the operation"
        )]
    );
    // The same value, another place: a slot of an entry, not the payload.
    let lines = bound(
        "value-fixture-place",
        "/payload",
        "1",
        r#"{ "payload": "e30", "signatures": [{ "protected": 1, "signature": "AA" }] }"#,
    );
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].contains(
            "`value-replaced` at `/payload` is bound to a refusal by `type` or `minItems`"
        ),
        "{lines:#?}"
    );
    // Another keyword: a member the envelope does not name.
    let lines = bound(
        "value-fixture-keyword",
        "/payload",
        "1",
        r#"{ "payload": "e30", "signatures": [{ "protected": "e30", "signature": "AA" }], "extra": 1 }"#,
    );
    assert_eq!(lines.len(), 1, "{lines:#?}");
}

#[test]
fn the_entries_under_a_value_replaced_ask_no_sibling() {
    let two = |name: &str, at: &str, value: &str, sibling: &str| {
        let mini = with_recipes(name);
        halves(
            &mini,
            "bound",
            &TWO,
            &format!("{sibling}{}", free(&valued(at, value), REJECT_EMPTY)),
        );
        root_findings(&mini, "bound", "lint-7")
    };
    assert_eq!(
        two("value-sibling-none", "/signatures", "[]", ""),
        Vec::<String>::new()
    );
    let red = |detail: &str| {
        [format!(
            "conformance/recipes/golden/bound.json: lint-7: {detail}"
        )]
    };
    assert_eq!(
        two(
            "value-sibling-named",
            "/signatures",
            "[]",
            "\"permutation_of\": \"golden/envelope\", "
        ),
        red("/permutation_of: a recipe of 0 signature entry has no other order")
    );
    // A value replaced elsewhere leaves both entries, and their two orders.
    assert_eq!(
        two("value-sibling-owed", "/payload", "1", ""),
        red(
            "2 signature entries and no `permutation_of`: a recipe with two entries or more has its sibling in the other order"
        )
    );
}

#[test]
fn the_fixture_of_a_member_repeated_or_of_bytes_appended_is_refused_by_the_reader_for_it() {
    let bound = |name: &str, operation: &str, fixture: &str| {
        valued_findings(name, operation, "envelope/reject-read.json", Some(fixture))
    };
    let twice = r#"{ "op": "member-repeated", "at": "/payload" }"#;
    let appended = r#"{ "op": "bytes-appended", "text": "x" }"#;
    let start = "conformance/recipes/golden/bound.json: lint-8: /fixture: `format/fixtures/envelope/reject-read.json` is no reject fixture of the operation: ";
    let payload_twice = r#"{ "payload": "e30", "payload": "e30", "signatures": [{ "protected": "e30", "signature": "AA" }] }"#;
    let with_tail = format!("{SMALL_ENVELOPE} x");
    assert_eq!(
        bound("read-twice", twice, payload_twice),
        Vec::<String>::new()
    );
    assert_eq!(
        bound("read-tail", appended, &with_tail),
        Vec::<String>::new()
    );
    assert_eq!(
        bound(
            "read-tail-number",
            appended,
            &format!("{SMALL_ENVELOPE} 1.5")
        ),
        Vec::<String>::new()
    );
    let (repeated, after) = (
        "the member `payload` written twice in one object",
        "bytes after the container",
    );
    // No fault, the fault of the other operation, another member written twice,
    // names that hold the words of the refusal, and the fault beside another.
    let none = "neither a member written twice nor bytes after the container";
    let words = r#"{ "trailing characters": 0, "trailing characters": 1 }"#;
    let signatures = r#"{ "payload": "e30", "signatures": [{ "protected": "e30", "signature": "AA" }], "signatures": [] }"#;
    let both = format!("{payload_twice} x");
    for (name, operation, fixture, owed, held) in [
        ("read-twice-clean", twice, SMALL_ENVELOPE, repeated, none),
        ("read-tail-clean", appended, SMALL_ENVELOPE, after, none),
        ("read-twice-tail", twice, &with_tail, repeated, after),
        ("read-tail-twice", appended, payload_twice, after, repeated),
        (
            "read-twice-other",
            twice,
            signatures,
            repeated,
            "the member `signatures` written twice in one object",
        ),
        (
            "read-tail-words",
            appended,
            words,
            after,
            "the member `trailing characters` written twice in one object",
        ),
        (
            "read-twice-both",
            twice,
            &both,
            repeated,
            &format!("{repeated}, {after}"),
        ),
        (
            "read-tail-both",
            appended,
            &both,
            after,
            &format!("{repeated}, {after}"),
        ),
    ] {
        assert_eq!(
            bound(name, operation, fixture),
            [format!(
                "{start}it owes {owed} and no other fault, and it holds {held}"
            )],
            "{name}"
        );
    }
    // The fault alone, in what is no whole container without it.
    for (name, operation, fixture, owed, refused) in [
        ("read-tail-null", appended, "null x", after, "`type` at ``"),
        (
            "read-twice-elsewhere",
            twice,
            r#"{ "payload": "e30", "signatures": [{ "protected": "e30", "signature": "AA" }], "other": { "payload": 0, "payload": 1 } }"#,
            repeated,
            "`additionalProperties` at `/other`",
        ),
    ] {
        let lines = bound(name, operation, fixture);
        assert_eq!(lines.len(), 1, "{name}: {lines:#?}");
        assert!(
            lines[0].starts_with(&format!("{start}without {owed}, `"))
                && lines[0].ends_with(&format!(
                    "` still refuses it by {refused}: it is no whole container"
                )),
            "{name}: {lines:#?}"
        );
    }
    // Another fault of the text: nothing is read past it.
    let lines = bound("read-tail-fraction", appended, r#"{ "payload": 1.5 } x"#);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(lines[0].contains("it does not read: "), "{lines:#?}");
}

#[test]
fn a_reject_fixture_is_refused_at_one_place() {
    let entries = |items: &str| format!(r#"{{ "payload": "e30", "signatures": [{items}] }}"#);
    let (null, whole) = ("null", r#"{ "protected": "e30", "signature": "AA" }"#);
    let padded = r#"{ "protected": "e30=", "signature": "AA" }"#;
    let slot = r#"{ "op": "slot-form", "at": "/signatures/0/protected" }"#;
    for (name, operation, fault) in [
        ("one-place", valued("/signatures/0", "null"), null),
        ("one-place-slot", slot.to_string(), padded),
    ] {
        for (items, places) in [
            (format!("{fault}, {whole}"), 1),
            (format!("{fault}, {fault}"), 2),
        ] {
            let lines: Vec<String> = valued_findings(
                name,
                &operation,
                "envelope/reject-places.json",
                Some(&entries(&items)),
            )
            .into_iter()
            .filter(|line| line.contains("no reject fixture"))
            .collect();
            assert_eq!(lines.len(), places - 1, "{name}: {lines:#?}");
            assert!(
                lines
                    .iter()
                    .all(|line| line.contains("the operation makes one fault")),
                "{name}: {lines:#?}"
            );
        }
    }
}

/// `semantic` assembles the bundle `golden/bneg`, which holds `operation`,
/// over the profile `golden/one`; its twin is `golden/btwin`.
fn appended_twins(name: &str, operation: &str, change: &str) -> Vec<String> {
    let mini = bundle_twins(name, None, change);
    bundle_over(
        &mini,
        "bneg",
        "golden/one",
        Some((operation, "bundle/reject-bytes-appended.json")),
    );
    twin_findings(&mini.check())
}

#[test]
fn bytes_appended_to_the_top_recipe_are_the_change_of_a_twin() {
    let change = |at: &str, value: &str| {
        format!(
            r#"{{ "op": "bytes-appended", "file": "recipes/golden/bneg.json", "at": "{at}"{value} }}"#
        )
    };
    let appended = r#"{ "op": "bytes-appended", "text": " x" }"#;
    assert_eq!(
        appended_twins("appended", appended, &change("", r#", "value": " x""#)),
        Vec::<String>::new()
    );
    let red = |detail: &str| [format!("{SEMANTIC_FILE}: lint-4: /twin: {detail}")];
    assert_eq!(
        appended_twins("appended-other", appended, &change("", r#", "value": "x""#)),
        red("/change/value: the value the change gives is not the operation's")
    );
    assert_eq!(
        appended_twins("appended-none", appended, &change("", "")),
        red(
            "/change/value: the operation `bytes-appended` holds a value, and the change names none"
        )
    );
    assert_eq!(
        appended_twins(
            "appended-place",
            appended,
            &change("/root", r#", "value": " x""#)
        ),
        red("/change/at: the operation names `` from the top recipe, and the change names `/root`")
    );
}

#[test]
fn bytes_appended_inside_a_nested_container_or_white_space_alone_are_no_change() {
    let mini = bundle_twins(
        "appended-nested",
        None,
        r#"{ "op": "bytes-appended", "file": "recipes/golden/neg.json", "at": "/profile", "value": "x" }"#,
    );
    mini.edit(
        NEG_FILE,
        ADD_EXTRA,
        r#"{ "op": "bytes-appended", "text": "x" }"#,
    );
    assert_eq!(
        twin_findings(&mini.check()),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: `golden/neg` appends bytes inside the container that nests it, which is then no JSON text: a twin appends them to the top recipe alone"
        )]
    );
    let mini = bundle_twins(
        "appended-space",
        None,
        r#"{ "op": "bytes-appended", "file": "recipes/golden/bneg.json", "at": "", "value": " \n" }"#,
    );
    bundle_over(&mini, "bneg", "golden/one", None);
    mini.edit(
        "conformance/recipes/golden/bneg.json",
        "\"template\": \"bundle/1\",",
        "\"template\": \"bundle/1\", \"operation\": { \"op\": \"bytes-appended\", \"text\": \" \\n\" },",
    );
    assert_eq!(
        twin_findings(&mini.check()),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: `golden/bneg` appends JSON white space alone, which every reader accepts: it is no change a negative makes"
        )]
    );
}

#[test]
fn a_raw_control_character_in_a_segment_is_no_form_of_it() {
    for (name, raw) in [
        ("feed", '\n'),
        ("return", '\r'),
        ("tab", '\t'),
        ("null", '\0'),
    ] {
        let mini = payload_form(&format!("raw-{name}"), &|segment| {
            format!("{}{raw}{}", &segment[..10], &segment[10..])
        });
        let (twin, rule8) = value_findings(&mini);
        assert_eq!(rule8.len(), 1, "{name}: {rule8:#?}");
        assert!(
            rule8[0].contains("/fill/payload: the payload segment of another form holds no value the lint can read")
                && rule8[0].ends_with("(a raw control character is no JSON text)"),
            "{name}: {rule8:#?}"
        );
        assert_eq!(twin.len(), 1, "{name}: {twin:#?}");
    }
}

fn added(at: &str) -> String {
    format!(r#"{{ "op": "entry-added", "file": "recipes/golden/neg.json", "at": "{at}" }}"#)
}

#[test]
fn an_entry_added_is_another_valid_signature_under_a_key_of_the_twin() {
    let build = |name: &str, entries: &[&str], at: &str| {
        twin_findings(&entry_twins(name, &TWO, entries, &added(at), BOTH_FOLLOWS).check())
    };
    let (ml, es, second) = (TWO[0], TWO[1], "es384:verifies+other");
    // After the entry whose key it shares, before it, and away from it.
    for (name, entries, at) in [
        ("added-after", [ml, es, second], "/signatures/2"),
        ("added-before", [ml, second, es], "/signatures/1"),
        ("added-first", [second, ml, es], "/signatures/0"),
    ] {
        assert_eq!(build(name, &entries, at), Vec::<String>::new(), "{name}");
    }
    let red = |detail: &str| [format!("{SEMANTIC_FILE}: lint-4: /twin: /change: {detail}")];
    assert_eq!(
        build("added-copy", &[ml, es, es], "/signatures/2"),
        red(
            "the entry added at `/signatures/2` is the copy of an entry of the twin: that is an entry repeated"
        )
    );
    assert_eq!(
        build(
            "added-fails",
            &[ml, es, "es384:fails+other"],
            "/signatures/2"
        ),
        red(
            "the entry added at `/signatures/2` does not declare `verifies`: it is another valid signature under a key of the twin"
        )
    );
    let stranger = "the entry added at `/signatures/2` shares the key, the protected segment and the declarations of no entry of the twin: it is another valid signature under one of its keys";
    assert_eq!(
        build(
            "added-signer",
            &[ml, es, "es384:verifies+other@org-a-signer-2"],
            "/signatures/2"
        ),
        red(stranger)
    );
    assert_eq!(
        build(
            "added-header",
            &[ml, es, "es384:verifies+typ+other"],
            "/signatures/2"
        ),
        red(stranger)
    );
    // Another place than the entry's, a place beyond the array, two entries more.
    let more = |at: &str| {
        red(&format!(
            "`golden/neg` is not `golden/twin` with one entry more, at `{at}`, and the others in their order, each with its segments and declarations"
        ))
    };
    assert!(
        build("added-elsewhere", &[ml, es, second], "/signatures/0")
            .contains(&more("/signatures/0")[0])
    );
    assert_eq!(
        build("added-beyond", &[ml, es, second], "/signatures/3"),
        more("/signatures/3")
    );
    assert!(build("added-none", &[ml, es], "/signatures/2").contains(&more("/signatures/2")[0]));
    for at in ["/signatures/2", "/signatures/3"] {
        assert!(
            build("added-two", &[ml, es, second, second], at).contains(&more(at)[0]),
            "{at}"
        );
    }
    // A change that names no recipe is still one of the recipe share.
    let nameless = added("/signatures/2").replace("\"file\": \"recipes/golden/neg.json\", ", "");
    let run = entry_twins(
        "added-nameless",
        &TWO,
        &[ml, es, second],
        &nameless,
        BOTH_FOLLOWS,
    );
    assert_eq!(
        twin_findings(&run.check()),
        [format!(
            "{SEMANTIC_FILE}: lint-4: /twin: /change/file: an entry added is a change of the negative's recipe `recipes/golden/neg.json`"
        )]
    );
}

const SNAPSHOT_HEAD: &str = r#""document": "root", "role": "snapshot""#;

/// `accepted` and `semantic` hold one table of the root's role `snapshot`;
/// `semantic` checks it for the role `root`, which its twin's change sets.
fn role_twins(name: &str, twin: &str, negative: &str, change: &str) -> Mini {
    let mini = table_vectors(name, SNAPSHOT_HEAD, twin, negative, change);
    mini.edit(
        SEMANTIC_FILE,
        "\"role\": \"snapshot\"",
        "\"role\": \"root\"",
    );
    mini
}

const ROLE: &str = r#"{ "op": "member-set", "at": "/input/role", "value": "root" }"#;

#[test]
fn the_signers_of_a_table_whose_role_is_the_change_are_those_of_the_twins_role() {
    let table = table_of(&[table_signer("test-root-1-snapshot-1")], 1);
    let run = role_twins("role-changed", &table, &table, ROLE).check();
    assert_eq!(
        rule4_of(&run, SEMANTIC_FILE),
        Vec::<String>::new(),
        "{}",
        run.stdout
    );
    // The role alone changes: a signer that changes with it is a second
    // difference, whichever role it holds.
    for signer in ["test-root-1-root-1", "test-root-1-snapshot-2"] {
        let other = table_of(&[table_signer(signer)], 1);
        let run = role_twins(&format!("role-and-{signer}"), &table, &other, ROLE).check();
        assert!(
            !rule4_of(&run, SEMANTIC_FILE).is_empty(),
            "{signer}: {}",
            run.stdout
        );
    }
    // The same table and role under another change: no role is exempt.
    let zero = table_of(&[table_signer("test-root-1-snapshot-1")], 0);
    let run = role_twins("role-other-change", &table, &zero, THRESHOLD).check();
    assert!(
        rule4_of(&run, SEMANTIC_FILE).iter().any(|line| line.contains("`test-root-1-snapshot-1` is no signer of the manifest of the table's role or organisation")),
        "{}",
        run.stdout
    );
    // The twin holds the wrong signer for its own role: both sides say so.
    let wrong = table_of(&[table_signer("test-root-1-root-1")], 1);
    let run = role_twins("role-twin-wrong", &wrong, &wrong, ROLE).check();
    for file in [ACCEPTED_FILE, SEMANTIC_FILE] {
        assert!(
            rule4_of(&run, file).iter().any(|line| line.contains("`test-root-1-root-1` is no signer of the manifest of the table's role or organisation")),
            "{file}: {}",
            run.stdout
        );
    }
}

#[test]
fn a_table_refusal_names_no_signer() {
    let one = [table_signer("org-a-signer-1")];
    let mini = table_vectors(
        "table-signer-named",
        DELEGATION_HEAD,
        &table_of(&one, 1),
        &table_of(&one, 0),
        THRESHOLD,
    );
    mini.edit(
        SEMANTIC_FILE,
        "\"signer\": null",
        "\"signer\": \"org-a-signer-1\"",
    );
    let run = mini.check();
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with(&format!("{SEMANTIC_FILE}: lint-1: /expect: `oneOf`"))),
        "{}",
        run.stdout
    );
}

#[test]
fn an_empty_array_of_entries_is_red_beside_any_operation() {
    let mini = with_recipes("empty-hidden");
    mini.write(
        "conformance/format/fixtures/envelope/reject-valued.json",
        r#"{ "payload": null, "signatures": [{ "protected": "e30", "signature": "AA" }] }"#,
    );
    halves(
        &mini,
        "bound",
        &[],
        &free(&valued("/payload", "null"), "envelope/reject-valued.json"),
    );
    assert_eq!(
        root_findings(&mini, "bound", "lint-8"),
        [
            "conformance/recipes/golden/bound.json: lint-8: /fill/signatures: 0 entries, and the template asks 1 at least"
        ]
    );
}

#[test]
fn an_entry_replaced_keeps_its_fixture_in_the_other_order() {
    let mini = with_recipes("value-entry-orders");
    mini.write(
        "conformance/format/fixtures/envelope/reject-valued.json",
        r#"{ "payload": "e30", "signatures": [null] }"#,
    );
    let (ml, es, second) = (TWO[0], TWO[1], "ml-dsa-87:verifies+other");
    for (name, sibling, entries, at) in [
        ("left", "right", [second, ml, es], "/signatures/0"),
        ("right", "left", [es, ml, second], "/signatures/2"),
    ] {
        let extra = format!(
            "\"permutation_of\": \"golden/{sibling}\", {}",
            free(&valued(at, "null"), "envelope/reject-valued.json")
        );
        halves(&mini, name, &entries, &extra);
    }
    for name in ["left", "right"] {
        for rule in ["lint-7", "lint-8"] {
            assert_eq!(
                root_findings(&mini, name, rule),
                Vec::<String>::new(),
                "{name} {rule}"
            );
        }
    }
    // A fixture that replaces the array, or a slot of an entry, is of another kind.
    for (name, fixture) in [
        ("array", r#"{ "payload": "e30", "signatures": null }"#),
        (
            "slot",
            r#"{ "payload": "e30", "signatures": [{ "protected": null, "signature": "AA" }] }"#,
        ),
    ] {
        mini.write(
            "conformance/format/fixtures/envelope/reject-valued.json",
            fixture,
        );
        let lines = root_findings(&mini, "left", "lint-8");
        assert_eq!(lines.len(), 1, "{name}: {lines:#?}");
        assert!(
            lines[0].contains("is bound to a refusal by `type` or `minItems`"),
            "{lines:#?}"
        );
    }
}

#[test]
fn the_place_of_an_entry_is_a_canonical_index() {
    for (name, twin, negative, change) in [
        (
            "index-added",
            &TWO[..],
            &[TWO[0], TWO[1], "es384:verifies+other"][..],
            added("/signatures/02"),
        ),
        (
            "index-removed",
            &TWO[..],
            &TWO[..1],
            removed("/signatures/01"),
        ),
        (
            "index-repeated",
            &TWO[..],
            &[TWO[0], TWO[1], TWO[1]][..],
            repeated("/signatures/01"),
        ),
    ] {
        let run = entry_twins(name, twin, negative, &change, BOTH_FOLLOWS).check();
        assert!(!twin_findings(&run).is_empty(), "{name}: {}", run.stdout);
    }
}
