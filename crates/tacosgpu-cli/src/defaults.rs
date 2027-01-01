//! What answers for a setting that a command does not give. `default.settings` is the
//! one place where a default is written, for what no model file says: one `name=value`
//! a line, read as `--set` reads it, and joined to the program when it is built.
use crate::arguments::Asked;
use crate::command::Stop;
use std::path::Path;
use tacosgpu_core::{Limits, Request, Resolved, SettingRefusal, Value, SETTINGS};

const CONFIG: &str = include_str!("../default.settings");

/// The settings of one command: what it gives, then what the default configuration
/// gives of the rest.
pub(crate) struct Settings<'a> {
    asked: Asked<'a>,
    whole: Request<'a>,
}

impl<'a> Settings<'a> {
    /// The settings `left` out are not those of the model file of this command: the
    /// default configuration does not answer for them.
    pub(crate) fn of(asked: Asked<'a>, left: &[&str]) -> Result<Self, Stop> {
        let (config, mut whole) = (read(CONFIG)?.request, asked.request);
        for name in SETTINGS.iter().map(|setting| setting.name) {
            let wanted = whole.value(name).is_none() && !left.contains(&name);
            if let (true, Some(value)) = (wanted, config.value(name)) {
                whole.set(name, value)?;
            }
        }
        Ok(Self { asked, whole })
    }

    /// Every setting with its value under these limits, or the first refusal.
    pub(crate) fn under(&self, limits: &Limits) -> Result<Resolved<'a>, SettingRefusal> {
        self.whole.resolve(limits)
    }

    /// Whether the command itself gives this setting.
    pub(crate) fn given(&self, name: &str) -> bool {
        self.asked.request.value(name).is_some()
    }

    /// The path that the command gives for a setting that takes one.
    pub(crate) fn path(&self, name: &str) -> Option<&Path> {
        self.asked.path(name)
    }
}

/// The word that holds for a setting that takes one: the command gives it, or the default
/// configuration does.
pub(crate) fn word<'a>(asked: &Asked<'a>, name: &str) -> Result<Option<&'a str>, Stop> {
    let given = asked.request.value(name).or(read(CONFIG)?.request.value(name));
    Ok(given.and_then(|value| match value {
        Value::Text(word) => Some(word),
        _ => None,
    }))
}

/// The settings that a configuration gives. A line that the table does not take is a
/// fault of the program, not of the command: the tests read the lines that it holds.
fn read(config: &str) -> Result<Asked<'_>, Stop> {
    let mut read = Asked::default();
    for line in config.lines() {
        read.set(Some(line)).map_err(|stop| match stop {
            Stop::Refused(reason) => Stop::Failed(format!("default.settings: {reason}")),
            stop => stop,
        })?;
    }
    Ok(read)
}

#[cfg(test)]
mod tests {
    use super::{read, Stop, CONFIG};

    #[test]
    fn a_line_that_the_table_does_not_take_fails_and_says_why() {
        for (config, reason) in [
            ("frobnicate=1", "--set: unknown setting"),
            ("activation", "--set activation: expected activation=VALUE"),
            ("activation=", "--activation: expected float|int8"),
            ("activation=half", "--activation: expected float|int8"),
            ("activation-group=wide", "--activation-group: expected an unsigned decimal integer"),
            ("activation=int8\nactivation=float", "--activation: repeated argument"),
            ("activation=int8\n\nthreads=1", "--set: unknown setting"),
            ("# a comment", "--set: unknown setting"),
        ] {
            let Err(Stop::Failed(found)) = read(config) else { panic!("{config:?} is taken") };
            assert_eq!(found, format!("default.settings: {reason}"), "{config:?}");
        }
        assert!(read(CONFIG).is_ok() && read("").is_ok());
    }
}
