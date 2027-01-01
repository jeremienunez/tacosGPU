//! The sizes that a shader takes. A kernel refuses any other before the card sees it.
use core::fmt;

/// What a size must be for a kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// A multiple of this.
    MultipleOf(u64),
    /// 1, 2, 4, 8 and so on.
    PowerOfTwo,
    /// This or more.
    AtLeast(u64),
    /// This or less.
    AtMost(u64),
}

impl Rule {
    /// `found`, the size of `dimension`, when it keeps to this rule.
    pub fn check(self, dimension: &'static str, found: u64) -> Result<(), Misfit> {
        let kept = match self {
            Self::MultipleOf(step) => found > 0 && found % step == 0,
            Self::PowerOfTwo => found.is_power_of_two(),
            Self::AtLeast(least) => found >= least,
            Self::AtMost(most) => found <= most,
        };
        kept.then_some(()).ok_or(Misfit { dimension, found, rule: self })
    }
}

/// A size of the file that no kernel takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Misfit {
    /// What it is the size of.
    pub dimension: &'static str,
    /// The size in the file.
    pub found: u64,
    /// What it must be.
    pub rule: Rule,
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MultipleOf(step) => write!(f, "a multiple of {step}"),
            Self::PowerOfTwo => f.write_str("a power of two"),
            Self::AtLeast(least) => write!(f, "{least} or more"),
            Self::AtMost(most) => write!(f, "{most} or less"),
        }
    }
}

impl fmt::Display for Misfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { dimension, found, rule } = self;
        write!(f, "{dimension}: {found}, and the kernels of the card need {rule}")
    }
}
