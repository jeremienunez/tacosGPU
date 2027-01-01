//! The engine on a graphics card, without a browser. The program `tacosgpu` of this crate is the
//! command of tacosgpu-cli, with the card that is found here.
//!
//! - `card` drives a card through wgpu, by Vulkan: it answers what an executor asks.
//!
//! The plan, the kernels and the executor are those of `tacosgpu-gpu`, which a browser follows
//! too. Nothing is decided here: no size, no order and no place.
#![deny(unsafe_code)]

mod card;

pub use card::{Found, Native};
