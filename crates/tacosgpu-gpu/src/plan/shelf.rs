//! A buffer that several rows share, each one in a zone of its own.
use super::buffer::full_name;
use super::draft::refused;
use super::sizes::{bytes, rounded, sum, words};
use super::{Draft, Part, PlanRefusal, Zone};
use crate::card::Limit;
use crate::kernel::{Held, Row};

/// Such a buffer in a draft. It grows with each row that is laid in it.
#[derive(Debug, Clone, Copy)]
pub struct Shelf {
    buffer: usize,
    step: u64,
}

impl Draft {
    /// An empty one. The card will be asked for a multiple of `step` bytes.
    pub fn shelf(&mut self, part: Part, name: &str, step: u64) -> Result<Shelf, PlanRefusal> {
        self.buffer(part, None, name, 0, step)?;
        Ok(Shelf { buffer: self.buffers.len() - 1, step })
    }

    /// A row laid after those of `shelf`: as many values as the product of `counts`. It starts
    /// where every card lets a zone start, and what is left before it is padding.
    pub fn zone(
        &mut self,
        shelf: Shelf,
        block: Option<usize>,
        name: &str,
        counts: &[u64],
    ) -> Result<Row, PlanRefusal> {
        let batch = self.batch();
        let buffer = &mut self.buffers[shelf.buffer];
        let setting = buffer.part.told(batch);
        let counted = rounded(buffer.used, Limit::OffsetAlignment.guaranteed()).and_then(|start| {
            let bytes = bytes(counts)?;
            let used = sum([start, bytes])?;
            Ok((start, bytes, used, rounded(used, shelf.step)?, words(bytes)?))
        });
        let counted = counted.map_err(refused(setting, block, name));
        let (start, bytes, used, whole, values) = counted?;
        buffer.zones.push(Zone { name: full_name(block, name), start, bytes });
        (buffer.used, buffer.bytes) = (used, whole);
        let zone = buffer.zones.len() - 1;
        Ok(Row::new(Held::Zone { buffer: shelf.buffer, zone }, values))
    }
}
