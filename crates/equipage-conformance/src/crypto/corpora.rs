//! The corpus phase of `conformance:crypto`: the foreign test vectors of
//! record 0002 rule 9.1, under `corpora/`: the Wycheproof files copied
//! unchanged, the ACVP files an extract that keeps whole test groups. The
//! pinned OpenSSL judges them against the expectation each case maps to (rule 9.4; record
//! 0007, section 4, rules 3 to 5).
//!
//! - **Identity.** Three corpus files and the notice are pinned in this
//!   module: repository, commit, upstream path, length and SHA-384, and for
//!   an extract the same of the upstream file and what was kept. The
//!   files under `corpora/`, the two source records and `mapping.json` are
//!   held to that inventory in both directions. Each file is parsed from the
//!   bytes that were hashed.
//! - **Mapping.** A case falls in the first class of its source that
//!   selects it; the mapping pins the count of each class, and no member of
//!   it names a case, so nothing is excluded. A class is `unjudged` only
//!   for a reason of the closed list, before any signature is declared.
//! - **Agreement.** A case expected accepted must give the exact success
//!   outcome, a case expected refused the exact failed verification of its
//!   command form. A disagreement is a finding listed with its case, never
//!   dropped; an outcome that is neither is "could not judge".
//! - **Controls** (section 4, rule 4, as amended for a foreign key). A key
//!   with a case its corpus declares valid in this format's mode verifies
//!   it first, through the same conversion and the same key file. A key
//!   with none is judged under the run's controls of its algorithm and
//!   command form, and the mapping pins how many keys and cases.

use super::*;

/// The schema of a source record and of the mapping.
const SOURCE_SCHEMA: &str = "urn:equipage:conformance:corpus-source:1";
const MAPPING_SCHEMA: &str = "urn:equipage:conformance:corpus-mapping:1";

pub const MAPPING: &str = "corpora/mapping.json";

/// One file of a pinned corpus.
struct PinFile {
    path: &'static str,
    copied_as: &'static str,
    bytes: usize,
    sha384: &'static str,
    licence: &'static str,
    extract: Option<PinExtract>,
}

/// What a file that is not a whole copy keeps of the upstream one.
struct PinExtract {
    upstream_bytes: usize,
    upstream_sha384: &'static str,
    groups: &'static [i64],
    date: &'static str,
    change: &'static str,
}

/// The change of the ACVP extract, as the notice of its licence asks.
const ACVP_CHANGE: &str = "Extract of a file of the National Institute of Standards and Technology: the test groups of ML-DSA-44 and ML-DSA-65, and those whose externalMu is true, are removed whole; nothing else is changed.";
const ACVP_GROUPS: &[i64] = &[5, 6, 12];

/// The notice of a repository that has no licence file.
struct PinNotice {
    readme_path: &'static str,
    readme_bytes: usize,
    readme_sha384: &'static str,
    first_line: i64,
    last_line: i64,
    section_bytes: usize,
    section_sha384: &'static str,
    copied_as: &'static str,
    licence: &'static str,
}

/// A corpus identity: one repository at one commit.
struct Pin {
    source: &'static str,
    record: &'static str,
    repository: &'static str,
    commit: &'static str,
    files: &'static [PinFile],
    notice: Option<PinNotice>,
}

const ACVP_PROMPT: &str = "corpora/acvp/gen-val/json-files/ML-DSA-sigVer-FIPS204/prompt.json";
const ACVP_EXPECTED: &str =
    "corpora/acvp/gen-val/json-files/ML-DSA-sigVer-FIPS204/expectedResults.json";
const WYCHEPROOF_MLDSA: &str = "corpora/wycheproof/testvectors_v1/mldsa_87_verify_test.json";
const WYCHEPROOF_ECDSA: &str =
    "corpora/wycheproof/testvectors_v1/ecdsa_secp384r1_sha384_p1363_test.json";

const PINS: [Pin; 2] = [
    Pin {
        source: "wycheproof",
        record: "corpora/wycheproof/source.json",
        repository: "https://github.com/C2SP/wycheproof",
        commit: "cb2308fa39a7451e03405ef4796d62dc9924d82d",
        files: &[
            PinFile {
                path: "LICENSE",
                copied_as: "corpora/wycheproof/LICENSE",
                bytes: 11357,
                sha384: "5ac14e80b9bd5b7342bd026b1099074ac3ad21dd9e65bf2379b3fdccd5927550ddeb45782bf2309e043be67d1568c066",
                licence: "Apache-2.0",
                extract: None,
            },
            PinFile {
                path: "testvectors_v1/ecdsa_secp384r1_sha384_p1363_test.json",
                copied_as: WYCHEPROOF_ECDSA,
                bytes: 283550,
                sha384: "7561a6da0bc3a6c4ce631d710cd5227f2db38fb19c53adaadf4fac74e685038057b2894db726f128f44b227b6261d82d",
                licence: "Apache-2.0",
                extract: None,
            },
            PinFile {
                path: "testvectors_v1/mldsa_87_verify_test.json",
                copied_as: WYCHEPROOF_MLDSA,
                bytes: 2590324,
                sha384: "dbf746e06522c64e9d7d48df2551ac3bd26282732fc26fa1fbb606ebda9b0f0a09044934edf58a337c39211616db59cf",
                licence: "Apache-2.0",
                extract: None,
            },
        ],
        notice: None,
    },
    Pin {
        source: "acvp",
        record: "corpora/acvp/source.json",
        repository: "https://github.com/usnistgov/ACVP-Server",
        commit: "3adf0837732eab0f801b387692b2db2166687208",
        files: &[
            PinFile {
                path: "gen-val/json-files/ML-DSA-sigVer-FIPS204/expectedResults.json",
                copied_as: ACVP_EXPECTED,
                bytes: 3583,
                sha384: "293d33cccbd6c0972b8a3f9f7576e2ab5ceb043858bf68c53437ef53ed4cc47e076d0c6cb0696b6aaf89f14c9b28354b",
                licence: "NIST-software-notice",
                extract: Some(PinExtract {
                    upstream_bytes: 13956,
                    upstream_sha384: "a2c724299b17a7cd55f4fd236095fce1c6d2552c9c866d774f8fea547c7afd16b72c2b0290a223946f14e38fe9c166a7",
                    groups: ACVP_GROUPS,
                    date: "2026-12-29",
                    change: ACVP_CHANGE,
                }),
            },
            PinFile {
                path: "gen-val/json-files/ML-DSA-sigVer-FIPS204/prompt.json",
                copied_as: ACVP_PROMPT,
                bytes: 1051228,
                sha384: "e1cd0f6d4994ce025b32458f1589bfe4f5b1f18c14ec14475aea45a5c51d8302fd556d9c04713bec65aebfae3f19a123",
                licence: "NIST-software-notice",
                extract: Some(PinExtract {
                    upstream_bytes: 3233913,
                    upstream_sha384: "302d496e3ed8afcbd20d34b5c5de60a21293af03562fc31c49922e7b806fe11d3be30ff9dfa24feaf5ec1c2bb7190cdf",
                    groups: ACVP_GROUPS,
                    date: "2026-12-29",
                    change: ACVP_CHANGE,
                }),
            },
        ],
        notice: Some(PinNotice {
            readme_path: "README.md",
            readme_bytes: 21473,
            readme_sha384: "bb9d9ad70037d03ce4b3fb430f77b25f071dda02d7ba01434ee49282cb18fe526046269b7db825bfb3bac0680c2dbbf3",
            first_line: 290,
            last_line: 297,
            section_bytes: 1844,
            section_sha384: "74b73052401b26bcd4c50b49a153848dfc7734d614a90593ed854aaa2ddbe5fe029c82737c265596525f8b59e78bc146",
            copied_as: "corpora/acvp/LICENSE-NIST.md",
            licence: "NIST-software-notice",
        }),
    },
];

/// How a corpus file is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    WycheproofMlDsa,
    WycheproofEcdsa,
    AcvpMlDsa,
}

/// A mapped source of the mapping: its identifier, kind, file and algorithm,
/// and the classes its mapping must hold, in order.
struct Mapped {
    id: &'static str,
    kind: &'static str,
    file: &'static str,
    alg: Alg,
    classes: &'static [(&'static str, &'static str)],
}

const MAPPED: [Mapped; 3] = [
    Mapped {
        id: "wycheproof/ml-dsa-87",
        kind: "wycheproof-mldsa",
        file: WYCHEPROOF_MLDSA,
        alg: Alg::MlDsa87,
        classes: &[
            ("key-length", "unjudged:key-load"),
            ("signature-length", "unjudged:signature-length"),
            ("context-not-empty", "refused"),
            ("rest", "file-result"),
        ],
    },
    Mapped {
        id: "wycheproof/ecdsa-secp384r1-sha384-p1363",
        kind: "wycheproof-ecdsa-p1363",
        file: WYCHEPROOF_ECDSA,
        alg: Alg::Es384,
        classes: &[
            ("signature-length", "unjudged:signature-length"),
            ("rest", "file-result"),
        ],
    },
    Mapped {
        id: "acvp/ml-dsa-sigver",
        kind: "acvp-mldsa-sigver",
        file: ACVP_PROMPT,
        alg: Alg::MlDsa87,
        classes: &[
            ("outside-pure-mode", "refused"),
            ("context-not-empty", "refused"),
            ("rest", "file-result"),
        ],
    },
];

impl Mapped {
    fn read_kind(&self) -> Kind {
        match self.kind {
            "wycheproof-mldsa" => Kind::WycheproofMlDsa,
            "wycheproof-ecdsa-p1363" => Kind::WycheproofEcdsa,
            _ => Kind::AcvpMlDsa,
        }
    }
}

/// What a class does with its cases.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Expect {
    FileResult,
    Refused,
    Unjudged(String),
}

impl Expect {
    fn word(&self) -> String {
        match self {
            Expect::FileResult => "file-result".to_string(),
            Expect::Refused => "refused".to_string(),
            Expect::Unjudged(reason) => format!("unjudged:{reason}"),
        }
    }
}

/// One class of the mapping, as written.
#[derive(Debug, Clone)]
struct Class {
    name: String,
    select: String,
    expect: Expect,
    count: i64,
    file_accepted: i64,
}

/// What a selector reads of a case.
#[derive(Debug, Clone, Default)]
struct Facts {
    key_len: usize,
    signature_len: usize,
    context_not_empty: bool,
    outside_pure_mode: bool,
}

/// One case of a corpus file, as read.
struct Case {
    id: i64,
    label: String,
    key: usize,
    message: Vec<u8>,
    signature: Vec<u8>,
    file_accepted: bool,
    facts: Facts,
}

/// One key of a corpus file.
struct CorpusKey {
    spki: Option<Vec<u8>>,
    raw: Vec<u8>,
    /// The key file written for it, once; `failed` when it could not be.
    file: Option<PathBuf>,
    failed: bool,
}

impl CorpusKey {
    fn new(spki: Option<Vec<u8>>, raw: Vec<u8>) -> Self {
        CorpusKey {
            spki,
            raw,
            file: None,
            failed: false,
        }
    }
}

/// One source read and mapped, before any signature is declared.
struct Prepared {
    alg: Alg,
    path: &'static str,
    keys: Vec<CorpusKey>,
    cases: Vec<Case>,
    wants: Vec<Option<Want>>,
}

/// One judged case of a physical key: its source, its position in the
/// source and what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Item {
    source: usize,
    position: usize,
    id: i64,
    accepted: bool,
}

/// The physical key of a raw key: one entry per distinct (algorithm, raw
/// key), whichever group or source holds it.
fn intern(table: &mut BTreeMap<(Alg, Vec<u8>), usize>, alg: Alg, raw: &[u8]) -> usize {
    let next = table.len();
    *table.entry((alg, raw.to_vec())).or_insert(next)
}

/// The order a physical key's cases are verified in: the case its corpora
/// declare valid in this format's mode that comes first by (source, tcId)
/// leads, whatever the order of the files, then the others as they come.
/// The second value says whether the key has one.
fn control_first(items: &[Item]) -> (Vec<Item>, bool) {
    let first = items
        .iter()
        .filter(|item| item.accepted)
        .min_by_key(|item| (item.source, item.id))
        .copied();
    let mut ordered = Vec::with_capacity(items.len());
    if let Some(first) = first {
        ordered.push(first);
        ordered.extend(items.iter().filter(|item| **item != first).copied());
    } else {
        ordered.extend(items.iter().copied());
    }
    (ordered, first.is_some())
}

/// What a case is expected to give once its class is applied.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Want {
    Accepted,
    Refused,
    Unjudged(String),
}

fn selects(select: &str, alg: Alg, facts: &Facts) -> bool {
    match select {
        "key-length" => facts.key_len != alg.raw_len(),
        "signature-length" => facts.signature_len != alg.signature_len(),
        "context-not-empty" => facts.context_not_empty,
        "outside-pure-mode" => facts.outside_pure_mode,
        "rest" => true,
        _ => false,
    }
}

/// The class of the first selector that holds, and what the case then
/// wants; `None` when no class selects it.
fn classify_case(classes: &[Class], alg: Alg, case: &Case) -> Option<(usize, Want)> {
    for (position, class) in classes.iter().enumerate() {
        if selects(&class.select, alg, &case.facts) {
            let want = match &class.expect {
                Expect::FileResult => {
                    if case.file_accepted {
                        Want::Accepted
                    } else {
                        Want::Refused
                    }
                }
                Expect::Refused => Want::Refused,
                Expect::Unjudged(reason) => Want::Unjudged(reason.clone()),
            };
            return Some((position, want));
        }
    }
    None
}

/// The result a Wycheproof case states: `valid` or `invalid`; `acceptable`
/// and any other word is no result a mapping may read.
fn file_result(word: &str) -> Result<bool, String> {
    match word {
        "valid" => Ok(true),
        "invalid" => Ok(false),
        other => Err(format!("the result `{other}` is neither valid nor invalid")),
    }
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len() / 2)
        .map(|at| u8::from_str_radix(&text[2 * at..2 * at + 2], 16).ok())
        .collect()
}

/// The key, the message and the signature of one verification.
type Identity = (Vec<u8>, Vec<u8>, Vec<u8>);

/// The unchanged bytes of a corpus file, read once.
struct Loaded {
    bytes: Vec<u8>,
}

impl Run<'_> {
    /// Runs the corpus phase: the inventory, the digests, the mapping and
    /// the agreement. `keys` and `negatives` are what the test keys'
    /// controls gave in this run.
    pub(super) fn corpora(
        &mut self,
        keys: &[Key],
        negatives: &BTreeSet<Alg>,
    ) -> Result<(), String> {
        let start = self.openssl.calls();
        self.inventory();
        let loaded = self.identities()?;
        let mut forms = self.form_controls(keys, negatives)?;
        if let Some(mapping) = self.clear(MAPPING, Role::Registry, MAPPING_SCHEMA) {
            self.mapped(&mapping, &loaded, &mut forms)?;
        }
        self.out.judged.corpus_openssl_calls = self.openssl.calls() - start;
        Ok(())
    }

    /// The files under `corpora/` and the files the pinned identities name,
    /// compared both ways.
    fn inventory(&mut self) {
        let mut expected: BTreeSet<String> = BTreeSet::new();
        expected.insert(MAPPING.to_string());
        for pin in &PINS {
            expected.insert(pin.record.to_string());
            for file in pin.files {
                expected.insert(file.copied_as.to_string());
            }
            if let Some(notice) = &pin.notice {
                expected.insert(notice.copied_as.to_string());
            }
        }
        let present: BTreeSet<String> = self
            .found
            .iter()
            .filter(|file| file.starts_with("corpora/"))
            .cloned()
            .collect();
        for file in present.difference(&expected) {
            self.finding(
                file,
                "a file under corpora/ that no pinned corpus identity, source record or mapping names",
            );
        }
        for file in expected.difference(&present) {
            self.finding(
                file,
                "a file of the pinned corpus inventory (the identities of record 0002 rule 9.1, the source records and the mapping) that corpora/ does not hold",
            );
        }
    }

    /// Reads each pinned file once, hashes the very bytes read, and holds
    /// them to the pin and to the source record.
    fn identities(&mut self) -> Result<BTreeMap<String, Loaded>, String> {
        let mut loaded = BTreeMap::new();
        let mut order: Vec<(String, usize, &'static str, &'static str)> = Vec::new();
        let mut preimages: Vec<Vec<u8>> = Vec::new();
        for pin in &PINS {
            let mut paths: Vec<(&str, usize, &str)> = pin
                .files
                .iter()
                .map(|file| (file.copied_as, file.bytes, file.sha384))
                .collect();
            if let Some(notice) = &pin.notice {
                paths.push((
                    notice.copied_as,
                    notice.section_bytes,
                    notice.section_sha384,
                ));
            }
            for (path, bytes, sha) in paths {
                if !self.found.contains(path) {
                    continue;
                }
                let full = self.dir.join(path);
                let read = fs::read(&full)
                    .map_err(|error| format!("cannot read {}: {error}", full.display()))?;
                order.push((path.to_string(), bytes, sha, pin.source));
                preimages.push(read);
            }
        }
        let digests = if preimages.is_empty() {
            Vec::new()
        } else {
            self.openssl.sha384_of(&preimages)?
        };
        if digests.len() != preimages.len() {
            return Err(format!(
                "openssl gave {} digest(s) for {} corpus file(s)",
                digests.len(),
                preimages.len()
            ));
        }
        for (((path, bytes, sha, _), read), digest) in order.into_iter().zip(preimages).zip(digests)
        {
            if read.len() != bytes {
                self.finding(
                    &path,
                    format!("{} bytes, not the {bytes} of its pin", read.len()),
                );
            }
            if digest != sha {
                self.finding(
                    &path,
                    format!("its SHA-384 is {digest}, not the {sha} of its pin"),
                );
            }
            loaded.insert(path, Loaded { bytes: read });
        }
        for pin in &PINS {
            self.source_record(pin);
            if let Some(notice) = &pin.notice
                && let Some(section) = loaded.get(notice.copied_as)
            {
                let lines = section.bytes.iter().filter(|byte| **byte == b'\n').count() as i64;
                if lines != notice.last_line - notice.first_line + 1 {
                    self.finding(
                        notice.copied_as,
                        format!(
                            "{lines} line(s), not the {} of lines {} to {} of the README",
                            notice.last_line - notice.first_line + 1,
                            notice.first_line,
                            notice.last_line
                        ),
                    );
                }
            }
        }
        Ok(loaded)
    }

    /// A source record against its pin, both ways.
    fn source_record(&mut self, pin: &Pin) {
        if !self.found.contains(pin.record) {
            return;
        }
        let Some(record) = self.clear(pin.record, Role::Registry, SOURCE_SCHEMA) else {
            return;
        };
        let text = |value: &Json, name: &str| -> String {
            value
                .get(name)
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_string()
        };
        let number = |value: &Json, name: &str| -> i64 {
            value.get(name).and_then(Json::as_integer).unwrap_or(-1)
        };
        let mut differences: Vec<String> = Vec::new();
        for (name, pinned) in [
            ("source", pin.source),
            ("repository", pin.repository),
            ("commit", pin.commit),
        ] {
            if text(&record, name) != pinned {
                differences.push(format!("`{name}` is not `{pinned}`"));
            }
        }
        let files = record.get("files").and_then(Json::as_array).unwrap_or(&[]);
        let mut declared: BTreeSet<&str> = BTreeSet::new();
        for file in files {
            if let Some(name) = file.get("copied_as").and_then(Json::as_str)
                && !declared.insert(name)
            {
                differences.push(format!("`{name}` has more than one entry"));
            }
        }
        if files.len() != pin.files.len() {
            differences.push(format!(
                "{} file entr(y/ies), not the {} of the pin",
                files.len(),
                pin.files.len()
            ));
        }
        for pinned in pin.files {
            match files
                .iter()
                .find(|file| text(file, "copied_as") == pinned.copied_as)
            {
                None => differences.push(format!("no entry for `{}`", pinned.copied_as)),
                Some(file) => {
                    if text(file, "path") != pinned.path
                        || number(file, "bytes") != pinned.bytes as i64
                        || text(file, "sha384") != pinned.sha384
                        || text(file, "licence") != pinned.licence
                    {
                        differences.push(format!(
                            "the entry of `{}` is not its pinned path, length, SHA-384 and licence",
                            pinned.copied_as
                        ));
                    }
                    let extract = file.get("extract");
                    let held = match (&pinned.extract, extract) {
                        (None, None) => true,
                        (Some(kept), Some(extract)) => {
                            let groups: Option<Vec<i64>> = extract
                                .get("groups")
                                .and_then(Json::as_array)
                                .map(|groups| groups.iter().filter_map(Json::as_integer).collect());
                            number(extract, "upstream_bytes") == kept.upstream_bytes as i64
                                && text(extract, "upstream_sha384") == kept.upstream_sha384
                                && groups.as_deref() == Some(kept.groups)
                                && text(extract, "date") == kept.date
                                && text(extract, "change") == kept.change
                        }
                        _ => false,
                    };
                    if !held {
                        differences.push(format!(
                            "the entry of `{}` does not say of its extract what the pin does: the upstream length and SHA-384, the groups kept, the date and the change",
                            pinned.copied_as
                        ));
                    }
                }
            }
        }
        for name in declared {
            if !pin.files.iter().any(|pinned| pinned.copied_as == name) {
                differences.push(format!(
                    "an entry for `{name}`, which the pin does not hold"
                ));
            }
        }
        match (&pin.notice, record.get("notice")) {
            (None, Some(Json::Null)) | (None, None) => {}
            (None, Some(_)) => differences.push("a notice the pin does not hold".to_string()),
            (Some(_), Some(Json::Null)) | (Some(_), None) => {
                differences.push("no notice, which the pin holds".to_string());
            }
            (Some(pinned), Some(notice)) => {
                let readme = notice.get("readme").unwrap_or(&Json::Null);
                let section = notice.get("section").unwrap_or(&Json::Null);
                if text(readme, "path") != pinned.readme_path
                    || number(readme, "bytes") != pinned.readme_bytes as i64
                    || text(readme, "sha384") != pinned.readme_sha384
                {
                    differences
                        .push("the README is not its pinned path, length and SHA-384".to_string());
                }
                if number(section, "first_line") != pinned.first_line
                    || number(section, "last_line") != pinned.last_line
                    || number(section, "bytes") != pinned.section_bytes as i64
                    || text(section, "sha384") != pinned.section_sha384
                    || text(section, "copied_as") != pinned.copied_as
                    || text(section, "licence") != pinned.licence
                {
                    differences.push(
                        "the section is not its pinned lines, length, SHA-384, copy and licence"
                            .to_string(),
                    );
                }
            }
        }
        for difference in differences {
            self.finding(pin.record, difference);
        }
    }

    /// The positive and negative controls of each algorithm and command
    /// form that a key judged under them relies on. `pkeyutl` has the
    /// controls of this run; `dgst` is controlled here with the same keys.
    fn form_controls(
        &mut self,
        keys: &[Key],
        negatives: &BTreeSet<Alg>,
    ) -> Result<BTreeSet<(Alg, Form)>, String> {
        let mut ready = BTreeSet::new();
        for alg in ALGS {
            if keys.iter().any(|key| key.alg == alg && key.controlled) && negatives.contains(&alg) {
                ready.insert((alg, Form::Pkeyutl));
            }
            let Some(key) = keys.iter().find(|key| key.alg == alg && key.controlled) else {
                continue;
            };
            let (Some(key_file), Some(input)) = (key.key_file.clone(), key.control_input.clone())
            else {
                return Err(format!(
                    "the {} key of `{}` has a verified control and no key file or input",
                    alg.name(),
                    key.signer
                ));
            };
            let positive = self.verify_in(
                Form::Dgst,
                alg,
                &key_file,
                &input,
                &key.control_signature.clone(),
            )?;
            let mut flipped = key.control_signature.clone();
            flipped[alg.flip_offset()] ^= 0xFF;
            let negative = self.verify_in(Form::Dgst, alg, &key_file, &input, &flipped)?;
            match (positive, negative) {
                (Verdict::Verified, Verdict::Failed) => {
                    self.out.judged.corpus_form_controls += 2;
                    ready.insert((alg, Form::Dgst));
                }
                (positive, negative) => self.out.unjudged.push(format!(
                    "the `dgst -verify` controls of {} (the control of `{}`, then with byte {} flipped) gave {positive:?} then {negative:?}, not the exact success then the exact failure: no case of that form is judged",
                    alg.name(),
                    key.signer,
                    alg.flip_offset()
                )),
            }
        }
        Ok(ready)
    }

    /// The mapping against the pinned sources, then each source judged.
    fn mapped(
        &mut self,
        mapping: &Json,
        loaded: &BTreeMap<String, Loaded>,
        forms: &mut BTreeSet<(Alg, Form)>,
    ) -> Result<(), String> {
        let sources = mapping
            .get("sources")
            .and_then(Json::as_array)
            .unwrap_or(&[]);
        let declared: BTreeSet<String> = sources
            .iter()
            .filter_map(|source| source.get("id").and_then(Json::as_str))
            .map(str::to_string)
            .collect();
        for pinned in &MAPPED {
            if !declared.contains(pinned.id) {
                self.finding(
                    MAPPING,
                    format!(
                        "no source `{}`: every case of `{}` needs a mapped expectation",
                        pinned.id, pinned.file
                    ),
                );
            }
        }
        for id in &declared {
            if !MAPPED.iter().any(|pinned| pinned.id == id) {
                self.finding(
                    MAPPING,
                    format!("a source `{id}`, which no pinned corpus file holds"),
                );
            }
        }
        // One entry per pinned source, no more: a second entry of an
        // identifier would be read by no one and judged by none.
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for source in sources {
            if let Some(id) = source.get("id").and_then(Json::as_str)
                && !seen.insert(id)
            {
                self.finding(
                    MAPPING,
                    format!("the source `{id}` is written more than once"),
                );
            }
        }
        if sources.len() != MAPPED.len() {
            self.finding(
                MAPPING,
                format!(
                    "{} source(s), not the {} that the pinned corpus files give",
                    sources.len(),
                    MAPPED.len()
                ),
            );
        }
        let mut prepared = Vec::new();
        for pinned in &MAPPED {
            let Some(source) = sources
                .iter()
                .find(|source| source.get("id").and_then(Json::as_str) == Some(pinned.id))
            else {
                continue;
            };
            for (name, want) in [("kind", pinned.kind), ("file", pinned.file)] {
                if source.get(name).and_then(Json::as_str) != Some(want) {
                    self.finding(
                        MAPPING,
                        format!("`{}`: `{name}` is not `{want}`", pinned.id),
                    );
                }
            }
            if source.get("alg").and_then(Json::as_str) != Some(pinned.alg.name()) {
                self.finding(
                    MAPPING,
                    format!("`{}`: `alg` is not `{}`", pinned.id, pinned.alg.name()),
                );
            }
            let Some(file) = loaded.get(pinned.file) else {
                continue;
            };
            let extra = if pinned.read_kind() == Kind::AcvpMlDsa {
                loaded.get(ACVP_EXPECTED)
            } else {
                None
            };
            if pinned.read_kind() == Kind::AcvpMlDsa && extra.is_none() {
                continue;
            }
            if let Some(read) = self.prepare_source(pinned, source, file, extra)? {
                prepared.push(read);
            }
        }
        self.judge_all(mapping, prepared, forms)
    }

    /// Reads one corpus file and maps its cases, counting each class
    /// against the mapping.
    fn prepare_source(
        &mut self,
        pinned: &Mapped,
        source: &Json,
        file: &Loaded,
        expected: Option<&Loaded>,
    ) -> Result<Option<Prepared>, String> {
        let path = pinned.file;
        let id = pinned.id;
        let kind = pinned.read_kind();
        let document = match reader::parse_bytes(&file.bytes, Role::Registry) {
            Ok(document) => document,
            Err(error) => {
                self.finding(path, error);
                return Ok(None);
            }
        };
        let results = match expected {
            Some(expected) => match reader::parse_bytes(&expected.bytes, Role::Registry) {
                Ok(results) => Some(results),
                Err(error) => {
                    self.finding(ACVP_EXPECTED, error);
                    return Ok(None);
                }
            },
            None => None,
        };
        let (keys, cases) = match self.read_cases(kind, pinned.alg, &document, results.as_ref()) {
            Ok(read) => read,
            Err(reason) => {
                self.out.unjudged.push(format!("{path}: {reason}"));
                return Ok(None);
            }
        };
        let classes = self.classes_of(id, source, pinned);
        // Classes, before any signature is declared.
        let mut wants: Vec<Option<Want>> = Vec::new();
        let mut counts = vec![(0i64, 0i64); classes.len()];
        let mut accepted = 0i64;
        for case in &cases {
            accepted += i64::from(case.file_accepted);
            match classify_case(&classes, pinned.alg, case) {
                Some((position, want)) => {
                    counts[position].0 += 1;
                    counts[position].1 += i64::from(case.file_accepted);
                    wants.push(Some(want));
                }
                None => {
                    self.finding(
                        path,
                        format!(
                            "tcId {}: no class of `{id}` selects the case: every case needs a mapped expectation",
                            case.id
                        ),
                    );
                    wants.push(None);
                }
            }
        }
        let total = cases.len() as i64;
        let pins = |name: &str| source.get(name).and_then(Json::as_integer).unwrap_or(-1);
        for (name, actual) in [
            ("cases", total),
            ("file_accepted", accepted),
            ("file_refused", total - accepted),
        ] {
            if pins(name) != actual {
                self.finding(
                    MAPPING,
                    format!(
                        "`{id}`: `{name}` pins {}, the file holds {actual}",
                        pins(name)
                    ),
                );
            }
        }
        for (class, (count, class_accepted)) in classes.iter().zip(&counts) {
            for (name, pinned_count, actual) in [
                ("count", class.count, *count),
                ("file_accepted", class.file_accepted, *class_accepted),
            ] {
                if pinned_count != actual {
                    self.finding(
                        MAPPING,
                        format!(
                            "`{id}`, class `{}`: `{name}` pins {pinned_count}, the file gives {actual}",
                            class.name
                        ),
                    );
                }
            }
        }
        self.out.judged.corpus_cases += cases.len();
        Ok(Some(Prepared {
            alg: pinned.alg,
            path,
            keys,
            cases,
            wants,
        }))
    }

    /// Judges every source's cases key by key, the keys being the physical
    /// ones: a raw key met in several groups or sources is one key, and
    /// its own valid case, wherever it lies, is verified before any other
    /// case under it. Pins the counts of the keys.
    fn judge_all(
        &mut self,
        mapping: &Json,
        sources: Vec<Prepared>,
        forms: &BTreeSet<(Alg, Form)>,
    ) -> Result<(), String> {
        let mut table: BTreeMap<(Alg, Vec<u8>), usize> = BTreeMap::new();
        let mut physical: Vec<CorpusKey> = Vec::new();
        let mut items: BTreeMap<usize, Vec<Item>> = BTreeMap::new();
        let mut loads: Vec<(usize, usize)> = Vec::new();
        for (at, source) in sources.iter().enumerate() {
            let mut memo: BTreeMap<usize, usize> = BTreeMap::new();
            for (position, case) in source.cases.iter().enumerate() {
                let key = *memo.entry(case.key).or_insert_with(|| {
                    let raw = &source.keys[case.key].raw;
                    let key = intern(&mut table, source.alg, raw);
                    if key == physical.len() {
                        physical.push(CorpusKey::new(
                            source.keys[case.key].spki.clone(),
                            raw.clone(),
                        ));
                    }
                    key
                });
                if physical[key].spki != source.keys[case.key].spki
                    && physical[key].spki.is_some()
                    && source.keys[case.key].spki.is_some()
                {
                    self.finding(
                        source.path,
                        format!(
                            "tcId {}: two different `SubjectPublicKeyInfo` for one raw key",
                            case.id
                        ),
                    );
                }
                match &source.wants[position] {
                    Some(want @ (Want::Accepted | Want::Refused)) => {
                        items.entry(key).or_default().push(Item {
                            source: at,
                            position,
                            id: case.id,
                            accepted: *want == Want::Accepted,
                        });
                    }
                    Some(Want::Unjudged(reason)) if reason == "key-load" => {
                        loads.push((key, at * 1_000_000 + position));
                    }
                    _ => {}
                }
            }
        }
        let mut own = 0i64;
        let mut algorithm = (0i64, 0i64);
        let mut cache: BTreeMap<Identity, Verdict> = BTreeMap::new();
        for (key_at, list) in &items {
            let (ordered, has_own) = control_first(list);
            let alg = sources[ordered[0].source].alg;
            let first_path = sources[ordered[0].source].path;
            let Some(key_file) = self.corpus_key_file(first_path, alg, &mut physical[*key_at])?
            else {
                continue;
            };
            if has_own {
                own += 1;
            } else {
                algorithm.0 += 1;
                algorithm.1 += ordered.len() as i64;
            }
            let mut controlled = !has_own;
            for item in ordered {
                let source = &sources[item.source];
                let path = source.path;
                let case = &source.cases[item.position];
                let want = source.wants[item.position].clone().unwrap_or(Want::Refused);
                let form = if case.message.is_empty() {
                    Form::Dgst
                } else {
                    Form::Pkeyutl
                };
                if !forms.contains(&(alg, form)) {
                    self.out.unjudged.push(format!(
                        "{path}: tcId {}: no verified controls of {} through {form:?}: the case cannot be judged",
                        case.id,
                        alg.name()
                    ));
                    continue;
                }
                let identity = (
                    physical[*key_at].raw.clone(),
                    case.message.clone(),
                    case.signature.clone(),
                );
                let verdict = if let Some(verdict) = cache.get(&identity) {
                    verdict.clone()
                } else {
                    let input = self.write("corpus.msg", &case.message)?;
                    let verdict = self.verify_in(form, alg, &key_file, &input, &case.signature)?;
                    cache.insert(identity, verdict.clone());
                    verdict
                };
                if !controlled {
                    // The key's own valid case: its control.
                    if verdict == Verdict::Verified {
                        controlled = true;
                    } else {
                        self.out.unjudged.push(format!(
                            "{path}: tcId {}: the valid case of its key that verifies first gave {verdict:?}, not the exact success: no case of that key is judged",
                            case.id
                        ));
                        break;
                    }
                }
                self.agree(path, case, &want, &verdict);
            }
        }
        // The cases that wait for the load of their key.
        for source in &sources {
            for want in source.wants.iter().flatten() {
                if matches!(want, Want::Unjudged(_)) {
                    self.out.judged.corpus_unjudged += 1;
                }
            }
        }
        for (key_at, code) in loads {
            let (at, position) = (code / 1_000_000, code % 1_000_000);
            let alg = sources[at].alg;
            let path = sources[at].path;
            self.key_load(
                path,
                alg,
                &mut physical[key_at],
                &sources[at].cases[position],
            )?;
        }
        let pins = mapping.get("keys");
        for (name, actual) in [
            ("own_valid_case", own),
            ("algorithm_controls.keys", algorithm.0),
            ("algorithm_controls.cases", algorithm.1),
        ] {
            let pinned_value = match name {
                "own_valid_case" => pins.and_then(|keys| keys.get(name)),
                "algorithm_controls.keys" => pins
                    .and_then(|keys| keys.get("algorithm_controls"))
                    .and_then(|controls| controls.get("keys")),
                _ => pins
                    .and_then(|keys| keys.get("algorithm_controls"))
                    .and_then(|controls| controls.get("cases")),
            }
            .and_then(Json::as_integer)
            .unwrap_or(-1);
            if pinned_value != actual {
                self.finding(
                    MAPPING,
                    format!("the keys `{name}` pin {pinned_value}, the run counts {actual}"),
                );
            }
        }
        self.out.judged.corpus_keys_own += own as usize;
        self.out.judged.corpus_keys_algorithm += algorithm.0 as usize;
        self.out.judged.corpus_cases_algorithm += algorithm.1 as usize;
        Ok(())
    }

    /// The agreement of one verdict with what the case wants.
    fn agree(&mut self, path: &str, case: &Case, want: &Want, verdict: &Verdict) {
        match (want, verdict) {
            (Want::Accepted, Verdict::Verified) | (Want::Refused, Verdict::Failed) => {
                self.out.judged.corpus_agreed += 1;
            }
            (Want::Accepted, Verdict::Failed) | (Want::Refused, Verdict::Verified) => {
                self.out.judged.corpus_disagreements += 1;
                let (expected, got) = match want {
                    Want::Accepted => ("accepted", "refused it with the exact failure"),
                    _ => ("refused", "accepted it with the exact success"),
                };
                self.finding(
                    path,
                    format!(
                        "tcId {}: expected {expected} (the file says {}), openssl {got} ({})",
                        case.id,
                        if case.file_accepted {
                            "accepted"
                        } else {
                            "refused"
                        },
                        case.label
                    ),
                );
            }
            (_, Verdict::Neither(what)) => self.out.unjudged.push(format!(
                "{path}: tcId {}: neither the exact success nor the exact failure: {what}",
                case.id
            )),
            (Want::Unjudged(_), _) => {}
        }
    }

    /// A case pinned as a key that does not load: OpenSSL's load is run
    /// and its exact failure classified; anything else is a finding or
    /// "could not judge".
    fn key_load(
        &mut self,
        path: &str,
        alg: Alg,
        key: &mut CorpusKey,
        case: &Case,
    ) -> Result<(), String> {
        let Some(key_file) = self.corpus_key_file(path, alg, key)? else {
            return Ok(());
        };
        let input = self.write("corpus.msg", &case.message)?;
        let signature = case.signature.clone();
        let ran = match self.ran_verify(Form::Pkeyutl, alg, &key_file, &input, &signature)? {
            Ok(ran) => ran,
            Err(reason) => {
                self.out
                    .unjudged
                    .push(format!("{path}: tcId {}: {reason}", case.id));
                return Ok(());
            }
        };
        if is_key_load_failure(&ran, &key_file) {
            self.out.judged.corpus_key_load_failures += 1;
        } else {
            match classify(alg, &ran) {
                Verdict::Verified | Verdict::Failed => self.finding(
                    path,
                    format!(
                        "tcId {}: the mapping says the key does not load, and OpenSSL loaded it",
                        case.id
                    ),
                ),
                Verdict::Neither(what) => self.out.unjudged.push(format!(
                    "{path}: tcId {}: not the exact failure to load a key: {what}",
                    case.id
                )),
            }
        }
        Ok(())
    }

    /// The key file of a corpus key: its `SubjectPublicKeyInfo` written
    /// once. A raw key is wrapped by `asn1parse -genconf`; a key that comes
    /// with a DER form must agree with its raw form. `None` when the run
    /// could not build it (the reason is carried).
    fn corpus_key_file(
        &mut self,
        path: &str,
        alg: Alg,
        key: &mut CorpusKey,
    ) -> Result<Option<PathBuf>, String> {
        if let Some(file) = &key.file {
            return Ok(Some(file.clone()));
        }
        if key.failed {
            return Ok(None);
        }
        let file = self.build_key_file(path, alg, key)?;
        key.failed = file.is_none();
        key.file = file.clone();
        Ok(file)
    }

    fn build_key_file(
        &mut self,
        path: &str,
        alg: Alg,
        key: &mut CorpusKey,
    ) -> Result<Option<PathBuf>, String> {
        if key.spki.is_none() {
            let hex: String = key.raw.iter().map(|byte| format!("{byte:02x}")).collect();
            let config = format!(
                "asn1=SEQUENCE:spki\n[spki]\nalg=SEQUENCE:alg\nkey=FORMAT:HEX,BITSTRING:{hex}\n[alg]\noid=OID:2.16.840.1.101.3.4.3.19\n"
            );
            let cnf = self.write("spki.cnf", config.as_bytes())?;
            let der = self.scratch_path("spki.der");
            let scratch = self.openssl.scratch().to_path_buf();
            let mut argv = args(&["asn1parse", "-genconf"], &cnf, &["-noout", "-out"]);
            argv.push(der.as_os_str().to_os_string());
            let ran = self.openssl.ran(&scratch, &argv)?;
            if ran.code != Some(0) || !ran.stdout.is_empty() || !ran.stderr.is_empty() {
                self.out.unjudged.push(format!(
                    "{path}: asn1parse -genconf does not wrap a raw key of {} bytes: {}",
                    key.raw.len(),
                    String::from_utf8_lossy(&ran.stderr).trim()
                ));
                return Ok(None);
            }
            key.spki = Some(
                fs::read(&der)
                    .map_err(|error| format!("cannot read {}: {error}", der.display()))?,
            );
        } else if key.raw.len() == alg.raw_len() {
            let spki = key.spki.clone().unwrap_or_default();
            match self.is_wrapped_as(alg, &spki, &key.raw)? {
                Ok(true) => {}
                Ok(false) => {
                    self.finding(
                        path,
                        format!(
                            "a key whose `SubjectPublicKeyInfo` does not wrap its raw form ({} bytes)",
                            key.raw.len()
                        ),
                    );
                    return Ok(None);
                }
                Err(reason) => {
                    self.out.unjudged.push(format!("{path}: {reason}"));
                    return Ok(None);
                }
            }
        }
        let spki = key.spki.clone().unwrap_or_default();
        Ok(Some(self.write("corpus-key.der", &spki)?))
    }

    /// Whether `spki` wraps exactly `raw`.
    fn is_wrapped_as(
        &mut self,
        alg: Alg,
        spki: &[u8],
        raw: &[u8],
    ) -> Result<Result<bool, String>, String> {
        let file = self.write("corpus-wrapped.der", spki)?;
        let scratch = self.openssl.scratch().to_path_buf();
        let listing = self.openssl.ran(
            &scratch,
            &args(&["asn1parse", "-inform", "DER", "-in"], &file, &[]),
        )?;
        Ok(match parsed(&listing) {
            Parsed::Listing(text) => {
                Ok(locate_raw(alg, &text, spki).is_ok_and(|found| found == raw))
            }
            Parsed::Rejected => Ok(false),
            Parsed::Failed(what) => Err(what),
        })
    }

    /// The classes a mapping source writes, and the findings about their
    /// order against what the kind needs.
    fn classes_of(&mut self, id: &str, source: &Json, pinned: &Mapped) -> Vec<Class> {
        let mut classes = Vec::new();
        for class in source
            .get("classes")
            .and_then(Json::as_array)
            .unwrap_or(&[])
        {
            let expect = match class.get("expect") {
                Some(Json::String(word)) if word == "file-result" => Expect::FileResult,
                Some(Json::String(word)) if word == "refused" => Expect::Refused,
                Some(other) => Expect::Unjudged(
                    other
                        .get("unjudged")
                        .and_then(Json::as_str)
                        .unwrap_or("")
                        .to_string(),
                ),
                None => Expect::Unjudged(String::new()),
            };
            classes.push(Class {
                name: class
                    .get("name")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
                select: class
                    .get("select")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
                expect,
                count: class.get("count").and_then(Json::as_integer).unwrap_or(-1),
                file_accepted: class
                    .get("file_accepted")
                    .and_then(Json::as_integer)
                    .unwrap_or(-1),
            });
        }
        let declared: Vec<(String, String)> = classes
            .iter()
            .map(|class| (class.select.clone(), class.expect.word()))
            .collect();
        let required: Vec<(String, String)> = pinned
            .classes
            .iter()
            .map(|(select, expect)| (select.to_string(), expect.to_string()))
            .collect();
        if declared != required {
            let words = |list: &[(String, String)]| {
                list.iter()
                    .map(|(select, expect)| format!("{select} -> {expect}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            self.finding(
                MAPPING,
                format!(
                    "`{id}`: the classes are [{}], not the [{}] that record 0002 rule 9.4 gives this file, in this order",
                    words(&declared),
                    words(&required)
                ),
            );
        }
        classes
    }

    /// The keys and the cases of one corpus file.
    #[allow(clippy::too_many_lines)]
    fn read_cases(
        &mut self,
        kind: Kind,
        alg: Alg,
        document: &Json,
        results: Option<&Json>,
    ) -> Result<(Vec<CorpusKey>, Vec<Case>), String> {
        let text = |value: &Json, name: &str| -> Result<String, String> {
            value
                .get(name)
                .and_then(Json::as_str)
                .map(str::to_string)
                .ok_or_else(|| format!("a member `{name}` that is not a string"))
        };
        let bytes = |value: &Json, name: &str| -> Result<Vec<u8>, String> {
            unhex(&text(value, name)?).ok_or_else(|| format!("`{name}` is not hexadecimal"))
        };
        let groups = document
            .get("testGroups")
            .and_then(Json::as_array)
            .ok_or("no `testGroups` array")?;
        let mut keys = Vec::new();
        let mut cases = Vec::new();
        match kind {
            Kind::WycheproofMlDsa | Kind::WycheproofEcdsa => {
                let algorithm_ok = match kind {
                    Kind::WycheproofMlDsa => true,
                    _ => groups.iter().all(|group| {
                        group.get("sha").and_then(Json::as_str) == Some("SHA-384")
                            && group
                                .get("publicKey")
                                .and_then(|key| key.get("curve"))
                                .and_then(Json::as_str)
                                == Some("secp384r1")
                    }),
                };
                if !algorithm_ok {
                    return Err("a group that is not ECDSA P-384 over SHA-384".to_string());
                }
                for group in groups {
                    let raw = match kind {
                        Kind::WycheproofMlDsa => bytes(group, "publicKey")?,
                        _ => bytes(
                            group
                                .get("publicKey")
                                .ok_or("a group without `publicKey`")?,
                            "uncompressed",
                        )?,
                    };
                    keys.push(CorpusKey::new(
                        Some(bytes(group, "publicKeyDer")?),
                        raw.clone(),
                    ));
                    for case in group
                        .get("tests")
                        .and_then(Json::as_array)
                        .ok_or("a group without `tests`")?
                    {
                        let file_accepted =
                            file_result(&text(case, "result")?).map_err(|reason| {
                                format!(
                                    "tcId {}: {reason}",
                                    case.get("tcId").and_then(Json::as_integer).unwrap_or(-1)
                                )
                            })?;
                        let signature = bytes(case, "sig")?;
                        let context = match case.get("ctx") {
                            Some(_) => bytes(case, "ctx")?,
                            None => Vec::new(),
                        };
                        cases.push(Case {
                            id: case
                                .get("tcId")
                                .and_then(Json::as_integer)
                                .ok_or("a case without `tcId`")?,
                            label: text(case, "comment")?,
                            key: keys.len() - 1,
                            message: bytes(case, "msg")?,
                            facts: Facts {
                                key_len: raw.len(),
                                signature_len: signature.len(),
                                context_not_empty: !context.is_empty(),
                                ..Facts::default()
                            },
                            signature,
                            file_accepted,
                        });
                    }
                }
            }
            Kind::AcvpMlDsa => {
                let results = results.ok_or("no expected results")?;
                let mut passed: BTreeMap<i64, bool> = BTreeMap::new();
                for group in results
                    .get("testGroups")
                    .and_then(Json::as_array)
                    .ok_or("no `testGroups` in the expected results")?
                {
                    for test in group
                        .get("tests")
                        .and_then(Json::as_array)
                        .ok_or("a result group without `tests`")?
                    {
                        let id = test
                            .get("tcId")
                            .and_then(Json::as_integer)
                            .ok_or("a result without `tcId`")?;
                        let Some(Json::Bool(value)) = test.get("testPassed") else {
                            return Err(format!("tcId {id}: `testPassed` is not a boolean"));
                        };
                        if passed.insert(id, *value).is_some() {
                            return Err(format!("tcId {id} is in the expected results twice"));
                        }
                    }
                }
                let mut by_pk: BTreeMap<Vec<u8>, usize> = BTreeMap::new();
                let mut seen: BTreeSet<i64> = BTreeSet::new();
                for group in groups {
                    let group_id = group.get("tgId").and_then(Json::as_integer).unwrap_or(-1);
                    let set = text(group, "parameterSet")?;
                    if set != "ML-DSA-87" {
                        return Err(format!(
                            "tgId {group_id}: the parameter set is `{set}`: the extract keeps ML-DSA-87 alone"
                        ));
                    }
                    let interface = text(group, "signatureInterface")?;
                    let internal = match interface.as_str() {
                        "internal" => true,
                        "external" => false,
                        other => {
                            return Err(format!("the signatureInterface `{other}` is unknown"));
                        }
                    };
                    let prehash = match group.get("preHash") {
                        None => false,
                        Some(Json::String(word)) if word == "preHash" => true,
                        Some(Json::String(word)) if word == "pure" => false,
                        Some(_) => {
                            return Err("a `preHash` that is neither pure nor preHash".to_string());
                        }
                    };
                    if !internal && group.get("preHash").is_none() {
                        return Err("an external group with no `preHash`".to_string());
                    }
                    if !matches!(group.get("externalMu"), None | Some(Json::Bool(false))) {
                        return Err(format!(
                            "tgId {group_id}: `externalMu` is not false: the extract keeps the groups that give a message"
                        ));
                    }
                    for test in group
                        .get("tests")
                        .and_then(Json::as_array)
                        .ok_or("a group without `tests`")?
                    {
                        let id = test
                            .get("tcId")
                            .and_then(Json::as_integer)
                            .ok_or("a case without `tcId`")?;
                        seen.insert(id);
                        let file_accepted = *passed
                            .get(&id)
                            .ok_or_else(|| format!("tcId {id} has no expected result"))?;
                        let raw = bytes(test, "pk")?;
                        let signature = bytes(test, "signature")?;
                        let context = match test.get("context") {
                            Some(_) => bytes(test, "context")?,
                            None => Vec::new(),
                        };
                        let message = bytes(test, "message")
                            .map_err(|error| format!("tcId {id}: {error}"))?;
                        let key = *by_pk.entry(raw.clone()).or_insert_with(|| {
                            keys.push(CorpusKey::new(None, raw.clone()));
                            keys.len() - 1
                        });
                        cases.push(Case {
                            id,
                            label: format!("{set}, {interface}, tgId {group_id}"),
                            key,
                            message,
                            facts: Facts {
                                key_len: raw.len(),
                                signature_len: signature.len(),
                                context_not_empty: !context.is_empty(),
                                outside_pure_mode: internal || prehash,
                            },
                            signature,
                            file_accepted,
                        });
                    }
                }
                let expected: BTreeSet<i64> = passed.keys().copied().collect();
                if expected != seen {
                    return Err(
                        "the prompt and the expected results hold different tcIds".to_string()
                    );
                }
            }
        }
        let _ = alg;
        Ok((keys, cases))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn class(select: &str, expect: Expect) -> Class {
        Class {
            name: select.to_string(),
            select: select.to_string(),
            expect,
            count: 0,
            file_accepted: 0,
        }
    }

    fn case(facts: Facts, file_accepted: bool) -> Case {
        Case {
            id: 1,
            label: String::new(),
            key: 0,
            message: Vec::new(),
            signature: Vec::new(),
            file_accepted,
            facts,
        }
    }

    fn acvp() -> Vec<Class> {
        vec![
            class("outside-pure-mode", Expect::Refused),
            class("context-not-empty", Expect::Refused),
            class("rest", Expect::FileResult),
        ]
    }

    #[test]
    fn the_first_class_that_selects_a_case_decides_it() {
        let mode = Facts {
            outside_pure_mode: true,
            context_not_empty: true,
            key_len: 2592,
            signature_len: 4627,
        };
        let (position, want) =
            classify_case(&acvp(), Alg::MlDsa87, &case(mode, true)).expect("a class");
        assert_eq!(
            (position, want),
            (0, Want::Refused),
            "refused whatever the file says"
        );
        let plain = Facts {
            key_len: 2592,
            signature_len: 4627,
            ..Facts::default()
        };
        assert_eq!(
            classify_case(&acvp(), Alg::MlDsa87, &case(plain.clone(), true)),
            Some((2, Want::Accepted))
        );
        assert_eq!(
            classify_case(&acvp(), Alg::MlDsa87, &case(plain, false)),
            Some((2, Want::Refused))
        );
    }

    #[test]
    fn a_mapping_without_a_class_for_a_case_leaves_it_unmapped() {
        let classes = vec![class("context-not-empty", Expect::Refused)];
        assert_eq!(
            classify_case(&classes, Alg::MlDsa87, &case(Facts::default(), true)),
            None
        );
    }

    #[test]
    fn the_lengths_are_those_of_record_0002() {
        let facts = |key_len, signature_len| Facts {
            key_len,
            signature_len,
            ..Facts::default()
        };
        assert!(selects("key-length", Alg::MlDsa87, &facts(2591, 4627)));
        assert!(!selects("key-length", Alg::MlDsa87, &facts(2592, 4627)));
        assert!(selects(
            "signature-length",
            Alg::MlDsa87,
            &facts(2592, 4626)
        ));
        assert!(!selects(
            "signature-length",
            Alg::MlDsa87,
            &facts(2592, 4627)
        ));
        assert!(selects("signature-length", Alg::Es384, &facts(97, 95)));
        assert!(!selects("signature-length", Alg::Es384, &facts(97, 96)));
        assert!(!selects("no-such-selector", Alg::Es384, &facts(97, 96)));
    }

    #[test]
    fn a_result_that_is_neither_valid_nor_invalid_is_no_case() {
        assert_eq!(file_result("valid"), Ok(true));
        assert_eq!(file_result("invalid"), Ok(false));
        for word in ["acceptable", "Valid", "", "pass"] {
            assert!(file_result(word).is_err(), "{word}");
        }
    }

    #[test]
    fn identical_raw_keys_are_one_key_across_groups_and_sources() {
        let mut table = BTreeMap::new();
        let a = intern(&mut table, Alg::MlDsa87, &[1, 2, 3]);
        let b = intern(&mut table, Alg::MlDsa87, &[4]);
        assert_eq!(intern(&mut table, Alg::MlDsa87, &[1, 2, 3]), a);
        assert_eq!(intern(&mut table, Alg::MlDsa87, &[4]), b);
        assert_ne!(a, b);
        // The same bytes under another algorithm are another key.
        assert_ne!(intern(&mut table, Alg::Es384, &[1, 2, 3]), a);
        assert_eq!(table.len(), 3);
    }

    #[test]
    fn the_own_valid_case_of_a_key_leads_whatever_the_order_of_the_files() {
        let item = |source, id, accepted| Item {
            source,
            position: id as usize,
            id,
            accepted,
        };
        // A key met in a first group (refused cases), then in a later
        // group of another source whose case 2 is valid: it leads.
        let items = [
            item(0, 9, false),
            item(0, 7, false),
            item(1, 5, true),
            item(1, 2, true),
        ];
        let (ordered, has_own) = control_first(&items);
        assert!(has_own);
        assert_eq!(ordered[0], item(1, 2, true));
        assert_eq!(ordered.len(), 4);
        // The same cases in the reverse order: the same control.
        let mut reversed = items;
        reversed.reverse();
        assert_eq!(control_first(&reversed).0[0], ordered[0]);
        // The lowest source, then the lowest tcId, decides.
        let both = [item(1, 1, true), item(0, 8, true), item(0, 3, true)];
        assert_eq!(control_first(&both).0[0], item(0, 3, true));
        // A key with no valid case has no control of its own, and its
        // cases keep their order.
        let none = [item(0, 4, false), item(0, 1, false)];
        let (ordered, has_own) = control_first(&none);
        assert!(!has_own);
        assert_eq!(ordered, none);
    }

    #[test]
    fn hexadecimal_is_decoded_strictly() {
        assert_eq!(unhex(""), Some(Vec::new()));
        assert_eq!(unhex("00fF"), Some(vec![0, 255]));
        assert_eq!(unhex("0"), None);
        assert_eq!(unhex("0g"), None);
        assert_eq!(unhex("é0"), None);
    }
}
