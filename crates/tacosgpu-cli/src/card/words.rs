//! Why a card did not answer, in the words of this command line: the option to change first,
//! the one of the card itself when no other is the cause.
use crate::command::Stop;
use tacosgpu_gpu::{Setting, Trouble};

const CARD: &str = "--backend";

/// A card that is not there, or that stopped.
pub(super) fn failed(reason: &str) -> Stop {
    Stop::Failed(format!("{CARD}: {reason}"))
}

/// Why a model was not opened, or why its text stopped. No token is computed elsewhere.
pub(super) fn stopped(why: &Trouble) -> Stop {
    Stop::Failed(said(why))
}

/// The same, in words.
pub(super) fn said(why: &Trouble) -> String {
    let reason = why.to_string();
    // A plan starts its reason with its own name of the setting.
    let option = why.setting().and_then(|setting| Some((option(setting)?, setting.name)));
    let Some((option, name)) = option else { return format!("{CARD}: {reason}") };
    let rest = reason.strip_prefix(name).and_then(|rest| rest.strip_prefix(": "));
    format!("--{option}: {}", rest.unwrap_or(&reason))
}

/// The option of this command line for a setting of the plan, if it has one.
fn option(setting: Setting) -> Option<&'static str> {
    if setting == Setting::BUDGET {
        return Some("memory-budget-bytes");
    }
    tacosgpu_core::setting(setting.name).map(|known| known.name)
}
