//! The schema fixtures of the signed and stored documents (#49): each
//! fixture gets from its contract schema the verdict the table below
//! states, a refused one at its declared places alone (one place, or two
//! when a closed word is judged where it is defined and again by the form
//! that names it), and the schemas of
//! these documents define no member for a secret, a tool's key or its
//! digest, a tier or a tool.
//!
//! A fixture is a clear file the repository authors (record 0007, section
//! 2). The fixtures of the containers (envelope, protected header, bundle)
//! lie under `conformance/format/fixtures/<schema>/`, those of the
//! documents (root, delegation, snapshot, profile, generation file) under
//! `conformance/payloads/fixtures/<schema>/`, those of the wire documents a
//! host reads or hands to the core (the resolved view, the consent entry,
//! the identity input, the applied record, the answer of `bind`, the
//! answers of a publication, a read and an admission, the consent record;
//! record 0007, section 1, rule 11) under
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

use equipage_conformance::reader::{Role, parse_bytes, read_file, read_past};
use equipage_conformance::schema::{Context, Registry};
use equipage_conformance::value::Json;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The contract schemas #49, #50, #51, #52 and #173 write.
const SCHEMAS: [&str; 21] = [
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
    "applied-record",
    "bind-answer",
    "publication-answer",
    "read-answer",
    "list-answer",
    "admission-answer",
    "consent-record",
    "cli",
    "cli-test",
];

/// The directory that holds the fixtures of the containers, the one that
/// holds those of the documents, and the one that holds those of the wire
/// documents, from the repository root.
const CONTAINER_FIXTURES: &str = "conformance/format/fixtures";
const DOCUMENT_FIXTURES: &str = "conformance/payloads/fixtures";
const WIRE_FIXTURES: &str = "conformance/wire/fixtures";

/// The schemas whose fixtures are containers, and those whose fixtures are
/// wire documents; every other schema's lie under [`DOCUMENT_FIXTURES`].
const CONTAINERS: [&str; 4] = ["envelope", "protected-header", "bundle", "generation-file"];
const WIRES: [&str; 12] = [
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
];

/// The three fixture roots.
const FIXTURE_ROOTS: [&str; 3] = [CONTAINER_FIXTURES, DOCUMENT_FIXTURES, WIRE_FIXTURES];

/// What stands in the place of a keyword where the lint's reader refuses the
/// fixture, which no schema then judges: the member written twice is the place.
const WRITTEN_TWICE: &str = "written twice, by the reader";
const BYTES_AFTER: &str = "bytes after the value, by the reader";

/// Every fixture, by its path from the repository root: empty when its
/// schema accepts it, else each place it fails at with the keyword that
/// refuses it there.
const FIXTURES: &[(&str, &[(&str, &str)])] = &[
    // The envelope (record 0002, rules 1.2, 1.3 and 1.5).
    ("conformance/format/fixtures/envelope/accept.json", &[]),
    (
        "conformance/format/fixtures/envelope/reject-member-added.json",
        &[("/header", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-member-removed.json",
        &[("", "required")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-signatures-empty.json",
        &[("/signatures", "minItems")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-entry-member-added.json",
        &[("/signatures/0/header", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-entry-member-removed.json",
        &[("/signatures/0", "required")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-padding.json",
        &[("/signatures/0/signature", "pattern")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-unused-bits.json",
        &[("/payload", "pattern")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-payload-repeated.json",
        &[("/payload", WRITTEN_TWICE)],
    ),
    (
        "conformance/format/fixtures/envelope/reject-note-added.json",
        &[("/note", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-payload-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-payload-form.json",
        &[("/payload", "pattern")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-payload-number.json",
        &[("/payload", "type")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-signatures-object.json",
        &[("/signatures", "type")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-entry-note-added.json",
        &[("/signatures/0/note", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-protected-missing.json",
        &[("/signatures/0", "required")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-protected-form.json",
        &[("/signatures/0/protected", "pattern")],
    ),
    (
        "conformance/format/fixtures/envelope/reject-protected-number.json",
        &[("/signatures/0/protected", "type")],
    ),
    // The protected header (rules 1.6 to 1.8, 2.3).
    (
        "conformance/format/fixtures/protected-header/accept.json",
        &[],
    ),
    (
        "conformance/format/fixtures/protected-header/accept-es384.json",
        &[],
    ),
    (
        "conformance/format/fixtures/protected-header/reject-member-added.json",
        &[("/crit", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/protected-header/reject-member-removed.json",
        &[("", "required")],
    ),
    (
        "conformance/format/fixtures/protected-header/reject-alg.json",
        &[("/alg", "enum")],
    ),
    (
        "conformance/format/fixtures/protected-header/reject-typ.json",
        &[("/typ", "enum")],
    ),
    (
        "conformance/format/fixtures/protected-header/reject-kid.json",
        &[("/kid", "pattern")],
    ),
    // The bundle (rule 3.6).
    ("conformance/format/fixtures/bundle/accept.json", &[]),
    (
        "conformance/format/fixtures/bundle/reject-member-added.json",
        &[("/root_document", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/bundle/reject-member-removed.json",
        &[("", "required")],
    ),
    (
        "conformance/format/fixtures/bundle/reject-root.json",
        &[("/root", "pattern")],
    ),
    (
        "conformance/format/fixtures/bundle/reject-kind.json",
        &[("/bundle", "const")],
    ),
    (
        "conformance/format/fixtures/bundle/reject-envelope-member-added.json",
        &[("/profile/protected", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/bundle/reject-bytes-appended.json",
        &[("", BYTES_AFTER)],
    ),
    (
        "conformance/format/fixtures/bundle/reject-bundle-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/format/fixtures/bundle/reject-root-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/format/fixtures/bundle/reject-delegation-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/format/fixtures/bundle/reject-profile-missing.json",
        &[("", "required")],
    ),
    // The root (rules 2.1, 2.2, 3.1; the owner's answer R6).
    ("conformance/payloads/fixtures/root/accept.json", &[]),
    (
        "conformance/payloads/fixtures/root/reject-member-added.json",
        &[("/version", "additionalProperties")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-kind.json",
        &[("/kind", "enum")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-roles-member-added.json",
        &[("/roles/admin", "additionalProperties")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-role-missing.json",
        &[("/roles", "required")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-table-member-added.json",
        &[("/roles/snapshot/kids", "additionalProperties")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-signer-member-added.json",
        &[("/roles/root/signers/0/kid", "additionalProperties")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-keys-missing.json",
        &[("/roles/root/signers/0", "required")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-key-missing.json",
        &[("/roles/root/signers/0/keys", "required")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-keys-member-added.json",
        &[("/roles/root/signers/0/keys/ES256", "additionalProperties")],
    ),
    (
        "conformance/payloads/fixtures/root/reject-es384-unused-bits.json",
        &[("/roles/root/signers/0/keys/ES384", "pattern")],
    ),
    // The delegation (rule 3.2; the owner's answer R3).
    ("conformance/payloads/fixtures/delegation/accept.json", &[]),
    (
        "conformance/payloads/fixtures/delegation/accept-name-128-code-points.json",
        &[],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-member-added.json",
        &[("/roles", "additionalProperties")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-member-removed.json",
        &[("", "required")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-hosts-empty.json",
        &[("/hosts", "minItems")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-host-wildcard.json",
        &[("/hosts/0", "pattern")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-1.json",
        &[("/matrix_servers/0", "oneOf")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-10.json",
        &[("/matrix_servers/0", "oneOf")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-100.json",
        &[("/matrix_servers/0", "oneOf")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-1000.json",
        &[("/matrix_servers/0", "oneOf")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-matrix-host-254-port-10000.json",
        &[("/matrix_servers/0", "oneOf")],
    ),
    (
        "conformance/payloads/fixtures/delegation/reject-name-129-code-points.json",
        &[("/name", "maxLength")],
    ),
    // The snapshot (rule 3.4).
    ("conformance/payloads/fixtures/snapshot/accept.json", &[]),
    (
        "conformance/payloads/fixtures/snapshot/reject-member-added.json",
        &[("/hosts", "additionalProperties")],
    ),
    (
        "conformance/payloads/fixtures/snapshot/reject-floor-member-added.json",
        &[("/floor/snapshot", "additionalProperties")],
    ),
    (
        "conformance/payloads/fixtures/snapshot/reject-floor-member-removed.json",
        &[("/floor", "required")],
    ),
    (
        "conformance/payloads/fixtures/snapshot/reject-version-zero.json",
        &[("/version", "minimum")],
    ),
    (
        "conformance/payloads/fixtures/snapshot/reject-schema.json",
        &[("/schema", "const")],
    ),
    // The profile (record 0003, rules 1 to 4, 12, 15, 24 to 32; R3).
    ("conformance/payloads/fixtures/profile/accept.json", &[]),
    (
        "conformance/payloads/fixtures/profile/accept-unknown-members.json",
        &[],
    ),
    (
        "conformance/payloads/fixtures/profile/accept-label-64-code-points.json",
        &[],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-label-65-code-points.json",
        &[("/resources/0/label", "maxLength")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-schema.json",
        &[("/schema", "const")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-network.json",
        &[("/resources/0/network", "enum")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-effort.json",
        &[("/models/0/efforts/1", "enum")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-member-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-auth-empty.json",
        &[("/resources/0/auth", "minItems")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-extension-key.json",
        &[("/extensions/notes", "propertyNames")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-role-name.json",
        &[("/roles/Fast", "propertyNames")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-model-member-missing.json",
        &[("/models/2", "required")],
    ),
    (
        "conformance/payloads/fixtures/profile/reject-resource-id.json",
        &[("/resources/0/id", "pattern")],
    ),
    // The generation file (record 0006, section 3; record 0002, rule 5.3;
    // the owner's answer R6).
    (
        "conformance/format/fixtures/generation-file/accept.json",
        &[],
    ),
    (
        "conformance/format/fixtures/generation-file/reject-member-added.json",
        &[("/verdict", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/generation-file/reject-trust-member-added.json",
        &[("/trust/floor", "additionalProperties")],
    ),
    (
        "conformance/format/fixtures/generation-file/reject-trust-member-removed.json",
        &[("/trust", "required")],
    ),
    (
        "conformance/format/fixtures/generation-file/reject-member-removed.json",
        &[("", "required")],
    ),
    (
        "conformance/format/fixtures/generation-file/reject-state-format.json",
        &[("/state_format", "const")],
    ),
    (
        "conformance/format/fixtures/generation-file/reject-bundle-unused-bits.json",
        &[("/bundle", "pattern")],
    ),
    (
        "conformance/format/fixtures/generation-file/reject-writer-65.json",
        &[("/writer", "maxLength")],
    ),
    // The resolved view (record 0003, rules 34 and 35 to 38, 42; the owner's answers B2, R4, R5 and on the consent entry; record 0002, rules 5.3 and 6.2; record 0006, section 10).
    (
        "conformance/wire/fixtures/resolved/accept-auth-mixed.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/resolved/accept-auth-unknown-first.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/resolved/accept-catalogue.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/resolved/accept-endpoint-no-path.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/resolved/accept-endpoint-port-and-path.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/resolved/accept-forward-members.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/resolved/accept-notice-null.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/resolved/accept-validity-expired.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/resolved/accept-validity-revoked.json",
        &[],
    ),
    ("conformance/wire/fixtures/resolved/accept.json", &[]),
    (
        "conformance/wire/fixtures/resolved/reject-aliases-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-auth-empty.json",
        &[("/resources/0/auth", "minItems")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-member-added.json",
        &[("/consents_required/0/given_at", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-notice-absent.json",
        &[("/consents_required/0", "required")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-notice-member-added.json",
        &[("/consents_required/0/notice", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-organisation-member-added.json",
        &[(
            "/consents_required/0/organisation/domain",
            "additionalProperties",
        )],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-consent-schema-member.json",
        &[("/consents_required/0/schema", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-digest-short.json",
        &[("/generation/bundle_sha384", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-openai-v1-doubled.json",
        &[("/resources/0/endpoint/openai_v1", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-openai-v1-without-v1.json",
        &[("/resources/0/endpoint/openai_v1", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-origin-capital.json",
        &[("/resources/0/endpoint/origin", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-origin-port-443.json",
        &[("/resources/0/endpoint/origin", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-root-dot-segment.json",
        &[("/resources/0/endpoint/root", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-root-final-v1.json",
        &[("/resources/0/endpoint/root", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-endpoint-root-trailing-slash.json",
        &[("/resources/0/endpoint/root", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-member-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-model-effort.json",
        &[("/models/0/efforts/0", "enum")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-network.json",
        &[("/resources/0/network", "enum")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-report-code.json",
        &[("/reports/0/code", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-role-effort-null.json",
        &[("/roles/agent.classifier/effort", "enum")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-role-limits-null.json",
        &[("/roles/digest.later/limits", "type")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-report-kind.json",
        &[("/reports/0/kind", "enum")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-resource-member-missing.json",
        &[("/resources/0", "required")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-resource-notice-absent.json",
        &[("/resources/0", "required")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-schema-major.json",
        &[("/schema", "const")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-slug-capital.json",
        &[("/resources/0/slug", "pattern")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-cause-absent.json",
        &[("/validity", "required")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-cause-release.json",
        &[("/validity", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-expired-without-cause.json",
        &[("/validity", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-superseded.json",
        &[("/validity", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-superseded-with-cause.json",
        &[("/validity", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/resolved/reject-validity-valid-with-cause.json",
        &[("/validity", "oneOf")],
    ),
    // The consent entry (record 0003, rules 34 and 42; the owner's answers R4 and on the consent entry).
    (
        "conformance/wire/fixtures/consent/accept-notice-null.json",
        &[],
    ),
    ("conformance/wire/fixtures/consent/accept-private.json", &[]),
    ("conformance/wire/fixtures/consent/accept.json", &[]),
    (
        "conformance/wire/fixtures/consent/reject-destination-final-v1.json",
        &[("/destination", "pattern")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-member-added.json",
        &[("/given_at", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-member-removed.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-network.json",
        &[("/network", "enum")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-notice-absent.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-notice-member-added.json",
        &[("/notice", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-notice-version-absent.json",
        &[("/notice", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-organisation-member-added.json",
        &[("/organisation/domain", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-organisation-name-absent.json",
        &[("/organisation", "required")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-root-short.json",
        &[("/root", "pattern")],
    ),
    (
        "conformance/wire/fixtures/consent/reject-schema-member.json",
        &[("/schema", "additionalProperties")],
    ),
    // The identity input (record 0002, section 4, rule 1; the owner's answers O2 and on the identity input).
    ("conformance/wire/fixtures/identity/accept-absent.json", &[]),
    (
        "conformance/wire/fixtures/identity/accept-email-domain.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/identity/accept-matrix-server-port.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/identity/accept-matrix-server.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/identity/reject-absent-with-value.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-email-address.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-email-domain-port.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-empty-object.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-kind-case.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-kind-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-kind-unknown.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-matrix-server-capital.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-member-added.json",
        &[("/label", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-schema-member.json",
        &[("/schema", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-user-identifier.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-value-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/identity/reject-value-null.json",
        &[("", "oneOf")],
    ),
    // The applied record (record 0002, rules 4.5, 5.3 and 5.7; the owner's answers on the plan of #51).
    ("conformance/wire/fixtures/applied-record/accept.json", &[]),
    (
        "conformance/wire/fixtures/applied-record/accept-declared.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/applied-record/accept-compact-member-order.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/applied-record/accept-email-domain.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-anchor-kind-absent.json",
        &[("/binding", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-anchor-member-added.json",
        &[("/binding", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-declared-with-anchor.json",
        &[("/binding", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-format-2.json",
        &[("/applied_format", "const")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-format-string.json",
        &[("/applied_format", "const")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-member-added.json",
        &[("/verdict", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-member-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-position-member-added.json",
        &[("/position/floor", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-position-member-missing.json",
        &[("/position", "required")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-resource-member-added.json",
        &[("/resources/0/given_at", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-resource-notice-absent.json",
        &[("/resources/1", "required")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-root-short.json",
        &[("/root", "pattern")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-valid-until-not-time.json",
        &[("/valid_until", "pattern")],
    ),
    (
        "conformance/wire/fixtures/applied-record/reject-verified-without-anchor.json",
        &[("/binding", "oneOf")],
    ),
    // The answer of bind (record 0002, section 4 and rule 4.5).
    (
        "conformance/wire/fixtures/bind-answer/accept-declared.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/bind-answer/accept-verified-email-domain.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/bind-answer/accept-verified-matrix-server.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/bind-answer/reject-anchor-kind-absent.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/bind-answer/reject-anchor-kind-unknown.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/bind-answer/reject-anchor-member-added.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/bind-answer/reject-anchor-user-identifier.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/bind-answer/reject-answer-unknown.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/bind-answer/reject-declared-with-anchor.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/bind-answer/reject-member-added.json",
        &[("/account", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/bind-answer/reject-verified-without-anchor.json",
        &[("", "oneOf")],
    ),
    // The answer of a publication (record 0006, sections 7 and 10; record 0002, rules 5.4, 5.8 and 6.1).
    (
        "conformance/wire/fixtures/publication-answer/accept-first-import.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/publication-answer/accept-forward-members.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/publication-answer/accept-published.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/publication-answer/accept-published-revoked.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/publication-answer/accept-unchanged.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/publication-answer/reject-binding-member-added.json",
        &[("/binding/account", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/publication-answer/reject-first-import-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/publication-answer/reject-outcome-unknown.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/publication-answer/reject-unchanged-first-import.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/publication-answer/reject-validity-superseded.json",
        &[("/validity", "oneOf")],
    ),
    // The answer of a read (record 0006, sections 6 and 10; record 0002, rule 6.1; the plan review of #51, F3).
    (
        "conformance/wire/fixtures/read-answer/accept-absent.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/read-answer/accept-ahead-offer.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/read-answer/accept-ahead-renewal.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/read-answer/accept-available.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/read-answer/accept-forward-members.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/read-answer/accept-in-sync.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-absent-with-generation.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-ahead-generation-null.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-ahead-validity-null.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-applied-member-added.json",
        &[("/applied", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-class-conflict.json",
        &[("", "oneOf"), ("/continuity", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-class-unknown.json",
        &[("", "oneOf"), ("/continuity", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-generation-absent.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-in-sync-generation-null.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-in-sync-validity-null.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-read-unknown.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-renewal-absent.json",
        &[("/continuity", "required")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-renewal-with-in-sync.json",
        &[("/continuity", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-validity-superseded.json",
        &[("/validity", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/read-answer/reject-verdict-without-applied.json",
        &[("", "oneOf")],
    ),
    // The answer that lists the organisations (record 0006, section 6, point 7; record 0002, section 4 and rule 5.8), #173.
    (
        "conformance/wire/fixtures/list-answer/accept-empty.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/list-answer/accept-every-form.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/list-answer/accept-forward-members.json",
        &[],
    ),
    ("conformance/wire/fixtures/list-answer/accept-one.json", &[]),
    (
        "conformance/wire/fixtures/list-answer/reject-described-domains-null.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-described-name-null.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-described-servers-null.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-email-domain-grammar.json",
        &[("/organisations/0/email_domains", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-email-domains-absent.json",
        &[("/organisations/0", "required")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-generation-absent.json",
        &[("/organisations/0", "required")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-matrix-servers-absent.json",
        &[("/organisations/0", "required")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-name-absent.json",
        &[("/organisations/0", "required")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-neither-read-nor-refused.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-org-grammar.json",
        &[("/organisations/0/org", "pattern")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-organisations-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-read-generation-null.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-read-validity-null.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-read-with-refusal.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-refusal-absent.json",
        &[("/organisations/0", "required")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-refusal-detail-missing.json",
        &[("/organisations/0/refusal", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-refusal-member-added.json",
        &[("/organisations/0/refusal", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-refusal-step.json",
        &[("/organisations/0/refusal", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-refused-with-generation.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-refused-with-name.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-refused-with-validity.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-revoked-with-domains.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-revoked-with-name.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-revoked-with-servers.json",
        &[("/organisations/0", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-validity-absent.json",
        &[("/organisations/0", "required")],
    ),
    (
        "conformance/wire/fixtures/list-answer/reject-validity-superseded.json",
        &[
            ("/organisations/0", "oneOf"),
            ("/organisations/0/validity", "oneOf"),
        ],
    ),
    // The answer of an admission (record 0003, rule 41; record 0002, rules 5.7 and 6.3).
    (
        "conformance/wire/fixtures/admission-answer/accept.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/admission-answer/accept-forward-members.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/admission-answer/accept-no-verdict.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/admission-answer/accept-superseded.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/admission-answer/reject-applied-format-2.json",
        &[("/applied", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/admission-answer/reject-destination-member-missing.json",
        &[("/destination", "required")],
    ),
    (
        "conformance/wire/fixtures/admission-answer/reject-endpoint-root-final-v1.json",
        &[("/destination/endpoint/root", "pattern")],
    ),
    (
        "conformance/wire/fixtures/admission-answer/reject-network.json",
        &[("/destination/network", "enum")],
    ),
    (
        "conformance/wire/fixtures/admission-answer/reject-verdict-expired.json",
        &[("/applied_verdict", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/admission-answer/reject-verdict-without-applied.json",
        &[("", "oneOf")],
    ),
    // The consent record (record 0003, rule 42; the owner's answers on the plan of #51; the plan review of #51, F13).
    ("conformance/wire/fixtures/consent-record/accept.json", &[]),
    (
        "conformance/wire/fixtures/consent-record/accept-entry-notice-null.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/consent-record/reject-data-class-duplicate.json",
        &[("/data_classes", "uniqueItems")],
    ),
    (
        "conformance/wire/fixtures/consent-record/reject-data-class-grammar.json",
        &[("/data_classes/0", "pattern")],
    ),
    (
        "conformance/wire/fixtures/consent-record/reject-data-classes-not-array.json",
        &[("/data_classes", "type")],
    ),
    (
        "conformance/wire/fixtures/consent-record/reject-entry-member-added.json",
        &[("/entry/given_at", "additionalProperties")],
    ),
    (
        "conformance/wire/fixtures/consent-record/reject-given-at-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/consent-record/reject-given-at-not-time.json",
        &[("/given_at", "pattern")],
    ),
    (
        "conformance/wire/fixtures/consent-record/reject-member-added.json",
        &[("/account", "additionalProperties")],
    ), // The command surface (record 0001, section 3, rule 2) and the test
    // surface (record 0007, section 3, rule 5), #52.
    ("conformance/wire/fixtures/cli/accept-admit.json", &[]),
    (
        "conformance/wire/fixtures/cli/accept-admit-no-verdict.json",
        &[],
    ),
    ("conformance/wire/fixtures/cli/accept-apply.json", &[]),
    (
        "conformance/wire/fixtures/cli/accept-import-published.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-import-unchanged.json",
        &[],
    ),
    ("conformance/wire/fixtures/cli/accept-list.json", &[]),
    ("conformance/wire/fixtures/cli/accept-list-empty.json", &[]),
    (
        "conformance/wire/fixtures/cli/accept-list-forward-members.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-refusal-conflict.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-refusal-header-member.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-refusal-signer.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-refusal-state-io.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-refusal-usage.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-status-absent.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-status-available.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-status-forward-members.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-status-in-sync.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-version-pilot.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/accept-version-production.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli/reject-admit-entry-member-added.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-admit-entry-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-apply-record-member-added.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-import-unchanged-first-import.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-list-organisations-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-list-refusal-member-added.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-list-revoked-with-name.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-outcome-unknown.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-detail-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-document-unknown.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-member-added.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-schema-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-schema-test.json",
        &[("/schema", "const")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-status-applied-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-version-fingerprint-short.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-version-root-test.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-admit-applied-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-admit-applied-verdict-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-consent.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-code-grammar.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-code-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-document-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-document-release.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-outcome-missing.json",
        &[("", "oneOf"), ("", "required")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-schema-missing.json",
        &[("", "oneOf"), ("", "required")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-signer-grammar.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-refusal-signer-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-status-applied-verdict-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-status-generation-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-status-validity-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-version-fingerprint-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli/reject-version-root-missing.json",
        &[("", "oneOf")],
    ),
    (
        "conformance/wire/fixtures/cli-test/reject-fingerprint-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/cli-test/reject-root-missing.json",
        &[("", "required")],
    ),
    ("conformance/wire/fixtures/cli-test/accept.json", &[]),
    (
        "conformance/wire/fixtures/cli-test/accept-forward-members.json",
        &[],
    ),
    (
        "conformance/wire/fixtures/cli-test/reject-floor-missing.json",
        &[("", "required")],
    ),
    (
        "conformance/wire/fixtures/cli-test/reject-floor-not-time.json",
        &[("/snapshot_not_before", "pattern")],
    ),
    (
        "conformance/wire/fixtures/cli-test/reject-outcome-status.json",
        &[("/outcome", "const")],
    ),
    (
        "conformance/wire/fixtures/cli-test/reject-root-pilot.json",
        &[("/root", "const")],
    ),
    (
        "conformance/wire/fixtures/cli-test/reject-schema-release.json",
        &[("/schema", "const")],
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
        let path = repository().join(relative);
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{relative}: {error}"));
        let past = read_past(&bytes).unwrap_or_else(|error| panic!("{relative}: {error}"));
        let mut found: Vec<(String, &str)> = registry
            .validate(
                &format!("urn:equipage:contract:{schema}:1"),
                &past.value,
                Context::default(),
            )
            .unwrap_or_else(|error| panic!("{relative}: {error}"))
            .iter()
            .map(|failure| (failure.at.clone(), failure.keyword))
            .collect();
        for name in past.repeated {
            found.push((format!("/{name}"), WRITTEN_TWICE));
        }
        if past.trailing {
            found.push((String::new(), BYTES_AFTER));
        }
        found.sort();
        let mut wanted: Vec<(String, &str)> = expected
            .iter()
            .map(|(at, keyword)| (at.to_string(), *keyword))
            .collect();
        wanted.sort();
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

/// The members that carry a verdict where carrying it is the answer's
/// point (record 0002, rule 6.1: the candidate verdict is the view's
/// `validity`, the applied verdict travels beside the view and the record),
/// each at its exact logical location: the place in its schema, the index
/// of a `oneOf` or `anyOf` branch written `*`, since the member stands in
/// every branch that judges it. Every other place of a NEVER word stays
/// refused, the same name under another object of the same schema
/// included. No stored or signed document, the applied record and the
/// consent record included, holds one.
const VERDICT_MEMBERS: [&str; 14] = [
    "resolved/properties/validity",
    "publication-answer/properties/validity",
    "read-answer/properties/validity",
    "read-answer/oneOf/*/properties/validity",
    "read-answer/properties/applied_verdict",
    "read-answer/oneOf/*/properties/applied_verdict",
    "list-answer/$defs/entry/properties/validity",
    "list-answer/$defs/entry/oneOf/*/properties/validity",
    "admission-answer/properties/applied_verdict",
    "admission-answer/oneOf/*/properties/applied_verdict",
    "cli/oneOf/*/properties/validity",
    "cli/oneOf/*/oneOf/*/properties/validity",
    "cli/oneOf/*/properties/applied_verdict",
    "cli/oneOf/*/oneOf/*/properties/applied_verdict",
];

/// The logical location of a member: its place, every index that follows
/// `oneOf` or `anyOf` written `*`, and nothing else changed.
fn logical(at: &str) -> String {
    let segments: Vec<&str> = at.split('/').collect();
    segments
        .iter()
        .enumerate()
        .map(|(position, segment)| {
            let branch = position > 0
                && matches!(segments[position - 1], "oneOf" | "anyOf")
                && segment.parse::<usize>().is_ok();
            if branch { "*" } else { segment }
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[test]
fn a_logical_location_writes_only_a_branch_index_as_a_star() {
    assert_eq!(
        logical("read-answer/oneOf/2/properties/applied_verdict"),
        "read-answer/oneOf/*/properties/applied_verdict"
    );
    assert_eq!(
        logical("a/anyOf/10/properties/items/0/properties/validity"),
        "a/anyOf/*/properties/items/0/properties/validity"
    );
    assert_eq!(
        logical("a/properties/oneOf/properties/x"),
        "a/properties/oneOf/properties/x"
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
                && !VERDICT_MEMBERS.contains(&logical(at).as_str())
                && name
                    .to_ascii_lowercase()
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|word| NEVER.contains(&word) || word.contains("key"))
        })
        .map(|(name, at)| format!("{at}: `{name}`"))
        .collect();
    assert!(refused.is_empty(), "{}", refused.join("\n"));
    // Every allowed place is a member the schemas define: a row that names
    // nothing is a stale exception.
    let places: BTreeSet<String> = names.iter().map(|(_, at)| logical(at)).collect();
    let stale: Vec<&&str> = VERDICT_MEMBERS
        .iter()
        .filter(|place| !places.contains(**place))
        .collect();
    assert!(
        stale.is_empty(),
        "allowed places no schema defines: {stale:?}"
    );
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

// The operations of #51: bind, admit, consent.cover and the six state
// operations (record 0007, section 3, rule 3, as C1 gives them).

/// The members of a valid input or expectation, as JSON text, with
/// `replaced` put in place of the member of that name, or the member
/// removed when its text is empty.
fn object_of(members: &[(&str, &str)], replaced: &[(&str, &str)]) -> String {
    let mut parts = Vec::new();
    for (name, value) in members {
        let value = replaced
            .iter()
            .find(|(other, _)| other == name)
            .map_or(*value, |(_, text)| *text);
        if !value.is_empty() {
            parts.push(format!("\"{name}\": {value}"));
        }
    }
    for (name, value) in replaced {
        if !members.iter().any(|(other, _)| other == name) && !value.is_empty() {
            parts.push(format!("\"{name}\": {value}"));
        }
    }
    format!("{{ {} }}", parts.join(", "))
}

const TIME: &str = r#""2026-12-26T10:00:00Z""#;
const ABSENT: &str = r#"{ "kind": "absent" }"#;
const IDENTITY: &str = r#"{ "kind": "matrix_server", "value": "matrix.example.org" }"#;
const BUNDLE: &str = r#"{ "assemble": "org-a/bundle", "sha384": "306b40d5f9eba06e46dbc3fc1bc3037744690de0c5c42119fdbe072d0eff50602f57a3d0a4f1d521314d0892741e7e67", "len": 51886 }"#;
const APPLIED_FILE: &str = r#"{ "file": "payloads/applied/example-org.json" }"#;
const POSITION: &str = r#"{ "delegation_version": 4, "profile_version": 12, "snapshot_version": 9, "delegation_sha384": "24ee8acf185308fbf21d2057fed602c7c65ce3b4f78a4f679090f2bc3a01b390b35dbe243d82021faa198f57f2e36d93", "profile_sha384": "071a5b10d12b77f319fe0fad6eff2d1514d4c3176453fed626b1890ce22382810550b739c5564c188e04a5d0727aa8a4", "snapshot_sha384": "126e77b1906108df2b057cf95730291e6ef3615d41cb4db36cb1118045e388e6545a8bf10851339bc6dc0a0270da7eb6" }"#;
const TREE: &str =
    r#"[{ "root": "XDG_STATE_HOME", "path": "equipage", "type": "directory", "mode": "0700" }]"#;

fn import_input() -> Vec<(&'static str, &'static str)> {
    vec![
        ("bundle", BUNDLE),
        ("identity", ABSENT),
        ("applied", "null"),
        ("time", TIME),
    ]
}

fn admit_input() -> Vec<(&'static str, &'static str)> {
    vec![
        ("applied", APPLIED_FILE),
        ("resource", r#""llm-main""#),
        ("identity", ABSENT),
        ("time", TIME),
    ]
}

fn apply_input() -> Vec<(&'static str, &'static str)> {
    vec![
        ("organisation", r#""example-org""#),
        ("identity", ABSENT),
        ("applied", "null"),
        ("position", POSITION),
        ("time", TIME),
    ]
}

fn status_input() -> Vec<(&'static str, &'static str)> {
    vec![
        ("organisation", r#""example-org""#),
        ("applied", "null"),
        ("time", TIME),
    ]
}

/// The JSON text of a wire fixture.
fn fixture_text(name: &str) -> String {
    fs::read_to_string(repository().join(format!("{WIRE_FIXTURES}/{name}.json")))
        .unwrap_or_else(|error| panic!("{name}: {error}"))
}

#[test]
fn import_admit_and_apply_hold_the_stated_absence_and_bind_holds_an_identity() {
    for (operation, members) in [
        ("state/import:input", import_input()),
        ("admit:input", admit_input()),
        ("state/apply:input", apply_input()),
    ] {
        assert!(
            operation_accepts(operation, &object_of(&members, &[])),
            "{operation}"
        );
        for identity in [
            IDENTITY,
            r#"{ "kind": "email_domain", "value": "example.org" }"#,
            r#"{ "kind": "absent", "value": "example.org" }"#,
        ] {
            assert!(
                !operation_accepts(operation, &object_of(&members, &[("identity", identity)])),
                "{operation}: {identity}"
            );
        }
        // An identity is a vector of bind, at each of the three entry points.
        assert!(
            operation_accepts(
                "bind:input",
                &object_of(&members, &[("identity", IDENTITY)])
            ),
            "bind through {operation}"
        );
    }
}

#[test]
fn bind_holds_one_form_per_entry_point() {
    let mut import: Vec<(&str, &str)> = import_input();
    import[1].1 = IDENTITY;
    assert!(operation_accepts("bind:input", &object_of(&import, &[])));
    assert!(operation_accepts(
        "bind:input",
        &object_of(&import, &[("identity", ABSENT)])
    ));
    // The members of two entry points make no form.
    assert!(!operation_accepts(
        "bind:input",
        &object_of(&import, &[("resource", r#""llm-main""#)])
    ));
    assert!(!operation_accepts(
        "bind:input",
        &object_of(&import, &[("time", "")])
    ));
    // Through the admission the record is required: no verdict reads its
    // anchor.
    let mut admit = admit_input();
    admit[2].1 = IDENTITY;
    assert!(operation_accepts("bind:input", &object_of(&admit, &[])));
    assert!(!operation_accepts(
        "bind:input",
        &object_of(&admit, &[("applied", "null")])
    ));
    let mut apply = apply_input();
    apply[1].1 = IDENTITY;
    assert!(operation_accepts("bind:input", &object_of(&apply, &[])));
    let bound = |binding: &str| format!(r#"{{ "outcome": "bound", "binding": {binding} }}"#);
    assert!(operation_accepts(
        "bind:expect",
        &bound(&fixture_text("bind-answer/accept-verified-email-domain"))
    ));
    assert!(operation_accepts(
        "bind:expect",
        &bound(r#"{ "answer": "declared" }"#)
    ));
    assert!(!operation_accepts(
        "bind:expect",
        &bound(&fixture_text("bind-answer/reject-declared-with-anchor"))
    ));
    assert!(operation_accepts(
        "bind:expect",
        r#"{ "outcome": "refused", "code": "identity_mismatch", "document": null, "signer": null, "detail": null }"#
    ));
}

#[test]
fn every_state_input_holds_the_applied_record_or_null_and_admit_a_record() {
    for (operation, members) in [
        ("state/import:input", import_input()),
        ("state/apply:input", apply_input()),
        ("state/read:input", status_input()),
        ("state/verdict:input", status_input()),
        ("state/continuity:input", status_input()),
        ("state/tree:input", import_input()),
        ("state/tree:input", status_input()),
    ] {
        for applied in ["null", APPLIED_FILE, r#"{ "b64u": "e30" }"#] {
            assert!(
                operation_accepts(operation, &object_of(&members, &[("applied", applied)])),
                "{operation}: {applied}"
            );
        }
        for applied in [
            "",
            r#"{ "file": "vectors/state/a.json" }"#,
            r#"{ "file": "payloads/a.json", "b64u": "e30" }"#,
            r#"{ "applied_format": 1 }"#,
        ] {
            assert!(
                !operation_accepts(operation, &object_of(&members, &[("applied", applied)])),
                "{operation}: {applied}"
            );
        }
    }
    assert!(!operation_accepts(
        "admit:input",
        &object_of(&admit_input(), &[("applied", "null")])
    ));
}

#[test]
fn the_organisation_of_a_state_input_is_a_raw_string_the_state_layer_judges() {
    for (operation, members) in [
        ("state/apply:input", apply_input()),
        ("state/read:input", status_input()),
        ("state/verdict:input", status_input()),
        ("state/continuity:input", status_input()),
    ] {
        for organisation in [r#""Example_Org""#, r#""""#, r#""../org""#] {
            assert!(
                operation_accepts(
                    operation,
                    &object_of(&members, &[("organisation", organisation)])
                ),
                "{operation}: {organisation}"
            );
        }
        assert!(!operation_accepts(
            operation,
            &object_of(&members, &[("organisation", "7")])
        ));
    }
}

/// A list takes neither an organisation, nor what a tool applied, nor an
/// identity (record 0006, section 6, point 7).
#[test]
fn the_input_of_a_list_is_the_time_alone() {
    let time = r#""time": "2027-01-01T00:00:00Z""#;
    assert!(operation_accepts(
        "state/list:input",
        &format!("{{ {time} }}")
    ));
    assert!(!operation_accepts("state/list:input", "{}"));
    for member in [
        r#""organisation": "org-a""#,
        r#""applied": null"#,
        r#""identity": { "kind": "absent" }"#,
    ] {
        assert!(
            !operation_accepts("state/list:input", &format!("{{ {time}, {member} }}")),
            "{member}"
        );
    }
}

#[test]
fn the_three_operations_of_org_status_share_one_input() {
    let read = |operation: &str| {
        read_file(
            &repository().join(format!(
                "conformance/format/operations/state/{operation}/input.schema.json"
            )),
            Role::Schema,
        )
        .expect("an input schema")
    };
    let shape = |document: &Json| {
        ["type", "additionalProperties", "required", "properties"]
            .iter()
            .map(|member| document.get(member).cloned())
            .collect::<Vec<_>>()
    };
    let first = shape(&read("read"));
    assert!(first.iter().all(Option::is_some));
    for operation in ["verdict", "continuity"] {
        let other = shape(&read(operation));
        assert!(
            first
                .iter()
                .zip(&other)
                .all(|(a, b)| a.as_ref().zip(b.as_ref()).is_some_and(|(a, b)| a.same(b))),
            "state/{operation}"
        );
    }
}

/// A state expectation: a success, with the members given, or a refusal.
fn refusal(code: &str, detail: &str, tree: bool) -> String {
    let tree = if tree {
        format!(r#", "tree": {TREE}"#)
    } else {
        String::new()
    };
    format!(
        r#"{{ "outcome": "refused", "code": "{code}", "document": null, "signer": null, "detail": {detail}{tree} }}"#
    )
}

fn successes() -> Vec<(&'static str, String)> {
    let record = fixture_text("applied-record/accept");
    let generation = r#"{ "bundle_sha384": "306b40d5f9eba06e46dbc3fc1bc3037744690de0c5c42119fdbe072d0eff50602f57a3d0a4f1d521314d0892741e7e67", "position": POSITION_TEXT }"#
        .replace("POSITION_TEXT", POSITION);
    let valid = r#"{ "state": "valid", "cause": null, "valid_until": "2027-01-21T10:00:00Z" }"#;
    let publication = format!(
        r#"{{ "outcome": "published", "generation": {generation}, "validity": {valid}, "first_import": true, "binding": {{ "answer": "declared" }} }}"#
    );
    let read = format!(r#"{{ "outcome": "read", "read": "present", "generation": {generation} }}"#);
    vec![
        (
            "state/apply:expect",
            format!(r#"{{ "outcome": "applied", "applied": {record} }}"#),
        ),
        ("state/import:expect", publication.clone()),
        ("state/read:expect", read.clone()),
        (
            "state/list:expect",
            fixture_text("list-answer/accept-every-form").replacen(
                '{',
                r#"{ "outcome": "listed","#,
                1,
            ),
        ),
        (
            "state/list:expect",
            r#"{ "outcome": "listed", "organisations": [] }"#.to_string(),
        ),
        (
            "state/verdict:expect",
            format!(
                r#"{{ "outcome": "judged", "validity": {valid}, "applied_verdict": {valid}, "applied": {record} }}"#
            ),
        ),
        (
            "state/continuity:expect",
            r#"{ "outcome": "classed", "continuity": { "class": "ahead", "renewal": true } }"#
                .to_string(),
        ),
        ("state/tree:expect", publication),
        ("state/tree:expect", read),
    ]
}

/// `text`, an object, with the tree added as its last member.
fn with_tree(text: &str) -> String {
    let body = text.trim_end().strip_suffix('}').expect("an object");
    format!("{body}, \"tree\": {TREE} }}")
}

#[test]
fn every_state_expectation_gives_the_tree_it_leaves_refusals_included() {
    for (operation, success) in successes() {
        assert!(
            operation_accepts(operation, &with_tree(&success)),
            "{operation}: {success}"
        );
        assert!(
            !operation_accepts(operation, &success),
            "{operation} without a tree: {success}"
        );
        assert!(
            operation_accepts(operation, &refusal("state_locked", "null", true)),
            "{operation}"
        );
        assert!(
            !operation_accepts(operation, &refusal("state_locked", "null", false)),
            "{operation}: a refusal without its tree"
        );
    }
}

#[test]
fn the_object_of_state_io_is_the_refusal_of_a_publication_alone() {
    let object =
        |step: u8, uncertain: bool| format!(r#"{{ "step": {step}, "uncertain": {uncertain} }}"#);
    for operation in ["state/import:expect", "state/tree:expect"] {
        for step in [2, 3, 6, 7] {
            assert!(operation_accepts(
                operation,
                &refusal("state_io", &object(step, false), true)
            ));
        }
        assert!(operation_accepts(
            operation,
            &refusal("state_io", &object(8, true), true)
        ));
        for (step, uncertain) in [(4, false), (1, false), (8, false), (7, true)] {
            assert!(
                !operation_accepts(
                    operation,
                    &refusal("state_io", &object(step, uncertain), true)
                ),
                "{operation}: step {step}, uncertain {uncertain}"
            );
        }
        assert!(operation_accepts(
            operation,
            &refusal("state_conflict", r#""diverged""#, true)
        ));
    }
    for operation in [
        "state/read:expect",
        "state/list:expect",
        "state/verdict:expect",
        "state/continuity:expect",
        "state/apply:expect",
    ] {
        assert!(
            !operation_accepts(operation, &refusal("state_io", &object(6, false), true)),
            "{operation}"
        );
        assert!(operation_accepts(
            operation,
            &refusal("state_conflict", r#""missing""#, true)
        ));
    }
}

/// The detail of `state_io` the contract crate writes, for each step of
/// the record, is what the schema's definition accepts, and no other step
/// or flag is.
#[test]
fn the_state_io_detail_of_the_schema_is_the_one_the_refusal_type_writes() {
    use equipage_conformance::reader::write_wire;
    use equipage_contract::code::ErrorCode;
    use equipage_contract::detail::{Detail, PUBLICATION_STEPS, PublicationStep};
    use equipage_contract::refusal::Refusal;
    let registry = format_registry();
    let definition = "urn:equipage:contract:publication-answer:1#/$defs/state_io_detail";
    let accepts = |value: &Json| {
        registry
            .validate(definition, value, Context::default())
            .expect("the definition judges")
            .is_empty()
    };
    for number in 0..=10u8 {
        for uncertain in [false, true] {
            let text = format!(r#"{{ "step": {number}, "uncertain": {uncertain} }}"#);
            let value = equipage_conformance::reader::parse_bytes(text.as_bytes(), Role::Vector)
                .expect("JSON");
            let step = PublicationStep::new(u64::from(number));
            let written = step.filter(|step| step.uncertain() == uncertain);
            assert_eq!(accepts(&value), written.is_some(), "{text}");
            if let Some(step) = written {
                let refusal = Refusal {
                    code: ErrorCode::StateIo,
                    document: None,
                    signer: None,
                    detail: Some(Detail::Publication { step, uncertain }),
                };
                let json = write_wire(&refusal).expect("a refusal");
                assert!(
                    json.get("detail").is_some_and(|detail| detail.same(&value)),
                    "{json:?}"
                );
            }
        }
    }
    let steps: Vec<u8> = (0..=255u8)
        .filter(|number| {
            [false, true].iter().any(|uncertain| {
                let text = format!(r#"{{ "step": {number}, "uncertain": {uncertain} }}"#);
                accepts(
                    &equipage_conformance::reader::parse_bytes(text.as_bytes(), Role::Vector)
                        .expect("JSON"),
                )
            })
        })
        .collect();
    assert_eq!(steps, PUBLICATION_STEPS);
}

#[test]
fn consent_cover_refuses_with_consent_required_and_the_entry_alone() {
    use equipage_conformance::reader::{read_wire, write_wire};
    use equipage_contract::code::ErrorCode;
    use equipage_contract::detail::Detail;
    use equipage_contract::refusal::Refusal;
    use equipage_contract::wire::consent::ConsentEntry;
    let entry = fixture_text("consent/accept");
    let record = fixture_text("consent-record/accept");
    assert!(operation_accepts(
        "consent.cover:input",
        &format!(r#"{{ "entry": {entry}, "consents": [{record}] }}"#)
    ));
    assert!(operation_accepts(
        "consent.cover:input",
        &format!(r#"{{ "entry": {entry}, "consents": [] }}"#)
    ));
    assert!(!operation_accepts(
        "consent.cover:input",
        &format!(
            r#"{{ "entry": {entry}, "consents": [{}] }}"#,
            fixture_text("consent-record/reject-data-class-duplicate")
        )
    ));
    assert!(operation_accepts(
        "consent.cover:expect",
        r#"{ "outcome": "covered" }"#
    ));
    let refused = |code: &str, detail: &str| {
        format!(
            r#"{{ "outcome": "refused", "code": "{code}", "document": null, "signer": null, "detail": {detail} }}"#
        )
    };
    assert!(operation_accepts(
        "consent.cover:expect",
        &refused("consent_required", &entry)
    ));
    for (code, detail) in [
        ("consent_required", "null".to_string()),
        ("consent_required", r#""llm-main""#.to_string()),
        (
            "consent_required",
            fixture_text("consent/reject-member-added"),
        ),
        ("resource_unknown", entry.clone()),
        ("resource_unknown", "null".to_string()),
    ] {
        assert!(
            !operation_accepts("consent.cover:expect", &refused(code, &detail)),
            "{code}: {detail}"
        );
    }
    // The refusal the contract crate writes is the one the expectation
    // holds, entry for entry.
    let typed: ConsentEntry = read_wire(entry.as_bytes()).expect("an entry");
    let written = write_wire(&Refusal {
        code: ErrorCode::ConsentRequired,
        document: None,
        signer: None,
        detail: Some(Detail::Consent(typed)),
    })
    .expect("a refusal");
    let detail = written.get("detail").expect("a detail");
    let expected = equipage_conformance::reader::parse_bytes(entry.as_bytes(), Role::Vector)
        .expect("the entry");
    assert!(detail.same(&expected), "{written:?}");
}

#[test]
fn state_tree_takes_the_input_of_an_import_or_of_a_read_and_answers_one_of_three() {
    assert!(operation_accepts(
        "state/tree:input",
        &object_of(&import_input(), &[])
    ));
    assert!(operation_accepts(
        "state/tree:input",
        &object_of(&status_input(), &[])
    ));
    assert!(!operation_accepts(
        "state/tree:input",
        &object_of(&import_input(), &[("organisation", r#""example-org""#)])
    ));
    for (_, success) in successes()
        .into_iter()
        .filter(|(operation, _)| *operation == "state/tree:expect")
    {
        assert!(operation_accepts("state/tree:expect", &with_tree(&success)));
    }
    // A verdict or a class is no answer of state/tree.
    assert!(!operation_accepts(
        "state/tree:expect",
        &with_tree(
            r#"{ "outcome": "classed", "continuity": { "class": "none", "renewal": null } }"#
        )
    ));
}

#[test]
fn the_expectations_of_admit_and_of_the_reads_hold_their_forms() {
    let record = fixture_text("applied-record/accept");
    let destination = r#"{ "organisation": { "id": "example-org", "name": "Example Organisation" }, "resource": "llm-main", "endpoint": { "origin": "https://llm.example.org", "root": "https://llm.example.org/gateway", "openai_v1": "https://llm.example.org/gateway/v1" }, "network": "public", "valid_until": "2027-01-21T10:00:00Z" }"#;
    let entry = r#"{ "root": "ROOT", "organisation": { "id": "example-org", "name": "Example Organisation" }, "resource": "llm-main", "destination": "https://llm.example.org/gateway", "network": "public", "notice": null }"#
        .replace("ROOT", &"a".repeat(96));
    let admitted = |verdict: &str, applied: &str| {
        format!(
            r#"{{ "outcome": "admitted", "destination": {destination}, "applied_verdict": {verdict}, "applied": {applied}, "entry": {entry} }}"#
        )
    };
    let verdict = |state: &str, cause: &str| {
        format!(
            r#"{{ "state": "{state}", "cause": {cause}, "valid_until": "2027-01-21T10:00:00Z" }}"#
        )
    };
    let whole = admitted("null", "null");
    assert!(operation_accepts("admit:expect", &whole));
    assert!(!operation_accepts(
        "admit:expect",
        &whole.replace(&format!(r#", "entry": {entry}"#), "")
    ));
    assert!(operation_accepts(
        "admit:expect",
        &admitted(&verdict("valid", "null"), &record)
    ));
    assert!(operation_accepts(
        "admit:expect",
        &admitted(&verdict("superseded", "null"), &record)
    ));
    assert!(operation_accepts("admit:expect", &admitted("null", "null")));
    for (verdict, applied) in [
        (verdict("expired", r#""snapshot""#), record.clone()),
        (verdict("revoked", r#""delegation""#), record.clone()),
        (verdict("valid", "null"), "null".to_string()),
        ("null".to_string(), record.clone()),
    ] {
        assert!(
            !operation_accepts("admit:expect", &admitted(&verdict, &applied)),
            "{verdict} {applied}"
        );
    }
    assert!(operation_accepts(
        "admit:expect",
        r#"{ "outcome": "refused", "code": "resource_unknown", "document": null, "signer": null, "detail": null }"#
    ));
    // A read, a verdict and a class keep the forms of the read answer.
    let read = |state: &str, generation: &str| {
        with_tree(&format!(
            r#"{{ "outcome": "read", "read": "{state}", "generation": {generation} }}"#
        ))
    };
    assert!(operation_accepts(
        "state/read:expect",
        &read("absent", "null")
    ));
    assert!(!operation_accepts(
        "state/read:expect",
        &read("present", "null")
    ));
    let classed = |class: &str, renewal: &str| {
        with_tree(&format!(
            r#"{{ "outcome": "classed", "continuity": {{ "class": "{class}", "renewal": {renewal} }} }}"#
        ))
    };
    assert!(operation_accepts(
        "state/continuity:expect",
        &classed("in-sync", "null")
    ));
    for (class, renewal) in [
        ("conflict", "null"),
        ("in-sync", "true"),
        ("ahead", "null"),
        ("in_sync", "null"),
    ] {
        assert!(
            !operation_accepts("state/continuity:expect", &classed(class, renewal)),
            "{class} {renewal}"
        );
    }
    let judged = |validity: &str, applied_verdict: &str, applied: &str| {
        with_tree(&format!(
            r#"{{ "outcome": "judged", "validity": {validity}, "applied_verdict": {applied_verdict}, "applied": {applied} }}"#
        ))
    };
    assert!(operation_accepts(
        "state/verdict:expect",
        &judged(
            &verdict("valid", "null"),
            &verdict("superseded", "null"),
            &record
        )
    ));
    assert!(!operation_accepts(
        "state/verdict:expect",
        &judged(&verdict("superseded", "null"), "null", "null")
    ));
    assert!(!operation_accepts(
        "state/verdict:expect",
        &judged(&verdict("valid", "null"), &verdict("valid", "null"), "null")
    ));
}

#[test]
fn state_tree_pairs_each_form_of_its_input_with_the_answers_of_that_form() {
    let pair =
        |input: String, expect: &str| format!(r#"{{ "input": {input}, "expect": {expect} }}"#);
    let import = object_of(&import_input(), &[]);
    let read = object_of(&status_input(), &[]);
    let answers = successes();
    let publication = with_tree(&answers[1].1);
    let reading = with_tree(&answers[2].1);
    let state_io = refusal("state_io", r#"{ "step": 6, "uncertain": false }"#, true);
    let conflict = refusal("state_conflict", r#""missing""#, true);
    for (input, expect, valid) in [
        (&import, &publication, true),
        (&import, &state_io, true),
        (&import, &conflict, true),
        (&import, &reading, false),
        (&read, &reading, true),
        (&read, &conflict, true),
        (&read, &publication, false),
        (&read, &state_io, false),
    ] {
        assert_eq!(
            operation_accepts("state/tree:pair", &pair(input.clone(), expect)),
            valid,
            "{input} {expect}"
        );
        // Each side alone is accepted by its own schema.
        assert!(operation_accepts("state/tree:input", input));
        assert!(operation_accepts("state/tree:expect", expect));
    }
}

/// The definitions whose properties name `file` and that are no byte
/// input, each reviewed: the clear file a vector names with its schema,
/// the file a twin's change edits, the clear file that holds a derived
/// literal, and a part of a derivation read from a file. Each is a member
/// of the vector outside its input, its steps and its tree, and names a
/// path, never the bytes a runner hands an operation.
const NOT_BYTE_INPUTS: [&str; 4] = [
    "urn:equipage:conformance:vector:1/$defs/change/oneOf/0",
    "urn:equipage:conformance:vector:1/$defs/clear_file",
    "urn:equipage:conformance:vector:1/$defs/derived",
    "urn:equipage:conformance:vector:1/$defs/part_reference/oneOf/1",
];

/// Every definition of the vector format, the shared definitions of the
/// host operations and the operation schemas whose properties name `b64u`,
/// `assemble`, `file` or `repeat`, whatever their constraints, is one of the
/// definitions the lint marks (`lint::BYTES_DEFINITIONS`), so that every
/// byte input reaches the one search of byte inputs; or one of the
/// reviewed definitions of [`NOT_BYTE_INPUTS`], members of the vector
/// outside its input, steps and tree that name a file of `conformance/` by
/// its path. A definition written again with a byte form, under any
/// pattern, is red here.
#[test]
fn every_definition_that_holds_a_byte_form_is_one_the_lint_marks() {
    fn walk(value: &Json, at: &str, found: &mut Vec<String>) {
        match value {
            Json::Object(members) => {
                if let Some(properties) = value.get("properties").and_then(Json::as_object) {
                    let names: Vec<&str> =
                        properties.iter().map(|(name, _)| name.as_str()).collect();
                    if ["b64u", "assemble", "file", "repeat"]
                        .iter()
                        .any(|form| names.contains(form))
                    {
                        found.push(at.to_string());
                    }
                }
                for (name, member) in members {
                    walk(member, &format!("{at}/{name}"), found);
                }
            }
            Json::Array(items) => {
                for (position, item) in items.iter().enumerate() {
                    walk(item, &format!("{at}/{position}"), found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    let mut directories = vec![repository().join("conformance/format")];
    let mut read = 0;
    while let Some(dir) = directories.pop() {
        for entry in fs::read_dir(&dir).expect("a directory of the format") {
            let path = entry.expect("an entry").path();
            let name = path.to_string_lossy().into_owned();
            if path.is_dir() {
                if !name.ends_with("/fixtures") && !name.ends_with("/templates") {
                    directories.push(path);
                }
            } else if name.ends_with("vector.schema.json")
                || name.ends_with("host-operations.schema.json")
                || name.contains("/operations/") && name.ends_with(".schema.json")
            {
                read += 1;
                let document = read_file(&path, Role::Schema).expect("a schema");
                let id = document
                    .get("$id")
                    .and_then(Json::as_str)
                    .expect("an id")
                    .to_string();
                walk(&document, &id, &mut found);
            }
        }
    }
    assert!(read > 30, "the schemas are read: {read}");
    found.sort();
    for place in NOT_BYTE_INPUTS {
        assert!(found.iter().any(|at| at == place), "stale: {place}");
    }
    found.retain(|at| !NOT_BYTE_INPUTS.contains(&at.as_str()));
    assert_eq!(
        found,
        [
            "urn:equipage:conformance:vector:1/$defs/assembled",
            "urn:equipage:conformance:vector:1/$defs/b64u",
            "urn:equipage:conformance:vector:1/$defs/bytes/oneOf/3",
            "urn:equipage:conformance:vector:1/$defs/repeated",
            "urn:equipage:conformance:vector:1/$defs/tree_content/oneOf/1",
            "urn:equipage:conformance:vector:1/$defs/tree_content/oneOf/3",
        ],
        "a definition holds a byte form outside the marked definitions"
    );
    // The definitions found are the marked ones, or a branch of one.
    for place in &found {
        let definition = place.split("/oneOf/").next().expect("a place");
        let marked = definition.replacen("/$defs/", "#/$defs/", 1);
        assert!(
            equipage_conformance::lint::BYTES_DEFINITIONS.contains(&marked.as_str()),
            "{place}"
        );
    }
}

/// The spaces of a padded generation file are bounded as an expanded
/// `repeat` is: a runner allocates no more for one file.
#[test]
fn the_ceiling_of_a_padding_is_the_one_of_a_repeat() {
    let document = read_file(
        &repository().join("conformance/format/vector.schema.json"),
        Role::Schema,
    )
    .expect("the vector schema reads");
    let ceiling = document
        .pointer("/$defs/tree_content/oneOf/3/properties/padding/maximum")
        .and_then(Json::as_integer)
        .expect("a ceiling");
    assert_eq!(
        i128::from(ceiling),
        equipage_conformance::lint::REPEAT_MAX_BYTES
    );
}

/// Every contract schema of a document is one that judges an object at its
/// root, the scalars' definitions alone judge none, and neither does a
/// root keyword an object ignores, nor a `oneOf` with a branch that is no
/// object (lint rule 9 on the schema of a carried file).
#[test]
fn the_contract_schemas_of_documents_judge_an_object_at_their_root() {
    use equipage_conformance::lint::judges_at_its_root;
    let registry = registry();
    for name in SCHEMAS {
        let document = registry
            .document(&format!("urn:equipage:contract:{name}:1"))
            .unwrap_or_else(|| panic!("{name} is loaded"));
        assert_eq!(judges_at_its_root(document), name != "scalars", "{name}");
    }
    let parse = |text: &str| {
        equipage_conformance::reader::parse_bytes(text.as_bytes(), Role::Schema).expect("JSON")
    };
    let object = r#"{ "type": "object", "additionalProperties": false, "properties": {} }"#;
    assert!(judges_at_its_root(&parse(object)));
    assert!(judges_at_its_root(&parse(&format!(
        r#"{{ "oneOf": [{object}, {object}] }}"#
    ))));
    for text in [
        r#"{ "$id": "urn:equipage:contract:noop:1", "minLength": 0 }"#.to_string(),
        r#"{ "type": "object", "properties": {} }"#.to_string(),
        r#"{ "type": "object", "additionalProperties": false }"#.to_string(),
        format!(r#"{{ "oneOf": [{object}, {{ "type": "string" }}] }}"#),
        r#"{ "oneOf": [] }"#.to_string(),
    ] {
        assert!(!judges_at_its_root(&parse(&text)), "{text}");
    }
}

// The command surface `equipage.cli/1` and the test surface
// `equipage.cli-test/1` (#52).

/// A schema less its comments, its identifier and its definitions, each
/// reference local to `base` written absolute: what two schemas compare on
/// when one restates the other's members.
fn restated(schema: &Json, base: &str) -> Json {
    match schema {
        Json::Object(members) => Json::Object(
            members
                .iter()
                .filter(|(key, _)| !matches!(key.as_str(), "$comment" | "$id" | "$defs"))
                .map(|(key, value)| match (key.as_str(), value) {
                    ("$ref", Json::String(reference)) if reference.starts_with('#') => {
                        (key.clone(), Json::String(format!("{base}{reference}")))
                    }
                    _ => (key.clone(), restated(value, base)),
                })
                .collect(),
        ),
        Json::Array(items) => Json::Array(items.iter().map(|item| restated(item, base)).collect()),
        other => other.clone(),
    }
}

/// The schema less the members `names`, from its `properties` and its
/// `required`.
fn less_members(schema: &Json, names: &[&str]) -> Json {
    let Json::Object(members) = schema else {
        panic!("a schema object");
    };
    Json::Object(
        members
            .iter()
            .map(|(key, value)| match (key.as_str(), value) {
                ("properties", Json::Object(properties)) => (
                    key.clone(),
                    Json::Object(
                        properties
                            .iter()
                            .filter(|(name, _)| !names.contains(&name.as_str()))
                            .cloned()
                            .collect(),
                    ),
                ),
                ("required", Json::Array(items)) => (
                    key.clone(),
                    Json::Array(
                        items
                            .iter()
                            .filter(|item| !item.as_str().is_some_and(|name| names.contains(&name)))
                            .cloned()
                            .collect(),
                    ),
                ),
                _ => (key.clone(), value.clone()),
            })
            .collect(),
    )
}

/// The document of `equipage.cli/1` whose `outcome` is `word`, judged by
/// its own `const` or by the `const` of a branch of its own `oneOf`.
fn cli_document<'a>(cli: &'a Json, word: &str) -> &'a Json {
    let outcome_of = |branch: &Json| {
        branch
            .pointer("/properties/outcome/const")
            .and_then(Json::as_str)
            .map(str::to_string)
    };
    let found: Vec<&Json> = cli
        .get("oneOf")
        .and_then(Json::as_array)
        .expect("the documents")
        .iter()
        .filter(|document| {
            outcome_of(document).as_deref() == Some(word)
                || document
                    .get("oneOf")
                    .and_then(Json::as_array)
                    .is_some_and(|forms| {
                        forms
                            .iter()
                            .any(|form| outcome_of(form).as_deref() == Some(word))
                    })
        })
        .collect();
    assert_eq!(found.len(), 1, "one document answers `{word}`");
    found[0]
}

/// Each document of an answer is that answer plus its envelope, member for
/// member (P1 of #42): its members restated as references, the forms of
/// its `oneOf` the answer's, and only `schema`, `outcome` and, for
/// `org admit`, `entry` beside them.
#[test]
fn each_document_of_an_answer_is_the_answer_plus_its_envelope() {
    let registry = registry();
    let cli = registry
        .document("urn:equipage:contract:cli:1")
        .expect("the command surface");
    for (word, answer, envelope) in [
        ("published", "publication-answer", &[][..]),
        ("list", "list-answer", &["outcome"][..]),
        ("status", "read-answer", &["outcome"][..]),
        ("checked", "admission-answer", &["outcome", "entry"][..]),
    ] {
        let id = format!("urn:equipage:contract:{answer}:1");
        let answer_schema = registry.document(&id).expect("the answer");
        let document = less_members(&restated(cli_document(cli, word), &id), envelope);
        let expected = restated(answer_schema, &id);
        assert!(
            document.same(&expected),
            "the document of `{word}` is not `{answer}` plus its envelope:\n{document:?}\n{expected:?}"
        );
    }
    let entry = cli_document(cli, "checked")
        .pointer("/properties/entry/$ref")
        .and_then(Json::as_str);
    assert_eq!(entry, Some("urn:equipage:contract:consent:1"));
    let applied = cli_document(cli, "applied");
    assert_eq!(
        applied
            .pointer("/properties/applied/$ref")
            .and_then(Json::as_str),
        Some("urn:equipage:contract:applied-record:1")
    );
    assert_eq!(
        applied.get("required"),
        Some(&Json::Array(vec![
            Json::String("outcome".to_string()),
            Json::String("applied".to_string())
        ]))
    );
}

/// The outcomes of the documents are the words of `cli_outcome`, each
/// once, and the import's are the publication's own.
#[test]
fn the_outcomes_of_the_documents_are_the_words_of_cli_outcome() {
    use equipage_contract::vocab::{CliOutcome, PublicationOutcome};
    let registry = registry();
    let cli = registry
        .document("urn:equipage:contract:cli:1")
        .expect("the command surface");
    let mut words = Vec::new();
    for document in cli
        .get("oneOf")
        .and_then(Json::as_array)
        .expect("documents")
    {
        let forms: Vec<&Json> = match document.pointer("/properties/outcome/const") {
            Some(_) => vec![document],
            None => document
                .get("oneOf")
                .and_then(Json::as_array)
                .expect("the forms that judge the outcome")
                .iter()
                .collect(),
        };
        for form in forms {
            if let Some(word) = form
                .pointer("/properties/outcome/const")
                .and_then(Json::as_str)
            {
                words.push(word.to_string());
            }
        }
    }
    assert_eq!(words, CliOutcome::WORDS);
    for word in PublicationOutcome::WORDS {
        assert!(words.iter().any(|found| found == word), "{word}");
    }
}

/// A release build announces the kind of the root it pins, pilot or
/// production (record 0005, section 5): `test` is the test surface's
/// alone, and the version document of the test surface holds the floor.
#[test]
fn the_release_version_announces_pilot_or_production_and_the_test_version_test() {
    use equipage_contract::vocab::RootKind;
    let registry = registry();
    let cli = registry
        .document("urn:equipage:contract:cli:1")
        .expect("the command surface");
    let release: Vec<&str> = cli_document(cli, "version")
        .pointer("/properties/root/enum")
        .and_then(Json::as_array)
        .expect("the kinds of a release root")
        .iter()
        .filter_map(Json::as_str)
        .collect();
    let expected: Vec<&str> = RootKind::WORDS
        .iter()
        .copied()
        .filter(|word| *word != RootKind::Test.as_str())
        .collect();
    assert_eq!(release, expected);
    let test = registry
        .document("urn:equipage:contract:cli-test:1")
        .expect("the test surface");
    assert_eq!(
        test.pointer("/properties/root/const")
            .and_then(Json::as_str),
        Some(RootKind::Test.as_str())
    );
    assert!(test.pointer("/properties/snapshot_not_before").is_some());
    assert!(
        cli_document(cli, "version")
            .pointer("/properties/snapshot_not_before")
            .is_none()
    );
}

/// The option names of a grammar: every `name` of the `options` of each
/// form.
fn option_names(invocation: &Json) -> Vec<String> {
    let mut names = Vec::new();
    for form in invocation
        .get("oneOf")
        .and_then(Json::as_array)
        .expect("forms")
    {
        for option in form
            .pointer("/properties/options/const")
            .and_then(Json::as_array)
            .expect("the options of a form")
        {
            let name = option.get("name").and_then(Json::as_str).expect("a name");
            if !names.iter().any(|known| known == name) {
                names.push(name.to_string());
            }
        }
    }
    names
}

/// The release grammar, whole: each form's verb, operand and options, each
/// option with its name, the grammar of its value and its presence, in
/// the order written (record 0001, section 3, rule 2, as amended on
/// 2026-12-26; decisions 13 and 14 of #42). A form that gains, loses,
/// retypes or reorders anything is red here.
#[test]
fn the_release_grammar_is_pinned_whole() {
    let registry = registry();
    let invocation = registry
        .document("urn:equipage:contract:cli:1")
        .and_then(|cli| cli.pointer("/$defs/invocation"))
        .expect("the release grammar");
    let forms: Vec<Json> = invocation
        .get("oneOf")
        .and_then(Json::as_array)
        .expect("forms")
        .iter()
        .map(|form| {
            let member = |name: &str| {
                form.pointer(&format!("/properties/{name}/const"))
                    .cloned()
                    .unwrap_or_else(|| panic!("a form without `{name}`"))
            };
            Json::Object(vec![
                ("verb".to_string(), member("verb")),
                ("operand".to_string(), member("operand")),
                ("options".to_string(), member("options")),
            ])
        })
        .collect();
    let descriptor = |presence: &str| {
        format!(
            r#"{{ "name": "--applied-record-fd", "value": "descriptor", "presence": "{presence}" }}"#
        )
    };
    let pinned = format!(
        r#"[
  {{ "verb": "org import", "operand": "-", "options": [{optional}] }},
  {{ "verb": "org list", "operand": null, "options": [] }},
  {{ "verb": "org status", "operand": "<org-id>", "options": [{optional}] }},
  {{ "verb": "resolve", "operand": "<org-id>", "options": [] }},
  {{ "verb": "org admit", "operand": "<resource>", "options": [{required}] }},
  {{ "verb": "org apply", "operand": "<org-id>", "options": [
    {{ "name": "--delegation-version", "value": "integer", "presence": "required" }},
    {{ "name": "--profile-version", "value": "integer", "presence": "required" }},
    {{ "name": "--snapshot-version", "value": "integer", "presence": "required" }},
    {{ "name": "--delegation-sha384", "value": "digest", "presence": "required" }},
    {{ "name": "--profile-sha384", "value": "digest", "presence": "required" }},
    {{ "name": "--snapshot-sha384", "value": "digest", "presence": "required" }},
    {optional}
  ] }},
  {{ "verb": "version", "operand": null, "options": [
    {{ "name": "--json", "value": null, "presence": "required" }}
  ] }}
]"#,
        optional = descriptor("optional"),
        required = descriptor("required"),
    );
    let pinned = parse_bytes(pinned.as_bytes(), Role::Payload).expect("the pinned grammar");
    let found = Json::Array(forms);
    assert!(found.same(&pinned), "{found:?}");
}

/// The kinds of document a refusal of the command surface names, in the
/// document and in the expectation of `cli.surface`: the words of
/// `document_kind` but `release`. The release manifest is a later
/// record's (record 0002, rules 3.5 and 8.6, and its Consequences): the
/// surface frozen for the first slice has no verb that verifies one.
#[test]
fn the_document_of_a_refusal_of_the_surface_is_every_kind_but_release() {
    use equipage_contract::vocab::DocumentKind;
    let expected: Vec<&str> = DocumentKind::WORDS
        .iter()
        .copied()
        .filter(|word| *word != DocumentKind::Release.as_str())
        .collect();
    assert_eq!(expected.len(), DocumentKind::WORDS.len() - 1);
    let words = |schema: &Json, pointer: &str| -> Vec<String> {
        schema
            .pointer(pointer)
            .and_then(Json::as_array)
            .unwrap_or_else(|| panic!("{pointer}: the kinds"))
            .iter()
            .map(|word| word.as_str().expect("a word").to_string())
            .collect()
    };
    let registry = format_registry();
    let cli = registry
        .document("urn:equipage:contract:cli:1")
        .expect("the command surface");
    assert_eq!(
        words(
            cli_document(cli, "refused"),
            "/properties/document/oneOf/1/enum"
        ),
        expected
    );
    let expect = registry
        .document("urn:equipage:conformance:operation:cli.surface:expect")
        .expect("the expectation of cli.surface");
    assert_eq!(
        words(expect, "/oneOf/0/properties/document/oneOf/1/enum"),
        expected
    );
}

/// Every schema document of the format and of the contract crate, by its
/// `$id`.
fn every_schema() -> Vec<(String, Json)> {
    let mut found = Vec::new();
    let mut directories = vec![
        repository().join("conformance/format"),
        repository().join("crates/equipage-contract/schemas"),
    ];
    while let Some(dir) = directories.pop() {
        for entry in fs::read_dir(&dir).expect("a directory of schemas") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                directories.push(path);
            } else if path.to_string_lossy().ends_with(".schema.json") {
                let document = read_file(&path, Role::Schema).expect("a schema");
                let id = document
                    .get("$id")
                    .and_then(Json::as_str)
                    .expect("an $id")
                    .to_string();
                found.push((id, document));
            }
        }
    }
    found.sort_by(|left, right| left.0.cmp(&right.0));
    found
}

/// Every member named `detail` of an object's `properties`, by its
/// pointer, with its whole schema: its branches, a `pattern` written
/// directly and a `$ref` are judged by the schema itself.
fn detail_members<'a>(at: &str, schema: &'a Json, out: &mut Vec<(String, &'a Json)>) {
    match schema {
        Json::Object(members) => {
            for (name, value) in members {
                let here = format!("{at}/{name}");
                if name == "detail" && at.ends_with("/properties") {
                    out.push((here.clone(), value));
                }
                detail_members(&here, value, out);
            }
        }
        Json::Array(items) => {
            for (position, item) in items.iter().enumerate() {
                detail_members(&format!("{at}/{position}"), item, out);
            }
        }
        _ => {}
    }
}

/// Every word a refusal's detail can be, each word of each vocabulary a
/// code's detail takes (`DetailShape::Word`), `x5t#S256` among them, is
/// admitted by the whole schema of every member `detail` of the format and
/// contract schemas that holds a refusal's detail, whatever its shape (a
/// `pattern` in a branch or written directly, or behind a `$ref`), so that
/// no expectation or document refuses a refusal the core writes. Every
/// member `detail` is pinned, those that hold no refusal's detail apart: a
/// schema that adds one is read here.
#[test]
fn every_detail_word_pattern_admits_every_word_of_the_detail_vocabularies() {
    use equipage_contract::code::ErrorCode;
    use equipage_contract::detail::DetailShape;
    // The members `detail` that hold no refusal's detail: the consent a
    // check of consent.cover answers.
    const NO_REFUSAL: [&str; 1] =
        ["urn:equipage:conformance:operation:consent.cover:expect#/oneOf/1/properties/detail"];
    let words: BTreeSet<&str> = ErrorCode::ALL
        .iter()
        .filter_map(|code| match code.entry().detail {
            Some(DetailShape::Word(vocabulary)) => Some(vocabulary.entry().words),
            _ => None,
        })
        .flatten()
        .copied()
        .collect();
    assert!(words.contains("x5t#S256"), "a word with a capital letter");
    let registry = format_registry();
    let mut sites = Vec::new();
    let mut refused = Vec::new();
    for (id, document) in every_schema() {
        let mut found = Vec::new();
        detail_members("", &document, &mut found);
        for (at, member) in found {
            let site = format!("{id}#{at}");
            sites.push(site.clone());
            if NO_REFUSAL.contains(&site.as_str()) {
                continue;
            }
            for word in &words {
                let failures = registry
                    .validate_value(
                        &id,
                        member,
                        &Json::String((*word).to_string()),
                        Context::default(),
                    )
                    .expect("the member judges");
                if !failures.is_empty() {
                    refused.push(format!("{site}: `{word}`"));
                }
            }
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
    assert_eq!(
        sites,
        [
            "urn:equipage:conformance:coverage:1#/$defs/pair/properties/detail",
            "urn:equipage:conformance:host-operations:1#/$defs/refusal/properties/detail",
            "urn:equipage:conformance:host-operations:1#/$defs/state_refusal/properties/detail",
            "urn:equipage:conformance:host-operations:1#/$defs/publication_refusal/properties/detail",
            "urn:equipage:conformance:operation:bind:expect#/oneOf/1/properties/detail",
            "urn:equipage:conformance:operation:cli.surface:expect#/oneOf/0/properties/detail",
            "urn:equipage:conformance:operation:consent.cover:expect#/oneOf/1/properties/detail",
            "urn:equipage:conformance:operation:resolve:expect#/oneOf/0/properties/detail",
            "urn:equipage:conformance:operation:verify/bundle:expect#/oneOf/0/properties/detail",
            "urn:equipage:conformance:operation:verify/table:expect#/oneOf/0/properties/detail",
            "urn:equipage:contract:cli:1#/oneOf/6/properties/detail",
            "urn:equipage:contract:list-answer:1#/$defs/refusal/properties/detail",
        ]
    );
}

/// The release grammar lists the surface, and no option of it names an
/// input a release build refuses (record 0002, Verification row "No way
/// past a refusal"; record 0005, section 5): the seven verbs, the descriptor
/// of the applied record, `--json`, and the six members of the position.
#[test]
fn the_release_grammar_names_no_input_a_release_build_refuses() {
    let registry = registry();
    let invocation = registry
        .document("urn:equipage:contract:cli:1")
        .and_then(|cli| cli.pointer("/$defs/invocation"))
        .expect("the release grammar");
    let verbs: Vec<&str> = invocation
        .get("oneOf")
        .and_then(Json::as_array)
        .expect("forms")
        .iter()
        .filter_map(|form| {
            form.pointer("/properties/verb/const")
                .and_then(Json::as_str)
        })
        .collect();
    assert_eq!(
        verbs,
        [
            "org import",
            "org list",
            "org status",
            "resolve",
            "org admit",
            "org apply",
            "version"
        ]
    );
    let names = option_names(invocation);
    assert_eq!(
        names,
        [
            "--applied-record-fd",
            "--delegation-version",
            "--profile-version",
            "--snapshot-version",
            "--delegation-sha384",
            "--profile-sha384",
            "--snapshot-sha384",
            "--json"
        ]
    );
    for name in &names {
        for refused in [
            "root",
            "time",
            "clock",
            "threshold",
            "algorithm",
            "accept",
            "trust",
            "tier",
            "identity",
            "state",
            "dir",
            "key",
            "consent",
            "program",
            "path",
            "file",
        ] {
            assert!(
                !name.split('-').any(|word| word == refused),
                "`{name}` names `{refused}`, an input a release build refuses"
            );
        }
    }
}

/// The grammar of the test binary is the release grammar after one option,
/// the time, and nothing else (decisions 20 and 23 of #42).
#[test]
fn the_test_grammar_is_the_release_grammar_after_the_time_option() {
    let registry = registry();
    let invocation = registry
        .document("urn:equipage:contract:cli-test:1")
        .and_then(|test| test.pointer("/$defs/invocation"))
        .expect("the test grammar");
    assert_eq!(
        invocation
            .pointer("/properties/release/$ref")
            .and_then(Json::as_str),
        Some("urn:equipage:contract:cli:1#/$defs/invocation")
    );
    let names: Vec<&str> = invocation
        .get("properties")
        .and_then(Json::as_object)
        .expect("members")
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(names, ["time_option", "release"]);
    let option = invocation
        .pointer("/properties/time_option/const")
        .expect("the time option");
    let pinned = parse_bytes(
        br#"{ "name": "--test-time", "value": "time", "presence": "optional" }"#,
        Role::Payload,
    )
    .expect("the pinned option");
    assert!(option.same(&pinned), "{option:?}");
    let release = registry
        .document("urn:equipage:contract:cli:1")
        .and_then(|cli| cli.pointer("/$defs/invocation"))
        .expect("the release grammar");
    assert!(
        !option_names(release)
            .iter()
            .any(|name| name == "--test-time")
    );
}

/// The input of `cli.surface` holds an argument list, an optional time,
/// standard input as bytes and the descriptors the binary inherits, each
/// a number of 3 or more holding a record's bytes or closed; its
/// expectation is a refusal, an answer's outcome or the test version
/// document.
#[test]
fn the_input_and_expectation_of_cli_surface_hold_their_shape() {
    let input = |text: &str| operation_accepts("cli.surface:input", text);
    for accepted in [
        r#"{ "arguments": [] }"#,
        r#"{ "arguments": ["org", "status", ""], "time": "2026-11-15T00:00:00Z" }"#,
        r#"{ "arguments": ["org", "import", "-"], "stdin": { "b64u": "bm90IGpzb24" } }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": 3, "applied": { "file": "payloads/applied/foreign-root.json" } }, { "fd": 4, "closed": true }] }"#,
        r#"{ "arguments": ["a b"] }"#,
        r#"{ "arguments": ["~"] }"#,
    ] {
        assert!(input(accepted), "{accepted}");
    }
    for refused in [
        r#"{ }"#,
        r#"{ "arguments": ["\u0007"] }"#,
        r#"{ "arguments": ["x"], "descriptors": [] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": 2, "closed": true }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": 1, "applied": { "b64u": "" } }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": 3, "closed": false }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": 3 }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": 3, "closed": true, "applied": { "b64u": "" } }] }"#,
        r#"{ "arguments": ["x"], "time": "2026-11-15" }"#,
        r#"{ "arguments": ["x"], "environment": {} }"#,
        r#"{ "arguments": "version" }"#,
        r#"{ "arguments": [3] }"#,
        r#"{ "arguments": ["x"], "stdin": "x" }"#,
        r#"{ "arguments": ["x"], "descriptors": {} }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": 2, "applied": { "b64u": "" } }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": "3", "applied": { "b64u": "" } }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "applied": { "b64u": "" } }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "closed": true }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": "3", "closed": true }] }"#,
        r#"{ "arguments": ["x"], "descriptors": [{ "fd": 3, "applied": "x" }] }"#,
    ] {
        assert!(!input(refused), "{refused}");
    }
    let expect = |text: &str| operation_accepts("cli.surface:expect", text);
    let digest = "72a5db4f7547ff202236a5fcafc59305b2498f1eeb7579061e4e1e68ae2dd9d728309f2f12c8a0b5be04c5bef1783615";
    for accepted in [
        r#"{ "outcome": "refused", "code": "usage_invalid", "document": null, "signer": null, "detail": null }"#.to_string(),
        r#"{ "outcome": "refused", "code": "document_invalid", "document": "root", "signer": null, "detail": null }"#.to_string(),
        r#"{ "outcome": "refused", "code": "header_member_forbidden", "document": "profile", "signer": null, "detail": "x5t#S256" }"#.to_string(),
        r#"{ "outcome": "refused", "code": "signature_invalid", "document": "delegation", "signer": "org-a-signer-2", "detail": null }"#.to_string(),
        r#"{ "outcome": "status" }"#.to_string(),
        r#"{ "outcome": "resolved" }"#.to_string(),
        r#"{ "outcome": "published" }"#.to_string(),
        r#"{ "outcome": "checked" }"#.to_string(),
        r#"{ "outcome": "applied" }"#.to_string(),
        format!(r#"{{ "outcome": "version", "root": "test", "root_fingerprint": "{digest}", "snapshot_not_before": "2026-11-01T00:00:00Z" }}"#),
    ] {
        assert!(expect(&accepted), "{accepted}");
    }
    for refused in [
        r#"{ "outcome": "refused", "code": "usage_invalid", "document": null, "signer": null }"#
            .to_string(),
        r#"{ "outcome": "refused", "code": "document_invalid", "document": "release", "signer": null, "detail": null }"#.to_string(),
        r#"{ "outcome": "refused", "code": "usage_invalid", "document": null, "detail": null }"#.to_string(),
        r#"{ "outcome": "refused", "code": "usage_invalid", "signer": null, "detail": null }"#.to_string(),
        r#"{ "outcome": "refused", "document": null, "signer": null, "detail": null }"#.to_string(),
        r#"{ "outcome": "refused", "code": "Usage-Invalid", "document": null, "signer": null, "detail": null }"#.to_string(),
        r#"{ "outcome": "refused", "code": "signature_invalid", "document": "delegation", "signer": "Org Signer", "detail": null }"#.to_string(),
        r#"{ "outcome": "refused", "code": "header_member_forbidden", "document": "profile", "signer": null, "detail": "x5t S256" }"#.to_string(),
        r#"{ "outcome": "rejected", "code": "usage_invalid", "document": null, "signer": null, "detail": null }"#.to_string(),
        r#"{ "outcome": "version" }"#.to_string(),
        r#"{ "outcome": "status", "read": "absent" }"#.to_string(),
        format!(
            r#"{{ "outcome": "version", "root": "pilot", "root_fingerprint": "{digest}", "snapshot_not_before": "2026-11-01T00:00:00Z" }}"#
        ),
        format!(r#"{{ "outcome": "version", "root": "test", "root_fingerprint": "{digest}" }}"#),
        r#"{ "outcome": "version", "root": "test", "snapshot_not_before": "2026-11-01T00:00:00Z" }"#.to_string(),
        format!(r#"{{ "outcome": "version", "root": "test", "root_fingerprint": "{}", "snapshot_not_before": "2026-11-01T00:00:00Z" }}"#, &digest[1..]),
        format!(r#"{{ "outcome": "version", "root": "test", "root_fingerprint": "{digest}", "snapshot_not_before": "2026-11-01" }}"#),
    ] {
        assert!(!expect(&refused), "{refused}");
    }
}
