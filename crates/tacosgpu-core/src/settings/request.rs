//! The settings that an entry asks for, and their resolution under the limits of
//! the model and of the machine.
use super::kinds::{Limits, Setting, SettingKind, Standing, Value};
use super::pairs::{CONTRADICTIONS, REQUIREMENTS};
use super::refusal::SettingRefusal;
use super::resolved::Resolved;
use super::table::{position, CONTEXT, MEMORY_PLAN, SETTINGS, SETTINGS_LEN};

/// A set of requested settings, by place in `SETTINGS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request<'a> {
    values: [Option<Value<'a>>; SETTINGS_LEN],
}
const DECIMAL_BASE: u64 = 10;
const ASCII_ZERO: u8 = b'0';
fn parse_count(text: &str) -> Option<u64> {
    if text.is_empty() {
        return None;
    }
    let mut value = 0_u64;
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(DECIMAL_BASE)?.checked_add(u64::from(byte - ASCII_ZERO))?;
    }
    Some(value)
}
fn offered_has(offered: &[&str], text: &str) -> bool {
    offered.contains(&text)
}
fn not_kind(name: &'static str) -> SettingRefusal {
    SettingRefusal::NotOfKind { name }
}
fn text_of<'b>(written: Option<&'b str>, name: &'static str) -> Result<&'b str, SettingRefusal> {
    written.ok_or(SettingRefusal::NoValue { name })
}
fn text_value<'b>(text: &'b str, name: &'static str) -> Result<Value<'b>, SettingRefusal> {
    if text.is_empty() || text.starts_with('-') {
        Err(not_kind(name))
    } else {
        Ok(Value::Text(text))
    }
}
fn choice_value<'b>(
    offered: &'static [&'static str],
    text: &'b str,
    name: &'static str,
) -> Result<Value<'b>, SettingRefusal> {
    if offered_has(offered, text) {
        Ok(Value::Text(text))
    } else {
        Err(SettingRefusal::NotOffered { name, offered })
    }
}
impl<'a> Request<'a> {
    /// An empty request.
    pub const fn new() -> Self {
        Self { values: [None; SETTINGS_LEN] }
    }
    fn at(&self, index: usize) -> Option<Value<'a>> {
        self.values.get(index).copied().flatten()
    }
    /// The value that the request gives to a setting, if it gives one.
    pub fn value(&self, name: &str) -> Option<Value<'a>> {
        self.at(position(name)?)
    }
    fn place(&self, name: &str) -> Result<(usize, &'static Setting), SettingRefusal> {
        let Some(index) = position(name) else {
            return Err(SettingRefusal::Unknown);
        };
        let Some(setting) = SETTINGS.get(index) else {
            return Err(SettingRefusal::Unknown);
        };
        if self.at(index).is_some() {
            return Err(SettingRefusal::Repeated { name: setting.name });
        }
        Ok((index, setting))
    }
    fn store(&mut self, index: usize, value: Value<'a>) {
        if let Some(slot) = self.values.get_mut(index) {
            *slot = Some(value);
        }
    }
    fn active(&self, name: &str) -> bool {
        let Some(index) = position(name) else {
            return false;
        };
        !matches!(self.at(index), None | Some(Value::Switch(false)))
    }
    /// Give a setting as an entry writes it: name and optional text.
    pub fn give(&mut self, name: &str, written: Option<&'a str>) -> Result<(), SettingRefusal> {
        let (index, setting) = self.place(name)?;
        let value = match setting.kind {
            SettingKind::Switch if written.is_some() => return Err(not_kind(setting.name)),
            SettingKind::Switch => Value::Switch(true),
            SettingKind::Count => {
                let text = text_of(written, setting.name)?;
                Value::Count(parse_count(text).ok_or_else(|| not_kind(setting.name))?)
            }
            SettingKind::Text => text_value(text_of(written, setting.name)?, setting.name)?,
            SettingKind::Choice(offered) => {
                choice_value(offered, text_of(written, setting.name)?, setting.name)?
            }
        };
        self.store(index, value);
        Ok(())
    }
    /// Give a setting as the API gives it, already typed.
    pub fn set(&mut self, name: &str, value: Value<'a>) -> Result<(), SettingRefusal> {
        let (index, setting) = self.place(name)?;
        let stored = match (setting.kind, value) {
            (SettingKind::Switch, Value::Switch(flag)) => Value::Switch(flag),
            (SettingKind::Count, Value::Count(count)) => Value::Count(count),
            (SettingKind::Text, Value::Text(text)) => text_value(text, setting.name)?,
            (SettingKind::Choice(offered), Value::Text(text)) => {
                choice_value(offered, text, setting.name)?
            }
            _ => return Err(not_kind(setting.name)),
        };
        self.store(index, stored);
        Ok(())
    }
    /// Every setting with its value, or the first refusal: two settings that
    /// cannot go together, then a setting without the one it needs, then,
    /// in the order of the table, a required setting that is absent or a
    /// count outside its bounds.
    ///
    /// A setting that is not given takes what the table says to hold then: the
    /// context that the model file declares, the output to its end. Until the
    /// file is read both are absent, and no number stands for them.
    ///
    /// An absent count whose two bounds are known is refused with them
    /// (`OutOfBounds`): they say what to give. Nothing is corrected.
    pub fn resolve(&self, limits: &Limits) -> Result<Resolved<'a>, SettingRefusal> {
        for &(first, second) in &CONTRADICTIONS {
            if self.active(first) && self.active(second) {
                return Err(SettingRefusal::Contradiction { first, second });
            }
        }
        for &(name, needs) in &REQUIREMENTS {
            if self.active(name) && !self.active(needs) {
                return Err(SettingRefusal::Requires { name, needs });
            }
        }
        let mut values = self.values;
        for (value, setting) in values.iter_mut().zip(&SETTINGS) {
            let name = setting.name;
            let (low, high) = setting.bounds(limits);
            *value = value.or_else(|| self.standing(setting, limits));
            match value {
                Some(Value::Count(count)) if !(low..=high).contains(count) => {
                    return Err(SettingRefusal::OutOfBounds { name, low, high });
                }
                None if required(setting, limits) => {
                    let bounded = matches!(setting.kind, SettingKind::Count) && high != u64::MAX;
                    return Err(match bounded {
                        true => SettingRefusal::OutOfBounds { name, low, high },
                        false => SettingRefusal::Missing { name },
                    });
                }
                _ => {}
            }
        }
        Ok(Resolved::of(values, self.values.map(|value| value.is_some())))
    }

    /// What holds for a setting that the request does not give.
    fn standing(&self, setting: &Setting, limits: &Limits) -> Option<Value<'a>> {
        match setting.standing {
            Standing::Off => Some(Value::Switch(false)),
            Standing::File => declared(limits),
            // A memory plan generates nothing.
            Standing::Context if self.active(MEMORY_PLAN) => None,
            Standing::Context => self.value(CONTEXT).or_else(|| declared(limits)),
            Standing::Required | Standing::RequiredByHybrid | Standing::Absent => None,
        }
    }
}

/// The length that the model file declares; none until the file is read.
fn declared(limits: &Limits) -> Option<Value<'static>> {
    (limits.context != u64::MAX).then_some(Value::Count(limits.context))
}

/// Whether the caller must give this setting under these limits.
fn required(setting: &Setting, limits: &Limits) -> bool {
    match setting.standing {
        Standing::Required => true,
        Standing::RequiredByHybrid => limits.hybrid,
        _ => false,
    }
}

impl<'a> Default for Request<'a> {
    fn default() -> Self {
        Self::new()
    }
}
