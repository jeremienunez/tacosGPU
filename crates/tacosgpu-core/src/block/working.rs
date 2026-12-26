//! The working row of a block: how long it is, and the rows it is cut into.
use crate::{Error, ModelConfiguration};

/// The rows that a block computes in, cut from the working row of its caller.
pub(super) struct Rows<'w> {
    /// The gains of a normalization over the width of the model.
    pub gains: &'w mut [f32],
    /// The state, normalized: before the attention, then before the
    /// feed-forward layer.
    pub normalized: &'w mut [f32],
    /// What is added to the state: the attention, then the feed-forward layer.
    pub update: &'w mut [f32],
    /// The queries of the token.
    pub queries: &'w mut [f32],
    /// What the token takes from the tokens that it sees.
    pub mixed: &'w mut [f32],
    /// The gains of a normalization over one head.
    pub head_gains: &'w mut [f32],
    /// The table of the position of the token.
    pub table: &'w mut [f32],
    /// The gate of the feed-forward layer, then what the layer activates.
    pub gate: &'w mut [f32],
    /// The row that the feed-forward layer widens.
    pub up: &'w mut [f32],
    /// How much of each visible token one head takes.
    pub shares: &'w mut [f32],
}

impl ModelConfiguration {
    /// The length of each row of `Rows`, in the order of its fields.
    fn row_lengths(&self, visible: usize) -> [usize; 10] {
        let (width, heads, wide) = (self.shape().embedding, self.attention(), self.feed_forward());
        let (queries, head) = (heads.query_len(), heads.head());
        [width, width, width, queries, queries, head, head, wide, wide, visible]
    }

    /// How many values the working row of a block holds, for a token that
    /// sees `visible` tokens, itself among them.
    ///
    /// Three rows of the width of the model, two rows of queries, two heads,
    /// two rows of the feed-forward layer, and one value per visible token.
    /// A count that the machine cannot hold is refused (`SizeOverflow`).
    pub fn block_working_len(&self, visible: usize) -> Result<usize, Error> {
        let mut total = 0_usize;
        for len in self.row_lengths(visible) {
            total = total.checked_add(len).ok_or(Error::SizeOverflow)?;
        }
        Ok(total)
    }
}

impl<'w> Rows<'w> {
    /// Cut the start of `working` into the rows of a block. What the row
    /// holds past them is left as it is.
    ///
    /// A working row that is too short is refused (`InvalidLength`).
    pub(super) fn cut(
        configuration: &ModelConfiguration,
        visible: usize,
        working: &'w mut [f32],
    ) -> Result<Self, Error> {
        if working.len() < configuration.block_working_len(visible)? {
            return Err(Error::InvalidLength);
        }
        let mut rest = working;
        let [gains, normalized, update, queries, mixed, head_gains, table, gate, up, shares] =
            configuration.row_lengths(visible).map(|len| {
                let (row, after) = core::mem::take(&mut rest).split_at_mut(len);
                rest = after;
                row
            });
        Ok(Self { gains, normalized, update, queries, mixed, head_gains, table, gate, up, shares })
    }
}
