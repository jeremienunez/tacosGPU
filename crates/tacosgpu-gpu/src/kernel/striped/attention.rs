//! What a token takes from the tokens that it sees, where their keys are laid by stripes.
use super::Heads;
use crate::kernel::{Binding, Constant, Entry, Held, Kernel, Row, Step, WORD};

const LANES: u64 = 128;

/// The rows and the heads that the kernels of an attention work on.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// The words of the text: where the token is.
    pub text: Row,
    /// The queries of every head come first in this row.
    pub projected: Row,
    /// A piece of the keys and values of the text.
    pub kv: Held,
    /// One share for each place of the context and each head.
    pub shares: Row,
    /// What each head takes.
    pub into: Row,
    /// The heads.
    pub heads: Heads,
    /// The places of the context.
    pub context: u64,
    /// What a score is multiplied by.
    pub scale: f32,
}

impl Look {
    /// The attention over a text of any count of pieces.
    pub fn step(self) -> Step<Box<dyn Kernel>> {
        let [whole, score, share, mix] = [Work::Whole, Work::Score, Work::Share, Work::Mix]
            .map(|work| Part { look: self, work });
        Step::attention(whole, score, share, mix)
    }
}

/// What one of these kernels does, as `Attention` tells them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Work {
    Whole,
    Score,
    Share,
    Mix,
}

struct Part {
    look: Look,
    work: Work,
}

impl Kernel for Part {
    fn entry(&self) -> Entry {
        let name = match self.work {
            Work::Whole => "attention",
            Work::Score => "score",
            Work::Share => "share",
            Work::Mix => "mix",
        };
        Entry { file: "striped/attention", name }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    /// The query of the head, for the scores, and one value of each lane, for a sum.
    fn memory(&self) -> u64 {
        let rows = match self.work {
            Work::Whole => 2,
            Work::Score | Work::Share => 1,
            Work::Mix => 0,
        };
        rows * LANES * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let Look { heads, context, scale, .. } = self.look;
        let context = ("CONTEXT", Constant::Count(context));
        let mut constants = match self.work {
            Work::Share => vec![("HEADS", Constant::Count(heads.queries))],
            _ => heads.constants(),
        };
        constants.push(context);
        if matches!(self.work, Work::Whole | Work::Score) {
            constants.push(("SCALE", Constant::Float(scale)));
        }
        constants
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.look.heads.queries, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        let Look { text, projected, kv, shares, into, .. } = self.look;
        let (text, query) = (Binding::read(0, text), Binding::read(1, projected));
        let (kv, shares) = (Binding::read(2, kv), Binding::write(3, shares));
        let into = Binding::write(4, into);
        match self.work {
            Work::Whole => vec![text, query, kv, shares, into],
            Work::Score => vec![text, query, kv, shares],
            Work::Share => vec![text, shares],
            Work::Mix => vec![text, kv, shares, into],
        }
    }
}
