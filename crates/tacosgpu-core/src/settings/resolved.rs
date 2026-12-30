//! The settings of a request once it is accepted.
use super::kinds::{Setting, Value};
use super::table::{position, standing_value, SETTINGS, SETTINGS_LEN};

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
    /// The values of an accepted request; a setting that it did not give takes
    /// its standing value, or stays absent.
    pub(super) fn of(mut values: [Option<Value<'a>>; SETTINGS_LEN]) -> Self {
        let given = values.map(|value| value.is_some());
        for (value, setting) in values.iter_mut().zip(&SETTINGS) {
            if value.is_none() {
                *value = standing_value(setting.standing);
            }
        }
        Self { values, given }
    }

    /// Count of a setting, if given or standing.
    pub fn count(&self, name: &str) -> Option<u64> {
        let index = position(name)?;
        match self.at(index)? {
            Value::Count(count) => Some(count),
            _ => None,
        }
    }
    /// Switch of a setting; false when absent or off.
    pub fn switch(&self, name: &str) -> bool {
        let Some(index) = position(name) else {
            return false;
        };
        matches!(self.at(index), Some(Value::Switch(true)))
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

    /// Whether the request gave this setting: if not, its value is the
    /// standing one of the table, or it is absent.
    pub fn given(&self, name: &str) -> bool {
        position(name).and_then(|index| self.given.get(index).copied()).unwrap_or(false)
    }
}
