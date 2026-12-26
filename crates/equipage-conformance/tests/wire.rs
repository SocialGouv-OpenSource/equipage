//! The wire types of the contract crate against their schemas, in both
//! directions (record 0007, section 1, rules 9 to 11; section 6, rule 3: "a
//! wire type carries no marker: the tests in both directions tie it to its
//! schema").
//!
//! The fixtures lie under `conformance/wire/fixtures/<schema>/`, the
//! directory naming the schema (`resolved`, `consent`, `identity`), and
//! `tests/schemas.rs` gives each its verdict from the schema. Here each is
//! read by the type as well:
//!
//! - a *known* accept fixture holds only members the type knows: it
//!   deserialises, validates against its schema, and serialises back to an
//!   equal value (a member lost, renamed or retyped turns it red);
//! - a *forward* accept fixture adds members a later release may add, at
//!   every depth the view is open: the type accepts it, and what it writes
//!   back is the fixture less exactly those members (every known member
//!   survives, no unknown member is invented);
//! - a reject fixture is refused by the schema (the table of `schemas.rs`)
//!   and, where the type enforces the shape, by the type too. The table
//!   below says which: a bound, a pattern or a rule across members is the
//!   schema's alone, because a wire type carries no guarantee.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use equipage_conformance::reader::{Role, read_file, read_wire, write_wire};
use equipage_conformance::schema::{Context, Registry};
use equipage_conformance::value::Json;
use equipage_contract::code::{Class, ErrorCode};
use equipage_contract::vocab::{
    IdentityKind, Network, ReportKind, ValidityState, VerdictCause, Vocabulary,
};
use equipage_contract::wire::consent::ConsentEntry;
use equipage_contract::wire::identity::Identity;
use equipage_contract::wire::verdict::Verdict;
use equipage_contract::wire::view::Resolved;
use serde::Serialize;
use serde::de::DeserializeOwned;

const WIRE: &str = "conformance/wire/fixtures";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn bytes_of(relative: &str) -> Vec<u8> {
    fs::read(repository().join(relative)).unwrap_or_else(|error| panic!("{relative}: {error}"))
}

fn read(relative: &str) -> Json {
    read_file(&repository().join(relative), Role::Payload)
        .unwrap_or_else(|error| panic!("{relative}: {error}"))
}

/// Every fixture file of a schema, by its path from the repository root.
fn fixtures_of(schema: &str) -> Vec<String> {
    let dir = repository().join(WIRE).join(schema);
    let mut found: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{dir:?}: {error}"))
        .map(|entry| {
            let entry = entry.expect("a fixture");
            format!("{WIRE}/{schema}/{}", entry.file_name().to_string_lossy())
        })
        .collect();
    found.sort();
    found
}

/// Reads `bytes` into the wire type `T`, writes it back, and returns what
/// was written.
fn round<T: DeserializeOwned + Serialize>(bytes: &[u8]) -> Result<Json, String> {
    let typed: T = read_wire(bytes)?;
    write_wire(&typed)
}

/// The wire type of a schema, applied to bytes.
fn through_type(schema: &str, bytes: &[u8]) -> Result<Json, String> {
    match schema {
        "resolved" => round::<Resolved>(bytes),
        "consent" => round::<ConsentEntry>(bytes),
        "identity" => round::<Identity>(bytes),
        other => panic!("`{other}` has no wire type"),
    }
}

fn registry() -> Registry {
    let dir = repository().join("crates/equipage-contract/schemas");
    let mut documents = Vec::new();
    for entry in fs::read_dir(&dir).expect("the schemas") {
        let path = entry.expect("a schema").path();
        let name = path
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".schema.json") {
            let document = read_file(&path, Role::Schema)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            documents.push((name, document));
        }
    }
    Registry::load(documents).0
}

fn schema_accepts(registry: &Registry, schema: &str, relative: &str) -> bool {
    registry
        .validate(
            &format!("urn:equipage:contract:{schema}:1"),
            &read(relative),
            Context::default(),
        )
        .unwrap_or_else(|error| panic!("{relative}: {error}"))
        .is_empty()
}

/// The accept fixtures whose members the types all know.
const KNOWN: &[&str] = &[
    "resolved/accept",
    "resolved/accept-auth-mixed",
    "resolved/accept-auth-unknown-first",
    "resolved/accept-catalogue",
    "resolved/accept-endpoint-no-path",
    "resolved/accept-endpoint-port-and-path",
    "resolved/accept-notice-null",
    "resolved/accept-validity-expired",
    "resolved/accept-validity-revoked",
    "consent/accept",
    "consent/accept-notice-null",
    "consent/accept-private",
    "identity/accept-absent",
    "identity/accept-email-domain",
    "identity/accept-matrix-server",
    "identity/accept-matrix-server-port",
];

/// The accept fixtures that add members: each with the JSON pointers of
/// the members a later release adds, which the type drops.
const FORWARD: &[(&str, &[&str])] = &[(
    "resolved/accept-forward-members",
    &[
        "/future_member",
        "/organisation/display",
        "/profile/issued_by",
        "/validity/note",
        "/generation/hint",
        "/generation/position/floor",
        "/resources/0/tier",
        "/resources/0/capability/features",
        "/resources/0/endpoint/websocket",
        "/resources/0/auth/0/label",
        "/models/0/price",
        "/roles/digest.fast/temperature",
        "/aliases/0/since",
        "/notices/0/audience",
        "/reports/0/detail",
    ],
)];

/// Each reject fixture, with whether the type accepts it. `false`: the
/// type refuses what the schema refuses. `true`: the refusal is the
/// schema's alone (a pattern, a length, a rule across members, a code
/// the registry knows), the wire type being a plain record.
const REJECTS: &[(&str, bool)] = &[
    ("resolved/reject-aliases-missing", false),
    ("resolved/reject-auth-empty", true),
    ("resolved/reject-consent-member-added", false),
    ("resolved/reject-consent-notice-absent", false),
    ("resolved/reject-consent-notice-member-added", false),
    ("resolved/reject-consent-organisation-member-added", false),
    ("resolved/reject-consent-schema-member", false),
    ("resolved/reject-digest-short", true),
    ("resolved/reject-endpoint-openai-v1-doubled", true),
    ("resolved/reject-endpoint-openai-v1-without-v1", true),
    ("resolved/reject-endpoint-origin-capital", true),
    ("resolved/reject-endpoint-origin-port-443", true),
    ("resolved/reject-endpoint-root-dot-segment", true),
    ("resolved/reject-endpoint-root-final-v1", true),
    ("resolved/reject-endpoint-root-trailing-slash", true),
    ("resolved/reject-member-missing", false),
    ("resolved/reject-model-effort", false),
    ("resolved/reject-network", false),
    ("resolved/reject-report-code", true),
    ("resolved/reject-report-kind", false),
    ("resolved/reject-role-effort-null", true),
    ("resolved/reject-role-limits-null", true),
    ("resolved/reject-resource-member-missing", false),
    ("resolved/reject-resource-notice-absent", false),
    ("resolved/reject-schema-major", false),
    ("resolved/reject-slug-capital", true),
    ("resolved/reject-validity-cause-absent", false),
    ("resolved/reject-validity-cause-release", false),
    ("resolved/reject-validity-expired-without-cause", true),
    ("resolved/reject-validity-superseded", true),
    ("resolved/reject-validity-superseded-with-cause", true),
    ("resolved/reject-validity-valid-with-cause", true),
    ("consent/reject-destination-final-v1", true),
    ("consent/reject-member-added", false),
    ("consent/reject-member-removed", false),
    ("consent/reject-network", false),
    ("consent/reject-notice-absent", false),
    ("consent/reject-notice-member-added", false),
    ("consent/reject-notice-version-absent", false),
    ("consent/reject-organisation-member-added", false),
    ("consent/reject-organisation-name-absent", false),
    ("consent/reject-root-short", true),
    ("consent/reject-schema-member", false),
    ("identity/reject-absent-with-value", false),
    ("identity/reject-email-address", true),
    ("identity/reject-email-domain-port", true),
    ("identity/reject-empty-object", false),
    ("identity/reject-kind-case", false),
    ("identity/reject-kind-missing", false),
    ("identity/reject-kind-unknown", false),
    ("identity/reject-matrix-server-capital", true),
    ("identity/reject-member-added", false),
    ("identity/reject-schema-member", false),
    ("identity/reject-user-identifier", true),
    ("identity/reject-value-missing", false),
    ("identity/reject-value-null", false),
];

fn path(name: &str) -> String {
    format!("{WIRE}/{name}.json")
}

fn schema_of(name: &str) -> &str {
    name.split('/').next().expect("a schema directory")
}

#[test]
fn the_tables_name_every_fixture_on_disk_once() {
    let mut listed: Vec<String> = KNOWN.iter().map(|name| path(name)).collect();
    listed.extend(FORWARD.iter().map(|(name, _)| path(name)));
    listed.extend(REJECTS.iter().map(|(name, _)| path(name)));
    let unique: BTreeSet<&String> = listed.iter().collect();
    assert_eq!(unique.len(), listed.len(), "a fixture listed twice");
    let mut found = Vec::new();
    for schema in ["resolved", "consent", "identity"] {
        found.extend(fixtures_of(schema));
    }
    let found: BTreeSet<&String> = found.iter().collect();
    assert_eq!(found, unique);
}

#[test]
fn a_known_accept_fixture_validates_and_round_trips_to_an_equal_value() {
    let registry = registry();
    for name in KNOWN {
        let relative = path(name);
        let schema = schema_of(name);
        assert!(
            schema_accepts(&registry, schema, &relative),
            "{relative}: the schema refuses it"
        );
        let written = through_type(schema, &bytes_of(&relative))
            .unwrap_or_else(|error| panic!("{relative}: the type refuses it: {error}"));
        assert!(written.same(&read(&relative)), "{relative}");
    }
}

/// The value with the members at `pointers` removed.
fn without(value: &Json, pointers: &[&str]) -> Json {
    fn cut(value: &Json, tokens: &[&str]) -> Json {
        let Some((first, rest)) = tokens.split_first() else {
            panic!("an empty pointer");
        };
        match value {
            Json::Object(members) => Json::Object(
                members
                    .iter()
                    .filter(|(name, _)| !(rest.is_empty() && name == first))
                    .map(|(name, member)| {
                        if name == first && !rest.is_empty() {
                            (name.clone(), cut(member, rest))
                        } else {
                            (name.clone(), member.clone())
                        }
                    })
                    .collect(),
            ),
            Json::Array(items) => {
                let at: usize = first.parse().expect("an index");
                Json::Array(
                    items
                        .iter()
                        .enumerate()
                        .map(|(position, item)| {
                            if position == at {
                                assert!(!rest.is_empty(), "an item is not a member");
                                cut(item, rest)
                            } else {
                                item.clone()
                            }
                        })
                        .collect(),
                )
            }
            other => panic!("`{first}` in {other:?}"),
        }
    }
    let mut value = value.clone();
    for pointer in pointers {
        assert!(
            value.pointer(pointer).is_some(),
            "{pointer}: no such member"
        );
        let tokens: Vec<&str> = pointer.trim_start_matches('/').split('/').collect();
        value = cut(&value, &tokens);
        assert!(value.pointer(pointer).is_none(), "{pointer}");
    }
    value
}

#[test]
fn a_forward_fixture_is_accepted_and_every_known_member_survives() {
    let registry = registry();
    for (name, unknown) in FORWARD {
        let relative = path(name);
        let schema = schema_of(name);
        assert!(
            schema_accepts(&registry, schema, &relative),
            "{relative}: the schema refuses it"
        );
        let original = read(&relative);
        let written = through_type(schema, &bytes_of(&relative))
            .unwrap_or_else(|error| panic!("{relative}: the type refuses it: {error}"));
        assert!(!written.same(&original), "{relative}: it adds nothing");
        assert!(written.same(&without(&original, unknown)), "{relative}");
    }
}

#[test]
fn each_reject_fixture_is_refused_by_its_schema_and_by_the_type_where_the_table_says() {
    let registry = registry();
    let mut wrong = Vec::new();
    for (name, type_accepts) in REJECTS {
        let relative = path(name);
        let schema = schema_of(name);
        if schema_accepts(&registry, schema, &relative) {
            wrong.push(format!("{relative}: the schema accepts it"));
        }
        let accepted = through_type(schema, &bytes_of(&relative)).is_ok();
        if accepted != *type_accepts {
            wrong.push(format!(
                "{relative}: the type {} it",
                if accepted { "accepts" } else { "refuses" }
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The refusal a fixture gets from its type, which must name `cause`.
fn refusal_of(name: &str) -> String {
    through_type(schema_of(name), &bytes_of(&path(name)))
        .expect_err(&format!("{name}: the type accepts it"))
}

/// The view is open, the consent entry closed, wherever it stands: a view
/// that adds members at every depth is accepted, and the same kind of
/// member is refused in an entry, alone and inside the view, and in each
/// object nested in it.
#[test]
fn an_unknown_member_is_ignored_by_the_view_and_refused_in_a_consent_entry() {
    for (name, member) in [
        ("resolved/reject-consent-member-added", "given_at"),
        (
            "resolved/reject-consent-organisation-member-added",
            "domain",
        ),
        ("resolved/reject-consent-notice-member-added", "text"),
        ("resolved/reject-consent-schema-member", "schema"),
        ("consent/reject-member-added", "given_at"),
        ("consent/reject-organisation-member-added", "domain"),
        ("consent/reject-notice-member-added", "text"),
        ("consent/reject-schema-member", "schema"),
    ] {
        let refusal = refusal_of(name);
        assert!(
            refusal.contains(&format!("unknown field `{member}`")),
            "{name}: {refusal}"
        );
    }
}

/// A major the type does not know is refused whatever its spelling.
#[test]
fn the_view_accepts_its_own_major_only() {
    let text = String::from_utf8(bytes_of(&path("resolved/accept"))).expect("UTF-8");
    assert!(text.contains("\"equipage.resolved/1\""));
    for tag in [
        "equipage.resolved/2",
        "equipage.resolved/0",
        "equipage.resolved/1.0",
        "equipage.consent/1",
        "Equipage.resolved/1",
        "",
    ] {
        let other = text.replace("\"equipage.resolved/1\"", &format!("\"{tag}\""));
        assert!(
            through_type("resolved", other.as_bytes()).is_err(),
            "`{tag}`"
        );
    }
    let refusal = refusal_of("resolved/reject-schema-major");
    assert!(refusal.contains("unknown variant"), "{refusal}");
}

/// The members that are required and may be null are read present: a
/// missing member is never the null.
#[test]
fn a_required_nullable_member_is_never_read_from_its_absence() {
    assert!(through_type("resolved", &bytes_of(&path("resolved/accept-notice-null"))).is_ok());
    for (name, member) in [
        ("resolved/reject-resource-notice-absent", "notice"),
        ("resolved/reject-validity-cause-absent", "cause"),
        ("resolved/reject-consent-notice-absent", "notice"),
        ("consent/reject-notice-absent", "notice"),
    ] {
        let refusal = refusal_of(name);
        assert!(
            refusal.contains(&format!("missing field `{member}`")),
            "{name}: {refusal}"
        );
    }
}

/// A member that is optional stays absent: it is not written as null.
#[test]
fn an_optional_member_absent_stays_absent() {
    let written =
        through_type("resolved", &bytes_of(&path("resolved/accept-catalogue"))).expect("the view");
    let classifier = written.pointer("/roles/agent.classifier").expect("a role");
    assert!(classifier.get("effort").is_none(), "{classifier:?}");
    assert!(classifier.get("limits").is_none(), "{classifier:?}");
    let later = written.pointer("/roles/digest.later").expect("a role");
    assert_eq!(later.get("limits"), Some(&Json::Object(Vec::new())));
}

/// The four states of a verdict, a superseded one included, which the view
/// never carries but the applied verdict may.
#[test]
fn a_verdict_of_each_state_round_trips() {
    for (state, cause) in [
        ("valid", "null"),
        ("expired", "\"snapshot\""),
        ("superseded", "null"),
        ("revoked", "\"delegation\""),
    ] {
        let text = format!(
            r#"{{"state": "{state}", "cause": {cause}, "valid_until": "2027-01-21T10:00:00Z"}}"#
        );
        let written = round::<Verdict>(text.as_bytes()).expect("a verdict");
        let original = equipage_conformance::reader::parse_bytes(text.as_bytes(), Role::Payload)
            .expect("clear");
        assert!(written.same(&original), "{state}");
    }
    let unknown = r#"{"state": "lapsed", "cause": null, "valid_until": "2027-01-21T10:00:00Z"}"#;
    assert!(round::<Verdict>(unknown.as_bytes()).is_err());
}

#[test]
fn the_identity_forms_are_the_words_of_the_vocabulary() {
    let mut kinds = BTreeSet::new();
    for form in KNOWN.iter().filter(|name| name.starts_with("identity/")) {
        let value = read(&path(form));
        let kind = value
            .get("kind")
            .and_then(Json::as_str)
            .expect("a kind")
            .to_string();
        assert!(IdentityKind::parse(&kind).is_some(), "{form}: {kind}");
        kinds.insert(kind);
    }
    let words: BTreeSet<String> = IdentityKind::WORDS.iter().map(|w| w.to_string()).collect();
    assert_eq!(kinds, words, "a form of every kind is a fixture");
    // The type writes the words of the vocabulary.
    for identity in [
        Identity::MatrixServer {
            value: "example.org".into(),
        },
        Identity::EmailDomain {
            value: "example.org".into(),
        },
        Identity::Absent {},
    ] {
        let written = write_wire(&identity).expect("an identity");
        let kind = written.get("kind").and_then(Json::as_str).expect("a kind");
        assert!(IdentityKind::parse(kind).is_some(), "{kind}");
    }
}

/// The enumerations of the schemas are the vocabularies' words.
#[test]
fn the_schema_enumerations_are_the_words_of_the_vocabularies() {
    fn words(schema: &str, pointer: &str) -> Vec<String> {
        let document = read(&format!(
            "crates/equipage-contract/schemas/{schema}.schema.json"
        ));
        document
            .pointer(pointer)
            .unwrap_or_else(|| panic!("{schema}{pointer}"))
            .as_array()
            .expect("an enum")
            .iter()
            .map(|word| word.as_str().expect("a word").to_string())
            .collect()
    }
    let strings = |words: &[&str]| words.iter().map(|w| w.to_string()).collect::<Vec<_>>();
    assert_eq!(
        words("resolved", "/$defs/resource/properties/network/enum"),
        strings(Network::WORDS)
    );
    assert_eq!(
        words("consent", "/properties/network/enum"),
        strings(Network::WORDS)
    );
    assert_eq!(
        words("resolved", "/$defs/report/properties/kind/enum"),
        strings(ReportKind::WORDS)
    );
    assert_eq!(
        words("resolved", "/$defs/verdict/oneOf/1/properties/cause/enum"),
        strings(VerdictCause::WORDS)
    );
    // The candidate verdict is valid, expired or revoked, never superseded.
    let mut states = words("resolved", "/$defs/verdict/oneOf/1/properties/state/enum");
    states.insert(0, "valid".to_string());
    let candidate: Vec<String> = ValidityState::WORDS
        .iter()
        .filter(|word| **word != "superseded")
        .map(|word| word.to_string())
        .collect();
    assert_eq!(states, candidate);
    // The view reads any code of the grammar, since a later release of the
    // major may add one; what this release writes is a code of the class
    // report, in every accept fixture.
    for name in fixtures_of("resolved")
        .into_iter()
        .filter(|name| name.contains("/accept-"))
    {
        let view = read(&name);
        for report in view
            .pointer("/reports")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
        {
            let code = report
                .pointer("/code")
                .and_then(Json::as_str)
                .expect("a code");
            assert!(
                ErrorCode::parse(code).is_some_and(|known| known.entry().class == Class::Report),
                "{name}: `{code}` is no code of the class report"
            );
        }
    }
    assert!(Vocabulary::parse("validity_state").is_some());
}
