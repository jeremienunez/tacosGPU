//! Why a model was not opened on a card, or why its text stopped before its end.
use super::CardFault;
use crate::plan::{PlanRefusal, Setting};
use core::fmt;
use tacosgpu_core::Error;

/// What went wrong. No token is ever computed elsewhere instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// There is no plan. Nothing was created.
    Plan(PlanRefusal),
    /// There is no room for a buffer of the plan, or for the places of a text.
    Memory {
        /// What the buffer holds.
        by: String,
        /// Its bytes.
        bytes: u64,
        /// The bytes of the whole plan.
        whole: u64,
        /// The setting that makes it smaller, when there is one.
        setting: Option<Setting>,
    },
    /// The card is lost.
    Lost,
    /// The card refused a demand or failed in it: what its driver says.
    Refused(String),
    /// The file has no such tensor, or not with the type and the size that the plan reads. The
    /// card was not opened.
    Tensor(String),
    /// Bytes of the file are missing before those that were given, or at its end.
    Cut {
        /// The next byte that is needed.
        needed: u64,
        /// The first byte that was given, or the end of what was given.
        given: u64,
    },
    /// The text came to a place whose values are infinite or no number: no token is chosen
    /// there. Those before it were given.
    NotFinite,
    /// A demand that no executor takes: why.
    Request(Error),
    /// An executor gave no token, more than it was asked for, or one out of the vocabulary.
    Answer,
}

impl Trouble {
    /// The setting to change, when one is the cause.
    pub const fn setting(&self) -> Option<Setting> {
        match self {
            Self::Plan(refusal) => refusal.setting(),
            Self::Memory { setting, .. } => *setting,
            Self::Request(Error::ContextFull { .. }) => Some(Setting::CONTEXT),
            _ => None,
        }
    }
}

impl From<PlanRefusal> for Trouble {
    fn from(refusal: PlanRefusal) -> Self {
        Self::Plan(refusal)
    }
}

/// Every fault but a buffer without room, which has a name: `opening` gives it.
impl From<CardFault> for Trouble {
    fn from(fault: CardFault) -> Self {
        match fault {
            CardFault::Lost => Self::Lost,
            CardFault::Refused(why) => Self::Refused(why),
            CardFault::Memory(_) => Self::Refused("no room for a buffer".to_owned()),
        }
    }
}

impl From<Error> for Trouble {
    fn from(error: Error) -> Self {
        Self::Request(error)
    }
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let (Self::Memory { .. }, Some(setting)) = (self, self.setting()) {
            write!(f, "{}: ", setting.name)?;
        }
        match self {
            Self::Plan(refusal) => refusal.fmt(f),
            Self::Memory { by, bytes, whole, .. } => {
                write!(f, "there is no room for the {bytes} bytes of {by}, out of {whole}")
            }
            Self::Lost => f.write_str("the card is lost"),
            Self::Refused(why) => write!(f, "the card refused: {why}"),
            Self::Tensor(name) => write!(f, "the file has no {name} as the plan reads it"),
            Self::Cut { needed, given } => {
                write!(f, "byte {needed} of the file is needed, and byte {given} was given")
            }
            Self::NotFinite => f.write_str("a score is infinite or no number"),
            Self::Request(error) => write!(f, "the request is refused: {error}"),
            Self::Answer => f.write_str("the executor gave tokens that it was not asked for"),
        }
    }
}

impl std::error::Error for Trouble {}
