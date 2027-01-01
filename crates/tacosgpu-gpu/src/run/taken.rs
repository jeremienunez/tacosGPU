//! The buffers that a card holds for a plan.
use super::pieces::Pieces;
use super::{BufferId, Card, CardFault, Span, Trouble, User, Wanted};
use crate::kernel::Held;
use crate::plan::{Buffer, Part, Plan};

/// Every buffer of a plan, then the keys and values of the text so far.
pub struct Taken {
    /// The buffers of the plan, in its order.
    buffers: Vec<BufferId>,
    /// The keys and values of the text.
    pub pieces: Pieces,
}

impl Taken {
    /// Take them all, with the keys and values of a first token, or say which one has no room.
    pub fn new(card: &mut impl Card, plan: &Plan) -> Result<Self, Trouble> {
        let mut wanted = Vec::new();
        for buffer in plan.buffers() {
            let user = if buffer.part == Part::Readers { User::Host } else { User::Kernels };
            wanted.push(Wanted { bytes: buffer.bytes, user });
        }
        let buffers = card.take(&wanted).map_err(|fault| match fault {
            CardFault::Memory(at) => no_room(plan, at),
            other => other.into(),
        })?;
        let mut pieces = Pieces::none(plan.places());
        pieces.reach(card, plan, 1, plan.places().least(1))?;
        Ok(Self { buffers, pieces })
    }

    /// The buffer at place `at` of the plan.
    pub fn buffer(&self, at: usize) -> BufferId {
        self.buffers[at]
    }

    /// Each buffer of the plan, and the one that the card gave for it.
    pub fn each<'t>(&'t self, plan: &'t Plan) -> impl Iterator<Item = (&'t Buffer, BufferId)> {
        plan.buffers().iter().zip(self.buffers.iter().copied())
    }

    /// The part of a buffer that `held` names, for a text whose pieces end at `end`.
    pub fn span(&self, plan: &Plan, held: Held, end: u64) -> Span {
        let (buffer, start, bytes) = match held {
            Held::Buffer(at) => (self.buffers[at], 0, plan.buffers()[at].bytes),
            Held::Zone { buffer, zone } => {
                let zone = &plan.buffers()[buffer].zones[zone];
                (self.buffers[buffer], zone.start, zone.bytes)
            }
            Held::Piece { block, piece } => {
                let piece = self.pieces.piece(block, piece, end);
                let (buffer, bytes) = piece.expect("a piece of the text");
                (buffer, 0, bytes)
            }
        };
        Span { buffer, start, bytes }
    }
}

/// Buffer `at` of the plan has no room: its name, and the setting behind it.
fn no_room(plan: &Plan, at: usize) -> Trouble {
    let buffer = &plan.buffers()[at];
    let (by, setting) = (plan.fills().told(at, buffer), buffer.part.told(plan.batch()));
    // A plan whose bytes cannot be counted was refused.
    let whole = plan.whole().unwrap_or(u64::MAX);
    Trouble::Memory { by, bytes: buffer.bytes, whole, setting }
}
