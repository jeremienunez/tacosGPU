//! The choices of a plan on a card, as the page writes them. A word that the engine takes is one
//! line here, and is written nowhere else.
use super::lines::{count, switch, OFF, ON};
use super::{refused, Settled};
use crate::Refusal;
use tacosgpu_core::{Activation, KvStorage, SettingRefusal};
use tacosgpu_gpu::{Choices, Home, Setting};

/// The words of a setting, each with what it stands for.
type Words<T> = &'static [(&'static str, T)];

const HOMES: Words<Home> = &[
    ("card", Home::Card), // One line for each word.
    ("processor", Home::Processor),
];
/// What stands between the words of a list.
const NEXT: char = ',';

impl Settled {
    /// The choices of a plan for a model of `blocks` blocks. Refused by its name: a setting that
    /// the page does not give, unless the card answers for it, or a word that the engine has not.
    pub fn choices(&self, blocks: usize) -> Result<Choices, Refusal> {
        Ok(Choices {
            context: self.context(),
            steps: self.count(Setting::STEPS)?,
            batch: self.written(Setting::BATCH).map(|_| self.count(Setting::BATCH)).transpose()?,
            activation: self.activation()?,
            kv_format: self.kv_format()?,
            kv_home: word(Setting::KV_HOME, HOMES, self.given(Setting::KV_HOME)?)?,
            homes: self.homes(blocks)?,
            budget: self
                .written(Setting::BUDGET)
                .map(|_| self.count(Setting::BUDGET))
                .transpose()?,
            lanes: self.count(Setting::LANES)?,
            separate: self.switch(Setting::SEPARATE)?,
            timed: self.switch(Setting::TIMED)?,
        })
    }

    /// The format of the keys and values, by the words of the engine.
    pub(crate) fn kv_format(&self) -> Result<KvStorage, Refusal> {
        let format = self.resolved.text(Setting::KV_FORMAT.name).and_then(KvStorage::named);
        format.ok_or_else(|| missing(Setting::KV_FORMAT))
    }

    /// The processor of a module keeps the values as they are computed, and in no other format.
    pub(crate) fn keeps_exact(&self) -> Result<(), Refusal> {
        let (name, only) = (Setting::KV_FORMAT.name, KvStorage::F32);
        let says = || refused(Some(name), format!("{name}: the processor takes {}", only.name()));
        (self.kv_format()? == only).then_some(()).ok_or_else(says)
    }

    /// What the page wrote for a setting of the plan.
    pub(super) fn written(&self, setting: Setting) -> Option<&str> {
        let given = self.plan.iter().find(|(given, _)| *given == setting);
        given.map(|(_, text)| text.as_str())
    }

    fn given(&self, setting: Setting) -> Result<&str, Refusal> {
        self.written(setting).ok_or_else(|| missing(setting))
    }

    fn count(&self, setting: Setting) -> Result<u64, Refusal> {
        let says = || refused(Some(setting.name), format!("{}: expected a count", setting.name));
        count(self.given(setting)?).ok_or_else(says)
    }

    /// A switch is off until the page turns it on.
    fn switch(&self, setting: Setting) -> Result<bool, Refusal> {
        let name = setting.name;
        let says = || refused(Some(name), format!("{name}: expected {ON}|{OFF}"));
        self.written(setting).map_or(Ok(false), |text| switch(text).ok_or_else(says))
    }

    /// The rule of the tables, which the table of the engine reads.
    fn activation(&self) -> Result<Activation, Refusal> {
        match self.resolved.text(Setting::ACTIVATION.name) {
            None => Err(missing(Setting::ACTIVATION)),
            Some("int8") => {
                let group = self.resolved.count(Setting::ACTIVATION_GROUP.name);
                let group = group.ok_or_else(|| missing(Setting::ACTIVATION_GROUP))?;
                Ok(Activation::Int8 { group: usize::try_from(group).unwrap_or(usize::MAX) })
            }
            Some(_) => Ok(Activation::Float),
        }
    }

    /// One word for every block, or one for each of them in their order.
    fn homes(&self, blocks: usize) -> Result<Vec<Home>, Refusal> {
        let setting = Setting::PLACEMENT;
        let words = self.given(setting)?.split(NEXT).map(|text| word(setting, HOMES, text));
        let homes: Vec<Home> = words.collect::<Result<_, _>>()?;
        match homes[..] {
            [every] => Ok(vec![every; blocks]),
            _ if homes.len() == blocks => Ok(homes),
            _ => Err(refused(
                Some(setting.name),
                format!(
                    "{}: expected one word, or one for each of the {blocks} blocks",
                    setting.name
                ),
            )),
        }
    }
}

/// The word of a home, as the page writes it.
pub(crate) fn home(home: Home) -> &'static str {
    HOMES.iter().find(|(_, known)| *known == home).map_or("", |(word, _)| word)
}

/// What `text` stands for.
fn word<T: Copy>(setting: Setting, words: Words<T>, text: &str) -> Result<T, Refusal> {
    let found = words.iter().find(|(word, _)| *word == text);
    found.map(|(_, stands)| *stands).ok_or_else(|| {
        let known: Vec<&str> = words.iter().map(|(word, _)| *word).collect();
        refused(Some(setting.name), format!("{}: expected {}", setting.name, known.join("|")))
    })
}

fn missing(setting: Setting) -> Refusal {
    SettingRefusal::Missing { name: setting.name }.into()
}
