//! Read the options into a request for settings. Nothing is opened here: the
//! table of the settings of the engine says what each option takes, and
//! `--set name=value` gives any of them by its name.
use crate::command::Stop;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use tacosgpu_core::{setting, Request, SettingKind, SettingRefusal, Value};

/// What stands for a value that is not UTF-8: a path keeps its bytes beside
/// the request, and nothing else takes it.
const OPAQUE: &str = "?";
/// The option that gives a setting by its name, and how it writes a switch.
const SET: &str = "--set";
const ON: &str = "on";
const OFF: &str = "off";

/// The options of one command: the request, and each path as it was given.
pub struct Asked<'a> {
    pub request: Request<'a>,
    paths: Vec<(&'static str, &'a OsStr)>,
}

impl<'a> Asked<'a> {
    /// The path given for a setting that takes one.
    pub fn path(&self, name: &str) -> Option<&Path> {
        self.paths.iter().find(|(given, _)| *given == name).map(|(_, path)| Path::new(path))
    }

    /// One setting written `name=value`: what its option takes, `on` or `off`
    /// for a switch. A refusal quotes nothing of what was written: a name that
    /// the table does not hold is refused under `--set` itself. A path that is
    /// not UTF-8 is given by its option.
    fn set(&mut self, written: Option<&'a str>) -> Result<(), Stop> {
        let written = written.ok_or_else(|| refused("--set: expected NAME=VALUE".into()))?;
        let (name, value) = match written.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (written, None),
        };
        let found = setting(name).ok_or_else(|| refused("--set: unknown setting".into()))?;
        let name = found.name;
        let value = value.ok_or_else(|| refused(format!("--set {name}: expected {name}=VALUE")))?;
        match found.kind {
            SettingKind::Switch if value == ON => self.request.give(name, None)?,
            SettingKind::Switch if value == OFF => self.request.set(name, Value::Switch(false))?,
            SettingKind::Switch => {
                return Err(refused(format!("--set {name}: expected {ON}|{OFF}")));
            }
            SettingKind::Text => {
                let path = Some(value).filter(|path| !path.is_empty() && !path.starts_with('-'));
                self.request.give(name, path)?;
                self.paths.extend(path.map(|path| (name, OsStr::new(path))));
            }
            SettingKind::Count | SettingKind::Choice(_) => self.request.give(name, Some(value))?,
        }
        Ok(())
    }
}

fn refused(reason: String) -> Stop {
    Stop::Refused(reason)
}

/// Each option, in the order given. A standalone help flag has no request.
pub fn parse(args: &[OsString]) -> Result<Option<Asked<'_>>, Stop> {
    if let [only] = args {
        if matches!(only.to_str(), Some("--help" | "-h")) {
            return Ok(None);
        }
    }
    let mut asked = Asked { request: Request::new(), paths: Vec::new() };
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        if flag.to_str() == Some(SET) {
            asked.set(rest.next().and_then(|written| written.to_str()))?;
            continue;
        }
        let name = flag.to_str().and_then(|flag| flag.strip_prefix("--"));
        let found = name.and_then(setting).ok_or(SettingRefusal::Unknown)?;
        match found.kind {
            SettingKind::Switch => asked.request.give(found.name, None)?,
            SettingKind::Text => {
                let path = rest
                    .next()
                    .filter(|path| !path.is_empty() && !path.as_encoded_bytes().starts_with(b"-"));
                let written = path.map(|path| path.to_str().unwrap_or(OPAQUE));
                asked.request.give(found.name, written)?;
                asked.paths.extend(path.map(|path| (found.name, path.as_os_str())));
            }
            SettingKind::Count | SettingKind::Choice(_) => {
                let written = rest.next().map(|value| value.to_str().unwrap_or(OPAQUE));
                asked.request.give(found.name, written)?;
            }
        }
    }
    Ok(Some(asked))
}
