//! The name of a tensor of one block, built without allocation.
use crate::GGUF_MAX_NAME_BYTES;
use core::fmt::Write;

/// `blk.<block>.<tensor>`, as llama.cpp names the tensors of a block.
pub(crate) struct BlockName {
    bytes: [u8; GGUF_MAX_NAME_BYTES],
    len: usize,
}

impl BlockName {
    /// `None` when the name would be longer than a tensor name may be.
    pub(crate) fn new(block: usize, tensor: &str) -> Option<Self> {
        let mut name = Self { bytes: [0; GGUF_MAX_NAME_BYTES], len: 0 };
        write!(name, "blk.{block}.{tensor}").ok()?;
        Some(name)
    }

    pub(crate) fn as_str(&self) -> &str {
        self.bytes.get(..self.len).and_then(|bytes| core::str::from_utf8(bytes).ok()).unwrap_or("")
    }
}

impl Write for BlockName {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(core::fmt::Error)?;
        let free = self.bytes.get_mut(self.len..end).ok_or(core::fmt::Error)?;
        free.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}
