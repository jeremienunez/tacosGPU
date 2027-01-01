//! The buffers that a pass reads, then writes.
//!
//! Between two calls a card must wait before it writes a buffer that was bound to be read
//! only. Some drivers do not, and give stale values from the second submission on. A buffer
//! bound as written is waited for by all of them: `Choices::separate` binds so every buffer
//! that changes.
use super::{Call, Plan};
use crate::kernel::{Access, Held};
use std::collections::BTreeMap;

/// A buffer that one call is given to be read only, and that a later one writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rewrite {
    /// What is written: a buffer, or a zone of one.
    pub held: Held,
    /// The last call that reads bytes of it before, whole or by a zone, by its place in the
    /// list.
    pub read: usize,
    /// The call that writes it.
    pub written: usize,
}

/// What a card counts the use of: a buffer of the plan, or a piece of the keys and values of a
/// block.
type Counted = (Option<usize>, usize);

/// The bytes of it that a call is given: from where, up to where.
#[derive(Debug, Clone, Copy)]
struct Span {
    start: u64,
    end: u64,
}

impl Span {
    fn meets(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// What is left of these bytes once those of `other` are taken out.
    fn without(self, other: Self) -> impl Iterator<Item = Self> {
        let parts = if self.meets(other) {
            let before = (self.start < other.start).then_some(Self { end: other.start, ..self });
            let after = (other.end < self.end).then_some(Self { start: other.end, ..self });
            [before, after]
        } else {
            [Some(self), None]
        };
        parts.into_iter().flatten()
    }
}

impl Plan {
    /// Every such buffer in a list of calls that one pass runs, in the order of the writes. The
    /// weights never appear: nothing writes them. A whole buffer and a zone of it are the same
    /// bytes to a card: one that is read whole then written by a zone counts, and the reverse.
    pub fn rewrites(&self, calls: &[Call]) -> Vec<Rewrite> {
        // For each of them, the bytes that were last given to be read, each with the last call
        // that reads them.
        let mut reads: BTreeMap<Counted, Vec<(Span, usize)>> = BTreeMap::new();
        let mut found = Vec::new();
        for (written, call) in calls.iter().enumerate() {
            let slots = &self.pipelines[call.pipeline].slots;
            for (slot, &held) in slots.iter().zip(&call.held) {
                let (counted, span) = self.span(held);
                let last = reads.entry(counted).or_default();
                let met = last.iter().filter(|(other, _)| other.meets(span));
                let read = met.map(|&(_, call)| call).max();
                // What is given now takes the place of what these bytes were given before.
                if read.is_some() {
                    let left = last.iter().flat_map(|&(other, call)| {
                        other.without(span).map(move |rest| (rest, call))
                    });
                    *last = left.collect();
                }
                match slot.access {
                    Access::Read => last.push((span, written)),
                    Access::Write => found.extend(read.map(|read| Rewrite { held, read, written })),
                }
            }
        }
        found
    }

    /// What a call is given, by what a card counts and by its bytes there. A piece of keys and
    /// values is given whole.
    fn span(&self, held: Held) -> (Counted, Span) {
        match held {
            Held::Buffer(at) => ((None, at), Span { start: 0, end: self.buffers[at].bytes }),
            Held::Zone { buffer, zone } => {
                let zone = &self.buffers[buffer].zones[zone];
                ((None, buffer), Span { start: zone.start, end: zone.start + zone.bytes })
            }
            Held::Piece { block, piece } => ((Some(block), piece), Span { start: 0, end: 1 }),
        }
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
