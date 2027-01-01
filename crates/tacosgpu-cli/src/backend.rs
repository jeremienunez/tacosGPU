//! What computes the tokens of a command: the setting `backend`.
//!
//! This program computes on the processor and depends on no other crate. A graphics card
//! asked of it is refused by the name of the setting, before any file is opened: the
//! processor never stands in for the card in silence.
use crate::command::Stop;
use crate::defaults::Settings;

const NO_CARD: &str = "--backend: this program computes on the processor alone (cpu); \
                       it is built without a graphics card";

/// Refuse what this program does not have.
pub(crate) fn hold(settings: &Settings<'_>) -> Result<(), Stop> {
    match settings.word("backend") {
        Some("cpu") => Ok(()),
        _ => Err(Stop::Refused(NO_CARD.into())),
    }
}
