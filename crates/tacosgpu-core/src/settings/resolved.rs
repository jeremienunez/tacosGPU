//! The settings of a request once it is accepted.
use super::kinds::{Setting, Value};
use super::table::{position, SETTINGS, SETTINGS_LEN};

/// Settings after resolution, by place in `SETTINGS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolved<'a> {
    values: [Option<Value<'a>>; SETTINGS_LEN],
    given: [bool; SETTINGS_LEN],
}
impl<'a> Resolved<'a> {
    fn at(&self, index: usize) -> Option<Value<'a>> {
        self.values.get(index).copied().flatten()
    }
    /// The values of an accepted request, and which of them it gave.
    pub(super) fn of(
        values: [Option<Value<'a>>; SETTINGS_LEN],
        given: [bool; SETTINGS_LEN],
    ) -> Self {
        Self { values, given }
    }

    /// Count of a setting, if it has one.
    pub fn count(&self, name: &str) -> Option<u64> {
        let index = position(name)?;
        match self.at(index)? {
            Value::Count(count) => Some(count),
            _ => None,
        }
    }
    /// Switch of a setting; false when absent or off.
    pub fn switch(&self, name: &str) -> bool {
        self.switched(name) == Some(true)
    }
    /// Switch of a setting that may be absent: nobody chose, and something
    /// else decides.
    pub fn switched(&self, name: &str) -> Option<bool> {
        match self.at(position(name)?)? {
            Value::Switch(on) => Some(on),
            _ => None,
        }
    }
    /// Text or choice of a setting.
    pub fn text(&self, name: &str) -> Option<&'a str> {
        let index = position(name)?;
        match self.at(index)? {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }
    /// Each setting, in table order, with its value (`None`: absent).
    pub fn each(&self) -> impl Iterator<Item = (&'static Setting, Option<Value<'a>>)> + '_ {
        SETTINGS.iter().enumerate().map(move |(index, setting)| (setting, self.at(index)))
    }

    /// Whether the request gave this setting: if not, its value is what the
    /// table says to hold then, or it is absent.
    pub fn given(&self, name: &str) -> bool {
        position(name).and_then(|index| self.given.get(index).copied()).unwrap_or(false)
    }
}
