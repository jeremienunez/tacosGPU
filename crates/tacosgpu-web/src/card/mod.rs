//! A model on a graphics card, whatever drives the card.
//!
//! - `import` reads the file towards the card, and gives the model once the whole of it is proven.
//! - `demand` writes what the card of a browser is told once: its buffers, its kernels, its calls.
//! - `host` holds the imports that web/gpu/card.mjs answers, and `browser` is that card.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod browser;
pub mod demand;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod host;
mod import;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use browser::{Browser, Found};
pub use import::import;
