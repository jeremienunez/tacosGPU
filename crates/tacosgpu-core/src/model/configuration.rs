//! `ModelConfiguration`, read once from a directory, and the two plans that
//! it builds.
use super::keys;
use crate::{
    Error, Gguf, GroupedAttention, ModelRefusal, ModelShape, RotaryPositions, RotaryScaling,
};

/// What the file of a dense Qwen3 model fixes about the computation.
///
/// It can only come from `read`: its figures are those of a directory that
/// was checked, tensor by tensor, and its two plans are built from them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelConfiguration {
    pub(super) shape: ModelShape,
    pub(super) feed_forward: usize,
    rms_epsilon: f32,
    freq_base: f32,
    scaling: RotaryScaling,
    pub(super) attention: GroupedAttention,
    positions: RotaryPositions,
}

impl ModelConfiguration {
    /// Read the keys, build the two plans, then check every tensor.
    ///
    /// The directory alone is enough: no payload is read. The refusals and
    /// their order are listed in docs/CONFIGURATION.md.
    pub fn read(gguf: &Gguf<'_, '_>) -> Result<Self, ModelRefusal> {
        let shape = ModelShape::declared(gguf)?;
        let declared = keys::read(gguf)?;
        keys::refuse_unread(gguf)?;
        // The reference runtime stops on these two lengths when they differ.
        if shape.key_length != shape.value_length {
            return Err(ModelRefusal::KeysDisagree(keys::KEY_LENGTH, keys::VALUE_LENGTH));
        }
        let head = shape.key_length;
        let attention = GroupedAttention::new(declared.heads, shape.kv_heads, head).map_err(
            |error| match error {
                Error::SizeOverflow => ModelRefusal::SizeOverflow,
                // No count is zero: the heads of keys do not divide the others.
                _ => ModelRefusal::KeysDisagree(keys::HEADS, keys::KV_HEADS),
            },
        )?;
        let positions =
            RotaryPositions::new(head, declared.freq_base, declared.scaling).map_err(|error| {
                match error {
                    Error::InvalidFrequency => ModelRefusal::InvalidKey(keys::FREQ_BASE),
                    Error::InvalidScale => ModelRefusal::InvalidKey(keys::FACTOR),
                    // The trained context is not zero: the head has an odd length.
                    _ => ModelRefusal::InvalidKey(keys::KEY_LENGTH),
                }
            })?;
        let configuration = Self {
            shape,
            feed_forward: declared.feed_forward,
            rms_epsilon: declared.rms_epsilon,
            freq_base: declared.freq_base,
            scaling: declared.scaling,
            attention,
            positions,
        };
        configuration.check_tensors(gguf)?;
        Ok(configuration)
    }

    /// The seven figures that the memory plan counts with.
    pub const fn shape(&self) -> ModelShape {
        self.shape
    }

    /// The width of the feed-forward layer of a block.
    pub const fn feed_forward(&self) -> usize {
        self.feed_forward
    }

    /// What every normalization adds to the mean of the squares.
    pub const fn rms_epsilon(&self) -> f32 {
        self.rms_epsilon
    }

    /// The frequency base of the positions.
    pub const fn freq_base(&self) -> f32 {
        self.freq_base
    }

    /// How the positions are extended past the trained context.
    pub const fn scaling(&self) -> RotaryScaling {
        self.scaling
    }

    /// The heads of the attention and the scale of its scores.
    pub const fn attention(&self) -> GroupedAttention {
        self.attention
    }

    /// The plan of the rotary positions.
    pub const fn positions(&self) -> RotaryPositions {
        self.positions
    }
}
