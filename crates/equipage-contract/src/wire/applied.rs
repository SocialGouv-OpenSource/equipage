//! The applied record of `applied_format 1` (record 0002, rule 5.7; record
//! 0006, section 10).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use crate::wire::binding::Binding;
use crate::wire::consent::ConsentEntry;
use crate::wire::position::ClosedPosition;

/// What a tool keeps of the generation it applied. The core produces it
/// whole; a tool stores it as it is, hands it back byte for byte as the
/// core wrote it, and never computes or edits one. Closed at every depth:
/// a member added or changed is a new `applied_format`, and a record of a
/// later format, or one that is not this object, is refused, never read as
/// no record. No member names an account or a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppliedRecord {
    pub applied_format: AppliedFormat,
    /// The root fingerprint.
    pub root: String,
    /// The organisation identifier.
    pub org: String,
    pub position: ClosedPosition,
    pub delegation_expires_at: String,
    pub profile_expires_at: String,
    /// The consent entry of each resource of the generation applied.
    pub resources: Vec<ConsentEntry>,
    pub binding: Binding,
    /// The `valid_until` of the last applied verdict.
    pub valid_until: String,
    /// The hint of the light read (record 0006, section 6, point 6).
    pub bundle_sha384: String,
}

/// The member `applied_format`: the integer 1, and no other value. A later
/// format, a string, a fraction or `null` fails to deserialise and names
/// what it found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppliedFormat;

impl AppliedFormat {
    /// The format this release reads and writes.
    pub const NUMBER: u64 = 1;
}

impl Serialize for AppliedFormat {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(Self::NUMBER)
    }
}

impl<'de> Deserialize<'de> for AppliedFormat {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_u64(AppliedFormatVisitor)
    }
}

struct AppliedFormatVisitor;

impl AppliedFormatVisitor {
    fn number<E: de::Error>(found: fmt::Arguments<'_>, one: bool) -> Result<AppliedFormat, E> {
        if one {
            Ok(AppliedFormat)
        } else {
            Err(E::custom(format_args!(
                "the applied_format {found} is not {}, the format this reader knows",
                AppliedFormat::NUMBER
            )))
        }
    }
}

impl Visitor<'_> for AppliedFormatVisitor {
    type Value = AppliedFormat;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the applied_format 1, an integer")
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<AppliedFormat, E> {
        Self::number(format_args!("{number}"), number == AppliedFormat::NUMBER)
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<AppliedFormat, E> {
        Self::number(
            format_args!("{number}"),
            u64::try_from(number) == Ok(AppliedFormat::NUMBER),
        )
    }
}
