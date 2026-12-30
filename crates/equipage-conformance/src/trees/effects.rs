//! Rule 9 compares the effects declared for one execution (0006 §7).
//! It neither decides the outcome nor computes a successor trust state.
//! Under HOME, step 2 also creates what is missing of the path of the base.

use std::collections::BTreeMap;
use std::path::Path;

use super::{GENERATION_TEMPLATE, RULE_CONSISTENCY};
use crate::lint::Outcome;
use crate::recipes::{Library, clear_view};
use crate::report::Violation;
use crate::value::Json;

type Tree<'a> = BTreeMap<(&'a str, &'a str), &'a Json>;

fn by_key(entries: &[Json]) -> Tree<'_> {
    entries
        .iter()
        .filter_map(|entry| {
            Some((
                (entry.get("root")?.as_str()?, entry.get("path")?.as_str()?),
                entry,
            ))
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Effect {
    Preserve,
    Directories,
    Lock,
    Refusal,
    LockedRefusal,
    Unchanged,
    Write,
    Rename,
    Visible,
}

/// The path of the base under HOME (0006 section 2 point 1), from the top.
const BASE_UNDER_HOME: [&str; 2] = [".local", ".local/state"];

/// Only a pair at or above its own snapshot floor excludes the unlocked
/// read of 0006 §7.1. Opaque inputs cannot establish that fact.
fn excludes_pre_read(library: &Library, dir: &Path, incoming: Option<&Json>) -> Option<bool> {
    let built = library.build(dir, incoming?.get("assemble")?.as_str()?);
    let payload = |pointer: &str| {
        let slot = built
            .slots
            .iter()
            .find(|s| s.pointer == pointer && s.role == crate::recipes::SlotRole::Payload)?;
        let bytes = crate::recipes::value_of_segment(&slot.bytes)?;
        crate::reader::parse_bytes(&bytes, crate::reader::Role::Payload).ok()
    };
    let delegation = payload("/delegation/payload")?
        .get("version")?
        .as_integer()?;
    let profile = payload("/profile/payload")?.get("version")?.as_integer()?;
    let snapshot = payload("/snapshot/payload")?;
    let floor = snapshot.get("floor")?;
    Some(
        (delegation, profile)
            >= (
                floor.get("delegation")?.as_integer()?,
                floor.get("profile")?.as_integer()?,
            ),
    )
}

impl Effect {
    fn declared(
        effect: &Json,
        stored: bool,
        expect: &Json,
        read_requires_lock: impl Fn() -> bool,
    ) -> Result<Self, &'static str> {
        match effect.get("outcome").and_then(Json::as_str) {
            Some("published") => Ok(Self::Visible),
            Some("unchanged") => Ok(Self::Unchanged),
            Some("refused") => match effect.get("code").and_then(Json::as_str) {
                Some("state_io") => {
                    let step = effect.pointer("/detail/step").and_then(Json::as_integer);
                    if effect.pointer("/detail/uncertain") != Some(&Json::Bool(step == Some(8))) {
                        return Err("/detail/uncertain: true exactly at step 8");
                    }
                    match step {
                        Some(2) => Ok(Self::Directories),
                        Some(3) => Ok(Self::Lock),
                        Some(6) => Ok(Self::Write),
                        Some(7) => Ok(Self::Rename),
                        Some(8) => Ok(Self::Visible),
                        _ => Err("/detail/step: expected 2, 3, 6, 7 or 8"),
                    }
                }
                Some("state_corrupt" | "state_format_unsupported")
                    if stored && !read_requires_lock() =>
                {
                    Ok(Self::Refusal)
                }
                Some(
                    "state_locked"
                    | "state_lock_unsupported"
                    | "state_format_unsupported"
                    | "state_corrupt"
                    | "state_conflict"
                    | "version_fork"
                    | "rollback",
                ) => Ok(Self::LockedRefusal),
                Some("state_dir_untrusted") => Ok(Self::Refusal),
                // Step 4 can return the stored bundle's own verification code
                // (0006 §6.4). Step 1 alone cannot leave any artefact.
                Some(
                    "bundle_invalid"
                    | "root_mismatch"
                    | "envelope_invalid"
                    | "header_unprotected"
                    | "header_member_forbidden"
                    | "header_member_invalid"
                    | "document_too_large"
                    | "typ_mismatch"
                    | "alg_unsupported"
                    | "kid_unknown"
                    | "alg_key_mismatch"
                    | "signature_duplicate"
                    | "signer_incomplete"
                    | "signature_invalid"
                    | "threshold_not_met"
                    | "signer_table_invalid"
                    | "document_invalid"
                    | "chain_mismatch"
                    | "host_not_delegated"
                    | "byte_order_mark"
                    | "encoding_invalid"
                    | "json_invalid"
                    | "json_trailing_bytes"
                    | "json_duplicate_name"
                    | "profile_invalid"
                    | "schema_unsupported"
                    | "must_understand_unknown"
                    | "enforced_key_unknown"
                    | "endpoint_invalid"
                    | "endpoint_not_canonical"
                    | "host_not_listed",
                ) if stored => match expect.get("outcome").and_then(Json::as_str) {
                    // A successful incoming check rules out a step 1 verification error.
                    Some("authentic" | "bound") if read_requires_lock() => Ok(Self::LockedRefusal),
                    _ => Ok(Self::Refusal),
                },
                _ => Ok(Self::Preserve),
            },
            _ => Ok(Self::Preserve),
        }
    }
}

fn compatible(entry: &Json, kind: &str) -> bool {
    entry.get("type").and_then(Json::as_str) == Some(kind)
        && entry
            .get("mode")
            .and_then(Json::as_str)
            .and_then(|mode| u16::from_str_radix(mode, 8).ok())
            .is_some_and(|mode| mode & 0o022 == 0)
}

/// Every change starts forbidden. Only the exact keys and directions of
/// change allowed in the declared phase leave the preservation comparison.
struct Transition<'a> {
    before: Tree<'a>,
    after: Tree<'a>,
    allowed: Vec<String>,
    root: &'a str,
    shown: &'a str,
    findings: Vec<String>,
}

impl Transition<'_> {
    fn reject(&mut self, key: &str, detail: &str) {
        self.findings.push(format!(
            "the entry `{}` `{key}` (before: {}): {detail}",
            self.root, self.shown
        ));
    }

    fn preserves(&mut self) {
        let allowed = |root: &str, key: &str| {
            root == self.root && self.allowed.iter().any(|name| name == key)
        };
        for (&(root, key), entry) in &self.after {
            if allowed(root, key) {
                continue;
            }
            let reason = match self.before.get(&(root, key)) {
                Some(old) if old.same(entry) => continue,
                Some(_) => "is not the entry of the same key in",
                None => "is in no entry of",
            };
            self.findings.push(format!(
                "the entry `{root}` `{key}` {reason} {}: this entry must be preserved",
                self.shown
            ));
        }
        for &(root, key) in self.before.keys() {
            if !allowed(root, key) && !self.after.contains_key(&(root, key)) {
                self.findings.push(format!(
                    "the entry `{root}` `{key}` of {} is missing: this entry must be preserved",
                    self.shown
                ));
            }
        }
    }

    fn old(&self, key: &str) -> Option<&Json> {
        self.before.get(&(self.root, key)).copied()
    }

    fn expected(&self, key: &str) -> Option<&Json> {
        self.after.get(&(self.root, key)).copied()
    }

    fn check_old(&mut self, key: &str, kind: &str, required: bool) {
        match self.old(key) {
            Some(entry) if !compatible(entry, kind) => self.reject(
                key,
                &format!("expected a compatible {kind} (type and mode)"),
            ),
            None if required => self.reject(key, &format!("an existing {kind} is required")),
            _ => {}
        }
    }

    fn created(&self, key: &str) -> bool {
        self.old(key).is_none() && self.expected(key).is_some()
    }

    fn require_empty_before(&mut self, key: &str) {
        let prefix = format!("{key}/");
        if self
            .before
            .keys()
            .any(|&(root, path)| root == self.root && path.starts_with(&prefix))
        {
            self.reject(
                key,
                "an existing directory is required above stored entries",
            );
        }
    }

    fn directory(&mut self, key: &str) {
        if self.created(key) {
            self.require_empty_before(key);
            self.allowed.push(key.to_string());
            if !self.expected(key).is_some_and(|entry| {
                compatible(entry, "directory")
                    && entry.get("mode").and_then(Json::as_str) == Some("0700")
            }) {
                self.reject(key, "a new directory requires type directory and mode 0700");
            }
        } else {
            self.check_old(key, "directory", true);
        }
    }

    fn file(&mut self, key: &str) {
        self.allowed.push(key.to_string());
        if !self.expected(key).is_some_and(|entry| {
            compatible(entry, "file") && entry.get("mode").and_then(Json::as_str) == Some("0600")
        }) {
            self.reject(key, "a new regular file is required with mode 0600");
        }
    }

    fn infrastructure(&mut self, root_dir: &str, phase: Effect) {
        let roots = root_dir.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
        let equipage = roots.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
        let orgs = format!("{root_dir}/orgs");
        // Under HOME, step 2 creates what is missing of the path of the base,
        // `.local` then `.local/state`, before the directories of the
        // protocol. What exists of it is used as it is.
        let base_missing = self.root == "HOME" && self.old(BASE_UNDER_HOME[1]).is_none();
        let mut dirs: Vec<&str> = BASE_UNDER_HOME
            .into_iter()
            .filter(|key| base_missing && self.old(key).is_none())
            .collect();
        // The base created is judged at once: a refusal there leaves the whole
        // path of the base, and none of the directories below it.
        let path_of_base = dirs.len();
        let refused_base = base_missing && phase == Effect::Refusal;
        dirs.extend([equipage, roots, root_dir, &orgs]);
        let lock = format!("{root_dir}/lock");
        let partial = matches!(phase, Effect::Directories | Effect::Refusal);
        let reached = if refused_base {
            path_of_base
        } else if partial && !self.created(&lock) {
            dirs.iter()
                .rposition(|key| self.created(key))
                .map_or(0, |i| i + 1)
        } else {
            dirs.len()
        };
        if reached == 0 && phase == Effect::Refusal {
            return;
        }
        if self.root == "HOME" {
            for parent in [".", BASE_UNDER_HOME[0]] {
                if self.old(parent).is_some_and(|entry| {
                    entry.get("type").and_then(Json::as_str) != Some("directory")
                }) {
                    // The directory below it cannot be created: `state_io` at
                    // step 2, which leaves the tree as it was.
                    if phase == Effect::Directories {
                        return;
                    }
                    self.reject(parent, "expected a directory above the base");
                }
            }
            if !base_missing {
                self.check_old(BASE_UNDER_HOME[1], "directory", true);
            }
        } else {
            self.check_old(".", "directory", true);
        }
        for key in &dirs[..reached] {
            self.directory(key);
        }
        if phase == Effect::Directories || refused_base {
            return;
        }
        if self.created(&lock) {
            self.file(&lock);
            if self
                .expected(&lock)
                .and_then(|entry| entry.pointer("/content/empty"))
                != Some(&Json::Bool(true))
            {
                self.reject(&lock, "a new lock must be empty");
            }
        } else if phase != Effect::Refusal {
            self.check_old(&lock, "file", phase != Effect::Lock);
        }
    }

    fn organisation(&mut self, generation: &str, org_dir: &str, phase: Effect) {
        let orphan = format!("{generation}.tmp");
        let unchanged = phase == Effect::Unchanged;
        self.check_old(generation, "file", unchanged);
        if unchanged || self.old(org_dir).is_some() {
            self.check_old(org_dir, "directory", true);
        } else if phase == Effect::Visible || self.created(org_dir) {
            self.directory(org_dir);
        } else {
            self.require_empty_before(org_dir);
        }
        if unchanged {
            return;
        }
        if self.expected(&orphan).is_none() {
            self.check_old(&orphan, "file", false);
            self.allowed.push(orphan);
        } else if phase != Effect::Write {
            self.reject(&orphan, "the temporary file must be absent");
        }
        if phase == Effect::Visible {
            self.file(generation);
        }
    }
}

/// Rule 1 checks recursive standard, unpinned assembly; rule 8 checks the
/// clear schema, writer bound and recomputed digests for every recipe. Only
/// a newly visible generation must also agree with this import.
#[allow(clippy::too_many_arguments)]
fn generation_rules(
    library: &Library,
    dir: &Path,
    entry: &Json,
    incoming: Option<&Json>,
    fingerprint: &str,
    org: &str,
    effect: &Json,
    versions: Option<&Json>,
    reject: &mut impl FnMut(&str),
) {
    let Some(recipe) = entry
        .pointer("/content/assemble")
        .and_then(Json::as_str)
        .and_then(|name| library.recipes.get(name))
        .filter(|recipe| recipe.template() == GENERATION_TEMPLATE)
    else {
        reject("/content/assemble: a new generation requires a generation/1 recipe");
        return;
    };
    if entry.pointer("/content/padding").is_some() {
        reject("/content/padding: a new generation is written without padding");
    }
    let built = library.build(dir, &recipe.id);
    let fill = recipe.document.get("fill").unwrap_or(&Json::Null);
    let Some(view) = library
        .templates
        .get(GENERATION_TEMPLATE)
        .and_then(|template| clear_view(&template.members, fill, &built, ""))
    else {
        reject("/content/assemble: cannot project the generation/1 recipe");
        return;
    };
    for (name, expected) in [("root", fingerprint), ("org", org)] {
        if view.get(name).and_then(Json::as_str) != Some(expected) {
            reject(&format!(
                "/fill/{name}: differs from the publication target `{expected}`"
            ));
        }
    }
    let bundle = incoming
        .and_then(|value| value.get("assemble"))
        .and_then(Json::as_str);
    if !built.encoded.iter().any(|encoded| {
        encoded.pointer == "/bundle"
            && Some(encoded.nested.as_str()) == bundle
            && library
                .build(dir, &encoded.nested)
                .assembled()
                .is_some_and(|bytes| bytes.as_bytes() == encoded.bytes)
    }) {
        reject("/fill/bundle: expected the incoming bundle recipe and bytes in their own order");
    }
    for name in ["delegation_sha384", "profile_sha384", "snapshot_sha384"] {
        let source = format!("/trust/{name}/source");
        if fill.pointer(&source).and_then(Json::as_str) != Some("own") {
            reject(&format!("/fill{source}: a new generation requires `own`"));
        }
    }
    if let Some(versions) = versions {
        for name in ["delegation", "profile", "snapshot"] {
            let at = format!("/trust/{name}_version");
            if view.pointer(&at) != versions.get(name) {
                reject(&format!(
                    "/fill{at}: differs from authenticated {name} version"
                ));
            }
        }
    }
    if let Some(position) = effect.pointer("/generation/position") {
        for (name, value) in view.get("trust").and_then(Json::as_object).unwrap_or(&[]) {
            if position.get(name) != Some(value) {
                reject(&format!(
                    "/fill/trust/{name}: differs from /generation/position/{name}"
                ));
            }
        }
    }
}

/// `target` is the state root variable and generation path, or just the
/// fingerprint directory when only steps 2 and 3 can be addressed.
#[allow(clippy::too_many_arguments)]
pub(crate) fn effect_rules(
    library: &Library,
    dir: &Path,
    before_at: Option<&str>,
    before: &[Json],
    after: &[Json],
    effect: &Json,
    expect: &Json,
    incoming: Option<&Json>,
    target: Option<(&str, &str)>,
    prefix: &str,
    path: &str,
    out: &mut Outcome,
) {
    let (root, key) = target.unwrap_or_default();
    let mut transition = Transition {
        before: by_key(before),
        after: by_key(after),
        allowed: Vec::new(),
        root,
        shown: before_at.unwrap_or("the empty tree"),
        findings: Vec::new(),
    };
    let stored = key.ends_with("/generation.json") && transition.old(key).is_some();
    let phase = Effect::declared(effect, stored, expect, || {
        excludes_pre_read(library, dir, incoming) == Some(true)
    })
    .unwrap_or_else(|detail| {
        out.violations.push(Violation::new(
            path,
            RULE_CONSISTENCY,
            format!("{prefix}{detail}"),
        ));
        Effect::Preserve
    });
    if phase != Effect::Preserve {
        let generation = key.strip_suffix("/generation.json").and_then(|dir| {
            dir.rsplit_once("/orgs/")
                .map(|(base, org)| (base, org, dir))
        });
        if target.is_some() {
            transition.infrastructure(generation.map_or(key, |(base, _, _)| base), phase);
        } else if phase != Effect::Refusal {
            transition.reject(key, "the publication target is required");
        }
        if matches!(
            phase,
            Effect::Unchanged | Effect::Write | Effect::Rename | Effect::Visible
        ) {
            if let Some((base, org, org_dir)) = generation {
                transition.organisation(key, org_dir, phase);
                if phase == Effect::Visible
                    && let Some(entry) = transition.after.get(&(root, key)).copied()
                {
                    let fingerprint = base.rsplit('/').next().unwrap_or("");
                    generation_rules(
                        library,
                        dir,
                        entry,
                        incoming,
                        fingerprint,
                        org,
                        effect,
                        expect.get("versions"),
                        &mut |detail| transition.reject(key, detail),
                    );
                }
            } else if target.is_some() {
                transition.reject(key, "a generation target is required");
            }
        }
    }
    transition.preserves();
    for detail in transition.findings {
        out.violations.push(Violation::new(
            path,
            RULE_CONSISTENCY,
            format!("{prefix}/tree: {detail}"),
        ));
    }
}
