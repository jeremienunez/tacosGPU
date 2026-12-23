//! Reading numbers and text from the file bytes without going past the end.
use super::error::GgufError;

/// Checked little-endian reads: nothing is read, and nothing indexed, past the end.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cursor<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) pos: usize,
}

impl<'a> Cursor<'a> {
    pub(super) fn take(&mut self, len: usize) -> Result<&'a [u8], GgufError> {
        let end = self.pos.checked_add(len).ok_or(GgufError::Truncated)?;
        let slice = self.bytes.get(self.pos..end).ok_or(GgufError::Truncated)?;
        self.pos = end;
        Ok(slice)
    }

    pub(super) fn array<const N: usize>(&mut self) -> Result<[u8; N], GgufError> {
        self.take(N)?.try_into().map_err(|_| GgufError::Truncated)
    }

    pub(super) fn u32(&mut self) -> Result<u32, GgufError> {
        self.array().map(u32::from_le_bytes)
    }

    pub(super) fn u64(&mut self) -> Result<u64, GgufError> {
        self.array().map(u64::from_le_bytes)
    }

    /// A stored count or length, refused with `error` above `limit`.
    pub(super) fn length(&mut self, limit: usize, error: GgufError) -> Result<usize, GgufError> {
        match usize::try_from(self.u64()?) {
            Ok(len) if len <= limit => Ok(len),
            _ => Err(error),
        }
    }

    pub(super) fn string(&mut self, limit: usize, error: GgufError) -> Result<&'a str, GgufError> {
        let len = self.length(limit, error)?;
        core::str::from_utf8(self.take(len)?).map_err(|_| GgufError::InvalidUtf8)
    }
}
