//! The settings of a request, written for whoever keeps its result.
use crate::{arguments::Asked, Result};
use std::io::Write;
use tacosgpu_core::{Resolved, Value};

/// The name of the setting whose value the engine may choose.
const THREADS: &str = "threads";

/// One line for each setting of the table, in its order: `setting`, the name,
/// where the value comes from (`given`, `default` or `absent`), then the
/// value. A path is written as it was given. `threads` is the count that the
/// request runs on, also when the engine chose it.
pub(crate) fn write(
    log: &mut impl Write,
    resolved: &Resolved<'_>,
    asked: &Asked<'_>,
    threads: usize,
) -> Result<()> {
    for (setting, value) in resolved.each() {
        let name = setting.name;
        let origin = match (resolved.given(name), value) {
            (true, _) => "given",
            (false, None) if name != THREADS => "absent",
            (false, _) => "default",
        };
        let written = match (value, asked.path(name)) {
            _ if name == THREADS => threads.to_string(),
            (_, Some(path)) => path.display().to_string(),
            (Some(Value::Switch(on)), _) => String::from(if on { "on" } else { "off" }),
            (Some(Value::Count(count)), _) => count.to_string(),
            (Some(Value::Text(text)), _) => text.to_owned(),
            (None, _) => String::from("-"),
        };
        writeln!(log, "setting {name} {origin} {written}").map_err(|_| "cannot trace settings")?;
    }
    Ok(())
}

/// What a generation adds when helpers did not all start: `setting threads
/// started <count>`, the threads that compute, the caller included. Nothing is
/// written when every thread that the request was settled on started.
pub(crate) fn started(log: &mut impl Write, settled: usize, started: usize) -> Result<()> {
    if started == settled {
        return Ok(());
    }
    writeln!(log, "setting {THREADS} started {started}").map_err(|_| "cannot trace settings")
}

#[cfg(test)]
mod tests {
    /// The threads that a request was settled on, and fewer that started.
    const SETTLED: usize = 4;
    const FEWER: usize = 2;

    #[test]
    fn fewer_threads_than_settled_are_written_and_only_then() {
        let mut log = Vec::new();
        super::started(&mut log, SETTLED, SETTLED).unwrap();
        assert_eq!(log, b"");
        super::started(&mut log, SETTLED, FEWER).unwrap();
        assert_eq!(log, b"setting threads started 2\n");
    }
}
