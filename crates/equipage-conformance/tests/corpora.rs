//! `conformance:corpora` as the gate runs it: the built binary, the real
//! `openssl` (or a double that stands in front of it), on a copy of the
//! corpora under the test's own scratch.
//!
//! The corpus files are pinned by SHA-384 in the member, so a copy that must
//! pass holds the real bytes: each file is hard-linked into the scratch when
//! the test leaves it alone, and copied or rewritten when the test changes
//! it, so the repository's own files are never written through a link.
//! Nothing is ever deleted.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// What the member reads besides the corpora: the manifest, the controls of
/// the test keys and the payloads of the controls.
const COPIED: [&str; 2] = ["keys", "payloads/controls"];

const MAPPING: &str = "conformance/corpora/mapping.json";
const WYCHEPROOF_RECORD: &str = "conformance/corpora/wycheproof/source.json";
const ACVP_RECORD: &str = "conformance/corpora/acvp/source.json";
const ACVP_PROMPT: &str =
    "conformance/corpora/acvp/gen-val/json-files/ML-DSA-sigVer-FIPS204/prompt.json";
const ACVP_RESULTS: &str =
    "conformance/corpora/acvp/gen-val/json-files/ML-DSA-sigVer-FIPS204/expectedResults.json";
const LICENCE: &str = "conformance/corpora/wycheproof/LICENSE";
const NOTICE: &str = "conformance/corpora/acvp/LICENSE-NIST.md";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

struct Mini {
    base: PathBuf,
    root: PathBuf,
}

/// Copies a tree of small files.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("a directory of the copy");
    for entry in fs::read_dir(from).expect("a directory of the repository") {
        let entry = entry.expect("an entry");
        let kind = entry.file_type().expect("a file type");
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            assert!(kind.is_file(), "{}: a regular file", entry.path().display());
            fs::copy(entry.path(), target).expect("a file copied");
        }
    }
}

/// Links the files of the corpora tree into the copy, leaving out `omit`
/// (paths from the repository root) and the files of `rewrite`, which the
/// caller writes.
fn link_tree(from: &Path, to: &Path, omit: &[&str]) {
    fs::create_dir_all(to).expect("a directory of the copy");
    for entry in fs::read_dir(from).expect("a directory of the corpora") {
        let entry = entry.expect("an entry");
        let source = entry.path();
        let target = to.join(entry.file_name());
        let relative = source
            .strip_prefix(repository())
            .expect("under the repository")
            .to_string_lossy()
            .into_owned();
        if omit.contains(&relative.as_str()) {
            continue;
        }
        if entry.file_type().expect("a file type").is_dir() {
            link_tree(&source, &target, omit);
        } else if fs::hard_link(&source, &target).is_err() {
            fs::copy(&source, &target).expect("a file copied");
        }
    }
}

impl Mini {
    fn new(name: &str) -> Self {
        Self::without(name, &[])
    }

    /// A copy without the files of `omit`, which the test may write.
    fn without(name: &str, omit: &[&str]) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after the epoch")
            .as_nanos();
        let unique = format!(
            "corpora-{name}-{}-{nanos}-{}",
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
            );
        }
        link_tree(
            &conformance.join("corpora"),
            &root.join("conformance/corpora"),
            omit,
        );
        copy_tree(
            &repository().join("crates/equipage-contract/schemas"),
            &root.join("crates/equipage-contract/schemas"),
        );
        Mini { base, root }
    }

    fn real_openssl() -> PathBuf {
        std::env::split_paths(&std::env::var_os("PATH").expect("PATH"))
            .map(|dir| dir.join("openssl"))
            .find(|candidate| candidate.is_file())
            .expect("openssl on the PATH: run through devbox")
    }

    /// A double of `openssl` in front of the real one; `body` is the shell
    /// text that answers, `$REAL` the real program.
    fn double(&self, body: &str) -> std::ffi::OsString {
        let script = format!(
            "#!/bin/sh\nREAL='{}'\n{body}\n",
            Self::real_openssl().display()
        );
        let path = self.base.join("bin/openssl");
        // The executed file is never opened for writing in this process: a
        // short-lived child copies the text into place.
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
        dirs.extend(std::env::split_paths(
            &std::env::var_os("PATH").expect("PATH"),
        ));
        std::env::join_paths(dirs).expect("a PATH")
    }

    fn run_with(&self, path: &std::ffi::OsStr) -> Run {
        let output = Command::new(env!("CARGO_BIN_EXE_equipage-conformance"))
            .arg("corpora")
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
        self.run_with(&std::env::var_os("PATH").expect("PATH"))
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        let full = self.path(relative);
        fs::create_dir_all(full.parent().expect("a parent")).expect("directories");
        fs::write(full, bytes).expect("file written");
    }

    /// The bytes of a file of the repository, to write a changed copy.
    fn original(relative: &str) -> Vec<u8> {
        fs::read(repository().join(relative)).expect("a file of the repository")
    }
}

/// The text of the mapping without the first class named `name`: a class is
/// an object of eight spaces of indentation.
fn without_class(mapping: &str, name: &str) -> String {
    let at = mapping
        .find(&format!("\"name\": \"{name}\""))
        .expect("the class");
    let start = mapping[..at].rfind("        {\n").expect("its start");
    let end = at + mapping[at..].find("\n        },\n").expect("its end") + "\n        },\n".len();
    format!("{}{}", &mapping[..start], &mapping[end..])
}

fn unjudged(run: &Run) {
    assert_eq!(run.code, Some(2), "{}\n{}", run.stdout, run.stderr);
}

fn red(run: &Run) {
    assert_eq!(run.code, Some(1), "{}\n{}", run.stdout, run.stderr);
}

#[test]
fn the_corpora_agree_case_by_case_and_the_member_says_what_it_judged() {
    let output = Command::new(env!("CARGO_BIN_EXE_equipage-conformance"))
        .arg("corpora")
        .current_dir(repository())
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(output.stdout, b"");
    assert!(
        stderr.contains(
            "conformance:corpora: ok (566 case(s) read, 540 agreed with their expectation, 0 disagreement(s), 26 set aside by a class, 4 of those by a key that does not load; 107 key(s) under a valid case of their own, 58 key(s) holding 60 judged case(s) under the controls of their algorithm; 2 positive control(s) and 2 negative control(s) of the pkeyutl form, 4 of the dgst form; "
        ),
        "{stderr}"
    );
}

#[test]
fn a_signature_made_with_a_context_is_expected_refused() {
    // Without the class of the non-empty context, the two valid cases of
    // Wycheproof made with one (tcIds 3 and 4) are expected accepted, and
    // OpenSSL, which verifies with the empty context, refuses them.
    let mini = Mini::without("context", &[MAPPING]);
    let mapping = Mini::original(MAPPING);
    let mapping = String::from_utf8(mapping).expect("UTF-8");
    mini.write(
        MAPPING,
        without_class(&mapping, "context-not-empty").as_bytes(),
    );
    let run = mini.run();
    red(&run);
    for case in ["tcId 3: expected accepted", "tcId 4: expected accepted"] {
        assert!(run.stdout.contains(case), "{}", run.stdout);
    }
    assert!(
        run.stdout.contains("the classes are"),
        "the class sequence is part of the mapping: {}",
        run.stdout
    );
}

#[test]
fn a_moved_count_is_a_finding() {
    let mini = Mini::without("count", &[MAPPING]);
    let mapping = String::from_utf8(Mini::original(MAPPING)).expect("UTF-8");
    mini.write(
        MAPPING,
        mapping
            .replacen("\"count\": 227,", "\"count\": 226,", 1)
            .as_bytes(),
    );
    let run = mini.run();
    red(&run);
    assert!(
        run.stdout
            .contains("class `rest`: `count` pins 226, the file gives 227"),
        "{}",
        run.stdout
    );
}

#[test]
fn one_changed_byte_of_a_copied_file_is_red() {
    // The index is not read: a changed file whose index line was written
    // again is still red against the digest the upstream commit gives.
    let mini = Mini::without("byte", &[LICENCE, NOTICE]);
    let mut licence = Mini::original(LICENCE);
    licence[100] ^= 0x01;
    mini.write(LICENCE, &licence);
    let mut notice = Mini::original(NOTICE);
    let last = notice.len() - 1;
    notice[last] = b'!';
    mini.write(NOTICE, &notice);
    let run = mini.run();
    red(&run);
    for file in [LICENCE, NOTICE] {
        assert!(
            run.stdout
                .contains(&format!("{file}: crypto: its SHA-384 is")),
            "{}",
            run.stdout
        );
    }
}

#[test]
fn a_file_the_inventory_does_not_name_is_a_finding() {
    let mini = Mini::new("extra");
    mini.write(
        "conformance/corpora/wycheproof/testvectors_v1/extra.json",
        b"{}\n",
    );
    let run = mini.run();
    red(&run);
    assert!(
        run.stdout
            .contains("a file under corpora/ that no pinned corpus identity"),
        "{}",
        run.stdout
    );
}

#[test]
fn a_whole_source_removed_with_its_files_is_a_finding() {
    // The files, the record and the entry of the mapping of one source,
    // all gone: nothing left to disagree, and the inventory says so.
    let acvp = [
        ACVP_RECORD,
        NOTICE,
        "conformance/corpora/acvp/gen-val/json-files/ML-DSA-sigVer-FIPS204/prompt.json",
        "conformance/corpora/acvp/gen-val/json-files/ML-DSA-sigVer-FIPS204/expectedResults.json",
        MAPPING,
    ];
    let mini = Mini::without("source", &acvp);
    let mapping = String::from_utf8(Mini::original(MAPPING)).expect("UTF-8");
    let at = mapping
        .find("    {\n      \"id\": \"acvp/ml-dsa-sigver\"")
        .expect("the source");
    let close = at + mapping[at..].find("\n    }\n  ],").expect("its end");
    let before = mapping[..at].trim_end().trim_end_matches(',').to_string();
    mini.write(
        MAPPING,
        format!("{before}{}", &mapping[close + "\n    }".len()..]).as_bytes(),
    );
    let run = mini.run();
    red(&run);
    assert!(
        run.stdout
            .contains("prompt.json: crypto: a file of the pinned corpus inventory"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout.contains("no source `acvp/ml-dsa-sigver`"),
        "{}",
        run.stdout
    );
}

#[test]
fn a_source_record_is_held_to_its_schema_and_to_its_pin() {
    let mini = Mini::without("record", &[WYCHEPROOF_RECORD, ACVP_RECORD]);
    let wycheproof = String::from_utf8(Mini::original(WYCHEPROOF_RECORD)).expect("UTF-8");
    mini.write(
        WYCHEPROOF_RECORD,
        wycheproof
            .replacen(
                "\"source\": \"wycheproof\",",
                "\"source\": \"wycheproof\",\n  \"extra\": 1,",
                1,
            )
            .as_bytes(),
    );
    let acvp = String::from_utf8(Mini::original(ACVP_RECORD)).expect("UTF-8");
    mini.write(
        ACVP_RECORD,
        acvp.replacen(
            "3adf0837732eab0f801b387692b2db2166687208",
            "0000000000000000000000000000000000000000",
            1,
        )
        .as_bytes(),
    );
    let run = mini.run();
    red(&run);
    assert!(
        run.stdout.contains("wycheproof/source.json"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout
            .contains("`commit` is not `3adf0837732eab0f801b387692b2db2166687208`"),
        "{}",
        run.stdout
    );
}

/// The first test group of an ACVP file, as its text.
fn first_group(text: &str) -> &str {
    let start = text.find("    {\n      \"tgId\"").expect("a group");
    let end = start + text[start..].find("\n    }").expect("its end") + "\n    }".len();
    &text[start..end]
}

#[test]
fn a_group_the_extract_left_out_is_refused_when_it_comes_back() {
    for (from, to, detail) in [
        (
            "\"parameterSet\": \"ML-DSA-87\"",
            "\"parameterSet\": \"ML-DSA-65\"",
            "tgId 99: the parameter set is `ML-DSA-65`: the extract keeps ML-DSA-87 alone",
        ),
        (
            "\"tgId\": 99,",
            "\"tgId\": 99,\n      \"externalMu\": true,",
            "tgId 99: `externalMu` is not false: the extract keeps the groups that give a message",
        ),
    ] {
        let mini = Mini::without("group", &[ACVP_PROMPT, ACVP_RESULTS]);
        for file in [ACVP_PROMPT, ACVP_RESULTS] {
            let text = String::from_utf8(Mini::original(file)).expect("UTF-8");
            let group = first_group(&text).to_string();
            let mut other = group.replacen("\"tgId\": 5", "\"tgId\": 99", 1);
            // Identifiers of their own, so that the group itself is refused.
            other = other.replace("\"tcId\": ", "\"tcId\": 9");
            if file == ACVP_PROMPT {
                assert!(other.contains(from), "{from}");
                other = other.replacen(from, to, 1);
            }
            mini.write(
                file,
                text.replacen(&group, &format!("{group},\n{other}"), 1)
                    .as_bytes(),
            );
        }
        let run = mini.run();
        assert_ne!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
        assert!(
            format!("{}{}", run.stdout, run.stderr).contains(detail),
            "{detail}\n{}\n{}",
            run.stdout,
            run.stderr
        );
    }
}

#[test]
fn what_an_extract_says_of_itself_is_held_to_the_pin() {
    let record = String::from_utf8(Mini::original(ACVP_RECORD)).expect("UTF-8");
    let whole = {
        let start = record.find(",\n      \"extract\"").expect("an extract");
        let end = start + record[start..].find("\n      }").expect("its end") + "\n      }".len();
        record[start..end].to_string()
    };
    for (from, to) in [
        ("\"upstream_bytes\": 13956", "\"upstream_bytes\": 13957"),
        ("\"upstream_sha384\": \"a2c7", "\"upstream_sha384\": \"a2c8"),
        ("\"groups\": [5, 6, 12]", "\"groups\": [5, 6]"),
        ("\"date\": \"2026-12-29\"", "\"date\": \"2026-12-28\""),
        ("removed whole; nothing else", "removed; nothing else"),
        (whole.as_str(), ""),
    ] {
        let mini = Mini::without("extract", &[ACVP_RECORD]);
        assert!(record.contains(from), "{from}");
        mini.write(ACVP_RECORD, record.replacen(from, to, 1).as_bytes());
        let run = mini.run();
        red(&run);
        assert!(
            run.stdout
                .contains("does not say of its extract what the pin does"),
            "{from}: {}",
            run.stdout
        );
    }
}

#[test]
fn a_tool_error_is_not_a_refusal() {
    // Every verification under a corpus key gives a tool error: a case
    // that is expected refused must not agree on it.
    let mini = Mini::new("tool-error");
    let path = mini.double(
        "case \"$1 $*\" in 'pkeyutl '*corpus-key*) echo 'tool error' >&2; exit 1;; esac\nexec \"$REAL\" \"$@\"",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr
            .contains("neither the exact success nor the exact failure"),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains("tool error"), "{}", run.stderr);
}

#[test]
fn a_key_whose_own_valid_case_does_not_verify_judges_nothing_under_it() {
    // Every verification under a corpus key gives the exact failure: the
    // valid case that is a key's own control does not verify, so no case of
    // that key is declared, in agreement or not.
    let failure = "printf 'Signature Verification Failure\\n'; \
        case \"$*\" in *-digest*) echo '40000000000000:error:030000EA:digital envelope routines:EVP_DigestVerifyFinal:provider signature failure:crypto/evp/m_sigver.c:703:ECDSA digest_verify_final:' >&2;; \
        *) echo '40000000000000:error:030000EA:digital envelope routines:EVP_DigestVerify:provider signature failure:crypto/evp/m_sigver.c:781:ML-DSA-87 digest_verify:' >&2;; esac; exit 1";
    let mini = Mini::new("own-control");
    let path = mini.double(&format!(
        "case \"$1 $*\" in 'pkeyutl '*corpus-key*|'dgst '*-verify*corpus-key*) {failure};; esac\nexec \"$REAL\" \"$@\""
    ));
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr
            .contains("the valid case of its key that verifies first gave"),
        "{}",
        run.stderr
    );
    assert!(
        !run.stdout.contains("expected accepted") && !run.stdout.contains("expected refused"),
        "no disagreement is declared under a key whose control failed: {}",
        run.stdout
    );
    // The cases pinned as a key that does not load run OpenSSL's load: a
    // verification that answers is no failure to load.
    assert!(
        run.stdout
            .contains("the mapping says the key does not load, and OpenSSL loaded it"),
        "{}",
        run.stdout
    );
}

#[test]
fn the_dgst_form_needs_its_own_controls() {
    // A `dgst -verify` that verifies everything confirms what it must
    // refuse: its negative control gives it away, and no empty message is
    // judged under it.
    let mini = Mini::new("dgst-controls");
    let path = mini.double(
        "case \"$1 $*\" in 'dgst '*-verify*) echo 'Verified OK'; exit 0;; esac\nexec \"$REAL\" \"$@\"",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr.contains("the `dgst -verify` controls of"),
        "{}",
        run.stderr
    );
    assert!(
        run.stderr.contains("no verified controls of"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_dgst_failure_with_carriage_returns_is_no_exact_failure() {
    // Every `dgst -verify` under a corpus key (the cases of an empty
    // message) prints the measured failure with CRLF line ends: it is no
    // exact outcome, so the empty-message cases expected accepted are
    // neither agreements nor disagreements: the run could not judge them.
    let mini = Mini::new("crlf");
    let path = mini.double(
        "cr=$(printf '\\r'); case \"$1 $*\" in 'dgst '*-verify*corpus-key*) printf 'Verification failure\\n'; \
         case \"$*\" in *-sha384*) printf '40000000000000:error:030000EA:digital envelope routines:EVP_DigestVerifyFinal:provider signature failure:crypto/evp/m_sigver.c:703:ECDSA digest_verify_final:%s\\n' \"$cr\" >&2;; \
         *) printf '40000000000000:error:030000EA:digital envelope routines:EVP_DigestVerify:provider signature failure:crypto/evp/m_sigver.c:781:ML-DSA-87 digest_verify:%s\\n40000000000000:error:0300008B:digital envelope routines:evp_md_init_internal:no digest set:crypto/evp/digest.c:189:%s\\n' \"$cr\" \"$cr\" >&2;; esac; exit 1;; esac\nexec \"$REAL\" \"$@\"",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        !run.stdout.contains("expected accepted") && !run.stdout.contains("expected refused"),
        "{}",
        run.stdout
    );
    assert!(
        run.stderr.contains("gave Neither(") && !run.stderr.contains("gave Failed"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_failure_to_load_a_key_with_carriage_returns_is_no_failure_to_load() {
    // The load probe of the four cases pinned as keys that do not load:
    // the measured three lines, written with CRLF, are no exact failure.
    let mini = Mini::new("crlf-load");
    let path = mini.double(
        "case \"$1 $*\" in 'pkeyutl '*corpus-key*) \"$REAL\" \"$@\" 2>\"$TMPDIR/err\"; code=$?; sed 's/$/\\r/' \"$TMPDIR/err\" >&2; exit $code;; esac\nexec \"$REAL\" \"$@\"",
    );
    let run = mini.run_with(&path);
    unjudged(&run);
    assert!(
        run.stderr.contains("not the exact failure to load a key"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_second_entry_of_a_source_or_of_a_file_is_a_finding() {
    let mini = Mini::without("duplicates", &[MAPPING, WYCHEPROOF_RECORD]);
    let mapping = String::from_utf8(Mini::original(MAPPING)).expect("UTF-8");
    let start = mapping
        .find("    {\n      \"id\": \"wycheproof/ml-dsa-87\"")
        .expect("the source");
    let end = start + mapping[start..].find("\n    },\n").expect("its end") + "\n    },\n".len();
    let block = &mapping[start..end];
    mini.write(
        MAPPING,
        format!("{}{block}{}", &mapping[..end], &mapping[end..]).as_bytes(),
    );
    let record = String::from_utf8(Mini::original(WYCHEPROOF_RECORD)).expect("UTF-8");
    let start = record
        .find("    {\n      \"path\": \"LICENSE\"")
        .expect("the entry");
    let end = start + record[start..].find("\n    },\n").expect("its end") + "\n    },\n".len();
    let block = &record[start..end];
    mini.write(
        WYCHEPROOF_RECORD,
        format!("{}{block}{}", &record[..end], &record[end..]).as_bytes(),
    );
    let run = mini.run();
    red(&run);
    for finding in [
        "the source `wycheproof/ml-dsa-87` is written more than once",
        "4 source(s), not the 3 that the pinned corpus files give",
        "`corpora/wycheproof/LICENSE` has more than one entry",
        "4 file entr(y/ies), not the 3 of the pin",
    ] {
        assert!(run.stdout.contains(finding), "{finding}: {}", run.stdout);
    }
}
