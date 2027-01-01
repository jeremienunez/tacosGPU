//! What a token takes from the tokens that it sees.
//!
//! A text is a list of pieces. With one piece `Whole` does it all. With more, `Score` runs on
//! each piece that holds a token, `Share` once, then `Mix` on each: the same terms, added in
//! the same order.
use super::{Binding, Constant, Entry, Kernel, Look, Misfit, WORD};

const FILE: &str = "attention";
pub(super) const LANES: u64 = 128;

/// The whole work, on a text of one piece.
pub struct Whole(pub Look);

/// The scores of the places of one piece.
pub struct Score(pub Look);

/// Every score of the text into a share.
pub struct Share(pub Look);

/// The values of one piece, by their shares. The last piece opens the gates.
pub struct Mix(pub Look);

impl Kernel for Whole {
    fn entry(&self) -> Entry {
        Entry::named(FILE)
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        LANES * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        self.0.scaled()
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.0.heads(), 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        let Look { text, query, projected, kv, shares, into, .. } = self.0;
        vec![
            Binding::read(0, text),
            Binding::read(1, query),
            Binding::read(2, projected),
            Binding::read(3, kv),
            Binding::write(4, shares),
            Binding::write(5, into),
        ]
    }

    /// The three others work on the same heads: this check stands for them.
    fn check(&self) -> Result<(), Misfit> {
        self.0.check()
    }
}

impl Kernel for Score {
    fn entry(&self) -> Entry {
        Entry { file: FILE, name: "score" }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        self.0.scaled()
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.0.heads(), 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        let Look { text, query, kv, shares, .. } = self.0;
        vec![
            Binding::read(0, text),
            Binding::read(1, query),
            Binding::read(3, kv),
            Binding::write(4, shares),
        ]
    }
}

impl Kernel for Share {
    fn entry(&self) -> Entry {
        Entry { file: FILE, name: "share" }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        LANES * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let Look { context, .. } = self.0;
        vec![("HEADS", Constant::Count(self.0.heads())), ("CONTEXT", Constant::Count(context))]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.0.heads(), 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![Binding::read(0, self.0.text), Binding::write(4, self.0.shares)]
    }
}

impl Kernel for Mix {
    fn entry(&self) -> Entry {
        Entry { file: FILE, name: "mix" }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        self.0.constants()
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.0.heads(), 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        let Look { text, projected, kv, shares, into, .. } = self.0;
        vec![
            Binding::read(0, text),
            Binding::read(2, projected),
            Binding::read(3, kv),
            Binding::write(4, shares),
            Binding::write(5, into),
        ]
    }
}
