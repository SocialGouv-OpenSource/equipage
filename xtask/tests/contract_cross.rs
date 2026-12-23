//! `contract:cross` as the gate runs it: the repository's own `Taskfile.yml`,
//! the real `task` and `cargo`, on a miniature contract crate.
//!
//! Each test builds one miniature workspace of its own, uniquely named,
//! under the temporary directory cargo gives integration tests
//! (`CARGO_TARGET_TMPDIR`): the repository's `Taskfile.yml`, copied
//! unchanged, beside a package named `equipage-contract` without
//! dependencies, whose source refuses to compile for at most one target.
//! Nothing is ever deleted. `task` and `cargo` run with an emptied
//! environment, a scratch home, a scratch `CARGO_HOME`, offline, and a target
//! directory inside the miniature: they reach no registry and no other
//! workspace.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The two phone targets, with the `target_os` each compiles under.
const ANDROID: (&str, &str) = ("aarch64-linux-android", "android");
const IOS: (&str, &str) = ("aarch64-apple-ios", "ios");

/// The exit code of `task` when a command of the task it runs fails.
const TASK_FAILED: i32 = 201;

/// What one run of `task contract:cross` gave back.
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Run {
    /// True when `task` announced the build for `triple`.
    fn started(&self, triple: &str) -> bool {
        self.stderr.contains(&format!(
            "task: [contract:cross] cargo build --locked --target {triple} -p equipage-contract\n"
        ))
    }
}

/// A miniature workspace whose contract crate compiles for every target but
/// the one whose `target_os` is `refused`, if any.
fn miniature(name: &str, refused: Option<&str>) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after the epoch")
        .as_nanos();
    let unique = format!(
        "cross-{name}-{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    );
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(unique);
    fs::create_dir_all(base.parent().expect("a parent")).expect("target tmp dir");
    fs::create_dir(&base).expect("a scratch directory that does not exist yet");
    let base = base.canonicalize().expect("scratch path");
    let write = |path: &str, content: &str| {
        let full = base.join("ws").join(path);
        fs::create_dir_all(full.parent().expect("a parent")).expect("directories");
        fs::write(full, content).expect("file written");
    };
    let taskfile = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Taskfile.yml");
    write(
        "Taskfile.yml",
        &fs::read_to_string(&taskfile).expect("the repository's Taskfile.yml"),
    );
    write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/equipage-contract\"]\n",
    );
    write(
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"equipage-contract\"\nversion = \"0.1.0\"\n",
    );
    write(
        "crates/equipage-contract/Cargo.toml",
        "[package]\nname = \"equipage-contract\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\n",
    );
    let refusal = refused
        .map(|os| {
            format!(
                "#[cfg(target_os = \"{os}\")]\ncompile_error!(\"miniature refused for {os}\");\n"
            )
        })
        .unwrap_or_default();
    write(
        "crates/equipage-contract/src/lib.rs",
        &format!("#![no_std]\n{refusal}"),
    );
    for part in ["home", "cargo-home", "tmp"] {
        fs::create_dir(base.join(part)).expect("a directory of the scratch");
    }
    base
}

/// Runs `task contract:cross` in the miniature under `base`.
fn cross(base: &Path) -> Run {
    let ws = base.join("ws");
    let output = Command::new("task")
        .arg("contract:cross")
        .current_dir(&ws)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").expect("PATH"))
        .env("HOME", base.join("home"))
        .env("TMPDIR", base.join("tmp"))
        .env("CARGO_HOME", base.join("cargo-home"))
        .env("CARGO_TARGET_DIR", ws.join("target"))
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("task runs");
    Run {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).expect("UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("UTF-8"),
    }
}

/// Checks a run on a miniature refused for `refused`: the task failed on
/// that target's build, with the miniature's own compile error.
fn red_on(run: &Run, (triple, os): (&str, &str)) {
    let context = format!("stdout: {}\nstderr: {}", run.stdout, run.stderr);
    assert_eq!(run.code, Some(TASK_FAILED), "{context}");
    assert!(run.started(triple), "{context}");
    assert!(
        run.stderr
            .contains(&format!("error: miniature refused for {os}\n")),
        "{context}"
    );
}

#[test]
fn a_miniature_that_builds_for_both_targets_passes() {
    let run = cross(&miniature("clean", None));
    let context = format!("stdout: {}\nstderr: {}", run.stdout, run.stderr);
    assert_eq!(run.code, Some(0), "{context}");
    assert!(run.started(ANDROID.0), "{context}");
    assert!(run.started(IOS.0), "{context}");
}

#[test]
fn a_miniature_refused_for_android_only_is_red() {
    red_on(&cross(&miniature("android", Some(ANDROID.1))), ANDROID);
}

#[test]
fn a_miniature_refused_for_ios_only_is_red() {
    red_on(&cross(&miniature("ios", Some(IOS.1))), IOS);
}
