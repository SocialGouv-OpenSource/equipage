//! The wire types of the contract crate against their schemas, in both
//! directions (record 0007, section 1, rules 9 to 11; section 6, rule 3: "a
//! wire type carries no marker: the tests in both directions tie it to its
//! schema").
//!
//! The fixtures lie under `conformance/wire/fixtures/<schema>/`, the
//! directory naming the schema (`resolved`, `consent`, `identity`,
//! `applied-record`, `bind-answer`, `publication-answer`, `read-answer`,
//! `list-answer`, `admission-answer`, `consent-record`), and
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
    BindAnswer, ContinuityClass, IdentityKind, Network, PublicationOutcome, ReadOutcome,
    ReportKind, ValidityState, VerdictCause, Vocabulary,
};
use equipage_contract::wire::admission::AdmissionAnswer;
use equipage_contract::wire::applied::AppliedRecord;
use equipage_contract::wire::binding::{Anchor, Binding};
use equipage_contract::wire::cli::{
    AdmitDocument, ApplyDocument, ImportDocument, ListDocument, RefusalDocument, StatusDocument,
    TestVersionDocument, VersionDocument,
};
use equipage_contract::wire::consent::{ConsentEntry, ConsentRecord};
use equipage_contract::wire::identity::Identity;
use equipage_contract::wire::list::ListAnswer;
use equipage_contract::wire::position::{ClosedPosition, Position};
use equipage_contract::wire::publication::PublicationAnswer;
use equipage_contract::wire::read::ReadAnswer;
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
        "applied-record" => round::<AppliedRecord>(bytes),
        "bind-answer" => round::<Binding>(bytes),
        "publication-answer" => round::<PublicationAnswer>(bytes),
        "read-answer" => round::<ReadAnswer>(bytes),
        "list-answer" => round::<ListAnswer>(bytes),
        "admission-answer" => round::<AdmissionAnswer>(bytes),
        "consent-record" => round::<ConsentRecord>(bytes),
        "cli" => cli_document(bytes),
        "cli-test" => round::<TestVersionDocument>(bytes),
        other => panic!("`{other}` has no wire type"),
    }
}

/// A document of the command surface through the type its `outcome`
/// names, as a host reads it: the word is read by the vocabulary
/// `cli_outcome` of the contract crate, so that a word no document answers
/// is refused there, and each word reaches the one type that reads it.
fn cli_document(bytes: &[u8]) -> Result<Json, String> {
    use equipage_contract::vocab::CliOutcome;
    let value = equipage_conformance::reader::parse_bytes(bytes, Role::Payload)?;
    let word = value.get("outcome").and_then(Json::as_str);
    match word.and_then(CliOutcome::parse) {
        Some(CliOutcome::Published | CliOutcome::Unchanged) => round::<ImportDocument>(bytes),
        Some(CliOutcome::List) => round::<ListDocument>(bytes),
        Some(CliOutcome::Status) => round::<StatusDocument>(bytes),
        Some(CliOutcome::Checked) => round::<AdmitDocument>(bytes),
        Some(CliOutcome::Applied) => round::<ApplyDocument>(bytes),
        Some(CliOutcome::Version) => round::<VersionDocument>(bytes),
        Some(CliOutcome::Refused) => round::<RefusalDocument>(bytes),
        None => Err(format!(
            "no document of the command surface answers {word:?}"
        )),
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
    "applied-record/accept",
    "applied-record/accept-declared",
    "applied-record/accept-email-domain",
    "bind-answer/accept-declared",
    "bind-answer/accept-verified-email-domain",
    "bind-answer/accept-verified-matrix-server",
    "publication-answer/accept-first-import",
    "publication-answer/accept-published",
    "publication-answer/accept-published-revoked",
    "publication-answer/accept-unchanged",
    "read-answer/accept-absent",
    "read-answer/accept-ahead-offer",
    "read-answer/accept-ahead-renewal",
    "read-answer/accept-available",
    "read-answer/accept-in-sync",
    "list-answer/accept-empty",
    "list-answer/accept-every-form",
    "list-answer/accept-one",
    "admission-answer/accept",
    "admission-answer/accept-no-verdict",
    "admission-answer/accept-superseded",
    "consent-record/accept",
    "consent-record/accept-entry-notice-null",
    "applied-record/accept-compact-member-order",
    "cli/accept-admit",
    "cli/accept-admit-no-verdict",
    "cli/accept-apply",
    "cli/accept-import-published",
    "cli/accept-import-unchanged",
    "cli/accept-list",
    "cli/accept-list-empty",
    "cli/accept-refusal-conflict",
    "cli/accept-refusal-header-member",
    "cli/accept-refusal-signer",
    "cli/accept-refusal-state-io",
    "cli/accept-refusal-usage",
    "cli/accept-status-absent",
    "cli/accept-status-available",
    "cli/accept-status-in-sync",
    "cli/accept-version-pilot",
    "cli/accept-version-production",
    "cli-test/accept",
];

/// The accept fixtures that add members: each with the JSON pointers of
/// the members a later release adds, which the type drops.
const FORWARD: &[(&str, &[&str])] = &[
    (
        "publication-answer/accept-forward-members",
        &[
            "/future_member",
            "/generation/hint",
            "/generation/position/floor",
            "/validity/note",
        ],
    ),
    (
        "read-answer/accept-forward-members",
        &[
            "/future_member",
            "/generation/hint",
            "/validity/note",
            "/continuity/since",
            "/applied_verdict/note",
        ],
    ),
    (
        "list-answer/accept-forward-members",
        &[
            "/future_member",
            "/organisations/0/display",
            "/organisations/0/generation/hint",
            "/organisations/0/validity/note",
            "/organisations/1/since",
        ],
    ),
    (
        "admission-answer/accept-forward-members",
        &[
            "/entry",
            "/destination/label",
            "/destination/organisation/display",
            "/destination/endpoint/websocket",
            "/applied_verdict/note",
        ],
    ),
    (
        "cli/accept-list-forward-members",
        &["/future_member", "/organisations/0/display"],
    ),
    (
        "cli/accept-status-forward-members",
        &["/future_member", "/continuity/since"],
    ),
    ("cli-test/accept-forward-members", &["/core_version"]),
    (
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
    ),
];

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
    ("applied-record/reject-anchor-kind-absent", false),
    ("applied-record/reject-anchor-member-added", false),
    ("applied-record/reject-declared-with-anchor", false),
    ("applied-record/reject-format-2", false),
    ("applied-record/reject-format-string", false),
    ("applied-record/reject-member-added", false),
    ("applied-record/reject-member-missing", false),
    ("applied-record/reject-position-member-added", false),
    ("applied-record/reject-position-member-missing", false),
    ("applied-record/reject-resource-member-added", false),
    ("applied-record/reject-resource-notice-absent", false),
    ("applied-record/reject-root-short", true),
    ("applied-record/reject-valid-until-not-time", true),
    ("applied-record/reject-verified-without-anchor", false),
    ("bind-answer/reject-anchor-kind-absent", false),
    ("bind-answer/reject-anchor-kind-unknown", false),
    ("bind-answer/reject-anchor-member-added", false),
    ("bind-answer/reject-anchor-user-identifier", true),
    ("bind-answer/reject-answer-unknown", false),
    ("bind-answer/reject-declared-with-anchor", false),
    ("bind-answer/reject-member-added", false),
    ("bind-answer/reject-verified-without-anchor", false),
    ("publication-answer/reject-binding-member-added", false),
    ("publication-answer/reject-first-import-missing", false),
    ("publication-answer/reject-outcome-unknown", false),
    ("publication-answer/reject-unchanged-first-import", true),
    ("publication-answer/reject-validity-superseded", true),
    ("read-answer/reject-absent-with-generation", true),
    ("read-answer/reject-ahead-generation-null", true),
    ("read-answer/reject-ahead-validity-null", true),
    ("read-answer/reject-applied-member-added", false),
    ("read-answer/reject-class-conflict", false),
    ("read-answer/reject-class-unknown", false),
    ("read-answer/reject-generation-absent", false),
    ("read-answer/reject-in-sync-generation-null", true),
    ("read-answer/reject-in-sync-validity-null", true),
    ("read-answer/reject-read-unknown", false),
    ("read-answer/reject-renewal-absent", false),
    ("read-answer/reject-renewal-with-in-sync", true),
    ("read-answer/reject-validity-superseded", true),
    ("read-answer/reject-verdict-without-applied", true),
    // Which members go together is the schema's: the three forms of an
    // entry, and a refusal that names a step of a publication.
    ("list-answer/reject-described-domains-null", true),
    ("list-answer/reject-described-name-null", true),
    ("list-answer/reject-described-servers-null", true),
    ("list-answer/reject-email-domain-grammar", true),
    ("list-answer/reject-email-domains-absent", false),
    ("list-answer/reject-generation-absent", false),
    ("list-answer/reject-matrix-servers-absent", false),
    ("list-answer/reject-name-absent", false),
    ("list-answer/reject-neither-read-nor-refused", true),
    ("list-answer/reject-org-grammar", true),
    ("list-answer/reject-organisations-missing", false),
    ("list-answer/reject-read-generation-null", true),
    ("list-answer/reject-read-validity-null", true),
    ("list-answer/reject-read-with-refusal", true),
    ("list-answer/reject-refusal-absent", false),
    ("list-answer/reject-refusal-detail-missing", false),
    ("list-answer/reject-refusal-member-added", false),
    ("list-answer/reject-refusal-step", true),
    ("list-answer/reject-refused-with-generation", true),
    ("list-answer/reject-refused-with-name", true),
    ("list-answer/reject-refused-with-validity", true),
    ("list-answer/reject-revoked-with-domains", true),
    ("list-answer/reject-revoked-with-name", true),
    ("list-answer/reject-revoked-with-servers", true),
    ("list-answer/reject-validity-absent", false),
    ("list-answer/reject-validity-superseded", true),
    ("admission-answer/reject-applied-format-2", false),
    ("admission-answer/reject-destination-member-missing", false),
    ("admission-answer/reject-endpoint-root-final-v1", true),
    ("admission-answer/reject-network", false),
    ("admission-answer/reject-verdict-expired", true),
    ("admission-answer/reject-verdict-without-applied", true),
    ("consent-record/reject-data-class-duplicate", true),
    ("consent-record/reject-data-class-grammar", true),
    ("consent-record/reject-data-classes-not-array", false),
    ("consent-record/reject-entry-member-added", false),
    ("consent-record/reject-given-at-missing", false),
    ("consent-record/reject-given-at-not-time", true),
    ("consent-record/reject-member-added", false),
    ("cli/reject-admit-applied-missing", false),
    ("cli/reject-admit-applied-verdict-missing", false),
    ("cli/reject-admit-entry-member-added", false),
    ("cli/reject-admit-entry-missing", false),
    ("cli/reject-apply-record-member-added", false),
    ("cli/reject-import-unchanged-first-import", true),
    ("cli/reject-list-organisations-missing", false),
    ("cli/reject-list-refusal-member-added", false),
    ("cli/reject-list-revoked-with-name", true),
    ("cli/reject-outcome-unknown", false),
    // The binary refuses with no consent_required (org admit runs six
    // checks) and about no release manifest: the schema refuses both, the
    // type, which reads every refusal of the registry, does not.
    ("cli/reject-refusal-consent", true),
    ("cli/reject-refusal-code-grammar", false),
    ("cli/reject-refusal-code-missing", false),
    ("cli/reject-refusal-detail-missing", false),
    ("cli/reject-refusal-document-missing", false),
    ("cli/reject-refusal-document-release", true),
    ("cli/reject-refusal-document-unknown", false),
    ("cli/reject-refusal-member-added", false),
    ("cli/reject-refusal-outcome-missing", false),
    ("cli/reject-refusal-schema-missing", false),
    ("cli/reject-refusal-signer-grammar", true),
    ("cli/reject-refusal-signer-missing", false),
    ("cli/reject-schema-missing", false),
    ("cli/reject-schema-test", false),
    ("cli/reject-status-applied-missing", false),
    ("cli/reject-status-applied-verdict-missing", false),
    ("cli/reject-status-generation-missing", false),
    ("cli/reject-status-validity-missing", false),
    ("cli/reject-version-fingerprint-missing", false),
    ("cli/reject-version-fingerprint-short", true),
    ("cli/reject-version-root-missing", false),
    ("cli/reject-version-root-test", false),
    ("cli-test/reject-fingerprint-missing", false),
    ("cli-test/reject-floor-missing", false),
    ("cli-test/reject-floor-not-time", true),
    ("cli-test/reject-outcome-status", false),
    ("cli-test/reject-root-missing", false),
    ("cli-test/reject-root-pilot", false),
    ("cli-test/reject-schema-release", false),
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
    for schema in [
        "resolved",
        "consent",
        "identity",
        "applied-record",
        "bind-answer",
        "publication-answer",
        "read-answer",
        "list-answer",
        "admission-answer",
        "consent-record",
        "cli",
        "cli-test",
    ] {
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

// The applied record, the answer of bind, the answers of a publication, a
// read and an admission, and the consent record (#51).

/// The applied record, the answer of bind and the consent record are
/// closed at every depth; the answers that carry them are open, and their
/// forward fixtures keep every known member.
#[test]
fn an_unknown_member_is_refused_at_every_closed_depth_of_the_documents_of_51() {
    for (name, member) in [
        ("applied-record/reject-member-added", "verdict"),
        ("applied-record/reject-position-member-added", "floor"),
        ("applied-record/reject-resource-member-added", "given_at"),
        ("applied-record/reject-anchor-member-added", "label"),
        ("applied-record/reject-declared-with-anchor", "anchor"),
        ("bind-answer/reject-member-added", "account"),
        ("bind-answer/reject-anchor-member-added", "label"),
        ("bind-answer/reject-declared-with-anchor", "anchor"),
        ("publication-answer/reject-binding-member-added", "account"),
        ("read-answer/reject-applied-member-added", "account"),
        ("list-answer/reject-refusal-member-added", "path"),
        ("consent-record/reject-member-added", "account"),
        ("consent-record/reject-entry-member-added", "given_at"),
    ] {
        let refusal = refusal_of(name);
        assert!(
            refusal.contains(&format!("unknown field `{member}`")),
            "{name}: {refusal}"
        );
    }
}

/// The applied record reads its own format and no other spelling of a
/// number: a later or earlier format, a string, a fraction, a boolean and
/// null are refused, and the refusal of an integer names it.
#[test]
fn the_applied_record_accepts_its_own_format_only() {
    let text = String::from_utf8(bytes_of(&path("applied-record/accept"))).expect("UTF-8");
    assert!(text.contains("\"applied_format\": 1,"));
    assert!(through_type("applied-record", text.as_bytes()).is_ok());
    for (format, named) in [
        ("2", Some("applied_format 2")),
        ("0", Some("applied_format 0")),
        ("-1", Some("applied_format -1")),
        ("\"1\"", None),
        ("1.0", None),
        ("true", None),
        ("null", None),
    ] {
        let other = text.replace(
            "\"applied_format\": 1,",
            &format!("\"applied_format\": {format},"),
        );
        let refusal = through_type("applied-record", other.as_bytes())
            .expect_err(&format!("the format {format} is read"));
        if let Some(named) = named {
            assert!(refusal.contains(named), "{format}: {refusal}");
        }
    }
    // What the type writes is the integer 1.
    let written = through_type("applied-record", text.as_bytes()).expect("the record");
    assert_eq!(written.get("applied_format"), Some(&Json::Integer(1)));
}

/// Each required member that may be null is read present in the answers of
/// #51: left out, it is refused, never read as the null.
#[test]
fn a_required_nullable_member_of_an_answer_is_never_read_from_its_absence() {
    let absent = String::from_utf8(bytes_of(&path("read-answer/accept-absent"))).expect("UTF-8");
    let admitted =
        String::from_utf8(bytes_of(&path("admission-answer/accept-no-verdict"))).expect("UTF-8");
    for (schema, text, from, member) in [
        (
            "read-answer",
            &absent,
            "  \"generation\": null,\n",
            "generation",
        ),
        (
            "read-answer",
            &absent,
            "  \"validity\": null,\n",
            "validity",
        ),
        (
            "read-answer",
            &absent,
            "  \"applied_verdict\": null,\n",
            "applied_verdict",
        ),
        ("read-answer", &absent, ",\n  \"applied\": null", "applied"),
        (
            "read-answer",
            &absent,
            ",\n    \"renewal\": null",
            "renewal",
        ),
        (
            "admission-answer",
            &admitted,
            "  \"applied_verdict\": null,\n",
            "applied_verdict",
        ),
        (
            "admission-answer",
            &admitted,
            ",\n  \"applied\": null",
            "applied",
        ),
    ] {
        assert_eq!(text.matches(from).count(), 1, "{schema}: `{from}`");
        assert!(through_type(schema, text.as_bytes()).is_ok(), "{schema}");
        let refusal = through_type(schema, text.replacen(from, "", 1).as_bytes())
            .expect_err(&format!("{schema}: `{member}` read from its absence"));
        assert!(
            refusal.contains(&format!("missing field `{member}`")),
            "{schema}: {refusal}"
        );
    }
    for (name, member) in [
        ("applied-record/reject-resource-notice-absent", "notice"),
        ("read-answer/reject-generation-absent", "generation"),
        ("read-answer/reject-renewal-absent", "renewal"),
        ("list-answer/reject-name-absent", "name"),
        ("list-answer/reject-email-domains-absent", "email_domains"),
        ("list-answer/reject-matrix-servers-absent", "matrix_servers"),
        ("list-answer/reject-generation-absent", "generation"),
        ("list-answer/reject-validity-absent", "validity"),
        ("list-answer/reject-refusal-absent", "refusal"),
    ] {
        let refusal = refusal_of(name);
        assert!(
            refusal.contains(&format!("missing field `{member}`")),
            "{name}: {refusal}"
        );
    }
}

/// The closed sets of the answers refuse a word they do not hold: a
/// conflict is never a class, an outcome or a read of another word fails.
#[test]
fn the_closed_sets_of_the_answers_refuse_an_unknown_word() {
    for name in [
        "publication-answer/reject-outcome-unknown",
        "read-answer/reject-read-unknown",
        "read-answer/reject-class-conflict",
        "read-answer/reject-class-unknown",
        "bind-answer/reject-answer-unknown",
        "bind-answer/reject-anchor-kind-unknown",
        "bind-answer/reject-anchor-kind-absent",
    ] {
        let refusal = refusal_of(name);
        assert!(refusal.contains("unknown variant"), "{name}: {refusal}");
    }
}

#[test]
fn the_forms_of_the_answer_of_bind_are_the_words_of_the_vocabularies() {
    let mut answers = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for form in KNOWN.iter().filter(|name| name.starts_with("bind-answer/")) {
        let value = read(&path(form));
        answers.insert(
            value
                .get("answer")
                .and_then(Json::as_str)
                .expect("an answer")
                .to_string(),
        );
        if let Some(kind) = value.pointer("/anchor/kind").and_then(Json::as_str) {
            kinds.insert(kind.to_string());
        }
    }
    let words =
        |words: &[&str]| -> BTreeSet<String> { words.iter().map(|w| w.to_string()).collect() };
    assert_eq!(answers, words(BindAnswer::WORDS), "a form of every answer");
    let anchors: BTreeSet<String> = IdentityKind::WORDS
        .iter()
        .filter(|word| **word != "absent")
        .map(|word| word.to_string())
        .collect();
    assert_eq!(kinds, anchors, "an anchor of every kind but absent");
    // The type writes the words of the vocabularies.
    for binding in [
        Binding::Verified {
            anchor: Anchor::MatrixServer {
                value: "matrix.example.org".into(),
            },
        },
        Binding::Verified {
            anchor: Anchor::EmailDomain {
                value: "example.org".into(),
            },
        },
        Binding::Declared {},
    ] {
        let written = write_wire(&binding).expect("a binding");
        let answer = written
            .get("answer")
            .and_then(Json::as_str)
            .expect("an answer");
        assert!(BindAnswer::parse(answer).is_some(), "{answer}");
        if let Some(kind) = written.pointer("/anchor/kind").and_then(Json::as_str) {
            assert!(anchors.contains(kind), "{kind}");
        }
    }
}

/// The words the schemas of #51 hold are the vocabularies' words.
#[test]
fn the_schema_words_of_the_answers_are_the_words_of_the_vocabularies() {
    fn schema(name: &str) -> Json {
        read(&format!(
            "crates/equipage-contract/schemas/{name}.schema.json"
        ))
    }
    /// Every word a `const` or an `enum` holds under `member` of the
    /// branches at `pointer`.
    fn branch_words(document: &Json, pointer: &str, member: &str) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        for branch in document
            .pointer(pointer)
            .and_then(Json::as_array)
            .unwrap_or_else(|| panic!("{pointer}"))
        {
            let Some(property) = branch.pointer(&format!("/properties/{member}")) else {
                continue;
            };
            if let Some(word) = property.get("const").and_then(Json::as_str) {
                found.insert(word.to_string());
            }
            for word in property
                .get("enum")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
            {
                found.insert(word.as_str().expect("a word").to_string());
            }
        }
        found
    }
    let words =
        |words: &[&str]| -> BTreeSet<String> { words.iter().map(|w| w.to_string()).collect() };
    assert_eq!(
        branch_words(&schema("publication-answer"), "/oneOf", "outcome"),
        words(PublicationOutcome::WORDS)
    );
    assert_eq!(
        branch_words(&schema("read-answer"), "/oneOf", "read"),
        words(ReadOutcome::WORDS)
    );
    assert_eq!(
        branch_words(&schema("read-answer"), "/$defs/continuity/oneOf", "class"),
        words(ContinuityClass::WORDS)
    );
    // The forms of an entry of the list that hold a verdict hold every
    // state but superseded, which judges what a tool applied.
    let candidate: BTreeSet<String> = ValidityState::WORDS
        .iter()
        .filter(|word| **word != "superseded")
        .map(|word| word.to_string())
        .collect();
    assert_eq!(
        branch_words(
            &schema("list-answer"),
            "/$defs/entry/oneOf",
            "validity/properties/state"
        ),
        candidate
    );
    assert_eq!(
        branch_words(&schema("bind-answer"), "/oneOf", "answer"),
        words(BindAnswer::WORDS)
    );
    let anchors: BTreeSet<String> = IdentityKind::WORDS
        .iter()
        .filter(|word| **word != "absent")
        .map(|word| word.to_string())
        .collect();
    assert_eq!(
        branch_words(&schema("bind-answer"), "/$defs/anchor/oneOf", "kind"),
        anchors
    );
    // The applied verdict holds every state, superseded included; the one
    // an admission answers allows a send, valid or superseded.
    assert_eq!(
        branch_words(
            &schema("applied-record"),
            "/$defs/applied_verdict/oneOf",
            "state"
        ),
        words(ValidityState::WORDS)
    );
    assert_eq!(
        branch_words(
            &schema("applied-record"),
            "/$defs/applied_verdict/oneOf",
            "cause"
        ),
        words(VerdictCause::WORDS)
    );
    let sendable: BTreeSet<String> = schema("admission-answer")
        .pointer("/$defs/sendable_verdict/properties/state/enum")
        .and_then(Json::as_array)
        .expect("an enum")
        .iter()
        .map(|word| word.as_str().expect("a word").to_string())
        .collect();
    assert_eq!(sendable, words(&["valid", "superseded"]));
    let network: Vec<String> = schema("admission-answer")
        .pointer("/$defs/destination/properties/network/enum")
        .and_then(Json::as_array)
        .expect("an enum")
        .iter()
        .map(|word| word.as_str().expect("a word").to_string())
        .collect();
    assert_eq!(
        network,
        Network::WORDS
            .iter()
            .map(|word| word.to_string())
            .collect::<Vec<_>>()
    );
    // A conflict is never a class.
    for word in ["conflict", "missing", "behind", "diverged"] {
        assert!(ContinuityClass::parse(word).is_none(), "{word}");
    }
}

/// The closed position of the applied record holds the six members of the
/// view's position and of the generation file's, with the same grammars
/// (the Verification row "Applied record" of record 0002), and so do the
/// two wire types.
#[test]
fn the_three_positions_hold_the_same_six_members_with_the_same_grammars() {
    fn position(schema: &str, pointer: &str) -> Json {
        read(&format!(
            "crates/equipage-contract/schemas/{schema}.schema.json"
        ))
        .pointer(pointer)
        .unwrap_or_else(|| panic!("{schema}{pointer}"))
        .clone()
    }
    let view = position("resolved", "/$defs/generation/properties/position");
    let file = position("generation-file", "/$defs/position");
    let record = position("applied-record", "/$defs/position");
    let shape = |position: &Json| -> Vec<(String, String)> {
        position
            .get("properties")
            .and_then(Json::as_object)
            .expect("properties")
            .iter()
            .map(|(name, property)| {
                (
                    name.clone(),
                    property
                        .get("$ref")
                        .and_then(Json::as_str)
                        .expect("a grammar")
                        .to_string(),
                )
            })
            .collect()
    };
    let required = |position: &Json| position.get("required").cloned().expect("required");
    assert_eq!(shape(&view).len(), 6);
    assert_eq!(shape(&view), shape(&file));
    assert_eq!(shape(&view), shape(&record));
    assert!(required(&view).same(&required(&record)));
    assert!(required(&file).same(&required(&record)));
    // Closed in the record and in the generation file, open in the view.
    assert_eq!(record.get("additionalProperties"), Some(&Json::Bool(false)));
    assert_eq!(file.get("additionalProperties"), Some(&Json::Bool(false)));
    assert_eq!(
        view.get("additionalProperties"),
        Some(&Json::Object(Vec::new()))
    );
    // The two wire types write the same six names, in the schema's order.
    let digest = "0".repeat(96);
    let names = |written: Json| -> Vec<String> {
        written
            .as_object()
            .expect("an object")
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    };
    let open = names(
        write_wire(&Position {
            delegation_version: 1,
            profile_version: 1,
            snapshot_version: 1,
            delegation_sha384: digest.clone(),
            profile_sha384: digest.clone(),
            snapshot_sha384: digest.clone(),
        })
        .expect("a position"),
    );
    let closed = names(
        write_wire(&ClosedPosition {
            delegation_version: 1,
            profile_version: 1,
            snapshot_version: 1,
            delegation_sha384: digest.clone(),
            profile_sha384: digest.clone(),
            snapshot_sha384: digest,
        })
        .expect("a position"),
    );
    let schema_names: Vec<String> = shape(&record).into_iter().map(|(name, _)| name).collect();
    assert_eq!(open, schema_names);
    assert_eq!(closed, schema_names);
}

// The documents of the command surface (#52).

/// A value less the members `names` at its top.
fn less_top(value: &Json, names: &[&str]) -> Json {
    Json::Object(
        value
            .as_object()
            .expect("an object")
            .iter()
            .filter(|(name, _)| !names.contains(&name.as_str()))
            .cloned()
            .collect(),
    )
}

/// A document of an answer, less its envelope, reads as that answer and
/// writes back what the document's type writes, less the same envelope:
/// the document restates every member of the answer and adds only
/// `schema`, `outcome` and, for `org admit`, `entry` (P1 of #42).
#[test]
fn a_document_less_its_envelope_is_its_answer_member_for_member() {
    for (name, envelope) in [
        ("cli/accept-import-published", &["schema"][..]),
        ("cli/accept-import-unchanged", &["schema"][..]),
        ("cli/accept-list", &["schema", "outcome"][..]),
        ("cli/accept-list-empty", &["schema", "outcome"][..]),
        ("cli/accept-status-absent", &["schema", "outcome"][..]),
        ("cli/accept-status-available", &["schema", "outcome"][..]),
        ("cli/accept-status-in-sync", &["schema", "outcome"][..]),
        ("cli/accept-admit", &["schema", "outcome", "entry"][..]),
        (
            "cli/accept-admit-no-verdict",
            &["schema", "outcome", "entry"][..],
        ),
    ] {
        let bytes = bytes_of(&path(name));
        let document = cli_document(&bytes).unwrap_or_else(|error| panic!("{name}: {error}"));
        let answer_bytes = {
            let value = less_top(&read(&path(name)), envelope);
            let mut text = String::new();
            write_json(&value, &mut text);
            text.into_bytes()
        };
        let answer = match envelope.len() {
            1 => round::<PublicationAnswer>(&answer_bytes),
            2 if name.starts_with("cli/accept-list") => round::<ListAnswer>(&answer_bytes),
            2 => round::<ReadAnswer>(&answer_bytes),
            _ => round::<AdmissionAnswer>(&answer_bytes),
        }
        .unwrap_or_else(|error| panic!("{name} less its envelope: {error}"));
        assert_eq!(less_top(&document, envelope), answer, "{name}");
        for member in envelope {
            assert!(document.get(member).is_some(), "{name}: `{member}` written");
        }
    }
}

/// Writes a value as JSON text, members in their order.
fn write_json(value: &Json, out: &mut String) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Json::Integer(number) => out.push_str(&number.to_string()),
        Json::String(text) => {
            out.push('"');
            for c in text.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        Json::Array(items) => {
            out.push('[');
            for (position, item) in items.iter().enumerate() {
                if position > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        Json::Object(members) => {
            out.push('{');
            for (position, (name, member)) in members.iter().enumerate() {
                if position > 0 {
                    out.push(',');
                }
                write_json(&Json::String(name.clone()), out);
                out.push(':');
                write_json(member, out);
            }
            out.push('}');
        }
    }
}

/// The applied record an `org apply` document carries is the record's
/// exact bytes, which a host extracts by their span (record 0002, rule
/// 5.7): a compact record whose members stand in another order than its
/// type writes them, holding non-ASCII text and an escaped quote, comes
/// out of the document byte for byte, wherever it stands in it, while
/// the type reads the same record. This witnesses the extraction, not the
/// writing: lot 1 has no writer, and that the binary writes the record's
/// exact bytes into its document stays owed to lot 2.
#[test]
fn the_applied_record_of_an_apply_document_comes_out_as_its_exact_bytes() {
    use equipage_conformance::reader::raw_member;
    let record = bytes_of(&path("applied-record/accept-compact-member-order"));
    assert!(!record.ends_with(b"\n"), "compact, as the core writes it");
    assert!(record.iter().any(|byte| *byte >= 0x80), "non-ASCII text");
    assert!(
        record.windows(2).any(|pair| pair == b"\\\""),
        "an escaped quote"
    );
    let alone: AppliedRecord = read_wire(&record).expect("the record");
    let names = |value: &Json| -> Vec<String> {
        value
            .as_object()
            .expect("an object")
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    };
    assert_ne!(
        names(&read(&path("applied-record/accept-compact-member-order"))),
        names(&write_wire(&alone).expect("written")),
        "the type writes the members in another order"
    );
    let head = b"{\"schema\":\"equipage.cli/1\",\"outcome\":\"applied\",\"applied\":".to_vec();
    let mut last = head;
    last.extend_from_slice(&record);
    last.push(b'}');
    let mut first = b"{ \"applied\" : ".to_vec();
    first.extend_from_slice(&record);
    first.extend_from_slice(b" ,\n \"schema\": \"equipage.cli/1\", \"outcome\": \"applied\" }");
    for document in [last, first] {
        assert_eq!(
            raw_member(&document, "applied").expect("the span"),
            record,
            "{}",
            String::from_utf8_lossy(&document)
        );
        let typed: ApplyDocument = read_wire(&document).expect("an apply document");
        assert_eq!(typed.applied, alone);
    }
}

/// `reader::raw_member` gives the exact span of the member asked for,
/// whatever the spelling around it: a string holding brackets, braces,
/// commas, escaped quotes and backslashes (an odd and an even run before a
/// quote, `\u0022`), non-ASCII text, tabs and carriage returns between
/// the tokens, a member name written with an escape, a member of the same
/// name nested in another member before or after it, and a scalar ended
/// by whitespace. A document that is no clear payload, a member written
/// twice, gives no span.
#[test]
fn the_span_of_a_member_is_exact_whatever_its_spelling() {
    use equipage_conformance::reader::raw_member;
    let record = r#"{"a":"}{][,\\","b":"\"","c":"\\\"}","d":"\u0022}","e":[{"x":"]"}],"f":"été"}"#;
    let documents = [
        format!(r#"{{"schema":"s","applied":{record}}}"#),
        format!("{{\t\"applied\"\r\n:\t{record}\t,\"schema\":\"s\"}}"),
        format!(r#"{{"x":{{"applied":1}},"appl\u0069ed":{record},"y":[1,"applied"]}}"#),
        format!(r#"{{"applied":{record},"z":{{"applied":2}}}}"#),
    ];
    for document in &documents {
        assert_eq!(
            String::from_utf8(raw_member(document.as_bytes(), "applied").expect("the span"))
                .expect("UTF-8"),
            record,
            "{document}"
        );
    }
    let quoted = r#"{"applied":{"b":"\"","c":"x"},"schema":"s"}"#;
    assert_eq!(
        raw_member(quoted.as_bytes(), "applied").expect("the span"),
        br#"{"b":"\"","c":"x"}"#,
        "{quoted}"
    );
    for scalar in [r#""a\\""#, "12", "true", "null", r#""}""#] {
        for space in [" ", "\t", "\n", "\r"] {
            let document = format!(r#"{{"applied":{scalar}{space},"b":1}}"#);
            assert_eq!(
                raw_member(document.as_bytes(), "applied").expect("the span"),
                scalar.as_bytes(),
                "{document:?}"
            );
        }
    }
    for refused in [r#"{"applied":1,"applied":2}"#, r#"{"applied":1} {}"#] {
        assert!(
            raw_member(refused.as_bytes(), "applied").is_err(),
            "{refused}"
        );
    }
}

/// Each document type reads its own outcome alone: a document of another
/// outcome is refused by the type itself, whatever dispatches it.
#[test]
fn each_document_type_refuses_the_outcome_of_another() {
    use equipage_contract::vocab::CliOutcome;
    type Reads = fn(&[u8]) -> bool;
    let types: [(&str, &[&str], Reads); 7] = [
        (
            "cli/accept-import-published",
            PublicationOutcome::WORDS,
            |bytes| read_wire::<ImportDocument>(bytes).is_ok(),
        ),
        ("cli/accept-list-empty", &["list"], |bytes| {
            read_wire::<ListDocument>(bytes).is_ok()
        }),
        ("cli/accept-status-absent", &["status"], |bytes| {
            read_wire::<StatusDocument>(bytes).is_ok()
        }),
        ("cli/accept-admit-no-verdict", &["checked"], |bytes| {
            read_wire::<AdmitDocument>(bytes).is_ok()
        }),
        ("cli/accept-apply", &["applied"], |bytes| {
            read_wire::<ApplyDocument>(bytes).is_ok()
        }),
        ("cli/accept-version-pilot", &["version"], |bytes| {
            read_wire::<VersionDocument>(bytes).is_ok()
        }),
        ("cli/accept-refusal-usage", &["refused"], |bytes| {
            read_wire::<RefusalDocument>(bytes).is_ok()
        }),
    ];
    for (name, own, reads) in types {
        let text = String::from_utf8(bytes_of(&path(name))).expect("UTF-8");
        let current = read(&path(name))
            .get("outcome")
            .and_then(Json::as_str)
            .expect("an outcome")
            .to_string();
        let spelled = format!(r#""outcome": "{current}""#);
        assert_eq!(text.matches(&spelled).count(), 1, "{name}");
        for word in CliOutcome::WORDS {
            let changed = text.replace(&spelled, &format!(r#""outcome": "{word}""#));
            assert_eq!(
                reads(changed.as_bytes()),
                own.contains(word),
                "{name} with the outcome `{word}`"
            );
        }
    }
}

/// A refusal document ties its detail to its code, as a refusal does: a
/// word of another code's vocabulary, which the schema's pattern admits,
/// is refused by the type.
#[test]
fn a_refusal_document_refuses_a_detail_its_code_does_not_name() {
    let registry = registry();
    let bytes = br#"{"schema":"equipage.cli/1","outcome":"refused","code":"usage_invalid","document":null,"signer":null,"detail":"missing"}"#;
    let value = equipage_conformance::reader::parse_bytes(bytes, Role::Payload).expect("JSON");
    assert!(
        registry
            .validate("urn:equipage:contract:cli:1", &value, Context::default())
            .expect("judged")
            .is_empty(),
        "the schema admits the word"
    );
    let refused = read_wire::<RefusalDocument>(bytes).expect_err("the type refuses it");
    assert!(refused.contains("usage_invalid"), "{refused}");
    let conflict = br#"{"schema":"equipage.cli/1","outcome":"refused","code":"state_conflict","document":null,"signer":null,"detail":"missing"}"#;
    assert!(read_wire::<RefusalDocument>(conflict).is_ok());
}

/// The fixed words of the documents are words of `cli_outcome`, and the
/// import's outcome is the publication's own.
#[test]
fn the_outcome_words_of_the_document_types_are_the_words_of_cli_outcome() {
    use equipage_contract::vocab::CliOutcome;
    use equipage_contract::wire::cli::{
        AppliedOutcome, CheckedOutcome, ListOutcome, RefusedOutcome, StatusOutcome, VersionOutcome,
    };
    let mut words: Vec<&str> = PublicationOutcome::WORDS.to_vec();
    words.extend([
        ListOutcome::WORD,
        StatusOutcome::WORD,
        CheckedOutcome::WORD,
        AppliedOutcome::WORD,
        VersionOutcome::WORD,
        RefusedOutcome::WORD,
    ]);
    assert_eq!(words, CliOutcome::WORDS);
}
