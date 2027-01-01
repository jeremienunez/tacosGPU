//! Sizes counted on 64 bits: one that does not fit is refused, never cut.
use super::PlanRefusal;

/// The product of these figures.
pub fn product(figures: &[u64]) -> Result<u64, PlanRefusal> {
    let all = figures.iter().try_fold(1_u64, |all, &figure| all.checked_mul(figure));
    all.ok_or(PlanRefusal::SizeOverflow)
}

/// The sum of these sizes.
pub fn sum(sizes: impl IntoIterator<Item = u64>) -> Result<u64, PlanRefusal> {
    let all = sizes.into_iter().try_fold(0_u64, |all, size| all.checked_add(size));
    all.ok_or(PlanRefusal::SizeOverflow)
}

/// `size`, or the next multiple of `step` above it.
pub fn rounded(size: u64, step: u64) -> Result<u64, PlanRefusal> {
    size.checked_next_multiple_of(step).ok_or(PlanRefusal::SizeOverflow)
}

/// A figure as the shaders hold it, on 32 bits.
pub fn word(figure: u64) -> Result<u32, PlanRefusal> {
    u32::try_from(figure).map_err(|_| PlanRefusal::SizeOverflow)
}
