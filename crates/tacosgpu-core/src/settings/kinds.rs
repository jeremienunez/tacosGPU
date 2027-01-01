//! What a setting is: its kind, its bounds, what holds when it is not given, and
//! the value that an entry gives it.

/// What the model and the machine allow. Nothing is read here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Prompt and output capacity.
    pub context: u64,
    /// Allowed thread count.
    pub threads: u64,
    /// Model width.
    pub width: u64,
    /// Machine limit.
    pub machine: u64,
    /// Whether the model is a hybrid one: it asks for settings that no other takes.
    pub hybrid: bool,
}
impl Limits {
    /// Every bound is `u64::MAX`: the model is not known yet.
    pub const fn unknown() -> Self {
        let none = u64::MAX;
        Self { context: none, threads: none, width: none, machine: none, hybrid: false }
    }
}
/// One value of a setting. `Text` also holds a choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value<'a> {
    /// A switch.
    Switch(bool),
    /// A count.
    Count(u64),
    /// Text or a choice.
    Text(&'a str),
}
/// What kind of value a setting takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKind {
    /// A switch, written without a value.
    Switch,
    /// An unsigned decimal count.
    Count,
    /// A file path: non-empty text not starting with `-`.
    Text,
    /// One of the listed texts.
    Choice(&'static [&'static str]),
}
/// Where a bound of a count comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    /// A fixed number.
    Fixed(u64),
    /// The model context capacity.
    Context,
    /// The allowed thread count.
    Threads,
    /// The model width.
    Width,
    /// The machine limit.
    Machine,
}
/// What holds when a setting is not given. No value is written here: the model file
/// answers, or the caller does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// The setting must be given.
    Required,
    /// The setting must be given for a hybrid model, which alone takes it.
    RequiredByHybrid,
    /// The length of context that the model file declares.
    File,
    /// The context of the request: the output goes to its end, or to the one of the text.
    Context,
    /// No value; the setting stays absent.
    Absent,
    /// A switch that is off.
    Off,
}
/// One setting of the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting {
    /// Lower-case words joined by `-`, without leading dashes.
    pub name: &'static str,
    /// The kind of value the setting takes.
    pub kind: SettingKind,
    /// What holds when the setting is not given.
    pub standing: Standing,
    /// Low bound of a count.
    pub low: Bound,
    /// High bound of a count.
    pub high: Bound,
    /// Values proposed for a count; empty otherwise.
    pub offered: &'static [u64],
    /// One line of help.
    pub says: &'static str,
}
impl Setting {
    /// The bounds of a count under these limits.
    pub fn bounds(&self, limits: &Limits) -> (u64, u64) {
        (bound_value(self.low, limits), bound_value(self.high, limits))
    }
    /// The offered values that these limits allow.
    pub fn offered_within<'s>(&'s self, limits: &'s Limits) -> impl Iterator<Item = u64> + 's {
        let (low, high) = self.bounds(limits);
        self.offered.iter().copied().filter(move |value| *value >= low && *value <= high)
    }
}
fn bound_value(bound: Bound, limits: &Limits) -> u64 {
    match bound {
        Bound::Fixed(value) => value,
        Bound::Context => limits.context,
        Bound::Threads => limits.threads,
        Bound::Width => limits.width,
        Bound::Machine => limits.machine,
    }
}
