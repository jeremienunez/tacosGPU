//! A single caller-owned F32 row per greedy session. Every segment is
//! checked before borrowing it, including the combined slice limit on wasm32.
use crate::{Error, KvLayout, ModelConfiguration, ModelRefusal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionLayout {
    cache: usize,
    state: usize,
    work: usize,
    values: usize,
}

/// Disjoint borrows with the exact lengths expected by Greedy.
pub struct SessionRows<'a> {
    pub cache: &'a mut [f32],
    pub state: &'a mut [f32],
    pub work: &'a mut [f32],
    pub scores: &'a mut [f32],
}

impl SessionLayout {
    pub fn new(config: &ModelConfiguration, context: usize) -> Result<Self, ModelRefusal> {
        Self::cut(config, context, config.cache_len(context)?)
    }

    /// The same for a session that keeps its keys and its values apart, in
    /// the format of `kept`: the row `cache` is empty.
    pub fn beside(config: &ModelConfiguration, kept: &KvLayout) -> Result<Self, ModelRefusal> {
        Self::cut(config, kept.context(), 0)
    }

    fn cut(
        config: &ModelConfiguration,
        context: usize,
        cache: usize,
    ) -> Result<Self, ModelRefusal> {
        let state = config.shape().embedding;
        let work = config.block_working_len(context).map_err(|_| ModelRefusal::SizeOverflow)?;
        let values = total([cache, state, work, config.shape().vocabulary])?;
        Ok(Self { cache, state, work, values })
    }

    /// The F32 element count, including all cache positions.
    pub const fn values(self) -> usize {
        self.values
    }

    pub const fn bytes(self) -> usize {
        self.values * size_of::<f32>()
    }

    /// Reborrow for each new request. An unused suffix remains untouched.
    pub fn split(self, arena: &mut [f32]) -> Result<SessionRows<'_>, Error> {
        let all = arena.get_mut(..self.values).ok_or(Error::InvalidLength)?;
        let (cache, rest) = all.split_at_mut(self.cache);
        let (state, rest) = rest.split_at_mut(self.state);
        let (work, scores) = rest.split_at_mut(self.work);
        Ok(SessionRows { cache, state, work, scores })
    }
}

fn total(lengths: [usize; 4]) -> Result<usize, ModelRefusal> {
    lengths
        .into_iter()
        .try_fold(0usize, usize::checked_add)
        .filter(|&n| n <= isize::MAX as usize / size_of::<f32>())
        .ok_or(ModelRefusal::SizeOverflow)
}

#[test]
fn combined_slice_limit() {
    let n = isize::MAX as usize / size_of::<f32>();
    assert_eq!(total([n - 3, 1, 1, 1]), Ok(n));
    assert_eq!(total([n - 2, 1, 1, 1]), Err(ModelRefusal::SizeOverflow));
    assert_eq!(total([usize::MAX, 1, 1, 1]), Err(ModelRefusal::SizeOverflow));
}
