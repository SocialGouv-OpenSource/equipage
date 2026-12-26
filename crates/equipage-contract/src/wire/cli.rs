//! The documents of the command surface `equipage.cli/1` (record 0001,
//! section 3, rule 2) and the version document of the test surface
//! `equipage.cli-test/1` (record 0007, section 3, rule 5).
//!
//! A document of an answer is the answer in process plus `schema` and
//! `outcome` (P1 of #42): its fields restate the answer's, one by one, so
//! that the document reads and writes every member the answer does and the
//! envelope beside them. The documents are open, as their answers are; the
//! refusal is closed, and ties its detail to its code as [`Refusal`] does.
//! `resolve` prints the view [`crate::wire::view::Resolved`], its bytes
//! alone, and has no document here.
//!
//! The applied record an `org apply` document carries, and an `org status`
//! document when a record was handed in, are the record's exact bytes as a
//! raw sub-value: a host stores the bytes of that span, never the value a
//! type read and wrote again, which would reorder its members. The types
//! here read the value; they do not give the bytes.
//!
//! [`Refusal`]: crate::refusal::Refusal

use alloc::string::String;
use core::fmt;

use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use crate::code::ErrorCode;
use crate::detail::Detail;
use crate::refusal::{RawDetail, detail_of};
use crate::vocab::{DocumentKind, PublicationOutcome, ReadOutcome, RootKind};
use crate::wire::admission::WireDestination;
use crate::wire::applied::AppliedRecord;
use crate::wire::binding::Binding;
use crate::wire::consent::ConsentEntry;
use crate::wire::position::Generation;
use crate::wire::present;
use crate::wire::read::Continuity;
use crate::wire::verdict::Verdict;

/// Defines a member whose value is one fixed word: a unit struct that
/// writes the word and reads it alone, naming what it found otherwise.
macro_rules! word {
    ($(#[$meta:meta])* $name:ident = $word:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;

        impl $name {
            /// The one word of the member.
            pub const WORD: &'static str = $word;
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(Self::WORD)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct WordVisitor;

                impl Visitor<'_> for WordVisitor {
                    type Value = $name;

                    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                        write!(formatter, "the word `{}`", $name::WORD)
                    }

                    fn visit_str<E: de::Error>(self, found: &str) -> Result<$name, E> {
                        if found == $name::WORD {
                            Ok($name)
                        } else {
                            Err(E::custom(format_args!(
                                "`{found}` is not `{}`",
                                $name::WORD
                            )))
                        }
                    }
                }

                deserializer.deserialize_str(WordVisitor)
            }
        }
    };
}

word! {
    /// The member `schema` of every document of the command surface.
    CliSchema = "equipage.cli/1"
}

word! {
    /// The member `schema` of the version document of the test surface.
    CliTestSchema = "equipage.cli-test/1"
}

word! {
    /// The `outcome` of `version --json`.
    VersionOutcome = "version"
}

word! {
    /// The `outcome` of `org status`.
    StatusOutcome = "status"
}

word! {
    /// The `outcome` of `org admit`: the first six checks passed.
    CheckedOutcome = "checked"
}

word! {
    /// The `outcome` of `org apply`.
    AppliedOutcome = "applied"
}

word! {
    /// The `outcome` of a refusal.
    RefusedOutcome = "refused"
}

word! {
    /// The `root` of the test binary's version document: a root of kind
    /// `test`, and no other.
    TestRoot = "test"
}

/// `version --json` of a release build: the kind of the compiled root and
/// its fingerprint. That the kind is `pilot` or `production`, never
/// `test`, is the schema's. Open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionDocument {
    pub schema: CliSchema,
    pub outcome: VersionOutcome,
    pub root: RootKind,
    pub root_fingerprint: String,
}

/// `version --json` of the test binary: its compiled root, of kind `test`,
/// with its fingerprint and the floor compiled beside it. Open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestVersionDocument {
    pub schema: CliTestSchema,
    pub outcome: VersionOutcome,
    pub root: TestRoot,
    pub root_fingerprint: String,
    pub snapshot_not_before: String,
}

/// `org import -`: the answer of a publication, whose own `outcome` is the
/// document's, and `schema`. Open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportDocument {
    pub schema: CliSchema,
    pub outcome: PublicationOutcome,
    pub generation: Generation,
    pub validity: Verdict,
    pub first_import: bool,
    pub binding: Binding,
}

/// `org status <org-id>`: the answer of a read, `schema` and `outcome`.
/// Open; which members go together is the schema's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusDocument {
    pub schema: CliSchema,
    pub outcome: StatusOutcome,
    pub read: ReadOutcome,
    #[serde(deserialize_with = "present")]
    pub generation: Option<Generation>,
    #[serde(deserialize_with = "present")]
    pub validity: Option<Verdict>,
    pub continuity: Continuity,
    #[serde(deserialize_with = "present")]
    pub applied_verdict: Option<Verdict>,
    #[serde(deserialize_with = "present")]
    pub applied: Option<AppliedRecord>,
}

/// `org admit <resource>`: the answer of an admission after its first six
/// checks, `schema`, `outcome`, and the applied record's entry for the
/// resource, which the host compares with a consent of its own store. It
/// describes a destination and yields none. Open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmitDocument {
    pub schema: CliSchema,
    pub outcome: CheckedOutcome,
    pub destination: WireDestination,
    #[serde(deserialize_with = "present")]
    pub applied_verdict: Option<Verdict>,
    #[serde(deserialize_with = "present")]
    pub applied: Option<AppliedRecord>,
    pub entry: ConsentEntry,
}

/// `org apply <org-id>`: the applied record of the generation applied.
/// Open; the record keeps its closedness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyDocument {
    pub schema: CliSchema,
    pub outcome: AppliedOutcome,
    pub applied: AppliedRecord,
}

/// A refusal, of every verb: the code, the kind of the document, the
/// signer's identifier when one is concerned, and the detail its code
/// names. Closed: an unknown member, a member written twice or a missing
/// one fails, and so does a detail off the shape of its code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalDocument {
    pub schema: CliSchema,
    pub outcome: RefusedOutcome,
    pub code: ErrorCode,
    pub document: Option<DocumentKind>,
    pub signer: Option<String>,
    pub detail: Option<Detail>,
}

/// The members of a refusal document, in the order it is written.
const REFUSAL_MEMBERS: [&str; 6] = ["schema", "outcome", "code", "document", "signer", "detail"];

impl Serialize for RefusalDocument {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("RefusalDocument", REFUSAL_MEMBERS.len())?;
        state.serialize_field("schema", &self.schema)?;
        state.serialize_field("outcome", &self.outcome)?;
        state.serialize_field("code", &self.code)?;
        state.serialize_field("document", &self.document)?;
        state.serialize_field("signer", &self.signer)?;
        state.serialize_field("detail", &self.detail)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for RefusalDocument {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_struct("RefusalDocument", &REFUSAL_MEMBERS, RefusalDocumentVisitor)
    }
}

struct RefusalDocumentVisitor;

impl<'de> Visitor<'de> for RefusalDocumentVisitor {
    type Value = RefusalDocument;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .write_str("a refusal document: schema, outcome, code, document, signer and detail")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RefusalDocument, A::Error> {
        let mut schema: Option<CliSchema> = None;
        let mut outcome: Option<RefusedOutcome> = None;
        let mut code: Option<ErrorCode> = None;
        let mut document: Option<Option<DocumentKind>> = None;
        let mut signer: Option<Option<String>> = None;
        let mut detail: Option<Option<RawDetail>> = None;
        while let Some(name) = map.next_key::<String>()? {
            let seen = match name.as_str() {
                "schema" => schema.replace(map.next_value()?).is_some(),
                "outcome" => outcome.replace(map.next_value()?).is_some(),
                "code" => code.replace(map.next_value()?).is_some(),
                "document" => document.replace(map.next_value()?).is_some(),
                "signer" => signer.replace(map.next_value()?).is_some(),
                "detail" => detail.replace(map.next_value()?).is_some(),
                _ => return Err(de::Error::unknown_field(&name, &REFUSAL_MEMBERS)),
            };
            if seen {
                return Err(de::Error::custom(format_args!(
                    "the member `{name}` is written twice"
                )));
            }
        }
        let code = code.ok_or_else(|| de::Error::missing_field("code"))?;
        let raw = detail.ok_or_else(|| de::Error::missing_field("detail"))?;
        Ok(RefusalDocument {
            schema: schema.ok_or_else(|| de::Error::missing_field("schema"))?,
            outcome: outcome.ok_or_else(|| de::Error::missing_field("outcome"))?,
            code,
            document: document.ok_or_else(|| de::Error::missing_field("document"))?,
            signer: signer.ok_or_else(|| de::Error::missing_field("signer"))?,
            detail: detail_of(code, raw)?,
        })
    }
}
