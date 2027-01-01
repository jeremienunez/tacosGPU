//! What the settings may ask of a file together, the same on the processor and on a card.
use crate::command::Stop;
use crate::defaults::Settings;
use crate::Result;
use tacosgpu_core::{Activation, ChatTemplate, Gguf, Resolved};

const CLOSED: &str = "--chat: the chat template of this file is not proven against the \
                      reference; plain text stays available";
const NO_THINKING: &str = "--think: the chat template of this model has no thinking";
const GROUP_ALONE: &str = "--activation-group requires --activation int8";
const INT8: &str = "int8";

/// Refuse the thinking that is asked of a model whose template has none.
pub(crate) fn may_think(thinks: bool) -> std::result::Result<(), Stop> {
    match thinks {
        true => Ok(()),
        false => Err(Stop::Refused(NO_THINKING.into())),
    }
}

/// Refuse what the file, or the settings together, cannot do: a conversation in a template that
/// is not proven, a thinking that the template does not have, a group without the rule that has
/// groups.
pub(crate) fn held(
    settings: &Settings<'_>,
    resolved: &Resolved<'_>,
    gguf: &Gguf<'_, '_>,
) -> std::result::Result<(), Stop> {
    if resolved.switch("chat") {
        let template = ChatTemplate::read(gguf).map_err(|_| Stop::Refused(CLOSED.into()))?;
        if resolved.switch("think") {
            may_think(template.thinks())?;
        }
    }
    if settings.given("activation-group") && resolved.text("activation") != Some(INT8) {
        return Err(Stop::Refused(GROUP_ALONE.into()));
    }
    Ok(())
}

/// The rule that the settings ask for.
pub(crate) fn activation(resolved: &Resolved<'_>) -> Result<Activation> {
    if resolved.text("activation") != Some(INT8) {
        return Ok(Activation::Float);
    }
    let group = resolved.count("activation-group").and_then(|group| usize::try_from(group).ok());
    Ok(Activation::Int8 { group: group.ok_or("no activation group")? })
}
