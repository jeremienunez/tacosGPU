//! What the settings of the table forbid or need of one another.
use super::table::MEMORY_PLAN;

/// Pairs of settings that cannot be given together.
pub static CONTRADICTIONS: [(&str, &str); 7] = [
    (MEMORY_PLAN, "chat"),
    (MEMORY_PLAN, "trace-ids"),
    (MEMORY_PLAN, "max-new-tokens"),
    (MEMORY_PLAN, "ignore-end-of-text"),
    (MEMORY_PLAN, "prompt-ids"),
    ("prompt-ids", "chat"),
    ("turns", "system-file"),
];
/// Pairs (setting, the setting it needs).
pub static REQUIREMENTS: [(&str, &str); 3] =
    [("system-file", "chat"), ("think", "chat"), ("turns", "chat")];
