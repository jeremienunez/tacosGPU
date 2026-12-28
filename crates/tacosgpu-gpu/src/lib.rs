//! WebGPU projection planning. The private wasm module supplies a single
//! scratch tile and the existing Q1 scalar path to the JavaScript bridge.
#![deny(unsafe_code)]

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod wasm;

use tacosgpu_core::{Q1_BYTES, Q1_WEIGHTS};

/// Maximum whole rows for one dispatch. Zero means no compatible tile.
/// `binding` is the minimum of maxBufferSize and maxStorageBufferBindingSize.
/// `budget` covers the four dedicated device buffers in bytes. Host staging
/// is separate. One workgroup handles exactly one row.
pub fn tile_rows(rows: u32, cols: u32, binding: u32, budget: u32, groups: u32) -> u32 {
    let width = u64::from(cols);
    if width == 0 || width % Q1_WEIGHTS as u64 != 0 {
        return 0;
    }
    let stride = width / Q1_WEIGHTS as u64 * Q1_BYTES as u64;
    let input = width * 4;
    // Each staging slice must also fit in a Rust wasm32 allocation.
    let cap = u64::from(binding.min(i32::MAX as u32) & !3);
    if input > cap {
        return 0;
    }
    let remaining = u64::from(budget).saturating_sub(input);
    // The packed row is at least 18 bytes, hence both F32 output buffers
    // individually fit whenever the weight buffer does. Budget for both.
    let mut count = u64::from(rows.min(groups)).min(cap / stride).min(remaining / (stride + 8));
    // Two padding bytes at most. Losing one row always frees enough.
    if (count * stride).next_multiple_of(4) + count * 8 > remaining {
        count -= 1;
    }
    count as u32
}
