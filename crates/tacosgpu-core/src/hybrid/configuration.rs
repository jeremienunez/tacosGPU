//! `HybridConfiguration`, read once from a directory.
use super::keys::{self, Declared};
use super::rotation::Rotation;
use super::shape::{BlockKind, HybridShape, RecurrentShape};
use super::signs::Role;
use super::tensor_table::{DOWN, INNER_OUT, LOOKUP, MIXED_OUT, OUTPUT};
use super::{names, TextPositions};
use crate::{Error, Gguf, GroupedAttention, ModelRefusal};

/// What the file of a hybrid model fixes about the computation.
///
/// It can only come from `read`: its figures are those of a directory that
/// was checked, tensor by tensor. It borrows the signs of the rotation where
/// the file stores them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HybridConfiguration<'a> {
    pub(super) shape: HybridShape,
    rms_epsilon: f32,
    pub(super) attention: GroupedAttention,
    pub(super) query_rows: usize,
    pub(super) recurrent: RecurrentShape,
    pub(super) positions: TextPositions,
    pub(super) rotation: Rotation<'a>,
}

impl<'a> HybridConfiguration<'a> {
    /// Read the keys, hold them against each other, then check every tensor,
    /// the list of the rotated tables and the signs.
    ///
    /// The directory alone is enough: no payload is read. The refusals and
    /// their order are listed in docs/HYBRID.md.
    pub fn read(gguf: &Gguf<'a, '_>) -> Result<Self, ModelRefusal> {
        let declared = keys::read(gguf)?;
        let rotation = Rotation::read(gguf)?;
        keys::refuse_unread(gguf)?;
        let mut configuration = Self::of(&declared, rotation)?;
        configuration.check_tensors(gguf)?;
        configuration.rotation.folded = names::check(gguf)?;
        configuration.rotation.check_widths(&configuration.roles())?;
        Ok(configuration)
    }

    /// The figures that the keys lead to, when they agree.
    fn of(declared: &Declared, rotation: Rotation<'a>) -> Result<Self, ModelRefusal> {
        // The reference runtime stops on these two lengths when they differ.
        if declared.key_length != declared.value_length {
            return Err(ModelRefusal::KeysDisagree(keys::KEY_LENGTH, keys::VALUE_LENGTH));
        }
        let head = declared.key_length;
        let attention =
            GroupedAttention::new(declared.heads, declared.kv_heads, head).map_err(|error| {
                match error {
                    Error::SizeOverflow => ModelRefusal::SizeOverflow,
                    // No count is zero: the heads of keys do not divide the others.
                    _ => ModelRefusal::KeysDisagree(keys::HEADS, keys::KV_HEADS),
                }
            })?;
        let query_rows = attention.query_len().checked_mul(2).ok_or(ModelRefusal::SizeOverflow)?;
        let (state, value_heads) = (declared.state, declared.value_heads);
        let recurrent =
            RecurrentShape::new(declared.kernel, state, declared.key_heads, value_heads)
                .ok_or(ModelRefusal::SizeOverflow)?;
        if value_heads % declared.key_heads != 0 {
            return Err(ModelRefusal::KeysDisagree(keys::KEY_HEADS, keys::VALUE_HEADS));
        }
        if recurrent.inner_len() != declared.inner {
            return Err(ModelRefusal::KeysDisagree(keys::INNER, keys::VALUE_HEADS));
        }
        // A head turns by pairs, over no more than its own values, and the
        // sections deal every pair.
        if declared.rotary % 2 != 0 {
            return Err(ModelRefusal::InvalidKey(keys::ROTARY));
        }
        if declared.rotary > head {
            return Err(ModelRefusal::KeysDisagree(keys::ROTARY, keys::KEY_LENGTH));
        }
        let dealt =
            declared.sections.iter().try_fold(0_usize, |all, &pairs| all.checked_add(pairs));
        if dealt != Some(declared.rotary / 2) {
            return Err(ModelRefusal::KeysDisagree(keys::SECTIONS, keys::ROTARY));
        }
        let positions = TextPositions::new(declared.rotary, declared.freq_base, declared.sections)
            .map_err(|error| match error {
                Error::InvalidFrequency => ModelRefusal::InvalidKey(keys::FREQ_BASE),
                _ => ModelRefusal::InvalidKey(keys::ROTARY),
            })?;
        let shape = HybridShape {
            blocks: declared.blocks,
            embedding: declared.embedding,
            feed_forward: declared.feed_forward,
            vocabulary: declared.vocabulary,
            trained_context: declared.trained_context,
            interval: declared.interval,
        };
        let rms_epsilon = declared.rms_epsilon;
        Ok(Self { shape, rms_epsilon, attention, query_rows, recurrent, positions, rotation })
    }

    /// The widths that rotated tables read, each with the first table that
    /// reads it: the width of the model, what a block of attention mixes,
    /// what a recurrent block gives, and the feed-forward layer. A kind that
    /// the model has no block of reads nothing.
    fn roles(&self) -> [Option<Role>; 4] {
        let shape = self.shape;
        let role = |width, key, block, tensor| Some(Role { width, key, block, tensor });
        let first = shape.interval - 1;
        let mixed = role(self.attention.query_len(), keys::KEY_LENGTH, Some(first), MIXED_OUT);
        let inner = role(self.recurrent.inner_len(), keys::INNER, Some(0), INNER_OUT);
        [
            role(shape.embedding, keys::EMBEDDING, None, LOOKUP),
            mixed.filter(|_| shape.attention_blocks() > 0),
            inner.filter(|_| shape.recurrent_blocks() > 0),
            role(shape.feed_forward, keys::FEED_FORWARD, Some(0), DOWN),
        ]
    }

    /// The figures that the blocks share.
    pub const fn shape(&self) -> HybridShape {
        self.shape
    }

    /// The kind of block `block`, counted from 0; `None` past the last one.
    pub const fn block_kind(&self, block: usize) -> Option<BlockKind> {
        self.shape.kind(block)
    }

    /// What every normalization adds to the mean of the squares.
    pub const fn rms_epsilon(&self) -> f32 {
        self.rms_epsilon
    }

    /// The heads of a block of attention and the scale of its scores.
    pub const fn attention(&self) -> GroupedAttention {
        self.attention
    }

    /// The rows of the table of the queries of a block of attention: the
    /// queries of every head, then one gate for each value that it mixes.
    pub const fn query_rows(&self) -> usize {
        self.query_rows
    }

    /// The figures of a recurrent block.
    pub const fn recurrent(&self) -> RecurrentShape {
        self.recurrent
    }

    /// The plan of the positions of a text.
    pub const fn positions(&self) -> TextPositions {
        self.positions
    }

    /// The rotation folded into the ternary tables, and its signs.
    pub const fn rotation(&self) -> Rotation<'a> {
        self.rotation
    }

    /// The name of the table that gives the scores: the table of tokens when
    /// the model ties its output, its own output table otherwise.
    pub const fn output_table(&self) -> &'static str {
        if self.rotation.tied_output() {
            LOOKUP
        } else {
            OUTPUT
        }
    }
}
