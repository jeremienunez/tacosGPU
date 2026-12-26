//! `ModelWeights`: the weights of a file, checked once and given as views.
use super::block_weights::BlockWeights;
use super::configuration::ModelConfiguration;
use super::gains::Gains;
use super::payloads::{gains, table};
use crate::{Gguf, ModelRefusal, Q1Matrix};

/// The weights of a dense Qwen3 model, as the views that the operators read.
///
/// They can only come from `read`: they are those of the file that gave
/// their configuration, each payload was found whole, and each scale and
/// each gain finite. Nothing is copied: a view borrows the bytes of the file
/// and stays valid as long as they do.
#[derive(Debug, Clone, Copy)]
pub struct ModelWeights<'a, 'i> {
    gguf: Gguf<'a, 'i>,
    configuration: ModelConfiguration,
    tokens: Q1Matrix<'a>,
    output_gains: Gains<'a>,
}

impl<'a, 'i> ModelWeights<'a, 'i> {
    /// Read the configuration, look for every payload, then check every
    /// scale and every gain.
    ///
    /// The refusals and their order are listed in docs/WEIGHTS.md: those of
    /// the configuration first, then a payload that the bytes do not hold
    /// whole, then a weight that is not a finite number.
    pub fn read(gguf: &Gguf<'a, 'i>) -> Result<Self, ModelRefusal> {
        let configuration = ModelConfiguration::read(gguf)?;
        configuration.check_payloads(gguf)?;
        let [tokens, output_gains] = configuration.outside_the_blocks();
        let absent = |tensor| ModelRefusal::TensorMismatch { block: None, tensor };
        Ok(Self {
            gguf: *gguf,
            configuration,
            tokens: table(gguf, None, tokens.name).ok_or(absent(tokens.name))?,
            output_gains: gains(gguf, None, output_gains.name).ok_or(absent(output_gains.name))?,
        })
    }

    /// What the file fixes about the computation.
    pub const fn configuration(&self) -> ModelConfiguration {
        self.configuration
    }

    /// The table of tokens: one row per token. It is also the output table.
    pub const fn tokens(&self) -> Q1Matrix<'a> {
        self.tokens
    }

    /// The gains of the last normalization, before the output table.
    pub const fn output_gains(&self) -> Gains<'a> {
        self.output_gains
    }

    /// The weights of one block, counted from 0. `None` past the last block:
    /// the file holds no tensor of such a block, or its configuration would
    /// have been refused.
    ///
    /// The eleven tensors are found again by their names in the index of the
    /// directory: no weight is read.
    pub fn block(&self, index: usize) -> Option<BlockWeights<'a>> {
        BlockWeights::find(&self.gguf, self.configuration, index)
    }
}
