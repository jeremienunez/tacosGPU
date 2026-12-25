//! The questions a validated directory answers: sizes, one value by key,
//! one tensor by name, and everything in file order.
use super::byte_reader::Cursor;
use super::directory::Gguf;
use super::error::GgufError;
use super::limits::UNBOUNDED;
use super::metadata_value::{read_value, GgufValue};
use super::name_index::{find, label_at};
use super::tensor::GgufTensor;
use super::tensor_entry::read_entry;

impl<'a, 'i> Gguf<'a, 'i> {
    pub const fn metadata_len(&self) -> usize {
        self.keys.len()
    }

    pub const fn tensor_len(&self) -> usize {
        self.names.len()
    }

    pub const fn alignment(&self) -> usize {
        self.alignment
    }

    /// Position in the file of the first tensor payload.
    pub const fn data_offset(&self) -> usize {
        self.data_offset
    }

    /// Shortest file that holds every payload; the last tensor's padding is not required.
    pub const fn required_len(&self) -> usize {
        self.data_end
    }

    /// Sum of the exact payload sizes, without padding.
    pub const fn tensor_bytes(&self) -> usize {
        self.tensor_bytes
    }

    /// The value stored under `key`, found by binary search.
    pub fn metadata(&self, key: &str) -> Option<GgufValue<'a>> {
        let pos = find(self.bytes, self.keys, key)?;
        let mut cursor = Cursor { bytes: self.bytes, pos };
        cursor.string(usize::MAX, GgufError::InvalidKey).ok()?;
        read_value(&mut cursor, &UNBOUNDED).ok()
    }

    /// The tensor called `name`, found by binary search.
    pub fn tensor(&self, name: &str) -> Option<GgufTensor<'a>> {
        let pos = find(self.bytes, self.names, name)?;
        let entry = read_entry(&mut Cursor { bytes: self.bytes, pos }).ok()?;
        GgufTensor::locate(self.bytes, entry, self.data_offset)
    }

    /// The place in the file of the first pair whose key is `picked`, found
    /// through the index of keys: no value is read, however long.
    pub(crate) fn first_pair_where(&self, mut picked: impl FnMut(&str) -> bool) -> Option<usize> {
        let key = |&pos: &usize| core::str::from_utf8(label_at(self.bytes, pos)).ok();
        let first = self.keys.iter().filter(|pos| key(pos).is_some_and(&mut picked)).min()?;
        Some(self.keys.iter().filter(|pos| *pos < first).count())
    }

    /// Metadata pairs in file order.
    pub fn metadata_iter(&self) -> GgufMetadata<'a> {
        GgufMetadata {
            cursor: Cursor { bytes: self.bytes, pos: self.metadata_start },
            remaining: self.keys.len(),
        }
    }

    /// Tensors in file order, which is also the order of their payloads.
    pub fn tensors(&self) -> GgufTensors<'a> {
        GgufTensors {
            cursor: Cursor { bytes: self.bytes, pos: self.tensors_start },
            remaining: self.names.len(),
            data_offset: self.data_offset,
        }
    }
}

/// Iterator over metadata pairs in file order.
#[derive(Debug, Clone)]
pub struct GgufMetadata<'a> {
    cursor: Cursor<'a>,
    remaining: usize,
}

impl<'a> Iterator for GgufMetadata<'a> {
    type Item = (&'a str, GgufValue<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let item = self
            .cursor
            .string(usize::MAX, GgufError::InvalidKey)
            .and_then(|key| Ok((key, read_value(&mut self.cursor, &UNBOUNDED)?)))
            .ok();
        self.remaining = if item.is_some() { self.remaining - 1 } else { 0 };
        item
    }
}

/// Iterator over tensors in file order.
#[derive(Debug, Clone)]
pub struct GgufTensors<'a> {
    cursor: Cursor<'a>,
    remaining: usize,
    data_offset: usize,
}

impl<'a> Iterator for GgufTensors<'a> {
    type Item = GgufTensor<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let item = read_entry(&mut self.cursor)
            .ok()
            .and_then(|entry| GgufTensor::locate(self.cursor.bytes, entry, self.data_offset));
        self.remaining = if item.is_some() { self.remaining - 1 } else { 0 };
        item
    }
}
