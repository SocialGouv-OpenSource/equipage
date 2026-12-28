//! Resolve the generated segments of the committed recipes, not names tied
//! to a particular run of the generator.

use equipage_conformance::reader::{Role, read_file};
use equipage_conformance::value::Json;
use std::fs;
use std::path::Path;

fn recipe(id: &str) -> Json {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../conformance/recipes/{id}.json"));
    read_file(&file, Role::Recipe).expect("a committed recipe")
}

fn segment<'a>(entry: &'a Json, role: &str) -> &'a str {
    let path = entry
        .pointer(&format!("/{role}/segment"))
        .and_then(Json::as_str)
        .expect("a segment");
    let digest = path
        .strip_prefix(&format!("segments/{role}/"))
        .and_then(|name| name.strip_suffix(".b64u"))
        .expect("a generated segment of the declared role");
    assert!(
        digest.len() == 96
            && digest
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "{path}"
    );
    path
}

pub fn for_signer(id: &str, signer: &str, alg: &str, role: &str) -> String {
    let recipe = recipe(id);
    let entries = recipe
        .pointer("/fill/signatures")
        .and_then(Json::as_array)
        .expect("an envelope");
    let mut matching = entries.iter().filter(|entry| {
        entry
            .pointer("/signature/key/signer")
            .and_then(Json::as_str)
            == Some(signer)
            && entry.pointer("/signature/alg").and_then(Json::as_str) == Some(alg)
    });
    let entry = matching
        .next()
        .expect("a signature of this signer and algorithm");
    assert!(matching.next().is_none(), "ambiguous entry in {id}");
    segment(entry, role).to_string()
}

pub fn golden(half: &str, role: &str) -> String {
    for_signer(
        "golden/envelope",
        "org-a-signer-1",
        &half.to_ascii_uppercase(),
        role,
    )
}

/// Only the referenced files belong in the miniature: the lint rejects orphans.
pub fn copy_into(root: &Path, id: &str) {
    let recipe = recipe(id);
    for entry in recipe
        .pointer("/fill/signatures")
        .and_then(Json::as_array)
        .expect("an envelope")
    {
        for role in ["protected", "signature"] {
            let path = segment(entry, role);
            let target = root.join("conformance").join(path);
            fs::create_dir_all(target.parent().expect("a role")).expect("a role directory");
            fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../conformance")
                    .join(path),
                target,
            )
            .expect("a committed segment");
        }
    }
}
