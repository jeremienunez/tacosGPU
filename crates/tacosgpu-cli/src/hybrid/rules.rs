//! What the settings may ask of a file together, the same on the processor and on a card.
use crate::command::Stop;
use crate::defaults::Settings;
use crate::Result;
use tacosgpu_core::{Activation, ChatTemplate, Gguf, Resolved};

const CLOSED: &str = "--chat: the chat template of this file is not proven against the \
                      reference; plain text stays available";
const GROUP_ALONE: &str = "--activation-group requires --activation int8";
const INT8: &str = "int8";

/// Refuse what the file, or the settings together, cannot do: a conversation in a template that
/// is not proven, a group without the rule that has groups.
pub(crate) fn held(
    settings: &Settings<'_>,
    resolved: &Resolved<'_>,
    gguf: &Gguf<'_, '_>,
) -> std::result::Result<(), Stop> {
    // A model that thinks stays closed until the command gives its thinking apart.
    let open = |gguf| ChatTemplate::read(gguf).is_ok_and(|template| !template.thinks());
    if resolved.switch("chat") && !open(gguf) {
        return Err(Stop::Refused(CLOSED.into()));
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
