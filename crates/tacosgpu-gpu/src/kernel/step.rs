//! What a stage runs: its kernels in order, and those that follow the pieces of a text.
use super::Kernel;

/// A kernel, or the attention of a block: how many kernels this one takes depends on the
/// pieces that hold the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step<T> {
    /// The same kernel whatever the text holds.
    Once(T),
    /// Attention over the keys and values of the text.
    Attention(Attention<T>),
    /// The same kernel once for each piece that holds the text, in their order.
    Pieces(T),
}

/// Attention over the pieces that hold a text: one kernel for one piece. For more, `score` on
/// each, `share` once, then `mix` on each: the same terms, added in the same order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attention<T> {
    /// The whole work on a text of one piece.
    pub whole: T,
    /// The scores of the places of one piece.
    pub score: T,
    /// Every score into a share.
    pub share: T,
    /// The values of one piece, by their shares.
    pub mix: T,
}

/// The kernels of a stage, in the order that they run.
pub type Steps = Vec<Step<Box<dyn Kernel>>>;

impl<T> Step<T> {
    /// The same step, with what `make` gives for each of its kernels.
    pub fn map<U, E>(&self, mut make: impl FnMut(&T) -> Result<U, E>) -> Result<Step<U>, E> {
        Ok(match self {
            Self::Once(one) => Step::Once(make(one)?),
            Self::Pieces(one) => Step::Pieces(make(one)?),
            Self::Attention(Attention { whole, score, share, mix }) => Step::Attention(Attention {
                whole: make(whole)?,
                score: make(score)?,
                share: make(share)?,
                mix: make(mix)?,
            }),
        })
    }

    /// Every kernel that the step may run.
    pub fn each(&self) -> Vec<&T> {
        match self {
            Self::Once(one) | Self::Pieces(one) => vec![one],
            Self::Attention(Attention { whole, score, share, mix }) => {
                vec![whole, score, share, mix]
            }
        }
    }
}

impl Step<Box<dyn Kernel>> {
    /// Attention by these four kernels.
    pub fn attention(
        whole: impl Kernel + 'static,
        score: impl Kernel + 'static,
        share: impl Kernel + 'static,
        mix: impl Kernel + 'static,
    ) -> Self {
        Self::Attention(Attention {
            whole: Box::new(whole),
            score: Box::new(score),
            share: Box::new(share),
            mix: Box::new(mix),
        })
    }
}

impl<K: Kernel + 'static> From<K> for Step<Box<dyn Kernel>> {
    fn from(kernel: K) -> Self {
        Self::Once(Box::new(kernel))
    }
}
