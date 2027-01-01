//! What computes the tokens of a command: the setting `backend`.
//!
//! The usual program computes on the processor and depends on no crate from elsewhere. A
//! graphics card asked of it is refused by the name of the setting, before any file is opened:
//! the processor never stands in for the card in silence.
use crate::arguments::Asked;
use crate::command::Stop;
use crate::defaults;

const NO_CARD: &str = "--backend: this program computes on the processor alone (cpu); \
                       it is built without a graphics card";

/// Whether a command asks for a graphics card, itself or by the default configuration.
pub(crate) fn is_card(asked: &Asked<'_>) -> Result<bool, Stop> {
    Ok(defaults::word(asked, "backend")? == Some("gpu"))
}

/// What a program without a graphics card says when one is asked of it.
pub(crate) fn no_card() -> Stop {
    Stop::Refused(NO_CARD.into())
}
