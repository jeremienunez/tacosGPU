//! Why a model has no plan on a card. Nothing was created then.
use super::Setting;
use crate::card::{Feature, LanguageFeature, Limit};
use crate::kernel::Misfit;
use core::fmt;

/// Why there is no plan. Each refusal names the setting, the size, the buffer or the kernel
/// that it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanRefusal {
    /// The context is not from 1 to the one that the file declares.
    Context {
        /// The context asked for.
        requested: u64,
        /// The context that the file declares.
        declared: u64,
    },
    /// The kernels do not take the value of this setting.
    Value {
        /// The setting.
        setting: Setting,
        /// What they take.
        takes: String,
    },
    /// The homes are not one for each block.
    Homes {
        /// The homes given.
        given: usize,
        /// The blocks of the file.
        blocks: usize,
    },
    /// A block on the processor beside others on the card: nothing carries the rows yet.
    Mixed {
        /// The first block on the processor.
        block: usize,
    },
    /// No kernel takes a size of the file.
    Shape(Misfit),
    /// The card offers less than the plan needs, or does not tell what it offers.
    Limit {
        /// The limit.
        limit: Limit,
        /// The buffer or the kernel that needs the most.
        by: String,
        /// The setting that the size of that buffer follows, when there is one.
        setting: Option<Setting>,
        /// What it needs.
        needed: u64,
        /// What the card offers.
        offered: Option<u64>,
    },
    /// A setting needs a function that the card does not have.
    Feature {
        /// The setting.
        setting: Setting,
        /// The function.
        feature: Feature,
    },
    /// The language of the shaders of the card has not what a batch of more than one token
    /// needs. One token at a time is served.
    BatchLanguage {
        /// What it has not.
        feature: LanguageFeature,
    },
    /// The whole context needs more than the budget.
    Budget {
        /// Bytes of every buffer, with the keys and values of the whole context.
        needed: u64,
        /// The budget.
        given: u64,
    },
    /// A size does not fit 64 bits, or a figure the 32 bits of a shader.
    SizeOverflow {
        /// The buffer or the kernel that it belongs to.
        by: String,
        /// The setting that it follows, when there is one.
        setting: Option<Setting>,
    },
}

impl PlanRefusal {
    /// The kernels do not take the value of `setting`, and `takes` says what they take.
    pub fn value(setting: Setting, takes: impl Into<String>) -> Self {
        Self::Value { setting, takes: takes.into() }
    }

    /// The setting to change, when one is the cause.
    pub const fn setting(&self) -> Option<Setting> {
        match self {
            Self::Context { .. } => Some(Setting::CONTEXT),
            Self::Value { setting, .. } | Self::Feature { setting, .. } => Some(*setting),
            Self::Homes { .. } | Self::Mixed { .. } => Some(Setting::PLACEMENT),
            Self::Limit { setting, .. } | Self::SizeOverflow { setting, .. } => *setting,
            Self::Budget { .. } => Some(Setting::BUDGET),
            Self::BatchLanguage { .. } => Some(Setting::BATCH),
            Self::Shape(_) => None,
        }
    }
}

impl From<Misfit> for PlanRefusal {
    fn from(misfit: Misfit) -> Self {
        Self::Shape(misfit)
    }
}

impl fmt::Display for PlanRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(setting) = self.setting() {
            write!(f, "{}: ", setting.name)?;
        }
        match self {
            Self::Context { requested, declared } => {
                write!(f, "{requested} is not from 1 to the {declared} that the file declares")
            }
            Self::Value { takes, .. } => write!(f, "the kernels of the card take {takes}"),
            Self::Homes { given, blocks } => {
                write!(f, "it must say where each of the {blocks} blocks is computed, and ")?;
                write!(f, "says it for {given}")
            }
            Self::Mixed { block } => {
                write!(f, "block {block} is on the processor and others are on the card")
            }
            Self::Shape(misfit) => misfit.fmt(f),
            Self::Limit { limit, by, needed, offered, .. } => {
                let (name, unit) = (limit.name(), limit.unit());
                write!(f, "{by} needs {needed}{unit} of {name}, and the card ")?;
                match offered {
                    Some(offered) => write!(f, "offers {offered}{unit}"),
                    None => f.write_str("does not tell what it offers"),
                }
            }
            Self::Feature { feature, .. } => write!(f, "the card has no {}", feature.name()),
            Self::BatchLanguage { feature } => {
                write!(f, "the shader language of the card has no {}; ", feature.name())?;
                f.write_str("batch=1 is served")
            }
            Self::Budget { needed, given } => {
                write!(f, "the whole context takes {needed} bytes, and the budget is {given} bytes")
            }
            Self::SizeOverflow { by, .. } => write!(f, "the size of {by} cannot be counted"),
        }
    }
}

impl std::error::Error for PlanRefusal {}
