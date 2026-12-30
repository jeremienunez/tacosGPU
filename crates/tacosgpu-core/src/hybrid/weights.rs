//! `HybridWeights`: the weights of a hybrid file, checked once and given as views.
use super::configuration::HybridConfiguration;
use super::payloads::{floats, table};
use super::stops::StopTokens;
use crate::mixer::RecurrentWeights;
use crate::mixer::{AttentionWeights, FeedForward, Floats, HybridBlock, MixerWeights};
use crate::operators::unfold_f32;
use crate::{BlockKind, Error, Gguf, ModelRefusal, Ptq1Matrix};

/// The weights of a hybrid file, left where the file holds them.
///
/// They can only come from `read`, which checks the directory, then every
/// payload: each tensor is whole, and no scale and no 32-bit value is
/// infinite or NaN. A view given afterwards reads no scale again. The tokens
/// that end a generation are resolved at the same time.
#[derive(Debug, Clone, Copy)]
pub struct HybridWeights<'a, 'i> {
    gguf: Gguf<'a, 'i>,
    configuration: HybridConfiguration<'a>,
    tokens: Ptq1Matrix<'a>,
    output_gains: Floats<'a>,
    output: Ptq1Matrix<'a>,
    stops: StopTokens,
}

impl<'a, 'i> HybridWeights<'a, 'i> {
    /// The refusals are those of [HybridConfiguration::read], then
    /// `TensorTruncated` and `TensorNotFinite` for the first payload at
    /// fault, then those of [StopTokens::read].
    pub fn read(gguf: &Gguf<'a, 'i>) -> Result<Self, ModelRefusal> {
        let configuration = HybridConfiguration::read(gguf)?;
        configuration.check_payloads(gguf)?;
        let stops = StopTokens::read(gguf)?;
        let ([tokens, gains, _], _) = configuration.outside_the_blocks();
        let output = configuration.output_table();
        let absent = |tensor| ModelRefusal::TensorMismatch { block: None, tensor };
        Ok(Self {
            gguf: *gguf,
            configuration,
            tokens: table(gguf, None, tokens.name).ok_or(absent(tokens.name))?,
            output_gains: floats(gguf, None, gains.name).ok_or(absent(gains.name))?,
            output: table(gguf, None, output).ok_or(absent(output))?,
            stops,
        })
    }

    pub const fn configuration(&self) -> &HybridConfiguration<'a> {
        &self.configuration
    }

    /// The table of tokens, as the file stores it: one row for each token.
    pub const fn tokens(&self) -> Ptq1Matrix<'a> {
        self.tokens
    }

    /// The gains of the normalization that precedes the output table.
    pub const fn output_gains(&self) -> Floats<'a> {
        self.output_gains
    }

    /// The table of the output scores: the table of tokens when the model
    /// ties the two.
    pub const fn output(&self) -> Ptq1Matrix<'a> {
        self.output
    }

    /// The tokens that end a generation, as the file gives them.
    pub const fn stops(&self) -> StopTokens {
        self.stops
    }

    /// The row of a token, as the first block receives it: its row in the
    /// table of tokens, turned back and given its signs.
    ///
    /// A token that is not in the vocabulary (`RowOutOfRange`) and a row that
    /// is not as wide as the model (`InvalidLength`) are refused before
    /// anything is written.
    pub fn lookup(&self, token: u32, state: &mut [f32]) -> Result<(), Error> {
        let index = usize::try_from(token).map_err(|_| Error::RowOutOfRange)?;
        self.tokens.decode_row(index, state)?;
        let rotation = self.configuration.rotation();
        unfold_f32(state, rotation.signs(state.len()), rotation.block())
    }

    /// The tensors of block `index`: `None` past the last block.
    pub fn block(&self, index: usize) -> Option<HybridBlock<'a>> {
        let (table, floats) = (
            |name| table(&self.gguf, Some(index), name),
            |name| floats(&self.gguf, Some(index), name),
        );
        let (mixer, [after, gate, up, down]) = match self.configuration.block_kind(index)? {
            BlockKind::Recurrent => {
                let [norm, projection, gates, write, rise, taps, bias, rate, head, output, rest @ ..] =
                    self.configuration.recurrent_block().map(|sort| sort.name);
                let weights = RecurrentWeights {
                    norm: floats(norm)?,
                    projection: table(projection)?,
                    gate: table(gates)?,
                    taps: floats(taps)?,
                    rise: floats(rise)?,
                    write: floats(write)?,
                    bias: floats(bias)?,
                    rate: floats(rate)?,
                    head_norm: floats(head)?,
                    output: table(output)?,
                };
                (MixerWeights::Recurrent(weights), rest)
            }
            BlockKind::Attention => {
                let [norm, queries, keys, values, query_norm, key_norm, output, rest @ ..] =
                    self.configuration.attention_block().map(|sort| sort.name);
                let weights = AttentionWeights {
                    norm: floats(norm)?,
                    queries: table(queries)?,
                    keys: table(keys)?,
                    values: table(values)?,
                    query_norm: floats(query_norm)?,
                    key_norm: floats(key_norm)?,
                    output: table(output)?,
                };
                (MixerWeights::Attention(weights), rest)
            }
        };
        let after = FeedForward {
            norm: floats(after)?,
            gate: table(gate)?,
            up: table(up)?,
            down: table(down)?,
        };
        Some(HybridBlock { mixer, after })
    }
}
