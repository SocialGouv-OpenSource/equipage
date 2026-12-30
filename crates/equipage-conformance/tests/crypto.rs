//! `conformance:crypto` as the gate runs it: the built binary, the real
//! `openssl` (or a double that stands in front of it), on copies of the
//! committed test keys, controls, triples and golden envelope.
//!
//! Each test copies what the member reads into a scratch of its own,
//! uniquely named, under the temporary directory cargo gives integration
//! tests (`CARGO_TARGET_TMPDIR`), breaks it in exactly one way and reads
//! the outcome. The binary runs with an emptied environment, a `PATH` that
//! holds `openssl`, and a scratch home and temporary directory. Nothing is
//! ever deleted.

#[path = "support/segments.rs"]
mod segments;

use std::fs;

use base64::Engine as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// What the member reads, from `conformance/`.
const COPIED: [&str; 5] = [
    "keys",
    "payloads/controls",
    "payloads/golden",
    "recipes/golden",
    "format/templates",
];

const MANIFEST: &str = "conformance/keys/test/manifest.json";
const GOLDEN_RECIPE: &str = "conformance/recipes/golden/envelope.json";
const CONTROL_ML_DSA_SIG: &str =
    "conformance/keys/test/controls/test-root-2-release-1.ml-dsa-87.sig";
const CONTROL_ES384_SIG: &str = "conformance/keys/test/controls/test-root-1-snapshot-2.es384.sig";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Run {
    fn findings(&self) -> Vec<&str> {
        self.stdout.lines().collect()
    }
}

struct Mini {
    base: PathBuf,
    root: PathBuf,
}

/// Copies the tree at `from` to `to`, leaving out the paths of `skip`
/// (from the repository root).
fn copy_tree(from: &Path, to: &Path, skip: &[&str]) {
    fs::create_dir_all(to).expect("a directory of the copy");
    let mut entries: Vec<_> = fs::read_dir(from)
        .expect("a directory of the repository")
        .map(|entry| entry.expect("an entry"))
        .collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let source = entry.path();
        let target = to.join(entry.file_name());
        let relative = source
            .strip_prefix(repository())
            .expect("under the repository")
            .to_string_lossy()
            .into_owned();
        if skip.contains(&relative.as_str()) {
            continue;
        }
        let kind = entry.file_type().expect("a file type");
        if kind.is_dir() {
            copy_tree(&source, &target, skip);
        } else {
            assert!(kind.is_file(), "{relative}: a regular file");
            fs::copy(&source, &target).expect("a file copied");
        }
    }
}

impl Mini {
    fn new(name: &str) -> Self {
        Self::without(name, &[])
    }

    /// A copy of what the member reads, without the files of `skip`.
    fn without(name: &str, skip: &[&str]) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after the epoch")
            .as_nanos();
        let unique = format!(
            "crypto-{name}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        );
        let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(unique);
        fs::create_dir_all(base.parent().expect("a parent")).expect("target tmp dir");
        fs::create_dir(&base).expect("a scratch directory that does not exist yet");
        let base = base.canonicalize().expect("scratch path");
        for part in ["home", "tmp", "repo", "bin"] {
            fs::create_dir(base.join(part)).expect("a directory of the scratch");
        }
        let root = base.join("repo");
        let conformance = repository().join("conformance");
        for schema in fs::read_dir(conformance.join("format")).expect("the format") {
            let schema = schema.expect("an entry").path();
            if schema.to_string_lossy().ends_with(".schema.json") {
                let target = root
                    .join("conformance/format")
                    .join(schema.file_name().expect("a name"));
                fs::create_dir_all(target.parent().expect("a parent")).expect("format dir");
                fs::copy(&schema, target).expect("a schema copied");
            }
        }
        for tree in COPIED {
            copy_tree(
                &conformance.join(tree),
                &root.join("conformance").join(tree),
                skip,
            );
        }
        segments::copy_into(&root, "golden/envelope");
        // The tree of declared triples, which holds none once the golden
        // entries are a recipe's.
        fs::create_dir_all(root.join("conformance/keys/test/triples")).expect("the triples");
        // The contract schemas the format schemas refer to (the shared
        // grammars), which the member loads as the lint does.
        copy_tree(
            &repository().join("crates/equipage-contract/schemas"),
            &root.join("crates/equipage-contract/schemas"),
            skip,
        );
        Mini { base, root }
    }

    fn real_path() -> std::ffi::OsString {
        std::env::var_os("PATH").expect("PATH")
    }

    fn real_openssl() -> PathBuf {
        std::env::split_paths(&Self::real_path())
            .map(|dir| dir.join("openssl"))
            .find(|candidate| candidate.is_file())
            .expect("openssl on the PATH: run through devbox")
    }

    /// A double of `openssl` in front of the real one: `body` is the shell
    /// text that answers, `$REAL` the real program. Returns the `PATH` that
    /// finds it first.
    fn double(&self, body: &str) -> std::ffi::OsString {
        let script = format!(
            "#!/bin/sh\nREAL='{}'\n{body}\n",
            Self::real_openssl().display()
        );
        let path = self.base.join("bin/openssl");
        // The executed file is never opened for writing in this process: a
        // thread forking meanwhile would hand a copy of the write descriptor
        // to its child, and starting the double would fail with ETXTBSY. The
        // text goes to a file that is never executed, and a short-lived child
        // copies it into place.
        let source = self.base.join("double.sh");
        fs::write(&source, script).expect("the double text written");
        let copied = Command::new("cp")
            .arg(&source)
            .arg(&path)
            .stdin(Stdio::null())
            .status()
            .expect("cp starts");
        assert!(copied.success(), "the double is copied into place");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("executable");
        let mut dirs = vec![self.base.join("bin")];
        dirs.extend(std::env::split_paths(&Self::real_path()));
        std::env::join_paths(dirs).expect("a PATH")
    }

    fn run_with(&self, path: &std::ffi::OsStr) -> Run {
        let output = Command::new(env!("CARGO_BIN_EXE_equipage-conformance"))
            .arg("crypto")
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

    fn run(&self) -> Run {
        self.run_with(&Self::real_path())
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        let full = self.path(relative);
        fs::create_dir_all(full.parent().expect("a parent")).expect("directories");
        fs::write(full, bytes).expect("file written");
    }

    fn read(&self, relative: &str) -> Vec<u8> {
        fs::read(self.path(relative)).expect("file read")
    }

    fn text(&self, relative: &str) -> String {
        String::from_utf8(self.read(relative)).expect("UTF-8")
    }

    /// Replaces `from` by `to` in a file, where it appears exactly once.
    fn edit(&self, relative: &str, from: &str, to: &str) {
        let text = self.text(relative);
        assert_eq!(text.matches(from).count(), 1, "{relative}: `{from}`");
        self.write(relative, text.replacen(from, to, 1).as_bytes());
    }

    /// The golden entry of `word` (`ml-dsa-87` or `es384`), from the
    /// segments of the golden recipe: writes its signing input at
    /// `keys/test/golden/<word>.input`, for a triple of the test to name,
    /// and returns its signature.
    fn golden(&self, word: &str) -> Vec<u8> {
        let segment =
            |name: &str| self.text(&format!("conformance/{}", segments::golden(word, name)));
        let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(self.read("conformance/payloads/golden/envelope.json"));
        let input = format!("{}.{payload}", segment("protected"));
        self.write(
            &format!("conformance/keys/test/golden/{word}.input"),
            input.as_bytes(),
        );
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(segment("signature"))
            .expect("a base64url segment")
    }

    /// As [`Mini::golden`], and the signature written at
    /// `keys/test/golden/<word>.sig`, for a triple of the test to name.
    fn golden_file(&self, word: &str) -> Vec<u8> {
        let signature = self.golden(word);
        self.write(
            &format!("conformance/keys/test/golden/{word}.sig"),
            &signature,
        );
        signature
    }

    /// Inverts the byte at `offset` of a file.
    fn flip(&self, relative: &str, offset: usize) {
        let mut bytes = self.read(relative);
        bytes[offset] ^= 0xFF;
        self.write(relative, &bytes);
    }
}

/// Signs, with the real `openssl` and a committed private key of the copy,
/// the file `input` into `out` (paths from the copy's root), with an
/// empty configuration; `extra` adds options (`deterministic:1`).
fn sign_ml_dsa(mini: &Mini, private: &str, input: &str, out: &str, extra: &[&str]) {
    let empty = mini.base.join("tmp/empty.cnf");
    fs::write(&empty, b"").expect("an empty configuration");
    let status = Command::new(Mini::real_openssl())
        .args(["pkeyutl", "-sign", "-rawin", "-inkey"])
        .arg(mini.path(private))
        .args(["-keyform", "DER", "-in"])
        .arg(mini.path(input))
        .arg("-out")
        .arg(mini.path(out))
        .args(extra)
        .env_clear()
        .env("HOME", mini.base.join("home"))
        .env("OPENSSL_CONF", &empty)
        .stdin(std::process::Stdio::null())
        .status()
        .expect("openssl signs");
    assert!(status.success(), "openssl pkeyutl -sign");
}

/// The findings of a run that found something and judged everything else.
fn red(run: &Run) -> Vec<&str> {
    assert_eq!(
        run.code,
        Some(1),
        "stdout: {}\nstderr: {}",
        run.stdout,
        run.stderr
    );
    assert!(!run.stderr.contains("could not judge"), "{}", run.stderr);
    run.findings()
}

/// A run that could not judge: exit 2, never an ok.
fn unjudged(run: &Run) {
    assert_eq!(
        run.code,
        Some(2),
        "stdout: {}\nstderr: {}",
        run.stdout,
        run.stderr
    );
    assert!(!run.stderr.contains("crypto: ok"), "{}", run.stderr);
}

fn has(findings: &[&str], path: &str, part: &str) -> bool {
    findings
        .iter()
        .any(|line| line.starts_with(&format!("{path}: crypto: ")) && line.contains(part))
}

fn green(run: &Run) {
    assert_eq!(
        run.code,
        Some(0),
        "stdout: {}\nstderr: {}",
        run.stdout,
        run.stderr
    );
    assert_eq!(run.stdout, "");
}

#[test]
fn the_repository_keys_pass_and_the_member_says_what_it_judged() {
    let output = Command::new(env!("CARGO_BIN_EXE_equipage-conformance"))
        .arg("crypto")
        .current_dir(repository())
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(output.stdout, b"");
    assert!(
        stderr.contains(
            "conformance:crypto: ok (23 signer(s), 46 key(s) compared, 46 imported in a fresh scratch, 46 kid(s) recomputed; 46 positive control(s) verified, 2 negative control(s) failed exactly; triples: 119 verified, 42 failed, 2 not judged by their form; 626 recipe entr(y/ies), 463 of them shared with another recipe and judged once; "
        ),
        "{stderr}"
    );
}

#[test]
fn the_copy_as_made_passes() {
    green(&Mini::new("clean").run());
}

#[test]
fn a_control_removed_is_red() {
    let mini = Mini::without(
        "control-removed",
        &["conformance/keys/test/controls/org-b-signer-2.es384.json"],
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            MANIFEST,
            "the ES384 key of `org-b-signer-2`: its control `keys/test/controls/org-b-signer-2.es384.json` is missing"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_flipped_byte_of_a_control_signature_is_red_for_each_algorithm() {
    for (sig, triple, label) in [
        (
            CONTROL_ML_DSA_SIG,
            "conformance/keys/test/controls/test-root-2-release-1.ml-dsa-87.json",
            "the ML-DSA-87 key of `test-root-2-release-1`",
        ),
        (
            CONTROL_ES384_SIG,
            "conformance/keys/test/controls/test-root-1-snapshot-2.es384.json",
            "the ES384 key of `test-root-1-snapshot-2`",
        ),
    ] {
        let mini = Mini::new("control-flipped");
        mini.flip(sig, 17);
        let run = mini.run();
        let findings = red(&run);
        assert_eq!(
            findings,
            [format!(
                "{triple}: crypto: the control of {label} gives the failure outcome: nothing is judged under this key"
            )],
            "{sig}"
        );
    }
}

#[test]
fn a_flipped_byte_of_a_golden_signature_is_red() {
    let mini = Mini::new("golden-flipped");
    let path = format!("conformance/{}", segments::golden("ml-dsa-87", "signature"));
    let mut segment = mini.read(&path);
    segment[3000] = if segment[3000] == b'A' { b'B' } else { b'A' };
    mini.write(&path, &segment);
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            GOLDEN_RECIPE,
            "/fill/signatures/0/signature: declared `verifies`, and OpenSSL gives the exact failure outcome under the ML-DSA-87 key of `org-a-signer-1`"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_swapped_key_is_red() {
    let mini = Mini::new("key-swapped");
    mini.golden_file("es384");
    mini.write(
        EXTRA,
        b"{ \"triple_format\": 1, \"alg\": \"ES384\", \"key\": { \"signer\": \"org-a-signer-2\" },\n  \"input\": \"keys/test/golden/es384.input\",\n  \"signature\": \"keys/test/golden/es384.sig\",\n  \"expect\": \"verifies\" }\n",
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            EXTRA,
            "a judged triple under the ES384 key of `org-a-signer-2` signs an input other than the key's control or an entry of a recipe"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_private_key_swapped_in_the_manifest_is_red() {
    let mini = Mini::new("private-swapped");
    mini.edit(
        MANIFEST,
        "\"private\": \"keys/test/private/org-b-signer-1.ml-dsa-87.pkcs8.der\"",
        "\"private\": \"keys/test/private/org-b-signer-3.ml-dsa-87.pkcs8.der\"",
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            MANIFEST,
            "the ML-DSA-87 key of `org-b-signer-1`: its private half, imported in a fresh scratch, gives another public key than the manifest's"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_private_key_that_does_not_load_is_a_finding_and_never_a_refused_signature() {
    let mini = Mini::new("private-garbage");
    mini.write(
        "conformance/keys/test/private/example-org-signer-3.es384.pkcs8.der",
        &[0x41; 185],
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            MANIFEST,
            "the ES384 key of `example-org-signer-3`: its private half does not import in a fresh scratch"
        ),
        "{findings:#?}"
    );
    assert!(
        !findings.iter().any(|line| line.contains("failure outcome")),
        "{findings:#?}"
    );
}

#[test]
fn an_openssl_of_another_minor_could_not_judge() {
    let mini = Mini::new("other-minor");
    let path = mini.double(
        "case $1 in version) echo 'OpenSSL 3.6.0 1 Apr 2026 (Library: OpenSSL 3.6.0 1 Apr 2026)';; *) exec \"$REAL\" \"$@\";; esac",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr.contains("`openssl version` says `OpenSSL 3.6.0"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_version_with_a_line_after_it_could_not_judge() {
    let mini = Mini::new("version-extra");
    let path = mini.double(
        "case $1 in version) \"$REAL\" \"$@\"; echo warning;; *) exec \"$REAL\" \"$@\";; esac",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr.contains("`openssl version` says `OpenSSL 3.5."),
        "{}",
        run.stderr
    );
}

#[test]
fn a_version_that_writes_on_its_standard_error_could_not_judge() {
    let mini = Mini::new("version-stderr");
    let path = mini.double(
        "case $1 in version) echo 'provider warning' >&2; exec \"$REAL\" \"$@\";; *) exec \"$REAL\" \"$@\";; esac",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr.contains(
            "wrote on its standard error, an outcome outside the measured success: provider warning"
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn a_digest_that_writes_on_its_standard_error_could_not_judge() {
    let mini = Mini::new("dgst-stderr");
    let path = mini.double(
        "case $1 in dgst) echo 'provider warning' >&2; exec \"$REAL\" \"$@\";; *) exec \"$REAL\" \"$@\";; esac",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr.contains(
            "wrote on its standard error, an outcome outside the measured success: provider warning"
        ),
        "{}",
        run.stderr
    );
}

#[test]
fn an_outcome_that_is_neither_success_nor_failure_could_not_judge() {
    // The failure line with an empty standard error: what OpenSSL prints
    // for an ES384 signature that is not DER, and no failed verification.
    let mini = Mini::new("neither");
    let path = mini.double(
        "case $1 in pkeyutl) echo 'Signature Verification Failure'; exit 1;; *) exec \"$REAL\" \"$@\";; esac",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr.contains("gives neither outcome: exit 1, standard output `Signature Verification Failure`, standard error ``"),
        "{}",
        run.stderr
    );
    assert_eq!(run.stdout, "");
}

#[test]
fn a_negative_control_that_verifies_could_not_judge() {
    let mini = Mini::new("negative-verifies");
    let path = mini.double(
        "case $1 in pkeyutl) echo 'Signature Verified Successfully'; exit 0;; *) exec \"$REAL\" \"$@\";; esac",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    for alg in ["ML-DSA-87", "ES384"] {
        assert!(
            run.stderr.contains(&format!("could not judge: the negative control of {alg}, the control of `test-root-1-root-1`")),
            "{alg}: {}",
            run.stderr
        );
    }
    assert!(
        run.stderr.contains(
            "not judged: the negative control of ML-DSA-87 did not fail exactly in this run"
        ),
        "{}",
        run.stderr
    );
}

/// A triple of the golden ML-DSA-87 entry with `expect` and `signature`
/// given.
fn golden_triple(signature: &str, expect: &str) -> String {
    format!(
        "{{ \"triple_format\": 1, \"alg\": \"ML-DSA-87\", \"key\": {{ \"signer\": \"org-a-signer-1\" }},\n  \"input\": \"keys/test/golden/ml-dsa-87.input\",\n  \"signature\": \"{signature}\",\n  \"expect\": {expect} }}\n"
    )
}

const EXTRA: &str = "conformance/keys/test/triples/extra.json";

#[test]
fn not_judged_on_a_well_formed_signature_is_red_and_its_twin_verifies() {
    // Over the control input of `org-a-signer-1`, a fresh randomised
    // signature: a triple of its own, which neither the control nor any
    // other triple declares.
    let control = |expect: &str| -> String {
        format!(
            "{{ \"triple_format\": 1, \"alg\": \"ML-DSA-87\", \"key\": {{ \"signer\": \"org-a-signer-1\" }},\n  \"input\": \"keys/test/controls/org-a-signer-1.ml-dsa-87.input\",\n  \"signature\": \"keys/test/triples/fresh.sig\",\n  \"expect\": {expect} }}\n"
        )
    };
    let sign = |mini: &Mini| {
        sign_ml_dsa(
            mini,
            "conformance/keys/test/private/org-a-signer-1.ml-dsa-87.pkcs8.der",
            "conformance/keys/test/controls/org-a-signer-1.ml-dsa-87.input",
            "conformance/keys/test/triples/fresh.sig",
            &[],
        )
    };
    let mini = Mini::new("not-judged-well-formed");
    sign(&mini);
    mini.write(EXTRA, control("{ \"not-judged\": \"length\" }").as_bytes());
    let run = mini.run();
    assert_eq!(
        red(&run),
        [format!(
            "{EXTRA}: crypto: `not-judged` (length) on a ML-DSA-87 signature of 4627 bytes under a raw key of the manifest: its declared length and form say otherwise, and a signature of the right form is judged"
        )]
    );
    let twin = Mini::new("not-judged-twin");
    sign(&twin);
    twin.write(EXTRA, control("\"verifies\"").as_bytes());
    let run = twin.run();
    green(&run);
    assert!(
        run.stderr
            .contains("triples: 3 verified, 0 failed, 0 not judged"),
        "{}",
        run.stderr
    );
}

#[test]
fn fails_on_a_signature_of_another_length_is_red_and_its_twin_is_not_judged() {
    let short = "conformance/keys/test/triples/short.sig";
    let mini = Mini::new("fails-short");
    let signature = mini.golden("ml-dsa-87");
    mini.write(short, &signature[..4626]);
    mini.write(
        EXTRA,
        golden_triple("keys/test/triples/short.sig", "\"fails\"").as_bytes(),
    );
    let run = mini.run();
    assert_eq!(
        red(&run),
        [format!(
            "{EXTRA}: crypto: `fails` declared on a ML-DSA-87 signature of 4626 bytes: another length than the 4627 of record 0002, rule 1.10 is `not-judged` and never handed to OpenSSL"
        )]
    );
    let twin = Mini::new("fails-short-twin");
    twin.golden("ml-dsa-87");
    twin.write(short, &signature[..4626]);
    twin.write(
        EXTRA,
        golden_triple(
            "keys/test/triples/short.sig",
            "{ \"not-judged\": \"length\" }",
        )
        .as_bytes(),
    );
    let run = twin.run();
    green(&run);
    assert!(
        run.stderr
            .contains("triples: 2 verified, 0 failed, 1 not judged"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_flipped_signature_declared_fails_is_confirmed() {
    let flipped = "conformance/keys/test/triples/flipped.sig";
    let mini = Mini::new("fails-confirmed");
    let mut signature = mini.golden("ml-dsa-87");
    signature[10] ^= 0xFF;
    mini.write(flipped, &signature);
    mini.write(
        EXTRA,
        golden_triple("keys/test/triples/flipped.sig", "\"fails\"").as_bytes(),
    );
    let run = mini.run();
    green(&run);
    assert!(
        run.stderr
            .contains("triples: 2 verified, 1 failed, 0 not judged"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_raw_key_that_is_not_the_located_bytes_is_red() {
    let mini = Mini::new("raw-not-located");
    let manifest = mini.text(MANIFEST);
    // The raw key of the first ES384 entry, its last coordinate byte
    // changed: still 97 bytes from 0x04.
    let start = manifest.find("\"ES384\": {").expect("an ES384 key");
    let at = start + manifest[start..].find("\"raw\": \"").expect("its raw key") + 8;
    let end = at + manifest[at..].find('"').expect("its end");
    let raw = &manifest[at..end];
    let last = raw.chars().last().expect("a character");
    let changed = format!(
        "{}{}",
        &raw[..raw.len() - 1],
        if last == 'A' { 'Q' } else { 'A' }
    );
    mini.edit(
        MANIFEST,
        &format!("\"raw\": \"{raw}\""),
        &format!("\"raw\": \"{changed}\""),
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            MANIFEST,
            "the ES384 key of `test-root-1-root-1`: its raw key is not the bytes asn1parse locates in the BIT STRING of its SubjectPublicKeyInfo"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_kid_off_its_derivation_is_red() {
    let mini = Mini::new("kid-off");
    let manifest = mini.text(MANIFEST);
    let at = manifest.find("\"kid\": \"").expect("a kid") + 8;
    let kid = &manifest[at..at + 64];
    let changed = format!(
        "{}{}",
        &kid[..63],
        if kid.ends_with('A') { 'B' } else { 'A' }
    );
    mini.edit(
        MANIFEST,
        &format!("\"kid\": \"{kid}\""),
        &format!("\"kid\": \"{changed}\""),
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            MANIFEST,
            &format!(
                "the ML-DSA-87 key of `test-root-1-root-1`: its kid `{changed}` is not `{kid}`"
            )
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_control_signed_over_another_signers_payload_is_red() {
    let mini = Mini::new("control-payload");
    mini.edit(
        MANIFEST,
        "\"control_payload\": \"payloads/controls/org-a-signer-3.json\"",
        "\"control_payload\": \"payloads/controls/org-a-signer-2.json\"",
    );
    let run = mini.run();
    let findings = red(&run);
    for word in ["ml-dsa-87", "es384"] {
        assert!(
            has(
                &findings,
                &format!("conformance/keys/test/controls/org-a-signer-3.{word}.json"),
                "a control is one entry of its signer's envelope, in its document kind and role"
            ),
            "{findings:#?}"
        );
    }
}

#[test]
fn an_entry_whose_declared_signing_input_drops_the_separator_fails() {
    // The oracle assembles what the entry declares: without the byte 0x2E
    // the signature does not verify (lint rule 8 refuses the declaration
    // too).
    let mini = Mini::new("signs-no-dot");
    let recipe = mini.text(GOLDEN_RECIPE);
    let declared = "\"signs\": [\n            \"protected\",\n            \"2E\",\n            \"payload\"\n          ]";
    assert_eq!(recipe.matches(declared).count(), 2, "{recipe}");
    mini.write(
        GOLDEN_RECIPE,
        recipe
            .replacen(
                declared,
                "\"signs\": [\n            \"protected\",\n            \"payload\"\n          ]",
                1,
            )
            .as_bytes(),
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            GOLDEN_RECIPE,
            "/fill/signatures/0/signature: declared `verifies`, and OpenSSL gives the exact failure outcome under the ML-DSA-87 key of `org-a-signer-1`"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_file_under_keys_no_one_names_is_red() {
    let mini = Mini::new("stray");
    let stray = "conformance/keys/test/private/stray.pkcs8.der";
    mini.write(stray, b"not named");
    let run = mini.run();
    assert_eq!(
        red(&run),
        [format!(
            "{stray}: crypto: a file under keys/test/ that neither the manifest, a control, a triple nor a recipe names"
        )]
    );
}

#[test]
fn a_manifest_that_is_not_marked_test_only_is_red() {
    let mini = Mini::new("not-test-only");
    mini.edit(MANIFEST, "\"test_only\": true", "\"test_only\": false");
    let run = mini.run();
    let findings = red(&run);
    assert!(has(&findings, MANIFEST, "/test_only"), "{findings:#?}");
}

#[test]
fn a_kid_shared_by_two_keys_is_red() {
    let mini = Mini::new("kid-shared");
    let manifest = mini.text(MANIFEST);
    let kids: Vec<&str> = manifest
        .match_indices("\"kid\": \"")
        .map(|(at, _)| &manifest[at + 8..at + 72])
        .collect();
    mini.edit(
        MANIFEST,
        &format!("\"kid\": \"{}\"", kids[1]),
        &format!("\"kid\": \"{}\"", kids[0]),
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            MANIFEST,
            "the kid of the ES384 key of `test-root-1-root-1` is also a kid of `test-root-1-root-1`: a key belongs to one signer and one role"
        ),
        "{findings:#?}"
    );
}

/// A triple of `alg` under a key `file` (or the golden signer when
/// `None`), over the golden input of that algorithm.
fn form_triple(alg: &str, word: &str, file: Option<&str>, signature: &str, reason: &str) -> String {
    let key = match file {
        Some(file) => format!("{{ \"file\": \"{file}\" }}"),
        None => "{ \"signer\": \"org-a-signer-1\" }".to_string(),
    };
    format!(
        "{{ \"triple_format\": 1, \"alg\": \"{alg}\", \"key\": {key},\n  \"input\": \"keys/test/golden/{word}.input\",\n  \"signature\": \"{signature}\",\n  \"expect\": {{ \"not-judged\": \"{reason}\" }} }}\n"
    )
}

/// The DER `Ecdsa-Sig-Value` of R then S, each a minimal positive
/// INTEGER.
fn der_of(rs: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    for half in [&rs[..48], &rs[48..]] {
        let start = half.iter().position(|b| *b != 0).unwrap_or(47);
        let mut value = half[start..].to_vec();
        if value[0] >= 0x80 {
            value.insert(0, 0);
        }
        body.extend([0x02, value.len() as u8]);
        body.extend(value);
    }
    let mut der = vec![0x30, body.len() as u8];
    der.extend(body);
    der
}

/// The `SubjectPublicKeyInfo` the manifest gives the `alg` key of `signer`.
fn spki_of(mini: &Mini, signer: &str, alg: &str) -> Vec<u8> {
    use base64::Engine as _;
    let manifest = mini.text(MANIFEST);
    let at = manifest
        .find(&format!("\"id\": \"{signer}\""))
        .expect("the signer");
    let at = at
        + manifest[at..]
            .find(&format!("\"{alg}\": {{"))
            .expect("its key");
    let at = at + manifest[at..].find("\"spki\": \"").expect("its spki") + 9;
    let end = at + manifest[at..].find('"').expect("its end");
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(&manifest[at..end])
        .expect("base64url")
}

const DER: &str = "conformance/keys/test/triples/der.sig";
const WRAPPED: &str = "conformance/keys/test/triples/wrapped.der";
const COMPRESSED: &str = "conformance/keys/test/triples/compressed.pub";

/// Writes the three `not-judged` triples and their files.
fn write_forms(mini: &Mini, der: &[u8], wrapped: &[u8], compressed: &[u8]) {
    mini.golden_file("es384");
    mini.write(DER, der);
    mini.write(WRAPPED, wrapped);
    mini.write(COMPRESSED, compressed);
    for (name, key, signature, reason) in [
        (
            "form-der",
            None,
            "keys/test/triples/der.sig",
            "der-signature",
        ),
        (
            "form-wrapped",
            Some("keys/test/triples/wrapped.der"),
            // Not the golden signature: under the golden signer's own SPKI
            // that would be the golden triple declared again.
            "keys/test/controls/org-a-signer-1.es384.sig",
            "wrapped-key",
        ),
        (
            "form-compressed",
            Some("keys/test/triples/compressed.pub"),
            "keys/test/golden/es384.sig",
            "compressed-point",
        ),
    ] {
        mini.write(
            &format!("conformance/keys/test/triples/{name}.json"),
            form_triple("ES384", "es384", key, signature, reason).as_bytes(),
        );
    }
}

#[test]
fn each_not_judged_reason_is_held_to_its_declared_form() {
    let mini = Mini::new("forms");
    let rs = mini.golden_file("es384");
    let der = der_of(&rs);
    let spki = spki_of(&mini, "org-a-signer-1", "ES384");
    let ml_dsa_spki = spki_of(&mini, "org-a-signer-1", "ML-DSA-87");
    let mut point = vec![0x02];
    point.extend_from_slice(&spki[24..72]);
    write_forms(&mini, &der, &spki, &point);
    let run = mini.run();
    green(&run);
    assert!(
        run.stderr
            .contains("triples: 2 verified, 0 failed, 3 not judged"),
        "{}",
        run.stderr
    );

    // Each reason on what has another form: R then S, lookalikes of a DER
    // signature and of a wrapped key, a raw key, a key of another
    // algorithm, an uncompressed prefix.
    // A byte after the two INTEGERs inside the sequence, and a sequence
    // length one more than its body: each seen by one check alone.
    let mut trailing = [der.clone(), vec![0]].concat();
    trailing[1] += 1;
    let mut longer = der.clone();
    longer[1] += 1;
    let raw = spki[23..].to_vec();
    let truncated = spki[..spki.len() - 1].to_vec();
    let mut uncompressed = point.clone();
    uncompressed[0] = 0x04;
    // A SubjectPublicKeyInfo of P-384 whose consistent lengths wrap a key
    // of 49 bytes, not the 97 of rule 2.1.
    let mut bit_string = vec![0x03, 50, 0x00];
    bit_string.extend_from_slice(&spki[23..72]);
    let inner = [&spki[2..20], &bit_string[..]].concat();
    let short_key = [vec![0x30, inner.len() as u8], inner].concat();
    let mut point_05 = spki.clone();
    point_05[23] = 0x05;
    let lookalike = vec![0x30, 0x02, 0xFF, 0xFF];
    let one_byte = vec![0x30];
    // R then S of another signature than the golden one: over the golden
    // input, the golden signature would be the golden triple again.
    let other_rs = mini.read("conformance/keys/test/controls/org-a-signer-2.es384.sig");
    for (name, der_bytes, wrapped_bytes, compressed_bytes, file) in [
        ("form-der-rs", &other_rs, &spki, &point, "form-der.json"),
        (
            "form-der-lookalike",
            &lookalike,
            &spki,
            &point,
            "form-der.json",
        ),
        (
            "form-der-trailing",
            &trailing,
            &spki,
            &point,
            "form-der.json",
        ),
        ("form-der-longer", &longer, &spki, &point, "form-der.json"),
        (
            "form-wrapped-one-byte",
            &der,
            &one_byte,
            &point,
            "form-wrapped.json",
        ),
        ("form-wrapped-raw", &der, &raw, &point, "form-wrapped.json"),
        (
            "form-wrapped-other-alg",
            &der,
            &ml_dsa_spki,
            &point,
            "form-wrapped.json",
        ),
        (
            "form-wrapped-truncated",
            &der,
            &truncated,
            &point,
            "form-wrapped.json",
        ),
        (
            "form-wrapped-point-05",
            &der,
            &point_05,
            &point,
            "form-wrapped.json",
        ),
        (
            "form-wrapped-short-key",
            &der,
            &short_key,
            &point,
            "form-wrapped.json",
        ),
        (
            "form-compressed",
            &der,
            &spki,
            &uncompressed,
            "form-compressed.json",
        ),
    ] {
        let mini = Mini::new(name);
        write_forms(&mini, der_bytes, wrapped_bytes, compressed_bytes);
        let run = mini.run();
        let findings = red(&run);
        assert_eq!(findings.len(), 1, "{name}: {findings:#?}");
        assert!(
            findings[0].starts_with(&format!(
                "conformance/keys/test/triples/{file}: crypto: `not-judged`"
            )),
            "{name}: {findings:#?}"
        );
    }
}

#[test]
fn a_judged_triple_under_a_key_file_is_red() {
    let mini = Mini::new("judged-key-file");
    mini.golden_file("es384");
    mini.write("conformance/keys/test/triples/key.der", &[0x30; 120]);
    mini.write(
        EXTRA,
        b"{ \"triple_format\": 1, \"alg\": \"ES384\", \"key\": { \"file\": \"keys/test/triples/key.der\" },\n  \"input\": \"keys/test/golden/es384.input\",\n  \"signature\": \"keys/test/golden/es384.sig\",\n  \"expect\": \"verifies\" }\n",
    );
    let run = mini.run();
    assert_eq!(
        red(&run),
        [format!(
            "{EXTRA}: crypto: `verifies` under a key file: only a not-judged triple names a key file; a judged triple names a signer of the manifest"
        )]
    );
}

/// Removes the blocks of `signers` from the manifest, and names nothing
/// else: their files stay, which the layout check then reports.
fn remove_signers(mini: &Mini, signers: &[&str]) {
    let manifest = mini.text(MANIFEST);
    let mut blocks: Vec<&str> = manifest.split("\n    { \"id\": \"").collect();
    let head = blocks.remove(0);
    let kept: Vec<&str> = blocks
        .into_iter()
        .filter(|block| {
            !signers
                .iter()
                .any(|id| block.starts_with(&format!("{id}\"")))
        })
        .collect();
    let mut text = head.to_string();
    for (position, block) in kept.iter().enumerate() {
        text.push_str("\n    { \"id\": \"");
        let last = position + 1 == kept.len();
        let block = block
            .strip_suffix("\n  ]\n}\n")
            .unwrap_or(block)
            .trim_end_matches(',');
        text.push_str(block);
        if !last {
            text.push(',');
        }
    }
    text.push_str("\n  ]\n}\n");
    mini.write(MANIFEST, text.as_bytes());
}

fn inventory_red(name: &str, signers: &[&str], issuer: &str, found: usize, expected: usize) {
    let mini = Mini::new(name);
    remove_signers(&mini, signers);
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            MANIFEST,
            &format!(
                "`{issuer}` has {found} signer(s), and the inventory of record 0007, section 4, rule 8 gives it {expected}"
            )
        ),
        "{findings:#?}"
    );
}

#[test]
fn the_manifest_rebuilt_by_the_helper_with_no_signer_removed_passes() {
    let mini = Mini::new("cut-none");
    remove_signers(&mini, &[]);
    green(&mini.run());
}

#[test]
fn a_root_signer_removed_is_red() {
    inventory_red(
        "cut-root",
        &["test-root-2-snapshot-1"],
        "test-root-2/snapshot",
        1,
        2,
    );
}

#[test]
fn an_organisation_signer_removed_is_red() {
    inventory_red("cut-org-signer", &["org-b-signer-2"], "org-b", 2, 3);
}

#[test]
fn an_organisation_removed_is_red() {
    inventory_red(
        "cut-org",
        &[
            "example-org-signer-1",
            "example-org-signer-2",
            "example-org-signer-3",
        ],
        "example-org",
        0,
        3,
    );
}

#[test]
fn a_signer_of_an_issuer_outside_the_inventory_is_red() {
    let mini = Mini::new("issuer-outside");
    mini.edit(
        MANIFEST,
        "\"id\": \"org-b-signer-3\", \"issuer\": { \"org\": \"org-b\" }",
        "\"id\": \"org-b-signer-3\", \"issuer\": { \"org\": \"org-c\" }",
    );
    let run = mini.run();
    let findings = red(&run);
    assert!(
        has(
            &findings,
            MANIFEST,
            "`org-b-signer-3` belongs to `org-c`, which is no issuer of the inventory"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_signer_held_for_a_vector_leaves_its_issuer_short_of_the_inventory() {
    // Held for one negative, `org-a-signer-3` no longer counts among the
    // three signers of `org-a`.
    let mini = Mini::new("held");
    mini.edit(
        MANIFEST,
        "\"id\": \"org-a-signer-3\", \"issuer\": { \"org\": \"org-a\" }, \"held_for\": null",
        "\"id\": \"org-a-signer-3\", \"issuer\": { \"org\": \"org-a\" }, \"held_for\": \"verify/delegation/one-key-under-two-signers\"",
    );
    let run = mini.run();
    let findings = red(&run);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(
        has(
            &findings,
            MANIFEST,
            "`org-a` has 2 signer(s), and the inventory of record 0007, section 4, rule 8 gives it 3"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_signer_held_for_a_vector_is_outside_the_inventory_and_has_keys_of_its_own() {
    // A fourth signer of `org-a`, held for one negative: not counted in the
    // three of the inventory, and its keys, those of `org-a-signer-3`
    // written again, are another signer's.
    let mini = Mini::new("held-fourth");
    let manifest = mini.text(MANIFEST);
    let start = manifest
        .find("    { \"id\": \"org-a-signer-3\"")
        .expect("the block");
    let end = manifest
        .find("    { \"id\": \"org-b-signer-1\"")
        .expect("the next block");
    let fourth = manifest[start..end]
        .replace("org-a-signer-3\"", "org-a-signer-4\"")
        .replacen(
            "\"held_for\": null",
            "\"held_for\": \"verify/no/such-vector\"",
            1,
        );
    let text = format!("{}{fourth}{}", &manifest[..end], &manifest[end..]);
    mini.write(MANIFEST, text.as_bytes());
    let run = mini.run();
    let findings = red(&run);
    assert!(
        !findings
            .iter()
            .any(|finding| finding.contains("`org-a` has")),
        "{findings:#?}"
    );
    assert!(
        has(
            &findings,
            MANIFEST,
            "the kid of the ML-DSA-87 key of `org-a-signer-4` is also a kid of `org-a-signer-3`: a key belongs to one signer and one role"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_triple_over_an_input_of_no_recipe_and_no_control_is_red() {
    // A root key signs a profile entry with no paired entry: a signature
    // that verifies, over an input outside its signer's role.
    use base64::Engine as _;
    let b64u = |bytes: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let mini = Mini::new("unassembled");
    let manifest = mini.text(MANIFEST);
    let at = manifest.find("\"kid\": \"").expect("a kid") + 8;
    let kid = &manifest[at..at + 64];
    let protected =
        format!("{{\"alg\":\"ML-DSA-87\",\"kid\":\"{kid}\",\"typ\":\"equipage-profile-v1+json\"}}");
    let payload = mini.read("conformance/payloads/golden/envelope.json");
    let input = format!("{}.{}", b64u(protected.as_bytes()), b64u(&payload));
    mini.write("conformance/keys/test/triples/root.input", input.as_bytes());
    sign_ml_dsa(
        &mini,
        "conformance/keys/test/private/test-root-1-root-1.ml-dsa-87.pkcs8.der",
        "conformance/keys/test/triples/root.input",
        "conformance/keys/test/triples/root.sig",
        &["-pkeyopt", "deterministic:1"],
    );
    mini.write(
        EXTRA,
        b"{ \"triple_format\": 1, \"alg\": \"ML-DSA-87\", \"key\": { \"signer\": \"test-root-1-root-1\" },\n  \"input\": \"keys/test/triples/root.input\",\n  \"signature\": \"keys/test/triples/root.sig\",\n  \"expect\": \"verifies\" }\n",
    );
    let run = mini.run();
    assert_eq!(
        red(&run),
        [format!(
            "{EXTRA}: crypto: a judged triple under the ML-DSA-87 key of `test-root-1-root-1` signs an input other than the key's control or an entry of a recipe: lint rule 8 holds those to their signer and role (record 0007, section 4, rule 9), and no other input is judged"
        )]
    );
}

#[test]
fn a_triple_declared_twice_is_judged_once_and_red() {
    // A triple file that declares the golden recipe's ES384 entry again.
    let mini = Mini::new("duplicate");
    mini.golden_file("es384");
    mini.write(
        "conformance/keys/test/triples/twice.json",
        b"{ \"triple_format\": 1, \"alg\": \"ES384\", \"key\": { \"signer\": \"org-a-signer-1\" },\n  \"input\": \"keys/test/golden/es384.input\",\n  \"signature\": \"keys/test/golden/es384.sig\",\n  \"expect\": \"verifies\" }\n",
    );
    let run = mini.run();
    assert_eq!(
        red(&run),
        [
            "conformance/keys/test/triples/twice.json: crypto: the same triple as `recipes/golden/envelope.json`: the same key, signing input and signature are judged once, and declared once"
        ]
    );
    assert!(
        run.stderr.contains("triples: 2 verified, 0 failed"),
        "{}",
        run.stderr
    );
}

/// A DER `Ecdsa-Sig-Value` of exactly 96 bytes: two INTEGERs of 45 bytes.
fn der_of_96() -> Vec<u8> {
    let mut der = vec![0x30, 0x5E];
    for fill in [0x11, 0x22] {
        der.extend([0x02, 45]);
        der.extend(std::iter::repeat_n(fill, 45));
    }
    assert_eq!(der.len(), 96);
    der
}

fn der_96_triple(expect: &str) -> String {
    format!(
        "{{ \"triple_format\": 1, \"alg\": \"ES384\", \"key\": {{ \"signer\": \"org-a-signer-1\" }},\n  \"input\": \"keys/test/golden/es384.input\",\n  \"signature\": \"keys/test/triples/der96.sig\",\n  \"expect\": {expect} }}\n"
    )
}

#[test]
fn a_der_signature_of_96_bytes_is_not_judged_and_never_read_as_r_and_s() {
    let mini = Mini::new("der-96");
    mini.golden("es384");
    mini.write("conformance/keys/test/triples/der96.sig", &der_of_96());
    mini.write(
        EXTRA,
        der_96_triple("{ \"not-judged\": \"der-signature\" }").as_bytes(),
    );
    let run = mini.run();
    green(&run);
    assert!(
        run.stderr
            .contains("triples: 2 verified, 0 failed, 1 not judged"),
        "{}",
        run.stderr
    );
    let twin = Mini::new("der-96-fails");
    twin.golden("es384");
    twin.write("conformance/keys/test/triples/der96.sig", &der_of_96());
    twin.write(EXTRA, der_96_triple("\"fails\"").as_bytes());
    let run = twin.run();
    assert_eq!(
        red(&run),
        [format!(
            "{EXTRA}: crypto: `fails` declared on an ES384 signature of 96 bytes that walks as a DER `Ecdsa-Sig-Value`: a DER signature is `not-judged` (der-signature), never read as R and S nor handed to OpenSSL"
        )]
    );
    assert!(run.stderr.contains("0 failed"), "{}", run.stderr);
}

#[test]
fn a_not_judged_triple_declared_twice_is_red_and_counted_once() {
    let mini = Mini::new("not-judged-twice");
    let signature = mini.golden("ml-dsa-87");
    mini.write(
        "conformance/keys/test/triples/short.sig",
        &signature[..4626],
    );
    let triple = golden_triple(
        "keys/test/triples/short.sig",
        "{ \"not-judged\": \"length\" }",
    );
    mini.write("conformance/keys/test/triples/one.json", triple.as_bytes());
    mini.write("conformance/keys/test/triples/two.json", triple.as_bytes());
    let run = mini.run();
    assert_eq!(
        red(&run),
        [
            "conformance/keys/test/triples/two.json: crypto: the same triple as `keys/test/triples/one.json`: the same key, signing input and signature are judged once, and declared once"
        ]
    );
    assert!(run.stderr.contains("1 not judged"), "{}", run.stderr);
}

#[test]
fn a_symbolic_link_under_the_triples_is_red_for_the_member_alone() {
    let mini = Mini::new("link");
    std::os::unix::fs::symlink(
        "../controls/org-a-signer-1.es384.json",
        mini.path("conformance/keys/test/triples/extra.json"),
    )
    .expect("a link in the copy");
    let run = mini.run();
    assert_eq!(
        red(&run),
        [
            "conformance/keys/test/triples/extra.json: lint-1: a symbolic link: the index holds bytes, and a link may point outside the roots"
        ]
    );
}

#[test]
fn a_control_declared_again_as_a_triple_is_red_and_not_judged_again() {
    let mini = Mini::new("control-reused");
    let control = mini.read("conformance/keys/test/controls/org-a-signer-1.es384.json");
    mini.write("conformance/keys/test/triples/reused.json", &control);
    let run = mini.run();
    assert_eq!(
        red(&run),
        [
            "conformance/keys/test/triples/reused.json: crypto: the same triple as `keys/test/controls/org-a-signer-1.es384.json`: the same key, signing input and signature are judged once, and declared once"
        ]
    );
    assert!(
        run.stderr.contains("46 positive control(s) verified, 2 negative control(s) failed exactly; triples: 2 verified, 0 failed, 0 not judged"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_schema_outside_the_profile_is_red_for_the_member_alone() {
    let mini = Mini::new("profile");
    mini.edit(
        "conformance/format/triple.schema.json",
        "\"$id\": \"urn:equipage:conformance:triple:1\",",
        "\"$id\": \"urn:equipage:conformance:triple:1\",\n  \"x-ignored\": true,",
    );
    let run = mini.run();
    let findings = red(&run);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(
        findings[0].starts_with("conformance/format/triple.schema.json: lint-2: "),
        "{findings:#?}"
    );
}

/// A copy holding the three `not-judged` forms, each of the right form.
fn mini_with_forms(name: &str) -> Mini {
    let mini = Mini::new(name);
    let rs = mini.golden_file("es384");
    let spki = spki_of(&mini, "org-a-signer-1", "ES384");
    let mut point = vec![0x02];
    point.extend_from_slice(&spki[24..72]);
    write_forms(&mini, &der_of(&rs), &spki, &point);
    mini
}

/// A run that could not judge and found nothing: exit 2, no finding.
fn unjudged_alone(run: &Run, part: &str) {
    unjudged(run);
    assert_eq!(run.stdout, "", "{}", run.stderr);
    assert!(run.stderr.contains(part), "{}", run.stderr);
}

#[test]
fn a_wrapped_key_whose_parse_dies_by_a_signal_could_not_judge() {
    let mini = mini_with_forms("wrapped-signal");
    let path =
        mini.double("case \"$*\" in *wrapped.der*) kill -9 $$;; esac\nexec \"$REAL\" \"$@\"");
    unjudged_alone(
        &mini.run_with(&path),
        "asn1parse gives neither a listing nor a refusal of the key file: ended by a signal",
    );
}

#[test]
fn a_wrapped_key_whose_parse_exits_with_another_code_could_not_judge() {
    let mini = mini_with_forms("wrapped-exit-3");
    let path = mini.double("case \"$*\" in *wrapped.der*) exit 3;; esac\nexec \"$REAL\" \"$@\"");
    unjudged_alone(
        &mini.run_with(&path),
        "asn1parse gives neither a listing nor a refusal of the key file: exit 3",
    );
}

#[test]
fn a_manifest_key_whose_parse_dies_by_a_signal_could_not_judge() {
    let mini = Mini::new("spki-signal");
    let path = mini.double(
        "case \"$*\" in *test-root-1-root-1.ml-dsa-87.spki.der*) kill -9 $$;; esac\nexec \"$REAL\" \"$@\"",
    );
    unjudged_alone(
        &mini.run_with(&path),
        "the ML-DSA-87 key of `test-root-1-root-1`: asn1parse gives neither a listing nor a refusal of its SubjectPublicKeyInfo: ended by a signal",
    );
}

#[test]
fn an_import_that_dies_by_a_signal_could_not_judge() {
    // The first import alone dies: the ML-DSA-87 key of the first signer.
    let mini = Mini::new("import-signal");
    let path = mini.double(
        "if [ \"$1\" = pkey ] && mkdir \"$TMPDIR/import-once\" 2>/dev/null; then kill -9 $$; fi\nexec \"$REAL\" \"$@\"",
    );
    unjudged_alone(
        &mini.run_with(&path),
        "the ML-DSA-87 key of `test-root-1-root-1`: the import of its private half in a fresh scratch gives neither success nor a refusal: ended by a signal",
    );
}

#[test]
fn an_import_that_exits_with_another_code_could_not_judge() {
    let mini = Mini::new("import-exit-3");
    let path = mini.double(
        "if [ \"$1\" = pkey ] && mkdir \"$TMPDIR/import-once\" 2>/dev/null; then exit 3; fi\nexec \"$REAL\" \"$@\"",
    );
    unjudged_alone(
        &mini.run_with(&path),
        "gives neither success nor a refusal: exit 3",
    );
}

// #162: a signature segment of another form.

/// A copy of the golden recipe whose first signature segment is `make` of the
/// golden one, the entry declared `expect`; `named` tells whether a
/// `slot-form` operation names that slot.
fn formed(name: &str, make: &dyn Fn(&str) -> String, expect: &str, named: bool) -> Run {
    let mini = Mini::new(name);
    let golden = segments::golden("ml-dsa-87", "signature");
    let segment = String::from_utf8(mini.read(&format!("conformance/{golden}"))).expect("ASCII");
    mini.write(
        "conformance/segments/golden/formed.b64u",
        make(&segment).as_bytes(),
    );
    let operation = if named {
        "\"operation\": { \"op\": \"slot-form\", \"at\": \"/signatures/0/signature\" },\n  \"fixture\": \"format/fixtures/envelope/reject-padding.json\","
    } else {
        ""
    };
    let recipe = String::from_utf8(mini.read(GOLDEN_RECIPE))
        .expect("UTF-8")
        .replace("  \"permutation_of\": \"golden/envelope-reversed\",\n", "")
        .replace(
            "  \"pinned\": \"keys/test/golden/envelope.bytes\",\n",
            operation,
        )
        .replace(&golden, "segments/golden/formed.b64u")
        .replacen("\"verifies\"", &format!("\"{expect}\""), 1);
    assert!(recipe.contains("segments/golden/formed.b64u"));
    mini.write(FORMED, recipe.as_bytes());
    mini.run()
}

const FORMED: &str = "conformance/recipes/golden/formed.json";

/// What makes a segment of another form out of a strict one.
type Form = fn(&str) -> String;

#[test]
fn a_signature_segment_an_operation_names_is_judged_by_the_value_it_holds() {
    let forms: [(&str, Form); 5] = [
        ("padding", |segment| format!("{segment}==")),
        ("space", |segment| {
            format!("{} {}", &segment[..9], &segment[9..])
        }),
        ("line-break", |segment| {
            format!("{}\\n{}", &segment[..9], &segment[9..])
        }),
        ("alphabet", |segment| {
            segment.replace('-', "+").replace('_', "/")
        }),
        ("unused-bits", |segment| {
            // 4 627 bytes leave four unused bits, zero in the strict form.
            let last = segment.chars().last().expect("a segment");
            let other = char::from(last as u8 + 1);
            format!("{}{other}", &segment[..segment.len() - 1])
        }),
    ];
    for (name, make) in forms {
        green(&formed(&format!("formed-{name}"), &make, "verifies", true));
    }
}

#[test]
fn a_signature_segment_of_another_form_no_operation_names_is_not_judged() {
    let run = formed(
        "formed-unnamed",
        &|segment| format!("{segment}=="),
        "verifies",
        false,
    );
    let findings = red(&run);
    assert!(
        has(
            &findings,
            FORMED,
            "/fill/signatures/0/signature: the signature segment is not base64url of the strict form of record 0002, rule 1.3, and nothing can be judged of it"
        ),
        "{findings:#?}"
    );
}

#[test]
fn a_signature_segment_of_another_form_that_holds_another_value_does_not_verify() {
    let flipped = |segment: &str| {
        let mut bytes = segment.as_bytes().to_vec();
        bytes[3000] = if bytes[3000] == b'A' { b'B' } else { b'A' };
        format!("{}==", String::from_utf8(bytes).expect("ASCII"))
    };
    let run = formed("formed-flipped", &flipped, "verifies", true);
    let findings = red(&run);
    assert!(
        has(
            &findings,
            FORMED,
            "/fill/signatures/0/signature: declared `verifies`, and OpenSSL gives the exact failure outcome under the ML-DSA-87 key of `org-a-signer-1`"
        ),
        "{findings:#?}"
    );
    // A raw line feed leaves no JSON text: the segment holds no value.
    let run = formed(
        "formed-raw",
        &|segment| format!("{}\n{}", &segment[..9], &segment[9..]),
        "verifies",
        true,
    );
    assert!(
        has(&red(&run), FORMED, "nothing can be judged of it"),
        "{}",
        run.stdout
    );
}
