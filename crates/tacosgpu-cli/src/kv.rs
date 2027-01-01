//! The keys and values of a request, in the format that its settings ask for.
use crate::{context_row, row, Result};
use tacosgpu_core::{Error, KvLayout, KvRoom, KvStorage, Resolved};

/// The format that the settings ask for: the table requires one.
pub(crate) fn format(resolved: &Resolved<'_>) -> Result<KvStorage> {
    resolved.text("kv-format").and_then(KvStorage::named).ok_or("no format of the KV cache")
}

/// The rows of a format that is not kept in the arena of the session.
pub(crate) struct KvRows {
    layout: KvLayout,
    words: Vec<u32>,
    desk: Vec<f32>,
}

impl KvRows {
    /// None for the exact format: a token is computed in its own place there.
    pub(crate) fn beside(layout: KvLayout) -> Result<Option<Self>> {
        if layout.storage() == KvStorage::F32 {
            return Ok(None);
        }
        let (words, desk) = (context_row(layout.words())?, row(layout.desk_len())?);
        Ok(Some(Self { layout, words, desk }))
    }

    pub(crate) fn room(&mut self) -> std::result::Result<KvRoom<'_>, Error> {
        KvRoom::new(self.layout, &mut self.words, &mut self.desk)
    }

    /// What these rows take, the desk included.
    pub(crate) fn bytes(&self) -> usize {
        self.layout.bytes() + desk_bytes(&self.layout)
    }
}

/// What a token is computed in before it is kept.
pub(crate) fn desk_bytes(layout: &KvLayout) -> usize {
    layout.desk_len() * core::mem::size_of::<f32>()
}
