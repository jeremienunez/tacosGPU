//! The one table of the settings of the engine, and what its settings forbid or
//! need of one another.
use super::kinds::{Bound, Setting, SettingKind, Standing, Value};

/// The number of settings in the table.
pub const SETTINGS_LEN: usize = 14;
/// The name of `max-new-tokens`.
pub(super) const MAX_NEW_TOKENS: &str = "max-new-tokens";
/// The name of `memory-plan`.
pub(super) const MEMORY_PLAN: &str = "memory-plan";
/// Build one table row.
const fn row(
    name: &'static str,
    kind: SettingKind,
    standing: Standing,
    low: Bound,
    high: Bound,
    offered: &'static [u64],
    says: &'static str,
) -> Setting {
    Setting { name, kind, standing, low, high, offered, says }
}
/// Every setting of the engine, in table order.
pub static SETTINGS: [Setting; SETTINGS_LEN] = [
    row(
        "model",
        SettingKind::Text,
        Standing::Required,
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "Path of an admitted model file.",
    ),
    row(
        "context",
        SettingKind::Count,
        Standing::Required,
        Bound::Fixed(1),
        Bound::Context,
        &[512, 1024, 2048, 4096, 8192],
        "Prompt and output capacity.",
    ),
    row(
        "max-new-tokens",
        SettingKind::Count,
        Standing::Required,
        Bound::Fixed(0),
        Bound::Machine,
        &[16, 64, 256],
        "Output token quota.",
    ),
    row(
        "threads",
        SettingKind::Count,
        Standing::Absent,
        Bound::Fixed(1),
        Bound::Threads,
        &[1, 2, 4],
        "CPU threads, the caller included.",
    ),
    row(
        "memory-budget-bytes",
        SettingKind::Count,
        Standing::Absent,
        Bound::Fixed(0),
        Bound::Machine,
        &[],
        "Buffer budget checked before reading weights.",
    ),
    row(
        "chat",
        SettingKind::Switch,
        Standing::Off,
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "Format one user message and optional system message.",
    ),
    row(
        "system-file",
        SettingKind::Text,
        Standing::Absent,
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "System message file for chat.",
    ),
    row(
        "trace-ids",
        SettingKind::Switch,
        Standing::Off,
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "Report generated token IDs before the stop reason.",
    ),
    row(
        "memory-plan",
        SettingKind::Switch,
        Standing::Off,
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "Print the memory plan as JSON.",
    ),
    row(
        "trace-settings",
        SettingKind::Switch,
        Standing::Off,
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "Report each setting, its value and where it comes from.",
    ),
    row(
        "ignore-end-of-text",
        SettingKind::Switch,
        Standing::Off,
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "Go on after an end-of-text token, which is then given as any other.",
    ),
    row(
        "prompt-ids",
        SettingKind::Switch,
        Standing::Off,
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "Read the prompt as token IDs separated by white space or commas.",
    ),
    row(
        "activation",
        SettingKind::Choice(&["float", "int8"]),
        Standing::Choice("float"),
        Bound::Fixed(0),
        Bound::Fixed(0),
        &[],
        "Activation rule of a hybrid model: what a rotated table receives.",
    ),
    row(
        "activation-group",
        SettingKind::Count,
        Standing::Count(32),
        Bound::Fixed(1),
        Bound::Width,
        &[32],
        "Values of a group of the rule int8.",
    ),
];
/// Pairs of settings that cannot be given together.
pub static CONTRADICTIONS: [(&str, &str); 6] = [
    (MEMORY_PLAN, "chat"),
    (MEMORY_PLAN, "trace-ids"),
    (MEMORY_PLAN, MAX_NEW_TOKENS),
    (MEMORY_PLAN, "ignore-end-of-text"),
    (MEMORY_PLAN, "prompt-ids"),
    ("prompt-ids", "chat"),
];
/// Pairs (setting, the setting it needs).
pub static REQUIREMENTS: [(&str, &str); 1] = [("system-file", "chat")];
/// Find a setting by name.
pub fn setting(name: &str) -> Option<&'static Setting> {
    SETTINGS.iter().find(|setting| setting.name == name)
}
/// Find the place of a setting by name.
pub(super) fn position(name: &str) -> Option<usize> {
    SETTINGS.iter().position(|setting| setting.name == name)
}
/// The value that a standing gives when the setting is not given.
pub(super) fn standing_value<'a>(standing: Standing) -> Option<Value<'a>> {
    match standing {
        Standing::Off => Some(Value::Switch(false)),
        Standing::Count(count) => Some(Value::Count(count)),
        Standing::Choice(text) => Some(Value::Text(text)),
        Standing::Required | Standing::Absent => None,
    }
}
