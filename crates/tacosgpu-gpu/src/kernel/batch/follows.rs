//! How each computation of a batch follows the number of its tokens.
use crate::kernel::{Kernel, Step};

/// One computation of a batch: four cases, and no more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Follows<T> {
    /// A line of groups for each token: the second axis of the groups is the rank of the token.
    Lines(T),
    /// One call for all the tokens, whatever their number.
    Once(T),
    /// One call whose groups follow the packets of the tokens: that of one packet, then of two,
    /// up to that of the longest batch.
    Packets(Vec<T>),
    /// The calls of one token at a time: those of the first token, then those of the second, up
    /// to the longest batch.
    Alone(Vec<Vec<Step<T>>>),
}

impl<T> Follows<T> {
    /// The same, with what `make` gives for each of its kernels.
    pub fn map<U, E>(&self, mut make: impl FnMut(&T) -> Result<U, E>) -> Result<Follows<U>, E> {
        Ok(match self {
            Self::Lines(one) => Follows::Lines(make(one)?),
            Self::Once(one) => Follows::Once(make(one)?),
            Self::Packets(all) => Follows::Packets(all.iter().map(make).collect::<Result<_, _>>()?),
            Self::Alone(tokens) => {
                let token = |steps: &Vec<Step<T>>| {
                    steps.iter().map(|step| step.map(&mut make)).collect::<Result<Vec<_>, E>>()
                };
                Follows::Alone(tokens.iter().map(token).collect::<Result<_, _>>()?)
            }
        })
    }

    /// Every kernel that it may run, whatever the number of tokens.
    pub fn each(&self) -> Vec<&T> {
        match self {
            Self::Lines(one) | Self::Once(one) => vec![one],
            Self::Packets(all) => all.iter().collect(),
            Self::Alone(tokens) => tokens.iter().flatten().flat_map(Step::each).collect(),
        }
    }
}

impl Follows<Box<dyn Kernel>> {
    /// A line of groups of `kernel` for each token.
    pub fn lines(kernel: impl Kernel + 'static) -> Self {
        Self::Lines(Box::new(kernel))
    }

    /// One call of `kernel` for all the tokens.
    pub fn once(kernel: impl Kernel + 'static) -> Self {
        Self::Once(Box::new(kernel))
    }
}
