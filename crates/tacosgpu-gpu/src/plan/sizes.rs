//! Sizes counted on 64 bits: one that does not fit is refused, never cut.
use super::{PlanRefusal, Setting};

/// A size that does not fit its bits. It is no refusal yet: whoever counts says what it was the
/// size of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overflow;

impl Overflow {
    /// The refusal of a size of `by`, a buffer or a kernel, that follows `setting`.
    pub fn of(self, by: impl Into<String>, setting: Option<Setting>) -> PlanRefusal {
        PlanRefusal::SizeOverflow { by: by.into(), setting }
    }
}

/// The product of these figures.
pub fn product(figures: &[u64]) -> Result<u64, Overflow> {
    let all = figures.iter().try_fold(1_u64, |all, &figure| all.checked_mul(figure));
    all.ok_or(Overflow)
}

/// The sum of these sizes.
pub fn sum(sizes: impl IntoIterator<Item = u64>) -> Result<u64, Overflow> {
    let all = sizes.into_iter().try_fold(0_u64, |all, size| all.checked_add(size));
    all.ok_or(Overflow)
}

/// `size`, or the next multiple of `step` above it.
pub fn rounded(size: u64, step: u64) -> Result<u64, Overflow> {
    size.checked_next_multiple_of(step).ok_or(Overflow)
}

/// A figure as the shaders hold it, on 32 bits.
pub fn word(figure: u64) -> Result<u32, Overflow> {
    u32::try_from(figure).map_err(|_| Overflow)
}
