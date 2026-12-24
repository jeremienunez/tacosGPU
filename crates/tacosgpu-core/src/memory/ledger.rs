//! The nine items of a plan, their total and the admission against a budget.
use crate::Error;

/// Explicit component ledger; bytes are caller's estimates, not measured RSS.
/// Include simultaneous staging/layout copies and allocator/OS margin.
#[derive(Debug, Clone, Copy, Default)]
pub struct MemoryPlan {
    pub weights: usize,
    pub scales: usize,
    pub tokenizer: usize,
    pub scratch: usize,
    pub logits: usize,
    pub kv_cache: usize,
    pub recurrent_state: usize,
    pub staging: usize,
    pub margin: usize,
}

impl MemoryPlan {
    pub fn total_bytes(&self) -> Result<usize, Error> {
        [
            self.weights,
            self.scales,
            self.tokenizer,
            self.scratch,
            self.logits,
            self.kv_cache,
            self.recurrent_state,
            self.staging,
            self.margin,
        ]
        .into_iter()
        .try_fold(0_usize, |sum, n| sum.checked_add(n).ok_or(Error::SizeOverflow))
    }

    /// A pure dry run. Passing does not guarantee actual OS/GPU allocation.
    pub fn admit(&self, budget: usize) -> Result<usize, Error> {
        let required = self.total_bytes()?;
        if required > budget {
            return Err(Error::InsufficientMemory { required, budget });
        }
        Ok(required)
    }
}
