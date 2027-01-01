//! What the page gives for a model, before its file is read.
use super::lines::{count, lines, switch, OFF, ON};
use super::{refused, Settled};
use crate::Refusal;
use tacosgpu_core::{setting, Limits, Request, SettingKind, SettingRefusal, Value};
use tacosgpu_gpu::Setting;

/// What computes the tokens of a model: it says which settings mean something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// The processor, which runs the 1.7B model.
    Processor,
    /// A graphics card, which follows a plan.
    Card,
}

impl Backend {
    /// The settings of the table of the engine that it reads for a model.
    pub(super) const fn table(self) -> &'static [&'static str] {
        match self {
            Self::Processor => &["context", "kv-format"],
            Self::Card => {
                &["context", "ignore-end-of-text", "activation", "activation-group", "kv-format"]
            }
        }
    }

    /// Those that only the plan of a card has.
    pub(super) fn plan(self, name: &str) -> Option<Setting> {
        let known = Setting::ALL.into_iter().find(|one| one.name == name);
        known.filter(|_| self == Self::Card)
    }
}

/// The settings that the page gives for a model, by their names. It knows them alone: the file
/// says later which values it takes.
#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub(super) table: Request<'static>,
    /// Those of the plan of a card, as they were written.
    pub(super) plan: Vec<(Setting, String)>,
}

impl Settings {
    /// Read the lines `name=value` of the page. Refused by its name: a setting that `backend`
    /// does not read, one that is given twice, or a value of another kind.
    pub fn read(bytes: &[u8], backend: Backend) -> Result<Self, Refusal> {
        let mut read = Self::default();
        for (name, text) in lines(bytes)? {
            match (setting(name), backend.plan(name)) {
                (Some(known), _) if backend.table().contains(&known.name) => {
                    read.table.set(known.name, value(known, text)?)?;
                }
                (None, Some(known)) => read.keep(known, text)?,
                (known, _) => return Err(unread(known.map(|known| known.name))),
            }
        }
        Ok(read)
    }

    fn keep(&mut self, known: Setting, text: &str) -> Result<(), Refusal> {
        let name = known.name;
        if self.plan.iter().any(|(given, _)| given.name == name) {
            return Err(SettingRefusal::Repeated { name }.into());
        }
        self.plan.push((known, text.to_owned()));
        Ok(())
    }

    /// What holds for the file `model`, which allows `limits`.
    pub fn settle(self, model: &'static str, limits: Limits) -> Result<Settled, Refusal> {
        Settled::of(self, model, limits)
    }
}

/// Read a value as the table of the engine writes its kind.
fn value(known: &tacosgpu_core::Setting, text: &str) -> Result<Value<'static>, Refusal> {
    let name = known.name;
    Ok(match known.kind {
        SettingKind::Switch => {
            let says = || refused(Some(name), format!("{name}: expected {ON}|{OFF}"));
            Value::Switch(switch(text).ok_or_else(says)?)
        }
        SettingKind::Count => Value::Count(count(text).ok_or(SettingRefusal::NotOfKind { name })?),
        SettingKind::Choice(offered) => {
            let word = offered.iter().copied().find(|word| *word == text);
            Value::Text(word.ok_or(SettingRefusal::NotOffered { name, offered })?)
        }
        SettingKind::Text => return Err(unread(Some(name))),
    })
}

/// A setting that has no meaning there.
fn unread(setting: Option<&'static str>) -> Refusal {
    match setting {
        Some(name) => refused(setting, format!("{name} is not given for this model")),
        None => refused(None, "a setting that the engine does not have"),
    }
}
