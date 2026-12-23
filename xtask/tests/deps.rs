//! `deps` as the gate runs it: the built binary, the real `cargo`, on
//! miniatures of path-only crates.
//!
//! Each test builds one miniature workspace of its own, uniquely named,
//! under the temporary directory cargo gives integration tests
//! (`CARGO_TARGET_TMPDIR`), breaks it in exactly one way and reads the
//! violations. Nothing is ever deleted. `cargo` runs offline, with an
//! emptied environment, a scratch home, a scratch `CARGO_HOME` and a target
//! directory inside the miniature: it reaches no registry and no other
//! workspace.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const ALL: &str = "x86_64-unknown-linux-gnu,aarch64-linux-android,aarch64-apple-ios";
const ALLOW: &str = "crates/equipage-contract/deps.allow";
const CONFORMANCE_ALLOW: &str = "crates/equipage-conformance/deps.allow";

/// What one run of the binary gave back.
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// A miniature workspace shaped as the real one: `equipage-contract`
/// depends on a path package named `serde`, declared as record 0007 says
/// (no default features, `derive` and `alloc`); `serde` on `serde_core`
/// with its feature `alloc` and on the procedural macro `pm`; `pm` on
/// `pmdep`. A break below the contract crate is made in `serde`, so that
/// the one direct dependency stays as declared. `equipage-conformance`
/// depends on the five packages of record 0007, section 1: the contract
/// crate, `serde` without its default features, and three empty path
/// packages named `serde_json`, `base64` and `regex`. A break below `serde`
/// shows in the listings of both crates: a test of the contract crate reads
/// the lines of the contract crate's files ([`contract_red`]).
struct Mini {
    base: PathBuf,
    ws: PathBuf,
}

impl Mini {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after the epoch")
            .as_nanos();
        let unique = format!(
            "deps-{name}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        );
        let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(unique);
        fs::create_dir_all(base.parent().expect("a parent")).expect("target tmp dir");
        fs::create_dir(&base).expect("a scratch directory that does not exist yet");
        let base = base.canonicalize().expect("scratch path");
        for part in ["home", "cargo-home", "ws"] {
            fs::create_dir(base.join(part)).expect("a directory of the scratch");
        }
        let mini = Self {
            ws: base.join("ws"),
            base,
        };
        mini.write(
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n",
        );
        mini.package(
            "equipage-contract",
            "MIT",
            "",
            "[dependencies]\nserde = { path = \"../serde\", default-features = false, features = [\"derive\", \"alloc\"] }\n",
        );
        mini.package(
            "serde",
            "MIT OR Apache-2.0",
            "",
            "[features]\ndefault = []\nderive = []\nalloc = []\n\n[dependencies]\nserde_core = { path = \"../serde_core\", features = [\"alloc\"] }\npm = { path = \"../pm\" }\n",
        );
        mini.package(
            "serde_core",
            "MIT OR Apache-2.0",
            "",
            "[features]\nalloc = []\nresult = []\n",
        );
        mini.package(
            "pm",
            "MIT",
            "[lib]\nproc-macro = true\n",
            "[dependencies]\npmdep = { path = \"../pmdep\" }\n",
        );
        mini.package("pmdep", "Unlicense", "", "");
        mini.write(
            ALLOW,
            &format!(
                "# A miniature.\nserde|MIT OR Apache-2.0|linked|{ALL}|alloc,derive\nserde_core|MIT OR Apache-2.0|linked|{ALL}|alloc\npm|MIT|build|all|\npmdep|Unlicense|build|all|\n"
            ),
        );
        for name in ["serde_json", "base64", "regex"] {
            mini.package(name, "MIT", "", "");
        }
        mini.package(
            "equipage-conformance",
            "MIT",
            "",
            "[dependencies]\nequipage-contract = { path = \"../equipage-contract\" }\nserde = { path = \"../serde\", default-features = false }\nserde_json = { path = \"../serde_json\" }\nbase64 = { path = \"../base64\" }\nregex = { path = \"../regex\" }\n",
        );
        mini.write(
            CONFORMANCE_ALLOW,
            &format!(
                "# A miniature.\nbase64|MIT|linked|{ALL}|\nequipage-contract|MIT|linked|{ALL}|\nregex|MIT|linked|{ALL}|\nserde|MIT OR Apache-2.0|linked|{ALL}|alloc,derive\nserde_core|MIT OR Apache-2.0|linked|{ALL}|alloc\nserde_json|MIT|linked|{ALL}|\npm|MIT|build|all|\npmdep|Unlicense|build|all|\n"
            ),
        );
        mini
    }

    fn write(&self, path: &str, content: &str) {
        let full = self.ws.join(path);
        fs::create_dir_all(full.parent().expect("a parent")).expect("directories");
        fs::write(full, content).expect("file written");
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.ws.join(path)).expect("file read")
    }

    /// Replaces `from` by `to` in a file, where it appears exactly once.
    fn edit(&self, path: &str, from: &str, to: &str) {
        let text = self.read(path);
        assert_eq!(text.matches(from).count(), 1, "{path}: `{from}`");
        self.write(path, &text.replacen(from, to, 1));
    }

    /// Writes the package `name` under `crates/`, with its licence, the
    /// manifest text that goes before and after its dependencies.
    fn package(&self, name: &str, licence: &str, before: &str, rest: &str) {
        self.write(
            &format!("crates/{name}/Cargo.toml"),
            &format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"{licence}\"\n\n{before}\n{rest}"
            ),
        );
        self.write(&format!("crates/{name}/src/lib.rs"), "");
    }

    /// Empties the environment of a command and points it at the scratch.
    fn isolated(&self, mut command: Command) -> Command {
        command
            .current_dir(&self.ws)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("PATH"))
            .env("HOME", self.base.join("home"))
            .env("CARGO_HOME", self.base.join("cargo-home"))
            .env("CARGO_TARGET_DIR", self.ws.join("target"))
            .env("CARGO_NET_OFFLINE", "true");
        command
    }

    /// Writes the lock file of the miniature as it stands.
    fn lock(&self) {
        let output = self
            .isolated(Command::new("cargo"))
            .args(["generate-lockfile", "--offline"])
            .output()
            .expect("cargo runs");
        assert!(
            output.status.success(),
            "cargo generate-lockfile: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// Runs the guard on the miniature, its lock file as it stands.
    fn deps_unlocked(&self, args: &[&str]) -> Run {
        let output = self
            .isolated(Command::new(env!("CARGO_BIN_EXE_xtask")))
            .arg("deps")
            .args(args)
            .output()
            .expect("xtask runs");
        Run {
            code: output.status.code(),
            stdout: String::from_utf8(output.stdout).expect("UTF-8"),
            stderr: String::from_utf8(output.stderr).expect("UTF-8"),
        }
    }

    /// Locks the miniature as it stands, then runs the guard.
    fn deps(&self) -> Run {
        self.lock();
        self.deps_unlocked(&[])
    }
}

/// The violation lines of a run that found some.
fn red(run: &Run) -> Vec<&str> {
    assert_eq!(
        run.code,
        Some(1),
        "stdout: {}\nstderr: {}",
        run.stdout,
        run.stderr
    );
    run.stdout.lines().collect()
}

/// The violation lines of a run that found some, those of the files of the
/// contract crate alone.
fn contract_red(run: &Run) -> Vec<&str> {
    red(run)
        .into_iter()
        .filter(|line| line.starts_with("crates/equipage-contract/"))
        .collect()
}

/// The violation lines of a run that found some, those of the files of the
/// conformance crate alone.
fn conformance_red(run: &Run) -> Vec<&str> {
    red(run)
        .into_iter()
        .filter(|line| line.starts_with("crates/equipage-conformance/"))
        .collect()
}

#[test]
fn the_miniature_as_built_passes() {
    let run = Mini::new("clean").deps();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "deps: ok (8 measured entries of equipage-contract, 20 measured entries of equipage-conformance over 10 listings)\n"
    );
}

#[test]
fn a_package_added_is_red() {
    let mini = Mini::new("added");
    mini.package("extra", "MIT", "", "");
    mini.edit(
        "crates/serde/Cargo.toml",
        "[dependencies]\n",
        "[dependencies]\nextra = { path = \"../extra\" }\n",
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D1: `extra` linked on aarch64-apple-ios is measured and not listed (licence `MIT`, features ``)",
            "crates/equipage-contract/deps.allow: D1: `extra` linked on aarch64-linux-android is measured and not listed (licence `MIT`, features ``)",
            "crates/equipage-contract/deps.allow: D1: `extra` linked on x86_64-unknown-linux-gnu is measured and not listed (licence `MIT`, features ``)",
        ]
    );
}

#[test]
fn a_line_removed_is_red() {
    let mini = Mini::new("removed");
    mini.edit(ALLOW, "pmdep|Unlicense|build|all|\n", "");
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D1: `pmdep` build on all platforms is measured and not listed (licence `Unlicense`, features ``)"
        ]
    );
}

#[test]
fn a_line_listed_and_not_measured_is_red() {
    let mini = Mini::new("unmeasured");
    mini.edit(
        ALLOW,
        "pmdep|Unlicense|build|all|\n",
        "pmdep|Unlicense|build|all|\nghost|MIT|build|all|\n",
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow:6: D2: `ghost` build on all platforms is listed and not measured"
        ]
    );
}

#[test]
fn a_licence_changed_is_red() {
    let mini = Mini::new("licence");
    mini.edit(
        "crates/pmdep/Cargo.toml",
        "license = \"Unlicense\"",
        "license = \"MIT\"",
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow:5: D3: `pmdep` build on all platforms: the licence measured is `MIT`, the line lists `Unlicense`"
        ]
    );
}

#[test]
fn a_licence_outside_the_closed_list_is_red() {
    let mini = Mini::new("closed-licence");
    mini.edit(
        "crates/pmdep/Cargo.toml",
        "license = \"Unlicense\"",
        "license = \"Unlicense OR GPL-3.0-only\"",
    );
    mini.edit(
        ALLOW,
        "pmdep|Unlicense|",
        "pmdep|Unlicense OR GPL-3.0-only|",
    );
    let run = mini.deps();
    let lines = contract_red(&run);
    assert!(!lines.is_empty());
    for line in lines {
        assert!(
            line.starts_with("crates/equipage-contract/deps.allow: D5: listing ")
                && line.ends_with(
                    ": `pmdep v0.1.0` has the licence `Unlicense OR GPL-3.0-only`, outside the closed list MIT, Apache-2.0, Unicode-3.0, Unlicense"
                ),
            "{line}"
        );
    }
}

#[test]
fn a_feature_added_is_red() {
    let mini = Mini::new("feature");
    mini.edit(
        "crates/serde/Cargo.toml",
        "features = [\"alloc\"]",
        "features = [\"alloc\", \"result\"]",
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow:3: D4: `serde_core` linked on aarch64-apple-ios: the features measured are `alloc,result`, the line lists `alloc`",
            "crates/equipage-contract/deps.allow:3: D4: `serde_core` linked on aarch64-linux-android: the features measured are `alloc,result`, the line lists `alloc`",
            "crates/equipage-contract/deps.allow:3: D4: `serde_core` linked on x86_64-unknown-linux-gnu: the features measured are `alloc,result`, the line lists `alloc`",
        ]
    );
}

#[test]
fn a_package_moved_from_build_to_linked_is_red() {
    let mini = Mini::new("moved");
    // `pmdep` leaves the macro for a linked package.
    mini.edit(
        "crates/pm/Cargo.toml",
        "pmdep = { path = \"../pmdep\" }\n",
        "",
    );
    mini.edit(
        "crates/serde/Cargo.toml",
        "[dependencies]\n",
        "[dependencies]\npmdep = { path = \"../pmdep\" }\n",
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D1: `pmdep` linked on aarch64-apple-ios is measured and not listed (licence `Unlicense`, features ``)",
            "crates/equipage-contract/deps.allow: D1: `pmdep` linked on aarch64-linux-android is measured and not listed (licence `Unlicense`, features ``)",
            "crates/equipage-contract/deps.allow: D1: `pmdep` linked on x86_64-unknown-linux-gnu is measured and not listed (licence `Unlicense`, features ``)",
            "crates/equipage-contract/deps.allow:5: D2: `pmdep` build on all platforms is listed and not measured",
        ]
    );
}

#[test]
fn a_dependency_for_one_phone_target_is_red_on_that_target_alone() {
    let mini = Mini::new("phone");
    mini.package("droid", "MIT", "", "");
    mini.write(
        "crates/serde/Cargo.toml",
        &format!(
            "{}\n[target.'cfg(target_os = \"android\")'.dependencies]\ndroid = {{ path = \"../droid\" }}\n",
            mini.read("crates/serde/Cargo.toml")
        ),
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D1: `droid` linked on aarch64-linux-android is measured and not listed (licence `MIT`, features ``)"
        ]
    );
}

#[test]
fn a_dependency_a_macro_takes_on_one_build_platform_is_red_on_any_machine() {
    // The platform is one no gate runs on: the listing over every platform
    // holds it all the same.
    let mini = Mini::new("build-platform");
    mini.package("hostonly", "MIT", "", "");
    mini.write(
        "crates/pm/Cargo.toml",
        &format!(
            "{}\n[target.'cfg(target_os = \"haiku\")'.dependencies]\nhostonly = {{ path = \"../hostonly\" }}\n",
            mini.read("crates/pm/Cargo.toml")
        ),
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D1: `hostonly` build on all platforms is measured and not listed (licence `MIT`, features ``)"
        ]
    );
}

#[test]
fn a_build_dependency_of_a_transitive_package_is_red() {
    let mini = Mini::new("build-edge");
    mini.package("bdep", "MIT", "", "");
    mini.write(
        "crates/serde/Cargo.toml",
        &format!(
            "{}\n[build-dependencies]\nbdep = {{ path = \"../bdep\" }}\n",
            mini.read("crates/serde/Cargo.toml")
        ),
    );
    mini.write("crates/serde/build.rs", "fn main() {}\n");
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D1: `bdep` build on all platforms is measured and not listed (licence `MIT`, features ``)"
        ]
    );
}

#[test]
fn a_feature_table_in_the_contract_crate_is_red() {
    let mini = Mini::new("features-table");
    mini.write(
        "crates/equipage-contract/Cargo.toml",
        &format!(
            "{}\n[features]\nextra = []\n",
            mini.read("crates/equipage-contract/Cargo.toml")
        ),
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/Cargo.toml: D7: equipage-contract has features (extra): it has no `[features]` table",
            "crates/equipage-contract/Cargo.toml:11: D7: equipage-contract has a `[features]` table: it has none",
        ]
    );
}

#[test]
fn an_empty_feature_table_in_the_contract_crate_is_red() {
    let mini = Mini::new("empty-features-table");
    mini.write(
        "crates/equipage-contract/Cargo.toml",
        &format!(
            "{}\n[features]\n",
            mini.read("crates/equipage-contract/Cargo.toml")
        ),
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/Cargo.toml:11: D7: equipage-contract has a `[features]` table: it has none"
        ]
    );
}

#[test]
fn a_second_direct_dependency_of_the_contract_crate_is_red() {
    // `serde_core` is already linked with exactly these features: the
    // listings and `deps.allow` stay as they are, the manifest alone shows
    // the second direct dependency.
    let mini = Mini::new("second-direct");
    mini.edit(
        "crates/equipage-contract/Cargo.toml",
        "[dependencies]\n",
        "[dependencies]\nserde_core = { path = \"../serde_core\", default-features = false, features = [\"alloc\"] }\n",
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/Cargo.toml: D7: equipage-contract has the normal dependency `serde_core`: its one direct dependency is `serde`"
        ]
    );
}

#[test]
fn the_direct_dependency_asked_for_another_feature_is_red() {
    let mini = Mini::new("direct-feature");
    mini.edit(
        "crates/serde/Cargo.toml",
        "alloc = []\n",
        "alloc = []\nextra = []\n",
    );
    mini.edit(
        "crates/equipage-contract/Cargo.toml",
        "features = [\"derive\", \"alloc\"]",
        "features = [\"derive\", \"alloc\", \"extra\"]",
    );
    mini.edit(ALLOW, "|alloc,derive\n", "|alloc,derive,extra\n");
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/Cargo.toml: D7: `serde` is asked for the features `alloc,derive,extra`: exactly `alloc,derive`"
        ]
    );
}

#[test]
fn one_name_measured_twice_in_one_context_is_red() {
    // Two path packages named `dup`, of two versions, both under the macro.
    let mini = Mini::new("twice");
    mini.edit(
        "Cargo.toml",
        "members = [\"crates/*\"]\n",
        "members = [\"crates/*\"]\nexclude = [\"vendor\"]\n",
    );
    mini.package("dup", "MIT", "", "");
    mini.write(
        "vendor/dup/Cargo.toml",
        "[package]\nname = \"dup\"\nversion = \"0.2.0\"\nedition = \"2024\"\nlicense = \"MIT\"\n",
    );
    mini.write("vendor/dup/src/lib.rs", "");
    mini.edit(
        "crates/pm/Cargo.toml",
        "[dependencies]\n",
        "[dependencies]\ndup = { path = \"../dup\" }\n",
    );
    mini.edit(
        "crates/pmdep/Cargo.toml",
        "license = \"Unlicense\"\n\n",
        "license = \"Unlicense\"\n\n[dependencies]\ndup2 = { package = \"dup\", path = \"../../vendor/dup\" }\n",
    );
    mini.edit(
        ALLOW,
        "pm|MIT|build|all|\n",
        "pm|MIT|build|all|\ndup|MIT|build|all|\n",
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D9: `dup` build on all platforms is measured twice, as `dup v0.1.0 (workspace)` and as `dup v0.2.0 (workspace)`"
        ]
    );
}

#[test]
fn one_name_of_two_versions_on_two_targets_is_red() {
    // `foo` v0.1.0 for Android, v0.2.0 for Linux: one line of `deps.allow`
    // with both targets would otherwise hold both packages.
    let mini = Mini::new("two-targets");
    mini.edit(
        "Cargo.toml",
        "members = [\"crates/*\"]\n",
        "members = [\"crates/*\"]\nexclude = [\"vendor\"]\n",
    );
    mini.package("foo", "MIT", "", "");
    mini.write(
        "vendor/foo/Cargo.toml",
        "[package]\nname = \"foo\"\nversion = \"0.2.0\"\nedition = \"2024\"\nlicense = \"MIT\"\n",
    );
    mini.write("vendor/foo/src/lib.rs", "");
    mini.write(
        "crates/serde/Cargo.toml",
        &format!(
            "{}\n[target.'cfg(target_os = \"android\")'.dependencies]\nfoo = {{ path = \"../foo\" }}\n\n[target.'cfg(target_os = \"linux\")'.dependencies]\nfoo2 = {{ package = \"foo\", path = \"../../vendor/foo\" }}\n",
            mini.read("crates/serde/Cargo.toml")
        ),
    );
    mini.edit(
        ALLOW,
        "pm|MIT|build|all|\n",
        "foo|MIT|linked|x86_64-unknown-linux-gnu,aarch64-linux-android|\npm|MIT|build|all|\n",
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D9: `foo` linked is measured as `foo v0.2.0 (workspace)` on x86_64-unknown-linux-gnu and as `foo v0.1.0 (workspace)` on aarch64-linux-android: one line names one package"
        ]
    );
}

#[test]
fn two_lines_for_one_package_and_context_are_exit_2() {
    // `serde_core` takes `result` on Android only; two lines would each
    // match the measure of their targets.
    let mini = Mini::new("two-lines");
    mini.write(
        "crates/serde/Cargo.toml",
        &format!(
            "{}\n[target.'cfg(target_os = \"android\")'.dependencies]\nserde_core = {{ path = \"../serde_core\", features = [\"result\"] }}\n",
            mini.read("crates/serde/Cargo.toml")
        ),
    );
    mini.edit(
        ALLOW,
        &format!("serde_core|MIT OR Apache-2.0|linked|{ALL}|alloc\n"),
        "serde_core|MIT OR Apache-2.0|linked|x86_64-unknown-linux-gnu,aarch64-apple-ios|alloc\nserde_core|MIT OR Apache-2.0|linked|aarch64-linux-android|alloc,result\n",
    );
    let run = mini.deps();
    assert_eq!(run.code, Some(2), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert!(
        run.stderr.starts_with(
            "xtask: error: crates/equipage-contract/deps.allow:4: `serde_core` linked is already listed on line 3: one line per package and context"
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn a_development_dependency_of_the_contract_crate_is_red() {
    let mini = Mini::new("dev");
    mini.package("devdep", "MIT", "", "");
    mini.write(
        "crates/equipage-contract/Cargo.toml",
        &format!(
            "{}\n[target.'cfg(unix)'.dev-dependencies]\ndevdep = {{ path = \"../devdep\" }}\n",
            mini.read("crates/equipage-contract/Cargo.toml")
        ),
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/Cargo.toml: D7: equipage-contract has the development dependency `devdep`: it has none"
        ]
    );
}

#[test]
fn a_build_script_of_the_contract_crate_is_red() {
    let mini = Mini::new("build-script");
    mini.write("crates/equipage-contract/build.rs", "fn main() {}\n");
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/Cargo.toml: D7: equipage-contract has a build script: it has none"
        ]
    );
}

#[test]
fn equipage_conformance_in_the_graph_is_red() {
    // The conformance crate keeps only the dependencies that make no cycle
    // once `serde` depends on it; its own files are red for that.
    let mini = Mini::new("conformance");
    mini.edit(
        "crates/equipage-conformance/Cargo.toml",
        "equipage-contract = { path = \"../equipage-contract\" }\nserde = { path = \"../serde\", default-features = false }\n",
        "",
    );
    mini.edit(
        "crates/serde/Cargo.toml",
        "[dependencies]\n",
        "[dependencies]\nequipage-conformance = { path = \"../equipage-conformance\" }\n",
    );
    mini.edit(
        ALLOW,
        "# A miniature.\n",
        &format!(
            "# A miniature.\nbase64|MIT|linked|{ALL}|\nequipage-conformance|MIT|linked|{ALL}|\nregex|MIT|linked|{ALL}|\nserde_json|MIT|linked|{ALL}|\n"
        ),
    );
    assert_eq!(
        contract_red(&mini.deps()),
        [
            "crates/equipage-contract/deps.allow: D8: listing A-aarch64-apple-ios: `equipage-conformance` is in the graph of equipage-contract",
            "crates/equipage-contract/deps.allow: D8: listing A-aarch64-linux-android: `equipage-conformance` is in the graph of equipage-contract",
            "crates/equipage-contract/deps.allow: D8: listing A-all: `equipage-conformance` is in the graph of equipage-contract",
            "crates/equipage-contract/deps.allow: D8: listing A-x86_64-unknown-linux-gnu: `equipage-conformance` is in the graph of equipage-contract",
            "crates/equipage-contract/deps.allow: D8: listing B: `equipage-conformance` is in the graph of equipage-contract",
        ]
    );
}

#[test]
fn a_path_outside_the_workspace_is_red_and_never_written() {
    let mini = Mini::new("outside");
    let outside = mini.base.join("outside");
    fs::create_dir_all(outside.join("src")).expect("outside package");
    fs::write(
        outside.join("Cargo.toml"),
        "[package]\nname = \"outside\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\n",
    )
    .expect("manifest");
    fs::write(outside.join("src/lib.rs"), "").expect("lib");
    mini.edit(
        "crates/serde/Cargo.toml",
        "[dependencies]\n",
        "[dependencies]\noutside = { path = \"../../../outside\" }\n",
    );
    mini.edit(
        ALLOW,
        "# A miniature.\n",
        &format!("# A miniature.\noutside|MIT|linked|{ALL}|\n"),
    );
    mini.lock();
    let path = outside.to_string_lossy().into_owned();
    let expected: Vec<String> = ["A-aarch64-apple-ios", "A-aarch64-linux-android", "A-all", "A-x86_64-unknown-linux-gnu", "B"]
        .iter()
        .map(|listing| {
            format!(
                "crates/equipage-contract/deps.allow: D6: listing {listing}: `outside v0.1.0` comes from `{path}`: a path outside the workspace or a source other than crates.io"
            )
        })
        .collect();
    assert_eq!(contract_red(&mini.deps_unlocked(&[])), expected);
    let run = mini.deps_unlocked(&["--write-listings"]);
    assert_eq!(run.code, Some(2), "{}", run.stderr);
    assert!(run.stderr.contains("nothing is written"), "{}", run.stderr);
    assert!(!mini.ws.join("crates/equipage-contract/listings").exists());
}

#[test]
fn write_listings_writes_the_normalised_listings_without_a_machine_path() {
    let mini = Mini::new("write");
    mini.lock();
    let run = mini.deps_unlocked(&["--write-listings"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let all = mini.read("crates/equipage-contract/listings/A-all.txt");
    assert_eq!(
        all,
        "0|equipage-contract v0.1.0 (workspace)|MIT|\n\
         1|serde v0.1.0 (workspace)|MIT OR Apache-2.0|alloc,derive\n\
         2|pm v0.1.0 (proc-macro) (workspace)|MIT|\n\
         3|pmdep v0.1.0 (workspace)|Unlicense|\n\
         2|serde_core v0.1.0 (workspace)|MIT OR Apache-2.0|alloc\n"
    );
    for name in [
        "A-x86_64-unknown-linux-gnu",
        "A-aarch64-linux-android",
        "A-aarch64-apple-ios",
        "B",
    ] {
        let text = mini.read(&format!("crates/equipage-contract/listings/{name}.txt"));
        assert_eq!(text, all, "{name}");
    }
}

#[test]
fn a_failing_cargo_is_exit_2_never_a_pass() {
    let mini = Mini::new("failing");
    mini.lock();
    // The lock file no longer matches the manifest, and every listing runs
    // with `--locked`.
    mini.package("late", "MIT", "", "");
    mini.edit(
        "crates/serde/Cargo.toml",
        "[dependencies]\n",
        "[dependencies]\nlate = { path = \"../late\" }\n",
    );
    let run = mini.deps_unlocked(&[]);
    assert_eq!(run.code, Some(2), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert!(
        run.stderr.starts_with("xtask: error: `cargo "),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains("failed (exit "), "{}", run.stderr);
}

#[test]
fn a_missing_allow_file_is_exit_2() {
    let mini = Mini::new("no-allow");
    mini.lock();
    fs::rename(
        mini.ws.join(ALLOW),
        mini.ws.join("crates/equipage-contract/deps.allow.moved"),
    )
    .expect("moved aside");
    let run = mini.deps_unlocked(&[]);
    assert_eq!(run.code, Some(2), "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains("deps.allow"), "{}", run.stderr);
}

#[test]
fn a_hash_crate_added_to_the_conformance_crate_is_red() {
    let mini = Mini::new("hash-crate");
    mini.package("sha2", "MIT OR Apache-2.0", "", "");
    mini.edit(
        "crates/equipage-conformance/Cargo.toml",
        "regex = { path = \"../regex\" }\n",
        "regex = { path = \"../regex\" }\nsha2 = { path = \"../sha2\" }\n",
    );
    assert_eq!(
        red(&mini.deps()),
        [
            "crates/equipage-conformance/Cargo.toml: D10: equipage-conformance has the normal dependency `sha2`: its direct dependencies are equipage-contract, serde, serde_json, base64, regex, normal ones",
            "crates/equipage-conformance/deps.allow: D1: `sha2` linked on aarch64-apple-ios is measured and not listed (licence `MIT OR Apache-2.0`, features ``)",
            "crates/equipage-conformance/deps.allow: D1: `sha2` linked on aarch64-linux-android is measured and not listed (licence `MIT OR Apache-2.0`, features ``)",
            "crates/equipage-conformance/deps.allow: D1: `sha2` linked on x86_64-unknown-linux-gnu is measured and not listed (licence `MIT OR Apache-2.0`, features ``)",
        ]
    );
}

#[test]
fn a_package_under_the_conformance_crate_alone_is_red_in_its_own_file() {
    let mini = Mini::new("conformance-added");
    mini.package("extra", "MIT", "", "");
    mini.edit(
        "crates/regex/Cargo.toml",
        "license = \"MIT\"\n\n",
        "license = \"MIT\"\n\n[dependencies]\nextra = { path = \"../extra\" }\n",
    );
    assert_eq!(
        red(&mini.deps()),
        [
            "crates/equipage-conformance/deps.allow: D1: `extra` linked on aarch64-apple-ios is measured and not listed (licence `MIT`, features ``)",
            "crates/equipage-conformance/deps.allow: D1: `extra` linked on aarch64-linux-android is measured and not listed (licence `MIT`, features ``)",
            "crates/equipage-conformance/deps.allow: D1: `extra` linked on x86_64-unknown-linux-gnu is measured and not listed (licence `MIT`, features ``)",
        ]
    );
}

#[test]
fn a_second_direct_dependency_of_the_conformance_crate_is_red() {
    // `serde_core` is already linked with exactly these features: the
    // listings and `deps.allow` stay as they are, the manifest alone shows
    // the sixth direct dependency.
    let mini = Mini::new("conformance-direct");
    mini.edit(
        "crates/equipage-conformance/Cargo.toml",
        "regex = { path = \"../regex\" }\n",
        "regex = { path = \"../regex\" }\nserde_core = { path = \"../serde_core\", features = [\"alloc\"] }\n",
    );
    assert_eq!(
        red(&mini.deps()),
        [
            "crates/equipage-conformance/Cargo.toml: D10: equipage-conformance has the normal dependency `serde_core`: its direct dependencies are equipage-contract, serde, serde_json, base64, regex, normal ones"
        ]
    );
}

#[test]
fn a_direct_dependency_of_the_conformance_crate_dropped_is_red() {
    // `serde` stays in the graph through the contract crate: the listings
    // and `deps.allow` stay as they are.
    let mini = Mini::new("conformance-dropped");
    mini.edit(
        "crates/equipage-conformance/Cargo.toml",
        "serde = { path = \"../serde\", default-features = false }\n",
        "",
    );
    assert_eq!(
        conformance_red(&mini.deps()),
        [
            "crates/equipage-conformance/Cargo.toml: D10: equipage-conformance declares `serde` 0 time(s): exactly once"
        ]
    );
}

#[test]
fn the_contract_rules_are_not_asked_of_the_conformance_crate() {
    // A feature table and a build script are D7 in the contract crate
    // alone; the conformance crate answers D10.
    let mini = Mini::new("conformance-features");
    mini.write(
        "crates/equipage-conformance/Cargo.toml",
        &format!(
            "{}\n[features]\nextra = []\n",
            mini.read("crates/equipage-conformance/Cargo.toml")
        ),
    );
    let run = mini.deps();
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_missing_conformance_crate_is_exit_2() {
    let mini = Mini::new("no-conformance");
    fs::rename(
        mini.ws.join("crates/equipage-conformance"),
        mini.base.join("equipage-conformance.moved"),
    )
    .expect("moved aside");
    let run = mini.deps();
    assert_eq!(run.code, Some(2), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert!(
        run.stderr
            .contains("cargo metadata lists 0 package(s) named equipage-conformance, expected 1"),
        "{}",
        run.stderr
    );
}
