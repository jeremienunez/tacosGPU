//! The buffers that a card gave for a plan.
use super::pieces::Pieces;
use super::{BufferId, Card, CardFault, Span, Trouble, User, Wanted};
use crate::kernel::Held;
use crate::plan::{Buffer, Part, Plan, Setting};

/// Every buffer of a plan, then the keys and values of the whole context.
pub struct Taken {
    /// The buffers of the plan, in its order.
    buffers: Vec<BufferId>,
    /// The keys and values of the text.
    pub pieces: Pieces,
}

impl Taken {
    /// Take them all, or say which one has no room.
    pub fn new(card: &mut impl Card, plan: &Plan) -> Result<Self, Trouble> {
        let mut wanted = Vec::new();
        for buffer in plan.buffers() {
            let user = if buffer.part == Part::Readers { User::Host } else { User::Kernels };
            wanted.push(Wanted { bytes: buffer.bytes, user });
        }
        let pieces = Pieces::wanted(plan.places());
        wanted.extend(pieces.iter().map(|&(_, wanted)| wanted));
        let mut buffers = card.take(&wanted).map_err(|fault| match fault {
            CardFault::Memory(at) => no_room(plan, &wanted, &pieces, at),
            other => other.into(),
        })?;
        let kept = buffers.split_off(plan.buffers().len());
        Ok(Self { buffers, pieces: Pieces::new(plan.places(), &kept) })
    }

    /// The buffer at place `at` of the plan.
    pub fn buffer(&self, at: usize) -> BufferId {
        self.buffers[at]
    }

    /// Each buffer of the plan, and the one that the card gave for it.
    pub fn each<'t>(&'t self, plan: &'t Plan) -> impl Iterator<Item = (&'t Buffer, BufferId)> {
        plan.buffers().iter().zip(self.buffers.iter().copied())
    }

    /// The part of a buffer that `held` names.
    pub fn span(&self, plan: &Plan, held: Held) -> Span {
        let (buffer, start, bytes) = match held {
            Held::Buffer(at) => (self.buffers[at], 0, plan.buffers()[at].bytes),
            Held::Zone { buffer, zone } => {
                let zone = &plan.buffers()[buffer].zones[zone];
                (self.buffers[buffer], zone.start, zone.bytes)
            }
            Held::Piece { block, piece } => {
                let (buffer, bytes) = self.pieces.piece(block, piece).expect("a piece of the text");
                (buffer, 0, bytes)
            }
        };
        Span { buffer, start, bytes }
    }
}

/// The buffer at place `at` of the demand has no room: its name, and the setting behind it.
fn no_room(plan: &Plan, wanted: &[Wanted], pieces: &[(usize, Wanted)], at: usize) -> Trouble {
    let (by, setting) = match plan.buffers().get(at) {
        Some(buffer) => (plan.fills().told(at, buffer), buffer.part.setting()),
        None => {
            let block = pieces.get(at - plan.buffers().len()).map_or(0, |&(block, _)| block);
            (format!("the keys and values of block {block}"), Some(Setting::CONTEXT))
        }
    };
    let whole = wanted.iter().map(|wanted| wanted.bytes).sum();
    Trouble::Memory { by, bytes: wanted.get(at).map_or(0, |one| one.bytes), whole, setting }
}
