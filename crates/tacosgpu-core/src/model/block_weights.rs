//! `BlockWeights`: the 7 tables and the 4 gains of one block.
use super::configuration::ModelConfiguration;
use super::gains::Gains;
use super::payloads::{gains, table};
use crate::{Gguf, Q1Matrix};

/// The weights of one block, each under the name of what it does, in the
/// order that a block uses them.
///
/// They can only come from the weights of a model: their sizes are those
/// that its configuration gives, and they keep that configuration, which a
/// block computes with. The names of the file are listed in docs/WEIGHTS.md.
#[derive(Debug, Clone, Copy)]
pub struct BlockWeights<'a> {
    configuration: ModelConfiguration,
    attention_gains: Gains<'a>,
    queries: Q1Matrix<'a>,
    keys: Q1Matrix<'a>,
    values: Q1Matrix<'a>,
    query_gains: Gains<'a>,
    key_gains: Gains<'a>,
    attention_output: Q1Matrix<'a>,
    feed_forward_gains: Gains<'a>,
    gate: Q1Matrix<'a>,
    up: Q1Matrix<'a>,
    down: Q1Matrix<'a>,
}

impl<'a> BlockWeights<'a> {
    /// The eleven tensors of `block`, each found by its name, with the
    /// configuration of their file.
    pub(super) fn find(
        gguf: &Gguf<'a, '_>,
        configuration: ModelConfiguration,
        block: usize,
    ) -> Option<Self> {
        let block = Some(block);
        Some(Self {
            configuration,
            attention_gains: gains(gguf, block, "attn_norm.weight")?,
            queries: table(gguf, block, "attn_q.weight")?,
            keys: table(gguf, block, "attn_k.weight")?,
            values: table(gguf, block, "attn_v.weight")?,
            query_gains: gains(gguf, block, "attn_q_norm.weight")?,
            key_gains: gains(gguf, block, "attn_k_norm.weight")?,
            attention_output: table(gguf, block, "attn_output.weight")?,
            feed_forward_gains: gains(gguf, block, "ffn_norm.weight")?,
            gate: table(gguf, block, "ffn_gate.weight")?,
            up: table(gguf, block, "ffn_up.weight")?,
            down: table(gguf, block, "ffn_down.weight")?,
        })
    }

    /// What the file of these weights fixes about the computation.
    pub const fn configuration(&self) -> ModelConfiguration {
        self.configuration
    }

    /// The gains of the normalization before the attention.
    pub const fn attention_gains(&self) -> Gains<'a> {
        self.attention_gains
    }

    /// The table that makes the queries of a token.
    pub const fn queries(&self) -> Q1Matrix<'a> {
        self.queries
    }

    /// The table that makes the keys of a token.
    pub const fn keys(&self) -> Q1Matrix<'a> {
        self.keys
    }

    /// The table that makes the values of a token.
    pub const fn values(&self) -> Q1Matrix<'a> {
        self.values
    }

    /// The gains of the normalization of each head of queries.
    pub const fn query_gains(&self) -> Gains<'a> {
        self.query_gains
    }

    /// The gains of the normalization of each head of keys.
    pub const fn key_gains(&self) -> Gains<'a> {
        self.key_gains
    }

    /// The table that brings the result of the attention back to the width
    /// of the model.
    pub const fn attention_output(&self) -> Q1Matrix<'a> {
        self.attention_output
    }

    /// The gains of the normalization before the feed-forward layer.
    pub const fn feed_forward_gains(&self) -> Gains<'a> {
        self.feed_forward_gains
    }

    /// The table of the gate of the feed-forward layer.
    pub const fn gate(&self) -> Q1Matrix<'a> {
        self.gate
    }

    /// The table that widens a row for the feed-forward layer.
    pub const fn up(&self) -> Q1Matrix<'a> {
        self.up
    }

    /// The table that brings the feed-forward layer back to the width of the
    /// model.
    pub const fn down(&self) -> Q1Matrix<'a> {
        self.down
    }
}
