//! Names kept in order, to refuse duplicates and to search by name.
use super::byte_reader::Cursor;
use super::error::GgufError;

/// The key or name stored at a directory position that was already validated.
pub(super) fn label_at(bytes: &[u8], pos: usize) -> &[u8] {
    let mut cursor = Cursor { bytes, pos };
    cursor.length(usize::MAX, GgufError::Truncated).and_then(|len| cursor.take(len)).unwrap_or(&[])
}

pub(super) fn sort_by_label(bytes: &[u8], index: &mut [usize]) -> bool {
    index.sort_unstable_by(|&a, &b| label_at(bytes, a).cmp(label_at(bytes, b)));
    index.windows(2).all(|pair| label_at(bytes, pair[0]) != label_at(bytes, pair[1]))
}

pub(super) fn find(bytes: &[u8], index: &[usize], label: &str) -> Option<usize> {
    let slot = index.binary_search_by(|&pos| label_at(bytes, pos).cmp(label.as_bytes())).ok()?;
    index.get(slot).copied()
}
