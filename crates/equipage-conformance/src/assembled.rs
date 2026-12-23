//! The type that holds the bytes of an assembled container: a bundle, an
//! envelope, an encoded protected header, as a recipe assembles them
//! (decision record 0007, section 2). A tool of lot 1 compares such bytes
//! with pinned bytes, a digest and a length; it never opens them as JSON.
//! No function of [`crate::reader`] takes this type, which the source rule
//! of `conformance:check` holds. The template fill that builds it lands
//! with the recipes (#54); until then nothing builds one.

/// The bytes of one assembled container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssembledBytes {
    bytes: Vec<u8>,
}

impl AssembledBytes {
    /// The bytes, to hash, measure and compare.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
