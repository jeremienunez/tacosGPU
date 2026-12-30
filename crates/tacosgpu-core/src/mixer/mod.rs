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
mod convolution;
mod floats;
mod gate;
mod memory;
mod rates;
mod unit;

pub use convolution::causal_conv_f32;
pub use floats::Floats;
pub use gate::{gate_f32, silu_f32};
pub use memory::recurrence_f32;
pub use rates::recurrence_rates_f32;
pub use unit::unit_f32;
