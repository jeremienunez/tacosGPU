//! Private WASM ABI for web/worker.mjs. Only one owner and no shared memory.
//! JS supplies lengths, never addresses. It writes what it is asked for, and
//! nothing else, in the rows that the module lends it.
//! - page is what the module takes of its page, and what it tells it.
//! - exports is what the page asks of the module, the same whatever computes.
//! - kernels holds the exports of the 1.7B on WebGPU, which has its own until its plan is computed.
#![allow(unsafe_code)] // Export names and the synchronous host imports only.

#[cfg(not(feature = "webgpu"))]
mod exports;
#[cfg(feature = "webgpu")]
mod kernels;
mod page;

#[cfg(feature = "webgpu")]
pub(super) use page::start;

#[no_mangle]
pub extern "C" fn simd() -> bool {
    cfg!(target_feature = "simd128")
}
