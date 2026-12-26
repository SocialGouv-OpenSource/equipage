//! The schema fixtures of the signed and stored documents (#49): each
//! fixture gets from its contract schema the verdict the table below
//! states, a refused one at its declared place alone, and the schemas of
//! these documents define no member for a secret, a tool's key or its
//! digest, a tier or a tool.
//!
//! A fixture is a clear file the repository authors (record 0007, section
//! 2). The fixtures of the containers (envelope, protected header, bundle)
//! lie under `conformance/format/fixtures/<schema>/`, those of the
//! documents (root, delegation, snapshot, profile, generation file) under
//! `conformance/payloads/fixtures/<schema>/`, those of the wire documents a
//! host reads or hands to the core (the resolved view, the consent entry,
//! the identity input; record 0007, section 1, rule 11) under
//! `conformance/wire/fixtures/<schema>/`; the directory names the
//! schema, `crates/equipage-contract/schemas/<schema>.schema.json`. Each
//! closed object has a fixture that adds an unknown member, refused by its
//! `additionalProperties: false`; the profile, open by record 0003, rule
//! 12, accepts unknown members at every depth. A fixture is the bytes of no
//! vector: its signatures and keys are filler of the right length, which a
//! schema never judges.
//!
//! Every member name these schemas define, at every depth, is pinned in
//! `tests/schema-members.txt`, sorted: a member added, removed or renamed
//! changes that inventory, and the reviewer reads it there. The inventory
//! proves nothing about what a name means; a word deny-list beside it is a
//! cheap tripwire, which a name it does not list (`access_code`) passes.
//!
//! What this does not see: lint rule 3 judges the scalar tables and the
//! clear files a vector names, not these fixtures, which this test alone
//! judges; and no test proves that no member holds a secret (record 0003,
//! rule 6): the inventory puts each name in front of a reviewer.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use equipage_conformance::reader::{Role, read_file};
use equipage_conformance::schema::{Context, Registry};
use equipage_conformance::value::Json;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The contract schemas #49 writes.
const SCHEMAS: [&str; 12] = [
    "scalars",
    "envelope",
    "protected-header",
    "bundle",
    "root",
    "delegation",
    "snapshot",
    "profile",
    "generation-file",
    "resolved",
    "consent",
    "identity",
];

/// The directory that holds the fixtures of the containers, the one that
/// holds those of the documents, and the one that holds those of the wire
/// documents, from the repository root.
const CONTAINER_FIXTURES: &str = "conformance/format/fixtures";
const DOCUMENT_FIXTURES: &str = "conformance/payloads/fixtures";
const WIRE_FIXTURES: &str = "conformance/wire/fixtures";

/// The schemas whose fixtures are containers, and those whose fixtures are
/// wire documents; every other schema's lie under [`DOCUMENT_FIXTURES`].
const CONTAINERS: [&str; 3] = ["envelope", "protected-header", "bundle"];
const WIRES: [&str; 3] = ["resolved", "consent", "identity"];

/// The three fixture roots.
const FIXTURE_ROOTS: [&str; 3] = [CONTAINER_FIXTURES, DOCUMENT_FIXTURES, WIRE_FIXTURES];

/// Every fixture, by its path from the repository root: `None` when its schema
/// accepts it, else the one place it fails at and the keyword that refuses
/// it there.
const FIXTURES: &[(&str, Option<(&str, &str)>)] = &[
    // The envelope (record 0002, rules 1.2, 1.3 and 1.5).
    ("conformance/format/fixtures/envelope/accept.json", None),
    (
        "conformance/format/fixtures/envelope/reject-member-added.json",
        Some(("/header", "additionalProperties")),
    ),
    (
        "conformance/format/fixtures/envelope/reject-member-removed.json",
        Some(("", "required")),
    ),
    (
        "conformance/format/fixtures/envelope/reject-signatures-empty.json",
        Some(("/signatures", "minItems")),
    ),
    (
        "conformance/format/fixtures/envelope/reject-entry-member-added.json",
        Some(("/signatures/0/header", "additionalProperties")),
    ),
    (
        "conformance/format/fixtures/envelope/reject-entry-member-removed.json",
        Some(("/signatures/0", "required")),
    ),
    (
        "conformance/format/fixtures/envelope/reject-padding.json",
        Some(("/signatures/0/signature", "pattern")),
    ),
    (
        "conformance/format/fixtures/envelope/reject-unused-bits.json",
        Some(("/payload", "pattern")),
    ),
    // The protected header (rules 1.6 to 1.8, 2.3).
    (
        "conformance/format/fixtures/protected-header/accept.json",
        None,
    ),
    (
        "conformance/format/fixtures/protected-header/accept-es384.json",
        None,
    ),
    (
        "conformance/format/fixtures/protected-header/reject-member-added.json",
        Some(("/crit", "additionalProperties")),
    ),
    (
        "conformance/format/fixtures/protected-header/reject-member-removed.json",
        Some(("", "required")),
    ),
    (
        "conformance/format/fixtures/protected-header/reject-alg.json",
        Some(("/alg", "enum")),
    ),
    (
        "conformance/format/fixtures/protected-header/reject-typ.json",
        Some(("/typ", "enum")),
    ),
    (
        "conformance/format/fixtures/protected-header/reject-kid.json",
        Some(("/kid", "pattern")),
    ),
    // The bundle (rule 3.6).
    ("conformance/format/fixtures/bundle/accept.json", None),
    (
        "conformance/format/fixtures/bundle/reject-member-added.json",
        Some(("/root_document", "additionalProperties")),
    ),
    (
        "conformance/format/fixtures/bundle/reject-member-removed.json",
        Some(("", "required")),
    ),
    (
        "conformance/format/fixtures/bundle/reject-root.json",
        Some(("/root", "pattern")),
    ),
    (
        "conformance/format/fixtures/bundle/reject-kind.json",
        Some(("/bundle", "const")),
    ),
    (
        "conformance/format/fixtures/bundle/reject-envelope-member-added.json",
        Some(("/profile/protected", "additionalProperties")),
    ),
    // The root (rules 2.1, 2.2, 3.1; the owner's answer R6).
    ("conformance/payloads/fixtures/root/accept.json", None),
    (
        "conformance/payloads/fixtures/root/reject-member-added.json",
        Some(("/version", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-kind.json",
        Some(("/kind", "enum")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-roles-member-added.json",
        Some(("/roles/admin", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-role-missing.json",
        Some(("/roles", "required")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-table-member-added.json",
        Some(("/roles/snapshot/kids", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-signer-member-added.json",
        Some(("/roles/root/signers/0/kid", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-keys-missing.json",
        Some(("/roles/root/signers/0", "required")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-key-missing.json",
        Some(("/roles/root/signers/0/keys", "required")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-keys-member-added.json",
        Some(("/roles/root/signers/0/keys/ES256", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/root/reject-es384-unused-bits.json",
        Some(("/roles/root/signers/0/keys/ES384", "pattern")),
    ),
    // The delegation (rule 3.2; the owner's answer R3).
    ("conformance/payloads/fixtures/delegation/accept.json", None),
    (
        "conformance/payloads/fixtures/delegation/accept-name-128-code-points.json",
        None,
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-member-added.json",
        Some(("/roles", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-member-removed.json",
        Some(("", "required")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-hosts-empty.json",
        Some(("/hosts", "minItems")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-host-wildcard.json",
        Some(("/hosts/0", "pattern")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-1.json",
        Some(("/matrix_servers/0", "oneOf")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-10.json",
        Some(("/matrix_servers/0", "oneOf")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-100.json",
        Some(("/matrix_servers/0", "oneOf")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-1000.json",
        Some(("/matrix_servers/0", "oneOf")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-10000.json",
        Some(("/matrix_servers/0", "oneOf")),
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-name-129-code-points.json",
        Some(("/name", "maxLength")),
    ),
    // The snapshot (rule 3.4).
    ("conformance/payloads/fixtures/snapshot/accept.json", None),
    (
        "conformance/payloads/fixtures/snapshot/reject-member-added.json",
        Some(("/hosts", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/snapshot/reject-floor-member-added.json",
        Some(("/floor/snapshot", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/snapshot/reject-floor-member-removed.json",
        Some(("/floor", "required")),
    ),
    (
        "conformance/payloads/fixtures/snapshot/reject-version-zero.json",
        Some(("/version", "minimum")),
    ),
    (
        "conformance/payloads/fixtures/snapshot/reject-schema.json",
        Some(("/schema", "const")),
    ),
    // The profile (record 0003, rules 1 to 4, 12, 15, 24 to 32; R3).
    ("conformance/payloads/fixtures/profile/accept.json", None),
    (
        "conformance/payloads/fixtures/profile/accept-unknown-members.json",
        None,
    ),
    (
        "conformance/payloads/fixtures/profile/accept-label-64-code-points.json",
        None,
    ),
    (
        "conformance/payloads/fixtures/profile/reject-label-65-code-points.json",
        Some(("/resources/0/label", "maxLength")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-schema.json",
        Some(("/schema", "const")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-network.json",
        Some(("/resources/0/network", "enum")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-effort.json",
        Some(("/models/0/efforts/1", "enum")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-member-missing.json",
        Some(("", "required")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-auth-empty.json",
        Some(("/resources/0/auth", "minItems")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-extension-key.json",
        Some(("/extensions/notes", "propertyNames")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-role-name.json",
        Some(("/roles/Fast", "propertyNames")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-model-member-missing.json",
        Some(("/models/2", "required")),
    ),
    (
        "conformance/payloads/fixtures/profile/reject-resource-id.json",
        Some(("/resources/0/id", "pattern")),
    ),
    // The generation file (record 0006, section 3; record 0002, rule 5.3;
    // the owner's answer R6).
    (
        "conformance/payloads/fixtures/generation-file/accept.json",
        None,
    ),
    (
        "conformance/payloads/fixtures/generation-file/reject-member-added.json",
        Some(("/verdict", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/generation-file/reject-trust-member-added.json",
        Some(("/trust/floor", "additionalProperties")),
    ),
    (
        "conformance/payloads/fixtures/generation-file/reject-trust-member-removed.json",
        Some(("/trust", "required")),
    ),
    (
        "conformance/payloads/fixtures/generation-file/reject-member-removed.json",
        Some(("", "required")),
    ),
    (
        "conformance/payloads/fixtures/generation-file/reject-state-format.json",
        Some(("/state_format", "const")),
    ),
    (
        "conformance/payloads/fixtures/generation-file/reject-bundle-unused-bits.json",
        Some(("/bundle", "pattern")),
    ),
    (
        "conformance/payloads/fixtures/generation-file/reject-writer-65.json",
        Some(("/writer", "maxLength")),
    ),
    // The resolved view (record 0003, rules 34 and 35 to 38, 42; the owner's answers B2, R4, R5 and on the consent entry; record 0002, rules 5.3 and 6.2; record 0006, section 10).
    (
        "conformance/wire/fixtures/resolved/accept-auth-mixed.json",
        None,
    ),
    (
        "conformance/wire/fixtures/resolved/accept-auth-unknown-first.json",
        None,
    ),
    (
        "conformance/wire/fixtures/resolved/accept-catalogue.json",
        None,
    ),
    (
        "conformance/wire/fixtures/resolved/accept-endpoint-no-path.json",
        None,
    ),
    (
        "conformance/wire/fixtures/resolved/accept-endpoint-port-and-path.json",
        None,
    ),
    (
        "conformance/wire/fixtures/resolved/accept-forward-members.json",
        None,
    ),
    (
        "conformance/wire/fixtures/resolved/accept-notice-null.json",
        None,
    ),
    (
        "conformance/wire/fixtures/resolved/accept-validity-expired.json",
        None,
    ),
    (
        "conformance/wire/fixtures/resolved/accept-validity-revoked.json",
        None,
    ),
    ("conformance/wire/fixtures/resolved/accept.json", None),
    (
        "conformance/wire/fixtures/resolved/reject-aliases-missing.json",
        Some(("", "required")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-auth-empty.json",
        Some(("/resources/0/auth", "minItems")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-member-added.json",
        Some(("/consents_required/0/given_at", "additionalProperties")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-notice-absent.json",
        Some(("/consents_required/0", "required")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-notice-member-added.json",
        Some(("/consents_required/0/notice", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-organisation-member-added.json",
        Some((
            "/consents_required/0/organisation/domain",
            "additionalProperties",
        )),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-schema-member.json",
        Some(("/consents_required/0/schema", "additionalProperties")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-digest-short.json",
        Some(("/generation/bundle_sha384", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-openai-v1-doubled.json",
        Some(("/resources/0/endpoint/openai_v1", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-openai-v1-without-v1.json",
        Some(("/resources/0/endpoint/openai_v1", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-origin-capital.json",
        Some(("/resources/0/endpoint/origin", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-origin-port-443.json",
        Some(("/resources/0/endpoint/origin", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-root-dot-segment.json",
        Some(("/resources/0/endpoint/root", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-root-final-v1.json",
        Some(("/resources/0/endpoint/root", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-root-trailing-slash.json",
        Some(("/resources/0/endpoint/root", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-member-missing.json",
        Some(("", "required")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-model-effort.json",
        Some(("/models/0/efforts/0", "enum")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-network.json",
        Some(("/resources/0/network", "enum")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-report-code.json",
        Some(("/reports/0/code", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-role-effort-null.json",
        Some(("/roles/agent.classifier/effort", "enum")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-role-limits-null.json",
        Some(("/roles/digest.later/limits", "type")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-report-kind.json",
        Some(("/reports/0/kind", "enum")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-resource-member-missing.json",
        Some(("/resources/0", "required")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-resource-notice-absent.json",
        Some(("/resources/0", "required")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-schema-major.json",
        Some(("/schema", "const")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-slug-capital.json",
        Some(("/resources/0/slug", "pattern")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-cause-absent.json",
        Some(("/validity", "required")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-cause-release.json",
        Some(("/validity", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-expired-without-cause.json",
        Some(("/validity", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-superseded.json",
        Some(("/validity", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-superseded-with-cause.json",
        Some(("/validity", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-valid-with-cause.json",
        Some(("/validity", "oneOf")),
    ),
    // The consent entry (record 0003, rules 34 and 42; the owner's answers R4 and on the consent entry).
    (
        "conformance/wire/fixtures/consent/accept-notice-null.json",
        None,
    ),
    (
        "conformance/wire/fixtures/consent/accept-private.json",
        None,
    ),
    ("conformance/wire/fixtures/consent/accept.json", None),
    (
        "conformance/wire/fixtures/consent/reject-destination-final-v1.json",
        Some(("/destination", "pattern")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-member-added.json",
        Some(("/given_at", "additionalProperties")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-member-removed.json",
        Some(("", "required")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-network.json",
        Some(("/network", "enum")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-notice-absent.json",
        Some(("", "required")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-notice-member-added.json",
        Some(("/notice", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-notice-version-absent.json",
        Some(("/notice", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-organisation-member-added.json",
        Some(("/organisation/domain", "additionalProperties")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-organisation-name-absent.json",
        Some(("/organisation", "required")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-root-short.json",
        Some(("/root", "pattern")),
    ),
    (
        "conformance/wire/fixtures/consent/reject-schema-member.json",
        Some(("/schema", "additionalProperties")),
    ),
    // The identity input (record 0002, section 4, rule 1; the owner's answers O2 and on the identity input).
    (
        "conformance/wire/fixtures/identity/accept-absent.json",
        None,
    ),
    (
        "conformance/wire/fixtures/identity/accept-email-domain.json",
        None,
    ),
    (
        "conformance/wire/fixtures/identity/accept-matrix-server-port.json",
        None,
    ),
    (
        "conformance/wire/fixtures/identity/accept-matrix-server.json",
        None,
    ),
    (
        "conformance/wire/fixtures/identity/reject-absent-with-value.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-email-address.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-email-domain-port.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-empty-object.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-kind-case.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-kind-missing.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-kind-unknown.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-matrix-server-capital.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-member-added.json",
        Some(("/label", "additionalProperties")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-schema-member.json",
        Some(("/schema", "additionalProperties")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-user-identifier.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-value-missing.json",
        Some(("", "oneOf")),
    ),
    (
        "conformance/wire/fixtures/identity/reject-value-null.json",
        Some(("", "oneOf")),
    ),
];

fn registry() -> Registry {
    let dir = repository().join("crates/equipage-contract/schemas");
    let documents = SCHEMAS
        .iter()
        .map(|name| {
            let path = dir.join(format!("{name}.schema.json"));
            let document = read_file(&path, Role::Schema)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            (format!("{name}.schema.json"), document)
        })
        .collect();
    // The profile of these schemas is lint rule 2's, run by the gate; a
    // schema that breaks it is still registered, and judged here.
    Registry::load(documents).0
}

/// Every fixture file under the two fixture directories, by its path from
/// the repository root, with the schema its directory names.
fn fixture_files() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for base in FIXTURE_ROOTS {
        let dir = repository().join(base);
        for schema in fs::read_dir(&dir).unwrap_or_else(|error| panic!("{dir:?}: {error}")) {
            let schema = schema.expect("a fixture directory");
            let name = schema.file_name().to_string_lossy().into_owned();
            for file in fs::read_dir(schema.path()).expect("the fixtures of a schema") {
                let file = file.expect("a fixture");
                found.push((
                    format!("{base}/{name}/{}", file.file_name().to_string_lossy()),
                    name.clone(),
                ));
            }
        }
    }
    found.sort();
    found
}

/// The schema a fixture path names: the directory under its fixture root.
fn schema_of(path: &str) -> &str {
    FIXTURE_ROOTS
        .iter()
        .find_map(|base| path.strip_prefix(&format!("{base}/")[..]))
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_else(|| panic!("{path}: under no fixture directory"))
}

#[test]
fn the_fixtures_on_disk_are_the_fixtures_of_the_table() {
    let listed: BTreeSet<String> = FIXTURES.iter().map(|(path, _)| path.to_string()).collect();
    assert_eq!(listed.len(), FIXTURES.len(), "a fixture listed twice");
    let found: BTreeSet<String> = fixture_files().into_iter().map(|(path, _)| path).collect();
    assert_eq!(found, listed);
}

/// A schema's fixtures lie under one root, the one of its kind: a fixture
/// of the same schema and name under the other root would be a second
/// file read for one name.
#[test]
fn each_schema_keeps_its_fixtures_under_the_root_of_its_kind() {
    let misplaced: Vec<String> = fixture_files()
        .into_iter()
        .filter(|(path, schema)| {
            let root = if CONTAINERS.contains(&schema.as_str()) {
                CONTAINER_FIXTURES
            } else if WIRES.contains(&schema.as_str()) {
                WIRE_FIXTURES
            } else {
                DOCUMENT_FIXTURES
            };
            !path.starts_with(&format!("{root}/")[..])
        })
        .map(|(path, _)| path)
        .collect();
    assert!(misplaced.is_empty(), "{}", misplaced.join("\n"));
}

#[test]
fn every_fixture_gets_the_verdict_its_table_states() {
    let registry = registry();
    let mut wrong = Vec::new();
    for &(relative, expected) in FIXTURES {
        let schema = schema_of(relative);
        let instance = read_file(&repository().join(relative), Role::Payload)
            .unwrap_or_else(|error| panic!("{relative}: {error}"));
        let failures = registry
            .validate(
                &format!("urn:equipage:contract:{schema}:1"),
                &instance,
                Context::default(),
            )
            .unwrap_or_else(|error| panic!("{relative}: {error}"));
        let found: Vec<(String, &str)> = failures
            .iter()
            .map(|failure| (failure.at.clone(), failure.keyword))
            .collect();
        let wanted: Vec<(String, &str)> = expected
            .map(|(at, keyword)| vec![(at.to_string(), keyword)])
            .unwrap_or_default();
        if found != wanted {
            wrong.push(format!("{relative}: expected {wanted:?}, found {found:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The words a member name of these schemas never holds (record 0003,
/// rule 6; record 0004, rule 3; record 0005, rule 2.3; record 0006,
/// section 11): a secret, a tool's key or its digest, a tier, a tool, a
/// consent or a verdict.
const NEVER: [&str; 22] = [
    "secret",
    "token",
    "password",
    "passphrase",
    "credential",
    "private",
    "apikey",
    "key",
    "tier",
    "tool",
    "tools",
    "consent",
    "grant",
    "verdict",
    "validity",
    "command",
    "executable",
    "script",
    "environment",
    "proxy",
    "certificate",
    "header",
];

/// Every member name the schema defines under a `properties`, with where.
fn member_names(schema: &Json, at: &str, out: &mut Vec<(String, String)>) {
    match schema {
        Json::Object(members) => {
            for (keyword, value) in members {
                if keyword == "properties"
                    && let Json::Object(properties) = value
                {
                    for (name, property) in properties {
                        out.push((name.clone(), format!("{at}/properties/{name}")));
                        member_names(property, &format!("{at}/properties/{name}"), out);
                    }
                } else {
                    member_names(value, &format!("{at}/{keyword}"), out);
                }
            }
        }
        Json::Array(items) => {
            for (position, item) in items.iter().enumerate() {
                member_names(item, &format!("{at}/{position}"), out);
            }
        }
        _ => {}
    }
}

/// Every member name of the schemas #49 writes, with where.
fn all_member_names() -> Vec<(String, String)> {
    let registry = registry();
    let mut names = Vec::new();
    for name in SCHEMAS {
        let document = registry
            .document(&format!("urn:equipage:contract:{name}:1"))
            .unwrap_or_else(|| panic!("{name} is loaded"));
        member_names(document, name, &mut names);
    }
    names
}

#[test]
fn the_member_names_of_the_schemas_are_the_pinned_inventory() {
    let mut found: Vec<String> = all_member_names().into_iter().map(|(_, at)| at).collect();
    found.sort();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/schema-members.txt");
    let pinned = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
    let pinned: Vec<&str> = pinned.lines().collect();
    let mut sorted = pinned.clone();
    sorted.sort();
    assert_eq!(pinned, sorted, "the inventory is sorted");
    assert_eq!(
        pinned,
        found.iter().map(String::as_str).collect::<Vec<_>>(),
        "the members the schemas define differ from tests/schema-members.txt; the schemas define:\n{}",
        found.join("\n")
    );
}

#[test]
fn no_schema_defines_a_member_for_a_secret_a_tool_key_a_tier_or_a_tool() {
    let names = all_member_names();
    assert!(
        names.len() > 60,
        "the member names are read: {}",
        names.len()
    );
    let refused: Vec<String> = names
        .iter()
        .filter(|(name, at)| {
            // The two public keys of a signer (record 0002, rule 2.1) are
            // the one member whose name holds `key`.
            name != "keys"
                // The candidate verdict of the view (record 0002, rule 6.2;
                // record 0003, rule 34) is the one member named `validity`.
                && at != "resolved/properties/validity"
                && name
                    .to_ascii_lowercase()
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|word| NEVER.contains(&word) || word.contains("key"))
        })
        .map(|(name, at)| format!("{at}: `{name}`"))
        .collect();
    assert!(refused.is_empty(), "{}", refused.join("\n"));
    let keys: Vec<&String> = names
        .iter()
        .filter(|(name, _)| name == "keys")
        .map(|(_, at)| at)
        .collect();
    assert_eq!(keys, ["root/$defs/signer/properties/keys"]);
}

/// The clear payloads of the base bundles and of the two test roots, each
/// with the schema of its kind: the generator writes them from its plan,
/// and nothing else judges them before a core does.
const BASE_PAYLOADS: [(&str, &str); 8] = [
    ("conformance/payloads/roots/test-root-1.json", "root"),
    ("conformance/payloads/roots/test-root-2.json", "root"),
    ("conformance/payloads/org-a/delegation.json", "delegation"),
    ("conformance/payloads/org-a/profile.json", "profile"),
    ("conformance/payloads/org-a/snapshot.json", "snapshot"),
    ("conformance/payloads/org-b/delegation.json", "delegation"),
    ("conformance/payloads/org-b/profile.json", "profile"),
    ("conformance/payloads/org-b/snapshot.json", "snapshot"),
];

#[test]
fn the_payloads_of_the_base_bundles_validate_against_their_schemas() {
    let registry = registry();
    for (path, kind) in BASE_PAYLOADS {
        let document = read_file(&repository().join(path), Role::Payload)
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        let failures = registry
            .validate(
                &format!("urn:equipage:contract:{kind}:1"),
                &document,
                Context::default(),
            )
            .expect("the schema judges");
        assert!(failures.is_empty(), "{path}: {failures:?}");
    }
}

/// The schemas of the format and of the contract crate, loaded together as
/// the lint loads them.
fn format_registry() -> Registry {
    let mut documents = Vec::new();
    let mut directories = vec![repository().join("conformance/format")];
    while let Some(dir) = directories.pop() {
        for entry in fs::read_dir(&dir).expect("a directory of the format") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                directories.push(path);
            } else if path.to_string_lossy().ends_with(".schema.json") {
                let document = read_file(&path, Role::Schema).expect("a schema");
                documents.push((path.to_string_lossy().into_owned(), document));
            }
        }
    }
    for name in SCHEMAS {
        let path = repository().join(format!(
            "crates/equipage-contract/schemas/{name}.schema.json"
        ));
        documents.push((
            name.to_string(),
            read_file(&path, Role::Schema).expect("a schema"),
        ));
    }
    Registry::load(documents).0
}

#[test]
fn the_expectations_of_the_verify_operations_hold_their_shape() {
    let registry = format_registry();
    let refusal = r#"{ "outcome": "refused", "code": "threshold_not_met", "document": "delegation", "signer": null, "detail": null }"#;
    let authentic = r#"{ "outcome": "authentic", "org": "org-a", "versions": { "delegation": 4, "profile": 12, "snapshot": 9 } }"#;
    for (operation, expect, valid) in [
        ("verify/bundle", refusal, true),
        ("verify/bundle", authentic, true),
        ("verify/bundle", r#"{ "outcome": "authentic" }"#, false),
        (
            "verify/bundle",
            r#"{ "outcome": "authentic", "org": "org-a", "versions": { "delegation": 4, "profile": 12 } }"#,
            false,
        ),
        (
            "verify/bundle",
            r#"{ "outcome": "refused", "code": "chain_mismatch", "document": "root", "signer": null, "detail": null }"#,
            false,
        ),
        (
            "verify/table",
            r#"{ "outcome": "refused", "code": "signer_table_invalid", "document": "root", "signer": null, "detail": "root-role-shape" }"#,
            true,
        ),
        ("verify/table", r#"{ "outcome": "accepted" }"#, true),
        (
            "verify/table",
            r#"{ "outcome": "refused", "code": "signer_table_invalid", "document": "profile", "signer": null, "detail": "kid-duplicate" }"#,
            false,
        ),
        ("verify/primitive", r#"{ "outcome": "fails" }"#, true),
        ("verify/primitive", r#"{ "outcome": "refused" }"#, false),
    ] {
        let instance = equipage_conformance::reader::parse_bytes(expect.as_bytes(), Role::Vector)
            .expect("a JSON expectation");
        let failures = registry
            .validate(
                &format!("urn:equipage:conformance:operation:{operation}:expect"),
                &instance,
                Context::default(),
            )
            .expect("the schema judges");
        assert_eq!(
            failures.is_empty(),
            valid,
            "{operation}: {expect}: {failures:?}"
        );
    }
}

#[test]
fn the_input_of_verify_table_binds_its_document_and_role() {
    let registry = format_registry();
    for (input, valid) in [
        (
            r#"{ "document": "root", "role": "root", "table": {} }"#,
            true,
        ),
        (
            r#"{ "document": "delegation", "role": null, "table": {} }"#,
            true,
        ),
        (
            r#"{ "document": "delegation", "role": "root", "table": {} }"#,
            false,
        ),
        (
            r#"{ "document": "root", "role": null, "table": {} }"#,
            false,
        ),
    ] {
        let instance = equipage_conformance::reader::parse_bytes(input.as_bytes(), Role::Vector)
            .expect("a JSON input");
        let failures = registry
            .validate(
                "urn:equipage:conformance:operation:verify/table:input",
                &instance,
                Context::default(),
            )
            .expect("the schema judges");
        assert_eq!(failures.is_empty(), valid, "{input}: {failures:?}");
    }
}

/// Judges `text` against the operation schema `name` of the format.
fn operation_accepts(name: &str, text: &str) -> bool {
    let instance = equipage_conformance::reader::parse_bytes(text.as_bytes(), Role::Vector)
        .expect("a JSON instance");
    format_registry()
        .validate(
            &format!("urn:equipage:conformance:operation:{name}"),
            &instance,
            Context::default(),
        )
        .expect("the schema judges")
        .is_empty()
}

#[test]
fn the_input_and_expectation_of_resolve_hold_their_shape() {
    let input = |organisation: &str, time: &str| {
        format!(r#"{{ "organisation": {organisation}, "time": {time} }}"#)
    };
    assert!(operation_accepts(
        "resolve:input",
        &input(r#""example-org""#, r#""2026-12-26T10:00:00Z""#)
    ));
    assert!(!operation_accepts(
        "resolve:input",
        &input(r#""Example-Org""#, r#""2026-12-26T10:00:00Z""#)
    ));
    assert!(!operation_accepts(
        "resolve:input",
        r#"{ "organisation": "example-org" }"#
    ));
    // The generation is never an input of resolve.
    assert!(!operation_accepts(
        "resolve:input",
        r#"{ "organisation": "example-org", "time": "2026-12-26T10:00:00Z", "bundle": {} }"#
    ));
    let view = std::fs::read_to_string(
        repository().join("conformance/wire/fixtures/resolved/accept.json"),
    )
    .expect("the view");
    let pinned = |text: &str| format!(r#"{{ "outcome": "resolved", "view": {text} }}"#);
    // The view of the record, less core_version.
    let without_core = view.replace("  \"core_version\": \"0.1.0\",\n", "");
    assert_ne!(without_core, view);
    assert!(operation_accepts("resolve:expect", &pinned(&without_core)));
    // A vector never pins core_version.
    assert!(!operation_accepts("resolve:expect", &pinned(&view)));
    assert!(!operation_accepts(
        "resolve:expect",
        &pinned(&without_core.replace("\"reports\": []", "\"reports\": 1"))
    ));
    assert!(operation_accepts(
        "resolve:expect",
        r#"{ "outcome": "refused", "code": "clock_regressed", "document": null, "signer": null, "detail": null }"#
    ));
    assert!(!operation_accepts(
        "resolve:expect",
        r#"{ "outcome": "refused", "code": "clock_regressed" }"#
    ));
}

#[test]
fn the_operations_on_the_endpoint_hold_their_shape() {
    assert!(operation_accepts(
        "endpoint.canonical:input",
        r#"{ "input": "https://llm.example.org/gateway/v1/" }"#
    ));
    assert!(!operation_accepts(
        "endpoint.canonical:input",
        r#"{ "input": 1 }"#
    ));
    let canonical = r#"{ "outcome": "canonical", "canonical": { "origin": "https://llm.example.org", "root": "https://llm.example.org/gateway", "openai_v1": "https://llm.example.org/gateway/v1" } }"#;
    assert!(operation_accepts("endpoint.canonical:expect", canonical));
    // A canonical root never ends in v1 (0003#21, answer R2).
    assert!(!operation_accepts(
        "endpoint.canonical:expect",
        &canonical.replace("gateway\", \"openai", "gateway/v1\", \"openai")
    ));
    assert!(operation_accepts(
        "endpoint.canonical:expect",
        r#"{ "outcome": "refused", "code": "endpoint_invalid" }"#
    ));
    // endpoint_not_canonical is witnessed through resolve, not here.
    assert!(!operation_accepts(
        "endpoint.canonical:expect",
        r#"{ "outcome": "refused", "code": "endpoint_not_canonical" }"#
    ));
    assert!(operation_accepts(
        "endpoint.equal:input",
        r#"{ "a": "https://llm.example.org", "b": "https://llm.example.org/" }"#
    ));
    assert!(!operation_accepts(
        "endpoint.equal:input",
        r#"{ "a": "https://llm.example.org" }"#
    ));
    assert!(operation_accepts(
        "endpoint.equal:expect",
        r#"{ "outcome": "compared", "equal": false }"#
    ));
    assert!(!operation_accepts(
        "endpoint.equal:expect",
        r#"{ "outcome": "compared", "equal": "no" }"#
    ));
    assert!(operation_accepts(
        "endpoint.equal:expect",
        r#"{ "outcome": "refused", "code": "endpoint_invalid", "input": "b" }"#
    ));
    assert!(!operation_accepts(
        "endpoint.equal:expect",
        r#"{ "outcome": "refused", "code": "endpoint_invalid", "input": "c" }"#
    ));
}
