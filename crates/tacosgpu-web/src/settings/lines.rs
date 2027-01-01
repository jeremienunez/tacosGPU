//! The form in which the page writes the settings of a model: a line `name=value` for each.
//! A refusal quotes nothing of what was written.
use super::refused;
use crate::Refusal;

/// A switch that is on, then one that is off.
pub const ON: &str = "on";
pub const OFF: &str = "off";

/// Each setting of `bytes` in its order: its name, then what the page gives for it.
pub fn lines(bytes: &[u8]) -> Result<Vec<(&str, &str)>, Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| unreadable())?;
    let written = text.split('\n').filter(|line| !line.is_empty());
    written.map(|line| line.split_once('=').ok_or_else(unreadable)).collect()
}

/// What a count is: decimal digits, and nothing else. None past 64 bits.
pub fn count(text: &str) -> Option<u64> {
    text.bytes().all(|digit| digit.is_ascii_digit()).then(|| text.parse().ok()).flatten()
}

/// Whether a switch is on. None if it is written otherwise.
pub fn switch(text: &str) -> Option<bool> {
    match text {
        ON => Some(true),
        OFF => Some(false),
        _ => None,
    }
}

fn unreadable() -> Refusal {
    refused(None, "a setting is written name=value, in UTF-8, on a line of its own")
}
