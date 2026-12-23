//! Metadata lists, left in place in the file.
use super::byte_reader::Cursor;
use super::error::GgufError;
use super::metadata_value::GgufType;

/// A validated metadata array, left in place in the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GgufArray<'a> {
    pub(super) element: GgufType,
    pub(super) len: usize,
    pub(super) payload: &'a [u8],
}

impl<'a> GgufArray<'a> {
    pub const fn element_type(&self) -> GgufType {
        self.element
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The stored elements: little-endian values of the element type, or for
    /// strings an eight-byte length followed by the bytes of each one.
    pub const fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// The elements of a string array, in order. Empty for any other element type.
    pub fn strings(&self) -> GgufStrings<'a> {
        let remaining = if self.element == GgufType::String { self.len } else { 0 };
        GgufStrings { cursor: Cursor { bytes: self.payload, pos: 0 }, remaining }
    }
}

/// Iterator over the elements of a string array.
#[derive(Debug, Clone)]
pub struct GgufStrings<'a> {
    cursor: Cursor<'a>,
    remaining: usize,
}

impl<'a> Iterator for GgufStrings<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        if self.remaining == 0 {
            return None;
        }
        let item = self.cursor.string(usize::MAX, GgufError::StringTooLong).ok();
        self.remaining = if item.is_some() { self.remaining - 1 } else { 0 };
        item
    }
}
