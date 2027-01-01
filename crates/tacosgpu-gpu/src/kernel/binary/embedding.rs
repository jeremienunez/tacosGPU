//! The row of a token.
use super::Table;
use crate::kernel::{along, Binding, Constant, Entry, Kernel, Misfit, Row};

const LANES: u64 = 64;

/// The row of the token, read from the binary table of the tokens.
pub struct Embedding {
    /// The words of the text: where the token is, and which one it is.
    pub text: Row,
    /// One row for each token of the vocabulary.
    pub table: Table,
    /// The row of the token.
    pub into: Row,
}

impl Kernel for Embedding {
    fn entry(&self) -> Entry {
        Entry { file: "binary/embedding", name: "embedding" }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        // The scales start after the signs of every token.
        let tokens = Constant::Count(self.table.rows);
        vec![("WIDTH", Constant::Count(self.table.columns)), ("VOCABULARY", tokens)]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        along(self.table.columns, LANES)
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.text),
            Binding::read(1, self.table.held),
            Binding::write(2, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.table.check()
    }
}
