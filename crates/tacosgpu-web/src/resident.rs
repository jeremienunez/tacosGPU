//! Exact device buffer plan for the pinned 512-position decoder.
use super::Failure;
/// The context of the kernels and of the tables of the device. Until the plan
/// of the device is computed from the file, they hold this one and no other.
pub const CONTEXT: usize = 512;
/// The row that the host writes one request in, for that context: no text of
/// its tokens is longer in this vocabulary. It follows the context once the
/// plan of the device is computed from the file, as the processor path does.
pub const REQUEST_BYTES: usize = 65_536;
pub const LAYERS: usize = 28;
pub const VOCAB: usize = 151_669;
pub const BATCH: usize = 8;
pub const GAINS: usize = LAYERS * (2048 * 2 + 128 * 2) + 2048;
pub const TURNS: usize = CONTEXT * 128;
pub const KV_BYTES: u32 = (LAYERS * CONTEXT * 1024 * 2 * 4) as u32;
pub const ARENA_BYTES: u32 = 786_432;
pub const HEAD_BYTES: u32 = VOCAB as u32 * 288;
pub const WEIGHT_BYTES: u32 = LAYERS as u32 * (2 * 2048 + 2 * 1024 + 3 * 6144) * 288 + HEAD_BYTES;
/// Two independent batches can be in flight.
pub const GPU_BYTES: u32 =
    WEIGHT_BYTES + KV_BYTES + ARENA_BYTES + (GAINS + TURNS + 2 * (BATCH + 1)) as u32 * 4;

/// Each layer binds a 4 MiB slice of the cache. Use a 2D dispatch for the head.
pub fn fits(binding: u32, groups: u32, budget: u32) -> bool {
    binding >= HEAD_BYTES && groups >= 512 && budget >= GPU_BYTES
}

/// The tokens that the device chooses for a request, after a prompt that fits
/// the context. A token that is given takes a place of the cache. A quota past
/// the room asks for one token more than it: it is not given, it tells whether
/// the text ends where the context does.
pub fn passes(prompt: usize, limit: usize) -> usize {
    limit.min(CONTEXT.saturating_sub(prompt) + 1)
}

/// The WebGPU variant serves the context of its kernels. Any other is refused
/// with its reason: no other context and no other backend stands in.
pub fn admit(context: usize) -> Result<(), Failure> {
    if context == CONTEXT {
        Ok(())
    } else {
        Err(Failure::UnsupportedContext)
    }
}
