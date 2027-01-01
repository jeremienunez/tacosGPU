//! The buffers that a pass reads, then writes.
//!
//! Between two calls a card must wait before it writes a buffer that was bound to be read
//! only. Some drivers do not, and give stale values from the second submission on. A buffer
//! bound as written is waited for by all of them: `Choices::separate` binds so every buffer
//! that changes.
use super::{Call, Plan};
use crate::kernel::{Access, Held};

/// A buffer that one call is given to be read only, and that a later one writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rewrite {
    /// The buffer.
    pub held: Held,
    /// The last call that reads it before, by its place in the list.
    pub read: usize,
    /// The call that writes it.
    pub written: usize,
}

impl Plan {
    /// Every such buffer in a list of calls that one pass runs, in the order of the writes.
    /// The weights never appear: nothing writes them.
    pub fn rewrites(&self, calls: &[Call]) -> Vec<Rewrite> {
        let mut reads: Vec<(Held, usize)> = Vec::new();
        let mut found = Vec::new();
        for (written, call) in calls.iter().enumerate() {
            let slots = &self.pipelines[call.pipeline].slots;
            for (slot, &held) in slots.iter().zip(&call.held) {
                let known = reads.iter().position(|&(other, _)| other == held);
                match (slot.access, known) {
                    (Access::Read, Some(known)) => reads[known].1 = written,
                    (Access::Read, None) => reads.push((held, written)),
                    (Access::Write, Some(known)) => {
                        let (_, read) = reads.swap_remove(known);
                        found.push(Rewrite { held, read, written });
                    }
                    (Access::Write, None) => {}
                }
            }
        }
        found
    }

    /// Declare as written each binding that receives a buffer that changes.
    pub(super) fn separate(&mut self) {
        let Self { buffers, pipelines, work, .. } = self;
        for call in work.calls() {
            for (slot, held) in pipelines[call.pipeline].slots.iter_mut().zip(&call.held) {
                let changes = match *held {
                    Held::Piece { .. } => true,
                    Held::Buffer(buffer) | Held::Zone { buffer, .. } => {
                        buffers[buffer].part.changes()
                    }
                };
                if changes {
                    slot.access = Access::Write;
                }
            }
        }
    }
}
