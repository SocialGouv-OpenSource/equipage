//! `conformance:crypto`: the oracle of the `crypto` layer (decision record
//! 0007, section 4), over the test keys of `conformance/keys/test/`, their
//! controls, the declared triples and the signature entries of the recipes.
//!
//! Only the OpenSSL command line says whether one signature verifies
//! (section 2): this module declares, assembles and compares, and hands
//! each signature to the pinned `openssl` with the exact command lines #41
//! measured (`docs/agents/testing/openssl-measure.md`). It never signs and
//! never generates a key.
//!
//! - **The manifest** (`keys/test/manifest.json`, closed, marked test
//!   only, against `format/key-manifest.schema.json`): each signer holds
//!   one ML-DSA-87 and one P-384 key (record 0002, rule 2.1), each with its
//!   private half, its raw public key, its `SubjectPublicKeyInfo`, its
//!   `kid` and its control. Each raw key has the length rule 2.1 fixes and
//!   is the bytes `openssl asn1parse` locates in the BIT STRING of its
//!   `SubjectPublicKeyInfo`, whose structure and algorithm are exact. Each
//!   `kid` is `BASE64URL(SHA-384(alg ‖ 0x00 ‖ raw))` (rule 2.3), hashed by
//!   `openssl dgst`. Each private half, copied alone into a fresh directory
//!   of the scratch, imports there and gives the committed
//!   `SubjectPublicKeyInfo`. Signer identifiers and `kid` are unique: a
//!   key belongs to one signer and one role (section 4, rule 9).
//! - **Positive controls** (section 4, rule 4): before any judgment under a
//!   key, the run verifies its control with the exact success outcome,
//!   through the same key file and the same conversion. The control is the
//!   key's signing input of one envelope entry of its signer, in its
//!   signer's own document kind (`typ`) and role: `BASE64URL` of the
//!   protected header `{"alg","kid","typ"}` built from the manifest, the
//!   byte `0x2E`, `BASE64URL` of the signer's control payload (rule 1.9).
//!   Both keys of a signer sign the same payload, so no key signs alone.
//! - **Negative controls**: per algorithm and per run, the control of the
//!   first signer of the manifest whose control verified, one byte of its
//!   signature flipped, MUST give the exact failure outcome.
//! - **Triples** (`keys/test/triples/*.json`, against
//!   `format/triple.schema.json`): a key, a signing input file, a signature
//!   file and an expectation are all the oracle reads (section 4, rule 3).
//!   `verifies` and `fails` are handed to OpenSSL only when the signature
//!   has the length of rule 1.10; `not-judged` is checked by its declared
//!   length and form and never handed to OpenSSL, and it is red on a
//!   signature of the right form. Each distinct triple is judged once.
//! - **Recipe entries** (`recipes/`, section 2, rule 5): each signature
//!   entry of a recipe is a triple whose signing input this module
//!   assembles from the recipe's own segments, as the entry declares it and
//!   lint rule 8 holds it to the template and to the key's signer and role.
//!   An entry several recipes share (a sibling in the other order, the twin
//!   of a negative) is judged once, under one expectation. A triple file
//!   signs a recipe entry's input or the key's control, never another
//!   input. The golden envelope of #53 is such a recipe, whose assembled
//!   bytes lint rule 8 compares with the committed ones.
//!
//! **Outcomes.** A success is exactly exit 0, `Signature Verified
//! Successfully` and an empty standard error. A failed verification is
//! exactly exit 1, `Signature Verification Failure`, and one error line of
//! code `030000EA` and the algorithm's `digest_verify` name, the thread
//! prefix and the source line number aside: both move with a run or a
//! patch release, the rest is the committed measure of
//! `conformance/gen/openssl-outcomes.txt`. A failed ES384 verification has
//! two more measured shapes: an R or an S outside the range of the order
//! (`0800009C`, one line) and a point at infinity (`0800006A` then
//! `08080010`). `openssl dgst -verify`, which reads the empty message that
//! `pkeyutl -rawin` cannot, has its own outcomes and its own classifier. Any other outcome is "could not
//! judge" (exit 2), never a confirmation and never a refused signature; so
//! is an `openssl` that is not 3.5 ([`crate::index::OpenSsl::start`]), and
//! a negative control that does not fail exactly.
//!
//! Exit codes: 0 every check judged and clean; 1 findings, one per line on
//! standard output; 2 something could not be judged.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use regex::Regex;

use crate::index::{self, Digester, OpenSsl, Ran};
use crate::lint::{CONFORMANCE, CONTRACT_SCHEMAS, contract_schemas, shown, validate_into};
use crate::reader::{self, Role};
use crate::report::Violation;
use crate::schema::{Context, Registry};
use crate::value::Json;

/// The rule every finding of this member names.
mod corpora;

pub const RULE_CRYPTO: &str = "crypto";

/// The manifest, from `conformance/`.
pub const MANIFEST: &str = "keys/test/manifest.json";
pub const MANIFEST_SCHEMA: &str = "urn:equipage:conformance:key-manifest:1";
pub const TRIPLE_SCHEMA: &str = "urn:equipage:conformance:triple:1";
/// The tree of the test keys, from `conformance/`.
pub const KEYS: &str = "keys/test/";
pub const PRIVATE: &str = "keys/test/private/";
pub const CONTROLS: &str = "keys/test/controls/";
pub const TRIPLES: &str = "keys/test/triples/";

/// The inventory of the test keys (record 0007, section 4, rule 8): two
/// test roots, each with three `root`, two `snapshot` and two `release`
/// signers, and three test organisations. The record fixes the roots, the
/// roles, their counts and the organisations; three signers per
/// organisation is #53's choice: a table of three signers, one and two of
/// them signing. A signer held for one negative alone (`held_for`, rule 9)
/// is outside these counts, with keys of its own: lint rule 8 holds its
/// keys to that vector.
pub const TEST_ROOTS: [&str; 2] = ["test-root-1", "test-root-2"];
pub const ROOT_ROLES: [(&str, usize); 3] = [("root", 3), ("snapshot", 2), ("release", 2)];
pub const TEST_ORGS: [&str; 3] = ["example-org", "org-a", "org-b"];
pub const SIGNERS_PER_ORG: usize = 3;

/// Each issuer of the inventory, as `root/role` or `org`, with its count.
pub fn inventory() -> Vec<(String, usize)> {
    let mut issuers = Vec::new();
    for root in TEST_ROOTS {
        for (role, count) in ROOT_ROLES {
            issuers.push((format!("{root}/{role}"), count));
        }
    }
    for org in TEST_ORGS {
        issuers.push((org.to_string(), SIGNERS_PER_ORG));
    }
    issuers
}

pub const SUCCESS: &[u8] = b"Signature Verified Successfully\n";
pub const FAILURE: &[u8] = b"Signature Verification Failure\n";
/// The success of `openssl dgst -verify` (record 0007, section 4, rule 2).
pub const DGST_SUCCESS: &[u8] = b"Verified OK\n";
/// The failed verification of `openssl dgst -verify`.
pub const DGST_FAILURE: &[u8] = b"Verification failure\n";

/// The two algorithms of format version 1 (record 0002, rule 1.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Alg {
    MlDsa87,
    Es384,
}

pub const ALGS: [Alg; 2] = [Alg::MlDsa87, Alg::Es384];

impl Alg {
    pub fn from_name(name: &str) -> Option<Alg> {
        match name {
            "ML-DSA-87" => Some(Alg::MlDsa87),
            "ES384" => Some(Alg::Es384),
            _ => None,
        }
    }

    /// The `alg` of a protected header, and of the `kid` preimage.
    pub fn name(self) -> &'static str {
        match self {
            Alg::MlDsa87 => "ML-DSA-87",
            Alg::Es384 => "ES384",
        }
    }

    /// The word of a file name.
    pub fn word(self) -> &'static str {
        match self {
            Alg::MlDsa87 => "ml-dsa-87",
            Alg::Es384 => "es384",
        }
    }

    /// The length of a signature (record 0002, rule 1.10).
    pub fn signature_len(self) -> usize {
        match self {
            Alg::MlDsa87 => 4627,
            Alg::Es384 => 96,
        }
    }

    /// The length of a raw public key (record 0002, rule 2.1).
    pub fn raw_len(self) -> usize {
        match self {
            Alg::MlDsa87 => 2592,
            Alg::Es384 => 97,
        }
    }

    /// The length of the private form #41 saw import again: PKCS#8 DER,
    /// the seed alone for ML-DSA-87, the named curve for P-384.
    pub fn private_len(self) -> usize {
        match self {
            Alg::MlDsa87 => 54,
            Alg::Es384 => 185,
        }
    }

    /// The byte a negative control flips: inside the signature for
    /// ML-DSA-87, inside R for ES384, as #41 measured.
    pub fn flip_offset(self) -> usize {
        match self {
            Alg::MlDsa87 => 2000,
            Alg::Es384 => 40,
        }
    }

    /// The structure `openssl asn1parse` prints for a
    /// `SubjectPublicKeyInfo` of this algorithm: depth, constructed, type
    /// and value of each line.
    fn spki_structure(self) -> &'static [(usize, bool, &'static str, &'static str)] {
        match self {
            Alg::MlDsa87 => &[
                (0, true, "SEQUENCE", ""),
                (1, true, "SEQUENCE", ""),
                (2, false, "OBJECT", "ML-DSA-87"),
                (1, false, "BIT STRING", ""),
            ],
            Alg::Es384 => &[
                (0, true, "SEQUENCE", ""),
                (1, true, "SEQUENCE", ""),
                (2, false, "OBJECT", "id-ecPublicKey"),
                (2, false, "OBJECT", "secp384r1"),
                (1, false, "BIT STRING", ""),
            ],
        }
    }

    /// The error lines of a failed `openssl dgst -verify`, as #55 measured
    /// them: ML-DSA-87 adds a second line, `no digest set`, which the
    /// ECDSA form with an explicit digest does not print.
    fn dgst_failure_lines(self) -> &'static [&'static str] {
        match self {
            Alg::MlDsa87 => &[
                r"^[0-9A-F]{8,16}:error:030000EA:digital envelope routines:EVP_DigestVerify:provider signature failure:crypto/evp/m_sigver\.c:[0-9]+:ML-DSA-87 digest_verify:$",
                r"^[0-9A-F]{8,16}:error:0300008B:digital envelope routines:evp_md_init_internal:no digest set:crypto/evp/digest\.c:[0-9]+:$",
            ],
            Alg::Es384 => &[
                r"^[0-9A-F]{8,16}:error:030000EA:digital envelope routines:EVP_DigestVerifyFinal:provider signature failure:crypto/evp/m_sigver\.c:[0-9]+:ECDSA digest_verify_final:$",
            ],
        }
    }

    /// The standard errors of a failed `pkeyutl -verify`, each a pattern
    /// over the whole stream (record 0007, section 4, rules 2 and 3):
    /// ML-DSA-87 has one shape; ES384 has three, the generic failure #41
    /// measured, an R or an S outside the range of the order, and a point
    /// at infinity.
    fn failure_shapes(self) -> &'static [&'static str] {
        match self {
            Alg::MlDsa87 => &[
                r"^[0-9A-F]{8,16}:error:030000EA:digital envelope routines:EVP_DigestVerify:provider signature failure:crypto/evp/m_sigver\.c:[0-9]+:ML-DSA-87 digest_verify:\n$",
            ],
            Alg::Es384 => &[
                r"^[0-9A-F]{8,16}:error:030000EA:digital envelope routines:EVP_DigestVerifyFinal:provider signature failure:crypto/evp/m_sigver\.c:[0-9]+:ECDSA digest_verify_final:\n$",
                r"^[0-9A-F]{8,16}:error:0800009C:elliptic curve routines:ossl_ecdsa_simple_verify_sig:bad signature:crypto/ec/ecdsa_ossl\.c:[0-9]+:\n$",
                r"^[0-9A-F]{8,16}:error:0800006A:elliptic curve routines:EC_POINT_get_affine_coordinates:point at infinity:crypto/ec/ec_lib\.c:[0-9]+:\n[0-9A-F]{8,16}:error:08080010:elliptic curve routines:ossl_ecdsa_simple_verify_sig:EC lib:crypto/ec/ecdsa_ossl\.c:[0-9]+:\n$",
            ],
        }
    }
}

/// The `typ` of a signer's own document kind (record 0002, rule 1.1): a
/// root signer's is the root document, which role `root` signs.
pub fn typ_of(issuer: &Issuer) -> &'static str {
    match issuer {
        Issuer::Root { role, .. } => match role.as_str() {
            "root" => "equipage-root-v1+json",
            "snapshot" => "equipage-snapshot-v1+json",
            _ => "equipage-release-v1+json",
        },
        Issuer::Org(_) => "equipage-profile-v1+json",
    }
}

/// Whom a signer belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issuer {
    Root { root: String, role: String },
    Org(String),
}

/// The two command forms the oracle verifies with: `pkeyutl -verify
/// -rawin`, and `dgst -verify`, which also reads an empty message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Form {
    Pkeyutl,
    Dgst,
}

/// What OpenSSL said of one signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Verified,
    Failed,
    /// Neither outcome: could not judge, with what it gave.
    Neither(String),
}

/// Classifies the outcome of `openssl pkeyutl -verify` for `alg`.
pub fn classify(alg: Alg, ran: &Ran) -> Verdict {
    let stderr = String::from_utf8_lossy(&ran.stderr);
    let failed = alg.failure_shapes().iter().any(|shape| {
        Regex::new(shape)
            .expect("the failure shape is a valid pattern")
            .is_match(&stderr)
    });
    match ran.code {
        Some(0) if ran.stdout == SUCCESS && ran.stderr.is_empty() => Verdict::Verified,
        Some(1) if ran.stdout == FAILURE && failed => Verdict::Failed,
        _ => Verdict::Neither(format!(
            "{}, standard output `{}`, standard error `{}`",
            ran.code
                .map_or("ended by a signal".to_string(), |code| format!(
                    "exit {code}"
                )),
            String::from_utf8_lossy(&ran.stdout).trim(),
            stderr.trim()
        )),
    }
}

/// Classifies the outcome of `openssl dgst -verify` for `alg`, by its own
/// exact lines: nothing of the `pkeyutl` form is reused.
pub fn classify_dgst(alg: Alg, ran: &Ran) -> Verdict {
    let expected = alg.dgst_failure_lines();
    let failed = ran.stdout == DGST_FAILURE
        && exact_lines(&ran.stderr).is_some_and(|lines| {
            lines.len() == expected.len()
                && lines.iter().zip(expected).all(|(line, pattern)| {
                    Regex::new(pattern)
                        .expect("the failure line is a valid pattern")
                        .is_match(line)
                })
        });
    match ran.code {
        Some(0) if ran.stdout == DGST_SUCCESS && ran.stderr.is_empty() => Verdict::Verified,
        Some(1) if failed => Verdict::Failed,
        _ => Verdict::Neither(described(ran)),
    }
}

/// The lines of a standard error that is UTF-8 and ends each line, the last
/// included, with exactly `\n`: a carriage return stays in its line, so a
/// line that holds one matches no exact text, and a stream with no final
/// newline, or empty, has no lines.
fn exact_lines(stderr: &[u8]) -> Option<Vec<&str>> {
    let text = std::str::from_utf8(stderr).ok()?;
    let body = text.strip_suffix('\n')?;
    Some(body.split('\n').collect())
}

/// Whether `ran` is exactly the failure of `openssl pkeyutl -verify` to
/// load a public key `key_file` holds, as #55 measured it: exit 1, nothing
/// on standard output, and three lines on standard error.
pub fn is_key_load_failure(ran: &Ran, key_file: &Path) -> bool {
    let Some(lines) = exact_lines(&ran.stderr) else {
        return false;
    };
    let store = Regex::new(
        r"^[0-9A-F]{8,16}:error:1608010C:STORE routines:ossl_store_handle_load_result:unsupported:crypto/store/store_result\.c:[0-9]+:provider=default$",
    )
    .expect("the store error line is a valid pattern");
    ran.code == Some(1)
        && ran.stdout.is_empty()
        && lines.len() == 3
        && lines[0]
            == format!(
                "Could not find private key of public key from {}",
                key_file.display()
            )
        && store.is_match(lines[1])
        && lines[2] == "pkeyutl: Error loading key"
}

/// What one `openssl asn1parse -inform DER` run said of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    /// It read the file whole: its listing.
    Listing(String),
    /// It completed and refused the bytes, with the exact outcome #53
    /// measured: exit 1, its listing so far then `Error in encoding`, and
    /// one `ASN1_get_object` error line; or, for an empty file, exit 1 and
    /// `Error: offset out of range` alone.
    Rejected,
    /// Anything else: a signal, another exit code, another output. The
    /// form was never determined: could not judge.
    Failed(String),
}

/// What one `openssl pkey` import of a private half said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Imported {
    /// Exit 0, nothing printed.
    Imported,
    /// It completed and refused the key, with the exact outcome measured:
    /// exit 1, nothing on standard output, `Could not find private key of
    /// key from key.der`, then only STORE and DECODER error lines.
    Rejected,
    /// Anything else: could not judge.
    Failed(String),
}

fn described(ran: &Ran) -> String {
    format!(
        "{}, standard output `{}`, standard error `{}`",
        ran.code
            .map_or("ended by a signal".to_string(), |code| format!(
                "exit {code}"
            )),
        String::from_utf8_lossy(&ran.stdout).trim(),
        String::from_utf8_lossy(&ran.stderr).trim()
    )
}

/// Classifies a run of `openssl asn1parse -inform DER -in <file>`. A
/// refusal is one of the three outcomes measured on OpenSSL 3.5, with the
/// thread prefix and the source line number masked: `header too long`
/// (`0680007B`, a truncated header or bytes after the object), `too long`
/// (`0680009B`, a length past the input) and `offset out of range` (an
/// empty file). Any other outcome is a failure of the tool.
pub fn parsed(ran: &Ran) -> Parsed {
    let stdout = String::from_utf8_lossy(&ran.stdout);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    let header = Regex::new(
        r"^[0-9A-F]{8,16}:error:(0680007B:asn1 encoding routines:ASN1_get_object:header too long|0680009B:asn1 encoding routines:ASN1_get_object:too long):crypto/asn1/asn1_lib\.c:[0-9]+:\n$",
    )
    .expect("the rejection line is a valid pattern");
    let listing_line = Regex::new(r"^ *[0-9]+:d=[0-9]+ +hl=[0-9]+ l= *[0-9]+ (prim|cons): .*$")
        .expect("a listing line is a valid pattern");
    let a_listing = !stdout.is_empty()
        && stdout.ends_with('\n')
        && stdout.lines().all(|line| listing_line.is_match(line));
    let listed_then_refused = stdout
        .strip_suffix("Error in encoding\n")
        .is_some_and(|listed| listed.lines().all(|line| listing_line.is_match(line)));
    match ran.code {
        Some(0) if ran.stderr.is_empty() && a_listing => Parsed::Listing(stdout.into_owned()),
        Some(1) if listed_then_refused && header.is_match(&stderr) => Parsed::Rejected,
        Some(1) if ran.stdout.is_empty() && stderr == "Error: offset out of range\n" => {
            Parsed::Rejected
        }
        _ => Parsed::Failed(described(ran)),
    }
}

/// Classifies a run of `openssl pkey -inform DER -in key.der -pubout …`.
/// A refusal is the line `Could not find private key of key from key.der`
/// followed by at least one, and only, of the two error lines measured on
/// OpenSSL 3.5 (the
/// `unsupported` line of the store and that of the decoder, in an order
/// that depends on the bytes), with the thread prefix and the source line
/// number masked. Any other outcome is a failure of the tool.
pub fn imported(ran: &Ran) -> Imported {
    let line = Regex::new(
        r"^[0-9A-F]{8,16}:error:(1608010C:STORE routines:ossl_store_handle_load_result:unsupported:crypto/store/store_result\.c:[0-9]+:provider=default|1E08010C:DECODER routines:OSSL_DECODER_from_bio:unsupported:crypto/encode_decode/decoder_lib\.c:[0-9]+:No supported data to decode\.  Input type: DER, Input structure: EncryptedPrivateKeyInfo)$",
    )
    .expect("an error line is a valid pattern");
    let stderr = String::from_utf8_lossy(&ran.stderr);
    let mut lines = stderr.lines();
    match ran.code {
        Some(0) if ran.stdout.is_empty() && ran.stderr.is_empty() => Imported::Imported,
        Some(1)
            if ran.stdout.is_empty()
                && stderr.ends_with('\n')
                && lines.next() == Some("Could not find private key of key from key.der")
                && lines.clone().next().is_some()
                && lines.all(|rest| line.is_match(rest)) =>
        {
            Imported::Rejected
        }
        _ => Imported::Failed(described(ran)),
    }
}

/// The raw key `openssl asn1parse` locates in a `SubjectPublicKeyInfo`:
/// `listing` is what it printed for `spki`. The structure is exact for
/// `alg`, the outer sequence spans the whole file, and the BIT STRING ends
/// it, with no unused bits.
pub fn locate_raw(alg: Alg, listing: &str, spki: &[u8]) -> Result<Vec<u8>, String> {
    let line = Regex::new(
        r"^ *([0-9]+):d=([0-9]+) +hl=([0-9]+) +l= *([0-9]+) +(prim|cons): +([A-Z][A-Z ]*[A-Z])(?: *:(.*))?$",
    )
    .map_err(|error| error.to_string())?;
    let expected = alg.spki_structure();
    let lines: Vec<&str> = listing.lines().map(str::trim_end).collect();
    if lines.len() != expected.len() {
        return Err(format!(
            "asn1parse prints {} line(s) where a {} SubjectPublicKeyInfo has {}",
            lines.len(),
            alg.name(),
            expected.len()
        ));
    }
    let mut last = (0, 0, 0);
    for (position, (text, (depth, constructed, kind, value))) in
        lines.iter().zip(expected).enumerate()
    {
        let captures = line
            .captures(text)
            .ok_or_else(|| format!("asn1parse line {}: `{text}` is not read", position + 1))?;
        let number = |at: usize| -> usize { captures[at].parse().unwrap_or(usize::MAX) };
        let found = (
            number(2),
            &captures[5] == "cons",
            captures[6].trim(),
            captures.get(7).map_or("", |m| m.as_str().trim()),
        );
        if found != (*depth, *constructed, *kind, *value) {
            return Err(format!(
                "asn1parse line {}: `{text}` where a {} SubjectPublicKeyInfo has depth {depth}, {}, {kind}{}",
                position + 1,
                alg.name(),
                if *constructed {
                    "constructed"
                } else {
                    "primitive"
                },
                if value.is_empty() {
                    String::new()
                } else {
                    format!(" :{value}")
                }
            ));
        }
        let (offset, header, len) = (number(1), number(3), number(4));
        if position == 0 && (offset != 0 || header.checked_add(len) != Some(spki.len())) {
            return Err(format!(
                "the outer sequence spans {}+{} bytes of a file of {}",
                header,
                len,
                spki.len()
            ));
        }
        last = (offset, header, len);
    }
    let (offset, header, len) = last;
    let start = offset.checked_add(header).ok_or("an offset overflows")?;
    if start.checked_add(len) != Some(spki.len()) || len == 0 {
        return Err(format!(
            "the BIT STRING at {offset} does not end the file of {} bytes",
            spki.len()
        ));
    }
    if spki[start] != 0 {
        return Err(format!(
            "the BIT STRING declares {} unused bit(s)",
            spki[start]
        ));
    }
    Ok(spki[start + 1..].to_vec())
}

/// The form of a raw public key (record 0002, rule 2.1): 2 592 bytes for
/// ML-DSA-87, `0x04` and 96 bytes for P-384.
pub fn is_raw_key(alg: Alg, raw: &[u8]) -> bool {
    raw.len() == alg.raw_len() && (alg != Alg::Es384 || raw.first() == Some(&0x04))
}

/// The protected header of one entry of a signer's envelope, as the
/// format writes it (record 0002, rule 1.6): three members, in this order.
pub fn protected(alg: Alg, kid: &str, typ: &str) -> String {
    format!(
        "{{\"alg\":\"{}\",\"kid\":\"{kid}\",\"typ\":\"{typ}\"}}",
        alg.name()
    )
}

/// The signing input of one entry (record 0002, rule 1.9).
pub fn signing_input(protected_segment: &str, payload_segment: &str) -> Vec<u8> {
    format!("{protected_segment}.{payload_segment}").into_bytes()
}

/// The envelope of rule 1.2 filled with its segments: one payload, then
/// each entry's protected header and signature, in order.
pub fn envelope(payload_segment: &str, entries: &[(String, String)]) -> Vec<u8> {
    let signatures: Vec<String> = entries
        .iter()
        .map(|(protected, signature)| {
            format!("{{\"protected\":\"{protected}\",\"signature\":\"{signature}\"}}")
        })
        .collect();
    format!(
        "{{\"payload\":\"{payload_segment}\",\"signatures\":[{}]}}",
        signatures.join(",")
    )
    .into_bytes()
}

pub fn b64u(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Canonical base64url without padding: the decoding encodes back to the
/// same text (non-zero unused bits refused).
pub fn from_b64u(text: &str) -> Option<Vec<u8>> {
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text)
        .ok()?;
    (b64u(&bytes) == text).then_some(bytes)
}

/// The form of a P-384 DER `Ecdsa-Sig-Value`, walked whole: a SEQUENCE in
/// short form that holds exactly two INTEGERs, each positive, minimal
/// and of 48 bytes of value at most, and nothing after them.
pub fn is_der_signature(bytes: &[u8]) -> bool {
    let [0x30, len, body @ ..] = bytes else {
        return false;
    };
    if *len >= 0x80 || usize::from(*len) != body.len() {
        return false;
    }
    let mut rest = body;
    for _ in 0..2 {
        let [0x02, len, tail @ ..] = rest else {
            return false;
        };
        let len = usize::from(*len);
        if len == 0 || len > 49 || len > tail.len() {
            return false;
        }
        let (value, after) = tail.split_at(len);
        let negative = value[0] >= 0x80;
        let padded = len > 1 && value[0] == 0x00 && value[1] < 0x80;
        if negative || padded || (len == 49 && value[0] != 0x00) {
            return false;
        }
        rest = after;
    }
    rest.is_empty()
}

/// What the member judged, for its last line and the pull request.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Judged {
    pub signers: usize,
    pub keys_compared: usize,
    pub keys_imported: usize,
    pub kids_recomputed: usize,
    pub controls_verified: usize,
    pub negative_controls: usize,
    pub verified: usize,
    pub failed: usize,
    pub not_judged: usize,
    /// The signature entries the recipes declare, and those of them
    /// shared with another recipe and judged once.
    pub recipe_entries: usize,
    pub recipe_shared: usize,
    pub openssl_calls: usize,
    /// The corpus phase: the cases read, those that agreed with their
    /// expectation, the disagreements, the cases set aside by a class, the
    /// keys judged under their own valid case and under the algorithm's
    /// controls with the cases they hold, the `dgst` controls, and the
    /// subprocesses of the phase.
    pub corpus_cases: usize,
    pub corpus_agreed: usize,
    pub corpus_disagreements: usize,
    pub corpus_unjudged: usize,
    pub corpus_key_load_failures: usize,
    pub corpus_keys_own: usize,
    pub corpus_keys_algorithm: usize,
    pub corpus_cases_algorithm: usize,
    pub corpus_form_controls: usize,
    pub corpus_openssl_calls: usize,
}

/// The findings, what could not be judged, and what was judged.
#[derive(Debug, Clone, Default)]
pub struct Outcome {
    pub violations: Vec<Violation>,
    pub unjudged: Vec<String>,
    pub judged: Judged,
}

/// One key of the manifest.
struct Key {
    signer: String,
    alg: Alg,
    typ: &'static str,
    kid: String,
    raw: Vec<u8>,
    spki: Vec<u8>,
    private: String,
    control: String,
    control_payload: String,
    /// The `SubjectPublicKeyInfo` written once in the scratch, the key
    /// file of every verification under this key.
    key_file: Option<PathBuf>,
    /// Its encodings, its `kid` and its import agree.
    sound: bool,
    /// Its control verified in this run.
    controlled: bool,
    /// Its control gave neither outcome in this run.
    control_unjudged: bool,
    /// A tool failure left its encodings or its import undetermined in
    /// this run: nothing under it is judged, and the run could not judge.
    key_unjudged: bool,
    control_signature: Vec<u8>,
    control_input: Option<PathBuf>,
    /// The signing input of its control, as this module assembled and
    /// verified it.
    control_assembled: Vec<u8>,
}

/// A triple as declared.
#[derive(Debug, Clone)]
struct Triple {
    path: String,
    alg: Alg,
    signer: Option<String>,
    key_file: Option<String>,
    input: String,
    signature: String,
    expect: Expect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Expect {
    Verifies,
    Fails,
    NotJudged(String),
}

/// What one declared signature is judged from: a triple file read, or an
/// entry of a recipe whose signing input this module assembled.
#[derive(Debug, Clone)]
struct Judgeable {
    /// The file findings name, and the place inside it they start with.
    path: String,
    at: String,
    alg: Alg,
    signer: Option<String>,
    key_file: Option<String>,
    input: Vec<u8>,
    /// The file of the signing input, for a triple file.
    input_path: Option<PathBuf>,
    signature: Vec<u8>,
    expect: Expect,
    /// Assembled by this module from a recipe's segments.
    assembled: bool,
}

/// The expectation a triple or a recipe entry declares.
fn expect_of(value: Option<&Json>) -> Expect {
    match value {
        Some(Json::String(word)) if word == "verifies" => Expect::Verifies,
        Some(Json::String(word)) if word == "fails" => Expect::Fails,
        Some(value) => Expect::NotJudged(
            value
                .get("not-judged")
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_string(),
        ),
        None => Expect::NotJudged(String::new()),
    }
}

/// A distinct triple: its algorithm, its key, its signing input and its
/// signature.
type Distinct = (Alg, Vec<u8>, Vec<u8>, Vec<u8>);

struct Run<'a> {
    dir: PathBuf,
    found: BTreeSet<String>,
    registry: Registry,
    openssl: &'a mut OpenSsl,
    phase: Phase,
    out: Outcome,
    /// Every file this member read or named under `keys/`.
    named: BTreeSet<String>,
    written: Vec<PathBuf>,
    next: usize,
    /// Each distinct triple judged, with the file that declared it first.
    judged_once: BTreeMap<Distinct, String>,
    /// Each distinct triple a recipe declared, with its expectation.
    recipe_judged: BTreeMap<Distinct, Expect>,
    /// The signing inputs of the recipes' entries, by signer and algorithm.
    recipe_inputs: BTreeMap<(String, Alg), BTreeSet<Vec<u8>>>,
}

/// Which member a run is: `conformance:crypto` judges the test keys and
/// their signatures; `conformance:corpora` judges the foreign corpora under
/// controls of its own, one test key per algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Crypto,
    Corpora,
}

/// Runs the member over the repository at `root`.
pub fn check(root: &Path, openssl: &mut OpenSsl) -> Result<Outcome, String> {
    run_phase(root, openssl, Phase::Crypto)
}

/// Runs `conformance:corpora` over the repository at `root`.
pub fn check_corpora(root: &Path, openssl: &mut OpenSsl) -> Result<Outcome, String> {
    run_phase(root, openssl, Phase::Corpora)
}

fn run_phase(root: &Path, openssl: &mut OpenSsl, phase: Phase) -> Result<Outcome, String> {
    let dir = root.join(CONFORMANCE);
    if !dir.is_dir() {
        return Err(format!(
            "{CONFORMANCE}/ is not a directory of {}",
            root.display()
        ));
    }
    // A file the walk refuses (a symbolic link, a name outside the
    // alphabet, a file outside the roots) is no file this member reads:
    // its finding is carried, so that the member never says ok over it.
    let (files, walked) = index::walk(&dir, CONFORMANCE)?;
    let found: BTreeSet<String> = files.into_iter().map(|file| file.path).collect();
    let mut documents = Vec::new();
    for path in &found {
        if path.starts_with("format/") && path.ends_with(".schema.json") {
            let document = reader::read_file(&dir.join(path), Role::Schema)
                .map_err(|error| format!("{}: {error}", shown(path)))?;
            documents.push((shown(path), document));
        }
    }
    // The schemas of the contracts, which those of the format refer to (the
    // shared grammars), loaded as the lint loads them, so that a reference
    // resolves here as it does there.
    for path in contract_schemas(&root.join(CONTRACT_SCHEMAS))? {
        let relative = path
            .strip_prefix(root)
            .map_err(|_| format!("{} lies outside the repository", path.display()))?
            .to_string_lossy()
            .into_owned();
        let document = reader::read_file(&path, Role::Schema)
            .map_err(|error| format!("{relative}: {error}"))?;
        documents.push((relative, document));
    }
    // A schema outside the profile is one this member cannot trust: its
    // findings (lint rule 2) are carried, as the walk's are.
    let (registry, profile) = Registry::load(documents);
    let mut walked = walked;
    walked.extend(profile);
    let mut run = Run {
        dir,
        found,
        registry,
        openssl,
        phase,
        out: Outcome {
            violations: walked,
            ..Outcome::default()
        },
        named: BTreeSet::new(),
        written: Vec::new(),
        next: 0,
        judged_once: BTreeMap::new(),
        recipe_judged: BTreeMap::new(),
        recipe_inputs: BTreeMap::new(),
    };
    let result = run.all();
    run.clean_up();
    result?;
    let mut out = std::mem::take(&mut run.out);
    out.judged.openssl_calls = run.openssl.calls();
    out.violations.sort();
    out.violations.dedup();
    Ok(out)
}

impl Run<'_> {
    fn finding(&mut self, path: &str, detail: impl Into<String>) {
        self.out
            .violations
            .push(Violation::new(shown(path), RULE_CRYPTO, detail));
    }

    fn all(&mut self) -> Result<(), String> {
        let Some(mut keys) = self.manifest()? else {
            return Ok(());
        };
        if self.phase == Phase::Corpora {
            // The controls of the corpora are one test key per algorithm,
            // judged here as they are by `conformance:crypto`.
            let mut kept = Vec::new();
            for alg in ALGS {
                if let Some(position) = keys.iter().position(|key| key.alg == alg) {
                    kept.push(keys.swap_remove(position));
                }
            }
            keys = kept;
        }
        self.keys(&mut keys)?;
        self.controls(&mut keys)?;
        let negatives = self.negative_controls(&keys)?;
        if self.phase == Phase::Corpora {
            return self.corpora(&keys, &negatives);
        }
        self.triples(&keys, &negatives)?;
        self.layout();
        Ok(())
    }

    /// A fresh path in the scratch, removed at the end of the run.
    fn scratch_path(&mut self, name: &str) -> PathBuf {
        self.next += 1;
        let path = self
            .openssl
            .scratch()
            .join(format!("crypto-{}-{name}", self.next));
        self.written.push(path.clone());
        path
    }

    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        let path = self.scratch_path(name);
        fs::write(&path, bytes)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        Ok(path)
    }

    /// Removes what the run wrote, by exact path, the last first: a fresh
    /// directory after the files in it.
    fn clean_up(&mut self) {
        for path in self.written.drain(..).rev() {
            if path.is_dir() {
                let _ = fs::remove_dir(&path);
            } else {
                let _ = fs::remove_file(&path);
            }
        }
    }

    /// The bytes of a file the index roots hold, or a finding.
    fn bytes_of(&mut self, from: &str, file: &str, what: &str) -> Option<Vec<u8>> {
        if !self.found.contains(file) {
            self.finding(
                from,
                format!("{what} `{file}` is no file of the index roots"),
            );
            return None;
        }
        if file.starts_with("keys/") {
            self.named.insert(file.to_string());
        }
        match fs::read(self.dir.join(file)) {
            Ok(bytes) => Some(bytes),
            Err(error) => {
                self.finding(from, format!("{what} `{file}` cannot be read: {error}"));
                None
            }
        }
    }

    /// Reads a clear file in `role` and validates it against `schema`.
    fn clear(&mut self, relative: &str, role: Role, schema: &str) -> Option<Json> {
        if relative.starts_with("keys/") {
            self.named.insert(relative.to_string());
        }
        let document = match reader::read_file(&self.dir.join(relative), role) {
            Ok(document) => document,
            Err(error) => {
                self.finding(relative, error);
                return None;
            }
        };
        let mut lint = crate::lint::Outcome::default();
        let clean = validate_into(
            &self.registry,
            schema,
            &document,
            Context::default(),
            &shown(relative),
            RULE_CRYPTO,
            "",
            &mut lint,
        );
        self.out.violations.extend(lint.violations);
        clean.then_some(document)
    }

    fn manifest(&mut self) -> Result<Option<Vec<Key>>, String> {
        if !self.found.contains(MANIFEST) {
            self.finding(MANIFEST, "the manifest of the test keys is missing");
            return Ok(None);
        }
        let Some(manifest) = self.clear(MANIFEST, Role::Registry, MANIFEST_SCHEMA) else {
            return Ok(None);
        };
        let mut keys = Vec::new();
        let mut ids = BTreeSet::new();
        let mut counted: BTreeMap<String, usize> = BTreeMap::new();
        for (position, signer) in manifest
            .get("signers")
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .iter()
            .enumerate()
        {
            let text = |name: &str| {
                signer
                    .get(name)
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string()
            };
            let id = text("id");
            if !ids.insert(id.clone()) {
                self.finding(
                    MANIFEST,
                    format!("/signers/{position}: the signer `{id}` is written twice"),
                );
            }
            let issuer = signer.get("issuer");
            let issuer = match (
                issuer
                    .and_then(|value| value.get("root"))
                    .and_then(Json::as_str),
                issuer
                    .and_then(|value| value.get("role"))
                    .and_then(Json::as_str),
                issuer
                    .and_then(|value| value.get("org"))
                    .and_then(Json::as_str),
            ) {
                (Some(root), Some(role), None) => Issuer::Root {
                    root: root.to_string(),
                    role: role.to_string(),
                },
                (None, None, Some(org)) => Issuer::Org(org.to_string()),
                _ => {
                    return Err(format!(
                        "/signers/{position}: an issuer the schema let through"
                    ));
                }
            };
            self.signers_seen();
            // A signer held for one negative alone is no signer of its
            // issuer's inventory: lint rule 8 holds its keys to that vector.
            let held = !matches!(signer.get("held_for"), Some(Json::Null));
            let name = match &issuer {
                Issuer::Root { root, role } => format!("{root}/{role}"),
                Issuer::Org(org) => org.clone(),
            };
            if !inventory().iter().any(|(known, _)| *known == name) {
                self.finding(
                    MANIFEST,
                    format!("/signers/{position}: `{id}` belongs to `{name}`, which is no issuer of the inventory of record 0007, section 4, rule 8"),
                );
            } else if !held {
                *counted.entry(name).or_insert(0) += 1;
            }
            for alg in ALGS {
                let Some(key) = signer.get("keys").and_then(|keys| keys.get(alg.name())) else {
                    return Err(format!(
                        "/signers/{position}: a pair the schema let through"
                    ));
                };
                let field = |name: &str| key.get(name).and_then(Json::as_str).unwrap_or("");
                let at = format!("/signers/{position}/keys/{}", alg.name());
                let raw = from_b64u(field("raw"));
                let spki = from_b64u(field("spki"));
                for (name, decoded) in [("raw", &raw), ("spki", &spki)] {
                    if decoded.is_none() {
                        self.finding(
                            MANIFEST,
                            format!("{at}/{name}: not canonical base64url without padding"),
                        );
                    }
                }
                for named in [field("private"), field("control")] {
                    self.named.insert(named.to_string());
                }
                keys.push(Key {
                    signer: id.clone(),
                    alg,
                    typ: typ_of(&issuer),
                    kid: field("kid").to_string(),
                    sound: raw.is_some() && spki.is_some(),
                    raw: raw.unwrap_or_default(),
                    spki: spki.unwrap_or_default(),
                    private: field("private").to_string(),
                    control: field("control").to_string(),
                    control_payload: text("control_payload"),
                    key_file: None,
                    controlled: false,
                    control_unjudged: false,
                    key_unjudged: false,
                    control_signature: Vec::new(),
                    control_input: None,
                    control_assembled: Vec::new(),
                });
            }
        }
        for (issuer, expected) in inventory() {
            let found = counted.get(&issuer).copied().unwrap_or(0);
            if found != expected {
                self.finding(
                    MANIFEST,
                    format!("`{issuer}` has {found} signer(s), and the inventory of record 0007, section 4, rule 8 gives it {expected}"),
                );
            }
        }
        let mut kids: BTreeMap<String, String> = BTreeMap::new();
        for key in &keys {
            if let Some(other) = kids.insert(key.kid.clone(), key.signer.clone()) {
                let detail = format!(
                    "the kid of the {} key of `{}` is also a kid of `{other}`: a key belongs to one signer and one role",
                    key.alg.name(),
                    key.signer
                );
                self.finding(MANIFEST, detail);
            }
        }
        Ok(Some(keys))
    }

    fn signers_seen(&mut self) {
        self.out.judged.signers += 1;
    }

    /// The encodings, the `kid` and the import of each key.
    fn keys(&mut self, keys: &mut [Key]) -> Result<(), String> {
        let mut preimages = Vec::new();
        let mut hashed = Vec::new();
        for (position, key) in keys.iter_mut().enumerate() {
            let label = format!("the {} key of `{}`", key.alg.name(), key.signer);
            if !key.sound {
                continue;
            }
            self.out.judged.keys_compared += 1;
            if !is_raw_key(key.alg, &key.raw) {
                key.sound = false;
                self.finding(
                    MANIFEST,
                    format!(
                        "{label}: its raw key is {} bytes{}; record 0002, rule 2.1 takes {}{}",
                        key.raw.len(),
                        if key.alg == Alg::Es384 {
                            format!(
                                ", first byte {:#04x}",
                                key.raw.first().copied().unwrap_or(0)
                            )
                        } else {
                            String::new()
                        },
                        key.alg.raw_len(),
                        if key.alg == Alg::Es384 {
                            ", first byte 0x04"
                        } else {
                            ""
                        }
                    ),
                );
            }
            let spki = key.spki.clone();
            let file = self.write(
                &format!("{}.{}.spki.der", key.signer, key.alg.word()),
                &spki,
            )?;
            let scratch = self.openssl.scratch().to_path_buf();
            let listing = self.openssl.ran(
                &scratch,
                &args(&["asn1parse", "-inform", "DER", "-in"], &file, &[]),
            )?;
            match parsed(&listing) {
                Parsed::Rejected => {
                    key.sound = false;
                    self.finding(
                        MANIFEST,
                        format!(
                            "{label}: asn1parse refuses its SubjectPublicKeyInfo: {}",
                            String::from_utf8_lossy(&listing.stderr).trim()
                        ),
                    );
                }
                Parsed::Failed(what) => {
                    key.sound = false;
                    key.key_unjudged = true;
                    self.out.unjudged.push(format!(
                        "{}: {label}: asn1parse gives neither a listing nor a refusal of its SubjectPublicKeyInfo: {what}",
                        shown(MANIFEST)
                    ));
                }
                Parsed::Listing(text) => match locate_raw(key.alg, &text, &spki) {
                    Ok(located) if located == key.raw => {}
                    Ok(_) => {
                        key.sound = false;
                        self.finding(MANIFEST, format!("{label}: its raw key is not the bytes asn1parse locates in the BIT STRING of its SubjectPublicKeyInfo"));
                    }
                    Err(error) => {
                        key.sound = false;
                        self.finding(MANIFEST, format!("{label}: {error}"));
                    }
                },
            }
            key.key_file = Some(file);
            let mut preimage = key.alg.name().as_bytes().to_vec();
            preimage.push(0x00);
            preimage.extend_from_slice(&key.raw);
            preimages.push(preimage);
            hashed.push(position);
            match self.imports(key)? {
                Some(true) => {}
                Some(false) => key.sound = false,
                None => {
                    key.sound = false;
                    key.key_unjudged = true;
                }
            }
        }
        if preimages.is_empty() {
            return Ok(());
        }
        let digests = self.openssl.sha384_of(&preimages)?;
        if digests.len() != hashed.len() {
            return Err(format!(
                "openssl gave {} digest(s) for {} kid preimage(s)",
                digests.len(),
                hashed.len()
            ));
        }
        for (position, digest) in hashed.into_iter().zip(digests) {
            self.out.judged.kids_recomputed += 1;
            let key = &mut keys[position];
            let bytes: Vec<u8> = (0..digest.len() / 2)
                .filter_map(|at| u8::from_str_radix(&digest[2 * at..2 * at + 2], 16).ok())
                .collect();
            let derived = b64u(&bytes);
            if derived != key.kid {
                key.sound = false;
                let detail = format!(
                    "the {} key of `{}`: its kid `{}` is not `{derived}`, BASE64URL(SHA-384(alg, 0x00, raw key)) (record 0002, rule 2.3)",
                    key.alg.name(),
                    key.signer,
                    key.kid
                );
                self.finding(MANIFEST, detail);
            }
        }
        Ok(())
    }

    /// The private half, copied alone into a fresh directory of the
    /// scratch, imports there and gives the committed public key.
    /// `None` when the import neither succeeded nor was refused.
    fn imports(&mut self, key: &Key) -> Result<Option<bool>, String> {
        let label = format!("the {} key of `{}`", key.alg.name(), key.signer);
        if !key.private.starts_with(PRIVATE) {
            self.finding(
                MANIFEST,
                format!(
                    "{label}: its private half `{}` is not under {PRIVATE}",
                    key.private
                ),
            );
            return Ok(Some(false));
        }
        let Some(private) = self.bytes_of(MANIFEST, &key.private.clone(), "the private half")
        else {
            return Ok(Some(false));
        };
        if private.len() != key.alg.private_len() {
            self.finding(
                MANIFEST,
                format!(
                    "{label}: its private half is {} bytes, not the {} of the form #41 saw import again",
                    private.len(),
                    key.alg.private_len()
                ),
            );
            return Ok(Some(false));
        }
        let fresh = self.scratch_path("import");
        fs::create_dir(&fresh)
            .map_err(|error| format!("cannot create {}: {error}", fresh.display()))?;
        let copy = fresh.join("key.der");
        let public = fresh.join("public.der");
        fs::write(&copy, &private)
            .map_err(|error| format!("cannot write {}: {error}", copy.display()))?;
        self.written.push(copy);
        self.written.push(public.clone());
        let ran = self.openssl.ran(
            &fresh,
            &[
                "pkey",
                "-inform",
                "DER",
                "-in",
                "key.der",
                "-pubout",
                "-outform",
                "DER",
                "-out",
                "public.der",
            ]
            .map(OsString::from),
        )?;
        match imported(&ran) {
            Imported::Imported => {}
            Imported::Rejected => {
                self.finding(
                    MANIFEST,
                    format!(
                        "{label}: its private half does not import in a fresh scratch: {}",
                        String::from_utf8_lossy(&ran.stderr).trim()
                    ),
                );
                return Ok(Some(false));
            }
            Imported::Failed(what) => {
                self.out.unjudged.push(format!(
                    "{}: {label}: the import of its private half in a fresh scratch gives neither success nor a refusal: {what}",
                    shown(MANIFEST)
                ));
                return Ok(None);
            }
        }
        self.out.judged.keys_imported += 1;
        let imported = fs::read(&public)
            .map_err(|error| format!("cannot read {}: {error}", public.display()))?;
        if imported != key.spki {
            self.finding(
                MANIFEST,
                format!("{label}: its private half, imported in a fresh scratch, gives another public key than the manifest's"),
            );
            return Ok(Some(false));
        }
        Ok(Some(true))
    }

    /// Reads a triple, or a finding.
    fn triple(&mut self, relative: &str) -> Option<Triple> {
        let document = self.clear(relative, Role::Triple, TRIPLE_SCHEMA)?;
        let text = |name: &str| {
            document
                .get(name)
                .and_then(Json::as_str)
                .map(str::to_string)
        };
        let key = document.get("key");
        let expect = match document.get("expect") {
            Some(Json::String(word)) if word == "verifies" => Expect::Verifies,
            Some(Json::String(word)) if word == "fails" => Expect::Fails,
            Some(value) => Expect::NotJudged(
                value
                    .get("not-judged")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
            ),
            None => return None,
        };
        Some(Triple {
            path: relative.to_string(),
            alg: Alg::from_name(&text("alg")?)?,
            signer: key
                .and_then(|key| key.get("signer"))
                .and_then(Json::as_str)
                .map(str::to_string),
            key_file: key
                .and_then(|key| key.get("file"))
                .and_then(Json::as_str)
                .map(str::to_string),
            input: text("input")?,
            signature: text("signature")?,
            expect,
        })
    }

    /// The signing inputs this module assembles for `key`: its verified
    /// control, and its entries in the recipes.
    fn assembled_for(&mut self, key: &Key) -> Vec<Vec<u8>> {
        let mut inputs = vec![key.control_assembled.clone()];
        if let Some(entries) = self.recipe_inputs.get(&(key.signer.clone(), key.alg)) {
            inputs.extend(entries.iter().cloned());
        }
        inputs
    }

    /// Whether `bytes` are a `SubjectPublicKeyInfo` of `alg` that wraps a
    /// raw key of the length of rule 2.1: `openssl asn1parse` reads them
    /// with the exact structure of the algorithm.
    /// The inner `Err` when `asn1parse` neither read nor refused them: the
    /// form was never determined, which is "could not judge".
    fn is_wrapped(&mut self, alg: Alg, bytes: &[u8]) -> Result<Result<bool, String>, String> {
        let file = self.write("wrapped.der", bytes)?;
        let scratch = self.openssl.scratch().to_path_buf();
        let listing = self.openssl.ran(
            &scratch,
            &args(&["asn1parse", "-inform", "DER", "-in"], &file, &[]),
        )?;
        match parsed(&listing) {
            Parsed::Listing(text) => Ok(Ok(
                locate_raw(alg, &text, bytes).is_ok_and(|raw| is_raw_key(alg, &raw))
            )),
            Parsed::Rejected => Ok(Ok(false)),
            Parsed::Failed(what) => Ok(Err(what)),
        }
    }

    /// Verifies one signature under a key's file, through the one
    /// conversion: an ES384 signature, R then S, becomes the DER OpenSSL
    /// takes. `Err` only when the run cannot go on.
    fn verify(
        &mut self,
        alg: Alg,
        key_file: &Path,
        input: &Path,
        signature: &[u8],
    ) -> Result<Verdict, String> {
        self.verify_in(Form::Pkeyutl, alg, key_file, input, signature)
    }

    /// `verify` in one of the two command forms, each read by its own
    /// classifier.
    fn verify_in(
        &mut self,
        form: Form,
        alg: Alg,
        key_file: &Path,
        input: &Path,
        signature: &[u8],
    ) -> Result<Verdict, String> {
        match self.ran_verify(form, alg, key_file, input, signature)? {
            Ok(ran) => Ok(match form {
                Form::Pkeyutl => classify(alg, &ran),
                Form::Dgst => classify_dgst(alg, &ran),
            }),
            Err(reason) => Ok(Verdict::Neither(reason)),
        }
    }

    /// Runs one verification and gives what OpenSSL said; the inner `Err`
    /// when the signature cannot be converted to the form OpenSSL takes.
    fn ran_verify(
        &mut self,
        form: Form,
        alg: Alg,
        key_file: &Path,
        input: &Path,
        signature: &[u8],
    ) -> Result<Result<Ran, String>, String> {
        let handed = match alg {
            Alg::MlDsa87 => signature.to_vec(),
            Alg::Es384 => match self.der_of(signature)? {
                Ok(der) => der,
                Err(reason) => return Ok(Err(reason)),
            },
        };
        let sigfile = self.write(&format!("{}.sig", alg.word()), &handed)?;
        let mut argv: Vec<OsString> = Vec::new();
        match form {
            Form::Pkeyutl => {
                let mut words = vec!["pkeyutl", "-verify", "-rawin"];
                if alg == Alg::Es384 {
                    words.extend(["-digest", "sha384"]);
                }
                words.extend(["-pubin", "-inkey"]);
                argv = args(&words, key_file, &["-keyform", "DER", "-in"]);
                argv.push(input.as_os_str().to_os_string());
                argv.push("-sigfile".into());
                argv.push(sigfile.as_os_str().to_os_string());
            }
            Form::Dgst => {
                argv.push("dgst".into());
                if alg == Alg::Es384 {
                    argv.push("-sha384".into());
                }
                argv.extend(["-verify".into(), key_file.as_os_str().to_os_string()]);
                argv.extend(["-keyform".into(), "DER".into(), "-signature".into()]);
                argv.push(sigfile.as_os_str().to_os_string());
                argv.push(input.as_os_str().to_os_string());
            }
        }
        let scratch = self.openssl.scratch().to_path_buf();
        Ok(Ok(self.openssl.ran(&scratch, &argv)?))
    }

    /// The DER `Ecdsa-Sig-Value` of R then S, built by `asn1parse
    /// -genconf` as #41 measured; the inner `Err` when it cannot be built.
    fn der_of(&mut self, rs: &[u8]) -> Result<Result<Vec<u8>, String>, String> {
        if rs.len() != Alg::Es384.signature_len() {
            return Ok(Err(format!("an ES384 signature of {} bytes", rs.len())));
        }
        let hex = |bytes: &[u8]| -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() };
        let config = format!(
            "asn1=SEQUENCE:sig\n[sig]\nr=INTEGER:0x{}\ns=INTEGER:0x{}\n",
            hex(&rs[..48]),
            hex(&rs[48..])
        );
        let cnf = self.write("rs.cnf", config.as_bytes())?;
        let der = self.scratch_path("rs.der");
        let scratch = self.openssl.scratch().to_path_buf();
        let mut argv = args(&["asn1parse", "-genconf"], &cnf, &["-noout", "-out"]);
        argv.push(der.as_os_str().to_os_string());
        let ran = self.openssl.ran(&scratch, &argv)?;
        if ran.code != Some(0) || !ran.stdout.is_empty() || !ran.stderr.is_empty() {
            return Ok(Err(format!(
                "asn1parse -genconf does not build the DER of R and S: {}",
                String::from_utf8_lossy(&ran.stderr).trim()
            )));
        }
        fs::read(&der)
            .map(Ok)
            .map_err(|error| format!("cannot read {}: {error}", der.display()))
    }

    /// Each key's positive control, verified before any judgment under it.
    fn controls(&mut self, keys: &mut [Key]) -> Result<(), String> {
        for key in keys.iter_mut() {
            let label = format!("the {} key of `{}`", key.alg.name(), key.signer);
            if !key.sound {
                self.name_files_of(&key.control.clone());
                continue;
            }
            if !key.control.starts_with(CONTROLS) || !key.control.ends_with(".json") {
                self.finding(
                    MANIFEST,
                    format!(
                        "{label}: its control `{}` is not a triple under {CONTROLS}",
                        key.control
                    ),
                );
                continue;
            }
            if !self.found.contains(&key.control) {
                self.finding(
                    MANIFEST,
                    format!("{label}: its control `{}` is missing: no judgment under a key without its control", key.control),
                );
                continue;
            }
            let control = key.control.clone();
            let Some(triple) = self.triple(&control) else {
                continue;
            };
            let declared = (
                triple.alg,
                triple.signer.as_deref(),
                triple.key_file.is_none(),
                &triple.expect,
            );
            if declared != (key.alg, Some(key.signer.as_str()), true, &Expect::Verifies) {
                self.finding(
                    &control,
                    format!(
                        "a control is a triple of its own key, {} of `{}`, that `verifies`",
                        key.alg.name(),
                        key.signer
                    ),
                );
                continue;
            }
            for file in [&triple.input, &triple.signature] {
                if !file.starts_with(CONTROLS) {
                    self.finding(&control, format!("`{file}` is not under {CONTROLS}"));
                }
            }
            let payload_path = key.control_payload.clone();
            let (Some(input), Some(signature), Some(payload)) = (
                self.bytes_of(&control, &triple.input, "the signing input"),
                self.bytes_of(&control, &triple.signature, "the signature"),
                self.bytes_of(MANIFEST, &payload_path, "the control payload"),
            ) else {
                continue;
            };
            if !payload_path.starts_with("payloads/") {
                self.finding(
                    MANIFEST,
                    format!("the control payload `{payload_path}` of `{}` is not a clear file under payloads/", key.signer),
                );
                continue;
            }
            let expected = signing_input(
                &b64u(protected(key.alg, &key.kid, key.typ).as_bytes()),
                &b64u(&payload),
            );
            if input != expected {
                self.finding(
                    &control,
                    format!(
                        "its signing input is not BASE64URL({}), 0x2E, BASE64URL of `{payload_path}`: a control is one entry of its signer's envelope, in its document kind and role",
                        protected(key.alg, &key.kid, key.typ)
                    ),
                );
                continue;
            }
            if signature.len() != key.alg.signature_len() {
                self.finding(
                    &control,
                    format!(
                        "its signature is {} bytes, not the {} of record 0002, rule 1.10",
                        signature.len(),
                        key.alg.signature_len()
                    ),
                );
                continue;
            }
            let Some(key_file) = key.key_file.clone() else {
                return Err(format!(
                    "the {} key of `{}` is sound and has no key file",
                    key.alg.name(),
                    key.signer
                ));
            };
            // Each control runs once per key and per run (section 4, rule
            // 7); its identity is recorded, so that a triple that declares
            // it again is a duplicate, never judged a second time.
            self.judged_once.insert(
                (key.alg, key.spki.clone(), input.clone(), signature.clone()),
                control.clone(),
            );
            let input_path = self.dir.join(&triple.input);
            match self.verify(key.alg, &key_file, &input_path, &signature)? {
                Verdict::Verified => {
                    key.controlled = true;
                    key.control_signature = signature;
                    key.control_input = Some(input_path);
                    key.control_assembled = input.clone();
                    self.out.judged.controls_verified += 1;
                }
                Verdict::Failed => self.finding(
                    &control,
                    format!("the control of {label} gives the failure outcome: nothing is judged under this key"),
                ),
                Verdict::Neither(what) => {
                    key.control_unjudged = true;
                    self.out.unjudged.push(format!(
                        "{}: the control of {label} gives neither outcome: {what}",
                        shown(&control)
                    ));
                }
            }
        }
        Ok(())
    }

    /// Per algorithm, a control with one byte flipped fails exactly. The
    /// algorithms whose negative control did so.
    fn negative_controls(&mut self, keys: &[Key]) -> Result<BTreeSet<Alg>, String> {
        let mut passed = BTreeSet::new();
        for alg in ALGS {
            let Some(key) = keys.iter().find(|key| key.alg == alg && key.controlled) else {
                self.out.unjudged.push(format!(
                    "no negative control for {}: no key of the manifest has a control that verified",
                    alg.name()
                ));
                continue;
            };
            let mut flipped = key.control_signature.clone();
            flipped[alg.flip_offset()] ^= 0xFF;
            // `controls` sets the key file and the control's input whenever
            // it marks a key controlled: one without the other is a defect
            // of this module, never a negative control to skip.
            let (Some(key_file), Some(input)) = (key.key_file.clone(), key.control_input.clone())
            else {
                return Err(format!(
                    "the {} key of `{}` has a verified control and no key file or input",
                    alg.name(),
                    key.signer
                ));
            };
            match self.verify(alg, &key_file, &input, &flipped)? {
                Verdict::Failed => {
                    self.out.judged.negative_controls += 1;
                    passed.insert(alg);
                }
                Verdict::Verified => self.out.unjudged.push(format!(
                    "the negative control of {}, the control of `{}` with byte {} flipped, verifies: the oracle confirms what it must refuse",
                    alg.name(),
                    key.signer,
                    alg.flip_offset()
                )),
                Verdict::Neither(what) => self.out.unjudged.push(format!(
                    "the negative control of {}, the control of `{}` with byte {} flipped, gives neither outcome: {what}",
                    alg.name(),
                    key.signer,
                    alg.flip_offset()
                )),
            }
        }
        Ok(passed)
    }

    /// Every triple under `keys/test/triples/`, and every file under
    /// `keys/test/controls/` that no key names.
    fn triples(&mut self, keys: &[Key], negatives: &BTreeSet<Alg>) -> Result<(), String> {
        let controls: BTreeSet<&str> = keys.iter().map(|key| key.control.as_str()).collect();
        let listed: Vec<String> = self.found.iter().cloned().collect();
        for file in &listed {
            if file.starts_with(CONTROLS)
                && file.ends_with(".json")
                && !controls.contains(file.as_str())
            {
                self.finding(
                    file,
                    "a triple under controls/ that no key of the manifest names as its control",
                );
            }
        }
        let entries = self.recipe_entries();
        for entry in &entries {
            if let Some(signer) = &entry.signer {
                self.recipe_inputs
                    .entry((signer.clone(), entry.alg))
                    .or_default()
                    .insert(entry.input.clone());
            }
        }
        // The recipes' entries first: a triple file that declares one again
        // is the duplicate.
        self.out.judged.recipe_entries = entries.len();
        for entry in &entries {
            self.judge(entry, keys, negatives)?;
        }
        for file in listed
            .iter()
            .filter(|file| file.starts_with(TRIPLES) && file.ends_with(".json"))
        {
            let Some(triple) = self.triple(file) else {
                continue;
            };
            let (Some(input), Some(signature)) = (
                self.bytes_of(file, &triple.input, "the signing input"),
                self.bytes_of(file, &triple.signature, "the signature"),
            ) else {
                continue;
            };
            let judgeable = Judgeable {
                path: triple.path.clone(),
                at: String::new(),
                alg: triple.alg,
                signer: triple.signer.clone(),
                key_file: triple.key_file.clone(),
                input_path: Some(self.dir.join(&triple.input)),
                input,
                signature,
                expect: triple.expect.clone(),
                assembled: false,
            };
            self.judge(&judgeable, keys, negatives)?;
        }
        Ok(())
    }

    /// The entries the recipes declare (record 0007, section 2, rule 5),
    /// each a triple whose signing input this module assembles from the
    /// recipe's own segments, as its `signs` declares and lint rule 8
    /// holds to the template; and the files the recipes pin, which are
    /// named.
    fn recipe_entries(&mut self) -> Vec<Judgeable> {
        let mut violations = Vec::new();
        let library = crate::recipes::load(&self.dir, &self.found, &self.registry, &mut violations);
        // A recipe that does not load is reported by the lint; here it only
        // keeps this member from saying ok over it.
        for violation in violations {
            self.out.violations.push(Violation::new(
                violation.path,
                RULE_CRYPTO,
                violation.detail,
            ));
        }
        let mut entries = Vec::new();
        for recipe in library.recipes.values() {
            if let Some(pinned) = recipe.pinned()
                && pinned.starts_with("keys/")
            {
                self.named.insert(pinned.to_string());
            }
            let built = library.build(&self.dir, &recipe.id);
            if built.out.is_none() || built.findings.iter().any(|(owner, _)| owner == &recipe.id) {
                self.finding(
                    &recipe.path,
                    "the recipe does not build, and its entries are not judged: lint rule 8 says why",
                );
                continue;
            }
            for entry in built
                .entries
                .iter()
                .filter(|entry| entry.recipe == recipe.id)
            {
                let at = format!("/fill{}: ", entry.at);
                let Some(alg) = Alg::from_name(entry.alg()) else {
                    self.finding(
                        &recipe.path,
                        format!("{at}`{}` is no algorithm of format version 1", entry.alg()),
                    );
                    continue;
                };
                let Some(input) = entry.signing_input() else {
                    self.finding(
                        &recipe.path,
                        format!("{at}its declared signing input names no slot of the entry"),
                    );
                    continue;
                };
                // The segment a `slot-form` operation names is judged by the
                // value it holds: its form is what the vector breaks, never
                // the signature (record 0007, section 4, rule 3).
                let held = if built.waived.contains(&entry.pointer) {
                    crate::recipes::value_of_segment(&entry.signature)
                } else {
                    std::str::from_utf8(&entry.signature)
                        .ok()
                        .and_then(from_b64u)
                };
                let Some(signature) = held else {
                    self.finding(
                        &recipe.path,
                        format!("{at}the signature segment is not base64url of the strict form of record 0002, rule 1.3, and nothing can be judged of it"),
                    );
                    continue;
                };
                let key = entry.fill.get("key");
                let text = |name: &str| {
                    key.and_then(|key| key.get(name))
                        .and_then(Json::as_str)
                        .map(str::to_string)
                };
                let key_file = text("file");
                if let Some(file) = &key_file
                    && file.starts_with("keys/")
                {
                    self.named.insert(file.clone());
                }
                entries.push(Judgeable {
                    path: recipe.path.clone(),
                    at,
                    alg,
                    signer: text("signer"),
                    key_file,
                    input,
                    input_path: None,
                    signature,
                    expect: expect_of(entry.fill.get("expect")),
                    assembled: true,
                });
            }
        }
        entries
    }

    fn judge(
        &mut self,
        triple: &Judgeable,
        keys: &[Key],
        negatives: &BTreeSet<Alg>,
    ) -> Result<(), String> {
        let path = triple.path.as_str();
        let at = triple.at.as_str();
        let key = match (&triple.signer, &triple.key_file) {
            (Some(signer), None) => {
                let Some(key) = keys
                    .iter()
                    .find(|key| &key.signer == signer && key.alg == triple.alg)
                else {
                    self.finding(path, format!("{at}`{signer}` is no signer of the manifest"));
                    return Ok(());
                };
                Some(key)
            }
            _ => None,
        };
        let key_bytes = match &triple.key_file {
            Some(file) => match self.bytes_of(path, file, "the key file") {
                Some(bytes) => Some(bytes),
                None => return Ok(()),
            },
            None => None,
        };
        let (input, signature) = (triple.input.clone(), triple.signature.clone());
        let alg = triple.alg;
        // A triple declared twice is red whatever its expectation, and
        // counted once.
        let key_identity = match (&key, &key_bytes) {
            (Some(key), _) => key.spki.clone(),
            (None, Some(bytes)) => bytes.clone(),
            (None, None) => Vec::new(),
        };
        let once = (alg, key_identity, input.clone(), signature.clone());
        // An entry that recipes share (a sibling in the other order, the
        // twin of a negative) is judged once, under one expectation.
        if triple.assembled
            && let Some(first) = self.recipe_judged.get(&once)
        {
            if *first == triple.expect {
                self.out.judged.recipe_shared += 1;
            } else {
                self.finding(path, format!("{at}the same key, signing input and signature as another recipe's entry, under another expectation"));
            }
            return Ok(());
        }
        if let Some(first) = self.judged_once.get(&once) {
            let detail = format!(
                "{at}the same triple as `{first}`: the same key, signing input and signature are judged once, and declared once"
            );
            self.finding(path, detail);
            return Ok(());
        }
        self.judged_once.insert(once.clone(), path.to_string());
        if triple.assembled {
            self.recipe_judged.insert(once, triple.expect.clone());
        }
        let right_length = signature.len() == alg.signature_len();
        // The DER form is decided by the whole walk, whatever the length:
        // a signature that walks as a DER `Ecdsa-Sig-Value` is never R and
        // S, even at 96 bytes.
        let der = alg == Alg::Es384 && is_der_signature(&signature);
        let wrapped = match (&triple.expect, &key_bytes) {
            (Expect::NotJudged(reason), Some(bytes)) if reason == "wrapped-key" => {
                match self.is_wrapped(alg, bytes)? {
                    Ok(wrapped) => wrapped,
                    Err(what) => {
                        self.out.unjudged.push(format!(
                            "{}: {at}asn1parse gives neither a listing nor a refusal of the key file: {what}",
                            shown(path)
                        ));
                        return Ok(());
                    }
                }
            }
            _ => false,
        };
        let expect = match &triple.expect {
            Expect::NotJudged(reason) => {
                let form = match reason.as_str() {
                    "length" => key.is_some() && !right_length,
                    "der-signature" => key.is_some() && der,
                    "wrapped-key" => wrapped,
                    "compressed-point" => {
                        alg == Alg::Es384
                            && key_bytes.as_ref().is_some_and(|bytes| {
                                bytes.len() == 49 && matches!(bytes.first(), Some(0x02 | 0x03))
                            })
                    }
                    _ => false,
                };
                if form {
                    self.out.judged.not_judged += 1;
                } else {
                    self.finding(
                        path,
                        format!(
                            "{at}`not-judged` ({reason}) on a {} signature of {} bytes{}: its declared length and form say otherwise, and a signature of the right form is judged",
                            alg.name(),
                            signature.len(),
                            match (&key, &key_bytes) {
                                (Some(_), _) => " under a raw key of the manifest".to_string(),
                                (None, Some(bytes)) => format!(" under a key file of {} bytes", bytes.len()),
                                _ => String::new(),
                            }
                        ),
                    );
                }
                return Ok(());
            }
            Expect::Verifies => Verdict::Verified,
            Expect::Fails => Verdict::Failed,
        };
        let word = if expect == Verdict::Verified {
            "verifies"
        } else {
            "fails"
        };
        let Some(key) = key else {
            self.finding(path, format!("{at}`{word}` under a key file: only a not-judged triple names a key file; a judged triple names a signer of the manifest"));
            return Ok(());
        };
        if der {
            self.finding(
                path,
                format!(
                    "{at}`{word}` declared on an ES384 signature of {} bytes that walks as a DER `Ecdsa-Sig-Value`: a DER signature is `not-judged` (der-signature), never read as R and S nor handed to OpenSSL",
                    signature.len()
                ),
            );
            return Ok(());
        }
        if !right_length {
            self.finding(
                path,
                format!(
                    "{at}`{word}` declared on a {} signature of {} bytes: another length than the {} of record 0002, rule 1.10 is `not-judged` and never handed to OpenSSL",
                    alg.name(),
                    signature.len(),
                    alg.signature_len()
                ),
            );
            return Ok(());
        }
        if key.key_unjudged {
            self.out.unjudged.push(format!(
                "{}: {at}not judged: the {} key of `{}` was left undetermined by a tool failure in this run",
                shown(path),
                alg.name(),
                key.signer
            ));
            return Ok(());
        }
        if key.control_unjudged {
            self.out.unjudged.push(format!(
                "{}: {at}not judged: the control of the {} key of `{}` gave neither outcome in this run",
                shown(path),
                alg.name(),
                key.signer
            ));
            return Ok(());
        }
        if !key.controlled {
            self.finding(
                path,
                format!(
                    "{at}not judged: the control of the {} key of `{}` did not verify in this run",
                    alg.name(),
                    key.signer
                ),
            );
            return Ok(());
        }
        // Record 0007, section 4, rule 9: a test key signs only signing
        // inputs of envelope entries of its own signer, in its role. Lint
        // rule 8 holds every entry of a recipe to its signer and role, and
        // this module assembles the entry's signing input from the recipe's
        // segments; a triple file signs one of those inputs, or the key's
        // control.
        if !triple.assembled && !self.assembled_for(key).contains(&input) {
            self.finding(
                path,
                format!(
                    "a judged triple under the {} key of `{}` signs an input other than the key's control or an entry of a recipe: lint rule 8 holds those to their signer and role (record 0007, section 4, rule 9), and no other input is judged",
                    alg.name(),
                    key.signer
                ),
            );
            return Ok(());
        }
        if !negatives.contains(&alg) {
            self.out.unjudged.push(format!(
                "{}: {at}not judged: the negative control of {} did not fail exactly in this run",
                shown(path),
                alg.name()
            ));
            return Ok(());
        }
        let Some(key_file) = key.key_file.clone() else {
            return Err(format!(
                "the {} key of `{}` has a verified control and no key file",
                alg.name(),
                key.signer
            ));
        };
        let input_path = match &triple.input_path {
            Some(input_path) => input_path.clone(),
            None => self.write(&format!("{}.input", alg.word()), &input)?,
        };
        let verdict = self.verify(alg, &key_file, &input_path, &signature)?;
        match verdict {
            Verdict::Neither(what) => self.out.unjudged.push(format!(
                "{}: {at}gives neither outcome: {what}",
                shown(path)
            )),
            found if found == expect => {
                if found == Verdict::Verified {
                    self.out.judged.verified += 1;
                } else {
                    self.out.judged.failed += 1;
                }
            }
            found => self.finding(
                path,
                format!(
                    "{at}declared `{word}`, and OpenSSL gives the exact {} outcome under the {} key of `{}`",
                    if found == Verdict::Verified { "success" } else { "failure" },
                    alg.name(),
                    key.signer
                ),
            ),
        }
        Ok(())
    }

    fn name_files_of(&mut self, relative: &str) {
        if let Some(triple) = self.triple_declared(relative) {
            for file in [triple.input, triple.signature] {
                self.named.insert(file);
            }
        }
    }

    /// The declaration of a triple, read again for its members alone.
    fn triple_declared(&mut self, relative: &str) -> Option<Triple> {
        if !self.found.contains(relative) {
            self.finding(relative, "the declared triple is missing");
            return None;
        }
        let before = self.out.violations.len();
        let triple = self.triple(relative);
        self.out.violations.truncate(before);
        triple
    }

    /// Every file under `keys/` is one this member named.
    fn layout(&mut self) {
        let unnamed: Vec<String> = self
            .found
            .iter()
            .filter(|file| file.starts_with("keys/") && !self.named.contains(*file))
            .cloned()
            .collect();
        for file in unnamed {
            let detail = if file.starts_with(KEYS) {
                "a file under keys/test/ that neither the manifest, a control, a triple nor a recipe names"
            } else {
                "a file under keys/ outside keys/test/, the one tree of keys record 0007, section 3 gives"
            };
            self.finding(&file, detail);
        }
    }
}

/// `words`, then a path, then `after`.
fn args(words: &[&str], path: &Path, after: &[&str]) -> Vec<OsString> {
    let mut argv: Vec<OsString> = words.iter().map(OsString::from).collect();
    argv.push(path.as_os_str().to_os_string());
    argv.extend(after.iter().map(OsString::from));
    argv
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ran(code: i32, stdout: &[u8], stderr: &str) -> Ran {
        Ran {
            code: Some(code),
            stdout: stdout.to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    const ML_DSA_FAILURE: &str = "40F7A1B2C3D4E5F6:error:030000EA:digital envelope routines:EVP_DigestVerify:provider signature failure:crypto/evp/m_sigver.c:781:ML-DSA-87 digest_verify:\n";
    const ES384_FAILURE: &str = "40F7A1B2C3D4E5F6:error:030000EA:digital envelope routines:EVP_DigestVerifyFinal:provider signature failure:crypto/evp/m_sigver.c:703:ECDSA digest_verify_final:\n";

    const ES384_RANGE: &str = "40F7A1B2C3D4E5F6:error:0800009C:elliptic curve routines:ossl_ecdsa_simple_verify_sig:bad signature:crypto/ec/ecdsa_ossl.c:488:\n";
    const ES384_INFINITY: &str = "40F7A1B2C3D4E5F6:error:0800006A:elliptic curve routines:EC_POINT_get_affine_coordinates:point at infinity:crypto/ec/ec_lib.c:916:\n40F7A1B2C3D4E5F6:error:08080010:elliptic curve routines:ossl_ecdsa_simple_verify_sig:EC lib:crypto/ec/ecdsa_ossl.c:534:\n";

    #[test]
    fn a_failed_es384_verification_has_three_measured_shapes_and_no_other() {
        for stderr in [ES384_FAILURE, ES384_RANGE, ES384_INFINITY] {
            assert_eq!(
                classify(Alg::Es384, &ran(1, FAILURE, stderr)),
                Verdict::Failed,
                "{stderr}"
            );
        }
        // Another line, an extra line, a missing line, the shapes of
        // another algorithm or of another code, and the silent failure.
        let other_code = ES384_RANGE.replace("0800009C", "0800009D");
        let extra = format!("{ES384_RANGE}{ES384_RANGE}");
        let half = ES384_INFINITY.lines().next().expect("a line").to_string() + "\n";
        let swapped_function =
            ES384_RANGE.replace("ossl_ecdsa_simple_verify_sig", "other_function");
        let unterminated = ES384_RANGE.trim_end().to_string();
        for stderr in [
            other_code.as_str(),
            extra.as_str(),
            half.as_str(),
            swapped_function.as_str(),
            unterminated.as_str(),
            ML_DSA_FAILURE,
            "",
        ] {
            assert!(
                matches!(
                    classify(Alg::Es384, &ran(1, FAILURE, stderr)),
                    Verdict::Neither(_)
                ),
                "{stderr}"
            );
        }
        // The two further shapes belong to ES384 alone.
        for stderr in [ES384_RANGE, ES384_INFINITY] {
            assert!(
                matches!(
                    classify(Alg::MlDsa87, &ran(1, FAILURE, stderr)),
                    Verdict::Neither(_)
                ),
                "{stderr}"
            );
        }
        assert!(matches!(
            classify(Alg::Es384, &ran(2, FAILURE, ES384_RANGE)),
            Verdict::Neither(_)
        ));
        assert!(matches!(
            classify(Alg::Es384, &ran(1, b"", ES384_RANGE)),
            Verdict::Neither(_)
        ));
    }

    #[test]
    fn a_stream_with_carriage_returns_or_no_final_newline_is_no_exact_outcome() {
        let crlf = |text: &str| text.replace('\n', "\r\n");
        let no_end = |text: &str| text.trim_end_matches('\n').to_string();
        // `pkeyutl`, every shape of each algorithm.
        for (alg, stderr) in [
            (Alg::MlDsa87, ML_DSA_FAILURE),
            (Alg::Es384, ES384_FAILURE),
            (Alg::Es384, ES384_RANGE),
            (Alg::Es384, ES384_INFINITY),
        ] {
            assert_eq!(classify(alg, &ran(1, FAILURE, stderr)), Verdict::Failed);
            for broken in [crlf(stderr), no_end(stderr)] {
                assert!(
                    matches!(
                        classify(alg, &ran(1, FAILURE, &broken)),
                        Verdict::Neither(_)
                    ),
                    "{broken:?}"
                );
            }
            assert!(matches!(
                classify(
                    alg,
                    &ran(
                        1,
                        &crlf("Signature Verification Failure\n").into_bytes(),
                        stderr
                    )
                ),
                Verdict::Neither(_)
            ));
        }
        // `dgst`.
        for (alg, stderr) in [
            (Alg::MlDsa87, DGST_ML_DSA_FAILURE),
            (Alg::Es384, ES384_FAILURE),
        ] {
            assert_eq!(
                classify_dgst(alg, &ran(1, DGST_FAILURE, stderr)),
                Verdict::Failed
            );
            for broken in [crlf(stderr), no_end(stderr)] {
                assert!(
                    matches!(
                        classify_dgst(alg, &ran(1, DGST_FAILURE, &broken)),
                        Verdict::Neither(_)
                    ),
                    "{broken:?}"
                );
            }
        }
        // The load of a key.
        let key = Path::new("/scratch/key.der");
        let measured = format!(
            "Could not find private key of public key from {}\n40F7A1B2C3D4E5F6:error:1608010C:STORE routines:ossl_store_handle_load_result:unsupported:crypto/store/store_result.c:160:provider=default\npkeyutl: Error loading key\n",
            key.display()
        );
        assert!(is_key_load_failure(&ran(1, b"", &measured), key));
        for broken in [crlf(&measured), no_end(&measured)] {
            assert!(
                !is_key_load_failure(&ran(1, b"", &broken), key),
                "{broken:?}"
            );
        }
        // A stream that is not UTF-8 is no exact outcome either.
        let mut bytes = measured.clone().into_bytes();
        bytes[3] = 0xFF;
        let invalid = Ran {
            code: Some(1),
            stdout: Vec::new(),
            stderr: bytes,
        };
        assert!(!is_key_load_failure(&invalid, key));
    }

    const DGST_ML_DSA_FAILURE: &str = "40F7A1B2C3D4E5F6:error:030000EA:digital envelope routines:EVP_DigestVerify:provider signature failure:crypto/evp/m_sigver.c:781:ML-DSA-87 digest_verify:\n40F7A1B2C3D4E5F6:error:0300008B:digital envelope routines:evp_md_init_internal:no digest set:crypto/evp/digest.c:189:\n";

    #[test]
    fn dgst_verify_is_read_by_its_own_exact_classifier() {
        assert_eq!(
            classify_dgst(Alg::MlDsa87, &ran(0, DGST_SUCCESS, "")),
            Verdict::Verified
        );
        assert_eq!(
            classify_dgst(Alg::Es384, &ran(0, DGST_SUCCESS, "")),
            Verdict::Verified
        );
        assert_eq!(
            classify_dgst(Alg::MlDsa87, &ran(1, DGST_FAILURE, DGST_ML_DSA_FAILURE)),
            Verdict::Failed
        );
        assert_eq!(
            classify_dgst(Alg::Es384, &ran(1, DGST_FAILURE, ES384_FAILURE)),
            Verdict::Failed
        );
        // The success and the failure of `pkeyutl` are not those of `dgst`.
        for (alg, ran) in [
            (Alg::MlDsa87, ran(0, SUCCESS, "")),
            (Alg::MlDsa87, ran(1, FAILURE, ML_DSA_FAILURE)),
            (Alg::Es384, ran(1, FAILURE, ES384_FAILURE)),
            // A success with something on standard error, a failure with
            // one line too few or too many, the range shape of `pkeyutl`.
            (Alg::MlDsa87, ran(0, DGST_SUCCESS, "warning\n")),
            (Alg::MlDsa87, ran(1, DGST_FAILURE, ML_DSA_FAILURE)),
            (
                Alg::MlDsa87,
                ran(
                    1,
                    DGST_FAILURE,
                    &format!("{DGST_ML_DSA_FAILURE}{ML_DSA_FAILURE}"),
                ),
            ),
            (Alg::Es384, ran(1, DGST_FAILURE, ES384_RANGE)),
            (Alg::Es384, ran(1, DGST_FAILURE, "")),
        ] {
            assert!(
                matches!(classify_dgst(alg, &ran), Verdict::Neither(_)),
                "{ran:?}"
            );
        }
    }

    #[test]
    fn a_failure_to_load_a_key_is_the_three_lines_measured_and_no_other() {
        let key = Path::new("/scratch/crypto-1-corpus-key.der");
        let store = "40F7A1B2C3D4E5F6:error:1608010C:STORE routines:ossl_store_handle_load_result:unsupported:crypto/store/store_result.c:160:provider=default\n";
        let measured = format!(
            "Could not find private key of public key from {}\n{store}pkeyutl: Error loading key\n",
            key.display()
        );
        assert!(is_key_load_failure(&ran(1, b"", &measured), key));
        let other_file = measured.replace("crypto-1-corpus-key", "crypto-2-corpus-key");
        let other_code = measured.replace("1608010C", "1608010D");
        let no_tail = measured.replace("pkeyutl: Error loading key\n", "");
        let extra = format!("{measured}more\n");
        for stderr in [other_file, other_code, no_tail, extra, String::new()] {
            assert!(!is_key_load_failure(&ran(1, b"", &stderr), key), "{stderr}");
        }
        assert!(!is_key_load_failure(&ran(2, b"", &measured), key));
        assert!(!is_key_load_failure(&ran(1, FAILURE, &measured), key));
    }

    #[test]
    fn only_the_exact_outcomes_are_a_success_or_a_failure() {
        for alg in ALGS {
            assert_eq!(classify(alg, &ran(0, SUCCESS, "")), Verdict::Verified);
        }
        assert_eq!(
            classify(Alg::MlDsa87, &ran(1, FAILURE, ML_DSA_FAILURE)),
            Verdict::Failed
        );
        assert_eq!(
            classify(Alg::Es384, &ran(1, FAILURE, ES384_FAILURE)),
            Verdict::Failed
        );
        let neither = [
            (Alg::MlDsa87, ran(1, FAILURE, ES384_FAILURE)),
            (Alg::Es384, ran(1, FAILURE, ML_DSA_FAILURE)),
            (Alg::Es384, ran(1, FAILURE, "")),
            (Alg::MlDsa87, ran(2, FAILURE, ML_DSA_FAILURE)),
            (Alg::MlDsa87, ran(1, b"", ML_DSA_FAILURE)),
            (
                Alg::MlDsa87,
                ran(1, FAILURE, &format!("{ML_DSA_FAILURE}{ML_DSA_FAILURE}")),
            ),
            (
                Alg::MlDsa87,
                ran(1, FAILURE, &ML_DSA_FAILURE.replace("030000EA", "030000EB")),
            ),
            (Alg::MlDsa87, ran(0, SUCCESS, "warning\n")),
            (
                Alg::MlDsa87,
                ran(0, b"Signature Verified Successfully\nmore\n", ""),
            ),
            (Alg::MlDsa87, ran(1, SUCCESS, "")),
            (Alg::MlDsa87, ran(0, FAILURE, ML_DSA_FAILURE)),
            (Alg::MlDsa87, ran(1, b"", "pkeyutl: Error loading key\n")),
        ];
        for (alg, outcome) in neither {
            assert!(
                matches!(classify(alg, &outcome), Verdict::Neither(_)),
                "{alg:?} {outcome:?}"
            );
        }
        let signalled = Ran {
            code: None,
            stdout: SUCCESS.to_vec(),
            stderr: Vec::new(),
        };
        assert!(matches!(
            classify(Alg::MlDsa87, &signalled),
            Verdict::Neither(_)
        ));
    }

    /// What a committed outcome of a verification must be to its classifier.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Class {
        Verified,
        Failed,
        /// Neither outcome: a tool error, or a failure of another shape.
        Neither,
        /// The exact failure to load a public key, which is no verdict.
        KeyLoad,
    }

    use Class::{Failed, KeyLoad, Neither, Verified};

    /// Every verification of the committed outcomes, by the label of its
    /// section: the algorithm its classifier reads it for, and what it must
    /// be. A verification the file holds and this table lacks is a failure,
    /// and so is a row of the table the file lacks.
    const VERIFICATIONS: [(&str, Alg, Class); 41] = [
        (
            "ML-DSA-87 verify, public key from the fresh scratch",
            Alg::MlDsa87,
            Verified,
        ),
        (
            "ES384 verify, signature rebuilt from R then S, key rebuilt from the raw point",
            Alg::Es384,
            Verified,
        ),
        (
            "fresh scratch control: ML-DSA-87, verify",
            Alg::MlDsa87,
            Verified,
        ),
        ("fresh scratch control: ES384, verify", Alg::Es384, Verified),
        ("ML-DSA-87, one input byte flipped", Alg::MlDsa87, Failed),
        (
            "ML-DSA-87, one signature byte flipped",
            Alg::MlDsa87,
            Failed,
        ),
        ("ES384, one input byte flipped", Alg::Es384, Failed),
        (
            "ES384, one byte of R flipped, DER rebuilt",
            Alg::Es384,
            Failed,
        ),
        (
            "ML-DSA-87 signature verified under the other half of the signer (wrong key type)",
            Alg::MlDsa87,
            Neither,
        ),
        ("missing key file", Alg::MlDsa87, Neither),
        (
            "unreadable key: bytes that are not DER",
            Alg::MlDsa87,
            Neither,
        ),
        (
            "2 592 bytes, the length of a raw ML-DSA-87 public key, handed as a key file",
            Alg::MlDsa87,
            Neither,
        ),
        ("ML-DSA-87 signature one byte short", Alg::MlDsa87, Failed),
        ("ES384 R then S handed as DER", Alg::Es384, Neither),
        ("missing signature file", Alg::MlDsa87, Neither),
        ("unknown option", Alg::MlDsa87, Neither),
        ("unknown -pkeyopt name", Alg::MlDsa87, Neither),
        (
            "ML-DSA-87 with -digest, which it does not support",
            Alg::MlDsa87,
            Neither,
        ),
        (
            "ML-DSA-87 deterministic signature verifies without the option",
            Alg::MlDsa87,
            Verified,
        ),
        (
            "ES384 deterministic signature verifies without the option",
            Alg::Es384,
            Verified,
        ),
        ("verify it with the empty context", Alg::MlDsa87, Failed),
        ("verify it with the same context", Alg::MlDsa87, Verified),
        (
            "verify the empty-context signature with the context",
            Alg::MlDsa87,
            Failed,
        ),
        (
            "ML-DSA-87 dgst verify, empty message",
            Alg::MlDsa87,
            Verified,
        ),
        (
            "ES384 dgst verify, empty message, explicit SHA-384",
            Alg::Es384,
            Verified,
        ),
        (
            "ML-DSA-87 dgst verify, a message of the pkeyutl form",
            Alg::MlDsa87,
            Verified,
        ),
        (
            "ES384 dgst verify, a message of the pkeyutl form, explicit SHA-384",
            Alg::Es384,
            Verified,
        ),
        (
            "ML-DSA-87 dgst verify, one signature byte flipped",
            Alg::MlDsa87,
            Failed,
        ),
        (
            "ML-DSA-87 dgst verify, a signature of the empty message over another message",
            Alg::MlDsa87,
            Failed,
        ),
        (
            "ES384 dgst verify, one byte of R flipped, DER rebuilt",
            Alg::Es384,
            Failed,
        ),
        (
            "ES384 dgst verify, a signature of the empty message over another message",
            Alg::Es384,
            Failed,
        ),
        (
            "ML-DSA-87 dgst verify, missing key file",
            Alg::MlDsa87,
            Neither,
        ),
        (
            "ES384 dgst verify, unreadable key, explicit SHA-384",
            Alg::Es384,
            Neither,
        ),
        (
            "ML-DSA-87 dgst verify, missing signature file",
            Alg::MlDsa87,
            Neither,
        ),
        (
            "ES384 dgst verify, missing message file",
            Alg::Es384,
            Neither,
        ),
        ("ES384 verify, R equal to 0", Alg::Es384, Failed),
        ("ES384 verify, S equal to 0", Alg::Es384, Failed),
        (
            "ES384 verify, R equal to the order of the curve",
            Alg::Es384,
            Failed,
        ),
        (
            "ES384 verify, a signature whose point is the point at infinity",
            Alg::Es384,
            Failed,
        ),
        (
            "ML-DSA-87 verify under a key of 2 591 bytes",
            Alg::MlDsa87,
            KeyLoad,
        ),
        (
            "ML-DSA-87 verify under a key of 2 593 bytes",
            Alg::MlDsa87,
            KeyLoad,
        ),
    ];

    /// The commands of the committed outcomes that verify nothing: each is
    /// read by no classifier, and a command outside this list and outside
    /// the two verification forms is a section this test does not know.
    const NOT_VERIFICATIONS: [&str; 10] = [
        "openssl version",
        "openssl pkey ",
        "openssl pkcs8 ",
        "openssl asn1parse -genconf ",
        "openssl pkeyutl -sign ",
        "openssl dgst -sign ",
        "openssl dgst -sha384 -sign ",
        "openssl dgst -sha384 -r ",
        "openssl asn1parse -inform ",
        "openssl genpkey ",
    ];

    /// The outcomes this module takes for exact are those #41 and #55
    /// committed, once the thread prefix is put back: every section of the
    /// file is read, each verification gets the class its row names from
    /// the classifier of its command form, and a section of the file or a
    /// row of the table that the other lacks fails.
    #[test]
    fn the_outcomes_are_the_committed_measure() {
        let text = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../conformance/gen/openssl-outcomes.txt"),
        )
        .expect("the committed outcomes");
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut verifications = 0;
        for body in text.split("\n### ").skip(1) {
            let label = body.lines().next().expect("a label").to_string();
            let command = body
                .lines()
                .find_map(|line| line.strip_prefix("$ "))
                .unwrap_or_else(|| panic!("section `{label}` has no command"));
            let mut outcome = Ran {
                code: None,
                stdout: Vec::new(),
                stderr: Vec::new(),
            };
            for line in body.lines() {
                if let Some(code) = line.strip_prefix("exit=") {
                    outcome.code = code.parse().ok();
                } else if let Some(out) = line.strip_prefix("stdout| ") {
                    outcome
                        .stdout
                        .extend_from_slice(format!("{out}\n").as_bytes());
                } else if let Some(err) = line.strip_prefix("stderr| ") {
                    let err = err.replace("<tid>", "40F7A1B2C3D4E5F6");
                    outcome
                        .stderr
                        .extend_from_slice(format!("{err}\n").as_bytes());
                }
            }
            assert!(
                seen.insert(label.clone()),
                "section `{label}` is written twice"
            );
            let pkeyutl = command.starts_with("openssl pkeyutl -verify ");
            let dgst = command.contains(" -verify ") && command.starts_with("openssl dgst ");
            if !pkeyutl && !dgst {
                assert!(
                    NOT_VERIFICATIONS
                        .iter()
                        .any(|prefix| command.starts_with(prefix) || command == prefix.trim_end()),
                    "section `{label}`: a command this test does not know: {command}"
                );
                continue;
            }
            verifications += 1;
            let row = VERIFICATIONS.iter().find(|(name, _, _)| *name == label);
            assert!(
                row.is_some(),
                "section `{label}`: a verification this test does not know"
            );
            let (_, alg, class) = row.expect("a row");
            let verdict = if pkeyutl {
                classify(*alg, &outcome)
            } else {
                classify_dgst(*alg, &outcome)
            };
            match class {
                Verified => assert_eq!(verdict, Verdict::Verified, "{label}"),
                Failed => assert_eq!(verdict, Verdict::Failed, "{label}"),
                Neither => assert!(
                    matches!(verdict, Verdict::Neither(_)),
                    "{label}: {verdict:?}"
                ),
                KeyLoad => {
                    assert!(
                        pkeyutl,
                        "{label}: a load failure is read in the pkeyutl form"
                    );
                    assert!(
                        matches!(verdict, Verdict::Neither(_)),
                        "{label}: {verdict:?}"
                    );
                    let key = command
                        .split_whitespace()
                        .skip_while(|word| *word != "-inkey")
                        .nth(1)
                        .unwrap_or_else(|| panic!("section `{label}` names no key"));
                    assert!(is_key_load_failure(&outcome, Path::new(key)), "{label}");
                }
            }
            if *class != KeyLoad {
                assert!(
                    !is_key_load_failure(&outcome, Path::new("absent.der")),
                    "{label}"
                );
            }
        }
        assert_eq!(verifications, VERIFICATIONS.len());
        for (label, _, _) in VERIFICATIONS {
            assert!(
                seen.contains(label),
                "a row of the table has no section: `{label}`"
            );
        }
    }

    const ML_DSA_LISTING: &str = "    0:d=0  hl=4 l=2610 cons: SEQUENCE          \n    4:d=1  hl=2 l=  11 cons: SEQUENCE          \n    6:d=2  hl=2 l=   9 prim: OBJECT            :ML-DSA-87\n   17:d=1  hl=4 l=2593 prim: BIT STRING        \n";
    const EC_LISTING: &str = "    0:d=0  hl=2 l= 118 cons: SEQUENCE          \n    2:d=1  hl=2 l=  16 cons: SEQUENCE          \n    4:d=2  hl=2 l=   7 prim: OBJECT            :id-ecPublicKey\n   13:d=2  hl=2 l=   5 prim: OBJECT            :secp384r1\n   20:d=1  hl=2 l=  98 prim: BIT STRING        \n";

    fn spki(len: usize, start: usize) -> Vec<u8> {
        let mut bytes: Vec<u8> = (0..len).map(|at| (at % 251) as u8).collect();
        bytes[start] = 0;
        bytes
    }

    #[test]
    fn the_raw_key_is_the_bit_string_asn1parse_locates() {
        let ml = spki(2614, 21);
        assert_eq!(
            locate_raw(Alg::MlDsa87, ML_DSA_LISTING, &ml),
            Ok(ml[22..].to_vec())
        );
        let ec = spki(120, 22);
        assert_eq!(
            locate_raw(Alg::Es384, EC_LISTING, &ec),
            Ok(ec[23..].to_vec())
        );
        // Another algorithm, a missing line, a file longer than the
        // sequence, unused bits, another object.
        assert!(locate_raw(Alg::Es384, ML_DSA_LISTING, &ml).is_err());
        assert!(locate_raw(Alg::MlDsa87, EC_LISTING, &ec).is_err());
        let three: String = ML_DSA_LISTING
            .lines()
            .take(3)
            .map(|l| format!("{l}\n"))
            .collect();
        assert!(locate_raw(Alg::MlDsa87, &three, &ml).is_err());
        let mut longer = ml.clone();
        longer.push(0);
        assert!(locate_raw(Alg::MlDsa87, ML_DSA_LISTING, &longer).is_err());
        let mut unused = ml.clone();
        unused[21] = 1;
        assert!(locate_raw(Alg::MlDsa87, ML_DSA_LISTING, &unused).is_err());
        let other = EC_LISTING.replace("secp384r1", "prime256v1");
        assert!(locate_raw(Alg::Es384, &other, &ec).is_err());
        let moved = ML_DSA_LISTING.replace("   17:d=1  hl=4", "   16:d=1  hl=4");
        assert!(locate_raw(Alg::MlDsa87, &moved, &ml).is_err());
    }

    #[test]
    fn the_skeletons_are_those_of_record_0002() {
        assert_eq!(
            protected(Alg::Es384, "K", "equipage-profile-v1+json"),
            r#"{"alg":"ES384","kid":"K","typ":"equipage-profile-v1+json"}"#
        );
        assert_eq!(signing_input("P", "Q"), b"P.Q".to_vec());
        assert_eq!(
            envelope("Y", &[("A".into(), "B".into()), ("C".into(), "D".into())]),
            br#"{"payload":"Y","signatures":[{"protected":"A","signature":"B"},{"protected":"C","signature":"D"}]}"#.to_vec()
        );
        assert_eq!(from_b64u("AQ"), Some(vec![1]));
        assert_eq!(from_b64u("AR"), None, "non-zero unused bits");
        assert_eq!(from_b64u("AQ=="), None, "padding");
    }

    #[test]
    fn asn1parse_and_pkey_outcomes_are_read_exactly() {
        let header = "40F7A1B2C3D4E5F6:error:0680007B:asn1 encoding routines:ASN1_get_object:header too long:crypto/asn1/asn1_lib.c:105:\n";
        let listing = "    0:d=0  hl=2 l=   2 cons: SEQUENCE          \n";
        assert_eq!(
            parsed(&ran(0, listing.as_bytes(), "")),
            Parsed::Listing(listing.to_string())
        );
        assert_eq!(
            parsed(&ran(1, b"Error in encoding\n", header)),
            Parsed::Rejected
        );
        assert_eq!(
            parsed(&ran(
                1,
                format!("{listing}Error in encoding\n").as_bytes(),
                header
            )),
            Parsed::Rejected
        );
        assert_eq!(
            parsed(&ran(1, b"", "Error: offset out of range\n")),
            Parsed::Rejected
        );
        let too_long = "40F7A1B2C3D4E5F6:error:0680009B:asn1 encoding routines:ASN1_get_object:too long:crypto/asn1/asn1_lib.c:95:\n";
        assert_eq!(
            parsed(&ran(1, b"Error in encoding\n", too_long)),
            Parsed::Rejected
        );
        let failed = [
            Ran {
                code: None,
                stdout: Vec::new(),
                stderr: Vec::new(),
            },
            ran(2, b"Error in encoding\n", header),
            ran(3, b"", ""),
            ran(1, b"", ""),
            ran(1, b"Error in encoding\n", ""),
            ran(1, b"Error in encoding\n", &format!("{header}{header}")),
            ran(1, b"Error in encoding\nmore\n", header),
            ran(
                1,
                b"Error in encoding\n",
                &header.replace("asn1 encoding", "digital envelope"),
            ),
            ran(0, listing.as_bytes(), "warning\n"),
            ran(0, b"provider failure\n", ""),
            ran(0, b"", ""),
            ran(
                1,
                b"Error in encoding\n",
                &header.replace("0680007B", "0680008E"),
            ),
            ran(
                1,
                b"Error in encoding\n",
                &header.replace("header too long", "wrong tag"),
            ),
            ran(
                1,
                b"Error in encoding\n",
                &too_long.replace(":too long:", ":header too long:"),
            ),
            ran(1, b"provider failure\nError in encoding\n", header),
            ran(
                1,
                format!("{listing}provider failure\nError in encoding\n").as_bytes(),
                header,
            ),
        ];
        for outcome in failed {
            assert!(matches!(parsed(&outcome), Parsed::Failed(_)), "{outcome:?}");
        }
        let store = "40F7A1B2C3D4E5F6:error:1608010C:STORE routines:ossl_store_handle_load_result:unsupported:crypto/store/store_result.c:160:provider=default\n";
        let refused = "Could not find private key of key from key.der\n";
        assert_eq!(imported(&ran(0, b"", "")), Imported::Imported);

        assert_eq!(
            imported(&ran(1, b"", &format!("{refused}{store}{store}"))),
            Imported::Rejected
        );
        let decoder = "40F7A1B2C3D4E5F6:error:1E08010C:DECODER routines:OSSL_DECODER_from_bio:unsupported:crypto/encode_decode/decoder_lib.c:104:No supported data to decode.  Input type: DER, Input structure: EncryptedPrivateKeyInfo\n";
        assert_eq!(
            imported(&ran(1, b"", &format!("{refused}{decoder}{store}{decoder}"))),
            Imported::Rejected
        );
        let failed = [
            Ran {
                code: None,
                stdout: Vec::new(),
                stderr: Vec::new(),
            },
            ran(2, b"", refused),
            ran(1, b"", ""),
            ran(1, b"x\n", refused),
            ran(1, b"", &format!("{refused}something else\n")),
            ran(1, b"", "Could not find private key of key from other.der\n"),
            ran(0, b"", "warning\n"),
            ran(1, b"", refused),
            ran(
                1,
                b"",
                &format!("{refused}{}", store.replace("unsupported", "out of memory")),
            ),
            ran(
                1,
                b"",
                &format!("{refused}{}", decoder.replace("1E08010C", "1E080100")),
            ),
            ran(
                1,
                b"",
                &format!(
                    "{refused}{}",
                    decoder.replace("EncryptedPrivateKeyInfo", "Garbage")
                ),
            ),
        ];
        for outcome in failed {
            assert!(
                matches!(imported(&outcome), Imported::Failed(_)),
                "{outcome:?}"
            );
        }
    }

    #[test]
    fn a_der_signature_is_walked_whole() {
        let int = |value: &[u8]| -> Vec<u8> {
            let mut out = vec![0x02, value.len() as u8];
            out.extend_from_slice(value);
            out
        };
        let seq = |parts: &[Vec<u8>]| -> Vec<u8> {
            let body: Vec<u8> = parts.concat();
            let mut out = vec![0x30, body.len() as u8];
            out.extend(body);
            out
        };
        let full = [&[0x00, 0x80][..], &[0x11; 47][..]].concat();
        assert!(is_der_signature(&seq(&[int(&[1]), int(&[1])])));
        // A single zero byte is the minimal INTEGER 0, not padding.
        assert!(is_der_signature(&seq(&[int(&[0x00]), int(&[1])])));
        assert!(is_der_signature(&seq(&[int(&full), int(&[0x7F; 48])])));
        for bad in [
            vec![0x30, 2, 0xFF, 0xFF],
            vec![0x30, 2, 2, 0],
            seq(&[int(&[1])]),
            seq(&[int(&[1]), int(&[1]), int(&[1])]),
            [seq(&[int(&[1]), int(&[1])]), vec![0]].concat(),
            seq(&[int(&[1]), int(&[1]), vec![0]]),
            {
                let mut longer = seq(&[int(&[1]), int(&[1])]);
                longer[1] += 1;
                longer
            },
            seq(&[int(&[0x80]), int(&[1])]),
            seq(&[int(&[0x00, 0x01]), int(&[1])]),
            seq(&[int(&[1]), int(&[0x11; 49])]),
            seq(&[int(&[1]), int(&[])]),
            seq(&[int(&[1]), vec![0x04, 1, 1]]),
            vec![0x31, 6, 2, 1, 1, 2, 1, 1],
        ] {
            assert!(!is_der_signature(&bad), "{bad:02x?}");
        }
    }

    #[test]
    fn each_role_signs_in_its_own_document_kind() {
        let root = |role: &str| Issuer::Root {
            root: "test-root-1".into(),
            role: role.into(),
        };
        assert_eq!(typ_of(&root("root")), "equipage-root-v1+json");
        assert_eq!(typ_of(&root("snapshot")), "equipage-snapshot-v1+json");
        assert_eq!(typ_of(&root("release")), "equipage-release-v1+json");
        assert_eq!(
            typ_of(&Issuer::Org("org-a".into())),
            "equipage-profile-v1+json"
        );
    }
}
