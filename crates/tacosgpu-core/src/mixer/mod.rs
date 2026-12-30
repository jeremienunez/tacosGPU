//! What a block of a hybrid model mixes into its state, one operator at a time.
//!
//! A recurrent block passes its row through a causal convolution, then keeps
//! a memory per head that each token updates and reads. A block of attention
//! lets what each head saw through a gate. The definitions, operation for
//! operation, are in docs/HYBRID.md.
//!
//! The memory of the recurrence and what it is computed from stay 32-bit
//! floats: a write may be far smaller than what a 16-bit float can add to a
//! cell. Sums are carried in 64 bits and rounded once.
//!
//! What each file of this folder holds:
//!
//! - `floats`: a tensor of 32-bit floats, left in place in the model file.
//! - `gate`: a row let through by its gates, and the activation of the convolution.
//! - `unit`: rows brought to length one, for the queries and the keys of the recurrence.
//! - `convolution`: the causal convolution, token by token, with its memory.
//! - `rates`: the write weight and the decay of each head of the recurrence.
//! - `memory`: one token through the memory of one head.
//! - `activation`: the rule under which a rotated table receives its row.
//! - `block`: what the two kinds of block share, the figures of the model and its rule.
//! - `recurrent_rows`, `recurrent`: the tensors and the rows of a recurrent block, then
//!   the block stage by stage.
//! - `attention_rows`, `attentive`: the same for a block of attention.
//! - `product`: what multiplies a ternary table by its row, and the two ways of the core.
//! - `feed_forward`: the feed-forward layer that follows the mixer of a block.
//! - `whole`: the tensors of a block, and one token through a whole block.
mod activation;
mod attention_rows;
mod attentive;
mod block;
mod convolution;
mod feed_forward;
mod floats;
mod gate;
mod memory;
mod product;
mod rates;
mod recurrent;
mod recurrent_rows;
mod unit;
mod whole;

pub use activation::Activation;
pub use attention_rows::{AttentionRows, AttentionWeights};
pub use block::Mixer;
pub use convolution::causal_conv_f32;
pub use feed_forward::FeedForward;
pub use floats::Floats;
pub use gate::{gate_f32, silu_f32};
pub use memory::recurrence_f32;
pub use product::{BySums, Direct, TableProduct};
pub use rates::recurrence_rates_f32;
pub use recurrent_rows::{RecurrentRows, RecurrentWeights};
pub use unit::unit_f32;
pub use whole::{HybridBlock, MixerWeights};
