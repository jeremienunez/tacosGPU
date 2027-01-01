//! What the module says to its page of an end, in JSON. It holds neither a prompt nor the name of
//! a file.
use super::served::Asked;
use super::settings::{home, Backend, Settled, Stated};
use super::{Refusal, Stop};
use std::fmt::Write;
use tacosgpu_gpu::Home;

/// What held for a model while it answered: its settings, who gave each one, and where each of
/// its blocks is computed.
pub struct Account {
    settings: Vec<Stated>,
    /// The quota that holds when a request gives none.
    quota: Stated,
    blocks: Vec<Home>,
}

impl Account {
    /// The account of a model whose blocks have these homes.
    pub fn of(backend: Backend, settled: &Settled, homes: &[Home]) -> Self {
        let (settings, quota) = (settled.stated(backend), settled.quota());
        Self { settings, quota, blocks: homes.to_vec() }
    }

    /// The account of a request, whatever its end: the settings, the homes, then `stop`, or what
    /// `refused` says.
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
        format!(r#"{{"settings":[{settings}],"blocks":[{blocks}],{end}}}"#)
    }
}

impl Stop {
    /// Its name in the page.
    pub fn name(self) -> &'static str {
        match self {
            Self::Limit => "limit",
            Self::Eos => "eos",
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
