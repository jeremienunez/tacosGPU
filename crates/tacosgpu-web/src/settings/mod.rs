//! The settings of a model: what its page gives, and what holds once its file is read. No value
//! is written here. What the page does not give, the file answers, or it is refused by its name.
//! - lines is the form in which the page writes them.
//! - given keeps them by their names, in the table of the engine and in the plan of a card.
//! - settled holds them under what the file declares.
//! - choices gives those of a card to its plan.
//! - stated tells them, and who gave each one.
mod choices;
mod given;
mod lines;
mod settled;
mod stated;

pub(crate) use choices::home;
pub use given::{Backend, Settings};
pub(crate) use lines::count;
pub use settled::Settled;
pub use stated::Stated;

use crate::{Failure, Refusal};

/// A setting that is not taken, by its name when the engine has one of that name.
fn refused(setting: Option<&'static str>, says: impl Into<String>) -> Refusal {
    Refusal { code: Failure::InvalidSetting, setting, says: says.into() }
}
