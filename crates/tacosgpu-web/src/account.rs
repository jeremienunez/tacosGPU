//! What the module says to its page of an end, in JSON. It holds neither a prompt nor the name of
//! a file.
use super::served::Asked;
use super::settings::{home, Backend, Settled, Stated};
use super::{Refusal, Stop};
use std::fmt::Write;
use tacosgpu_gpu::{Home, Tally};

/// What held for a model while it answered: its settings, who gave each one, and where each of
/// its blocks is computed.
pub struct Account {
    settings: Vec<Stated>,
    /// The quota that holds when a request gives none.
    quota: Stated,
    blocks: Vec<Home>,
    card: Option<OfCard>,
}

/// What a card holds for the model, and what the last request asked of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfCard {
    /// The bytes of its buffers once the request ended: the keys and values follow the text.
    pub bytes: u64,
    /// What they would be for the whole context.
    pub whole: u64,
    /// The most tokens of a prompt that are read together: 1 when each goes alone.
    pub batch: u64,
    /// The setting that brought it under the batch of the settings, when one did.
    pub batch_held_by: Option<&'static str>,
    /// What it was asked to compute.
    pub tally: Tally,
}

impl Account {
    /// The account of a model whose blocks have these homes.
    pub fn of(backend: Backend, settled: &Settled, homes: &[Home]) -> Self {
        let (settings, quota) = (settled.stated(backend), settled.quota());
        Self { settings, quota, blocks: homes.to_vec(), card: None }
    }

    /// Keep what the last request asked of the card.
    pub fn asked(&mut self, card: OfCard) {
        self.card = Some(card);
    }

    /// The account of a request, whatever its end: the settings, the homes, the card when there is
    /// one, then `stop`, or what `refused` says.
    pub fn ended(&self, asked: &Asked<'_>, end: &Result<Stop, Refusal>) -> String {
        let quota = asked.quota.map(|quota| self.quota.given(quota));
        let settings = self.settings.iter().chain([quota.as_ref().unwrap_or(&self.quota)]);
        let settings: Vec<String> = settings.map(stated).collect();
        let blocks: Vec<String> = self.blocks.iter().map(|&one| quoted(home(one))).collect();
        let end = match end {
            Ok(stop) => format!(r#""stop":{}"#, quoted(stop.name())),
            Err(refusal) => fields(refusal),
        };
        let (settings, blocks) = (settings.join(","), blocks.join(","));
        let card = self.card.as_ref().map_or_else(String::new, of_card);
        format!(r#"{{"settings":[{settings}],"blocks":[{blocks}],{card}{end}}}"#)
    }
}

impl Stop {
    /// Its name in the page.
    pub fn name(self) -> &'static str {
        match self {
            Self::Limit => "limit",
            Self::Eos => "eos",
            Self::Memory => "memory",
            Self::Context => "context",
        }
    }
}

/// A refusal: its kind, the setting to change when one is the cause, and the reason.
pub fn refused(refusal: &Refusal) -> String {
    format!("{{{}}}", fields(refusal))
}

fn fields(refusal: &Refusal) -> String {
    let setting = refusal.setting.map_or_else(none, quoted);
    let (code, says) = (quoted(refusal.code.name()), quoted(&refusal.says));
    format!(r#""code":{code},"setting":{setting},"says":{says}"#)
}

fn of_card(card: &OfCard) -> String {
    let OfCard { bytes, whole, batch, batch_held_by, tally } = card;
    let Tally { tokens, chosen, calls, batches, submissions, read_back } = tally;
    let held_by = batch_held_by.map_or_else(none, quoted);
    format!(
        r#""card":{{"bytes":{bytes},"whole":{whole},"batch":{batch},"batchHeldBy":{held_by},"tokens":{tokens},"chosen":{chosen},"calls":{calls},"batches":{batches},"submissions":{submissions},"readBack":{read_back}}},"#
    )
}

fn stated(one: &Stated) -> String {
    let value = one.value.as_deref().map_or_else(none, quoted);
    let (name, origin) = (quoted(one.name), quoted(one.origin));
    format!(r#"{{"name":{name},"origin":{origin},"value":{value}}}"#)
}

fn none() -> String {
    "null".to_owned()
}

/// A text as JSON writes it.
fn quoted(text: &str) -> String {
    let mut written = String::from('"');
    for letter in text.chars() {
        match letter {
            '"' | '\\' => written.extend(['\\', letter]),
            // Writing in a text never fails.
            _ if letter.is_control() => drop(write!(written, "\\u{:04x}", u32::from(letter))),
            _ => written.push(letter),
        }
    }
    written.push('"');
    written
}
