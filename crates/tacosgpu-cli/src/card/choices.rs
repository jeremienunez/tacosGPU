//! The choices of a plan, from the settings of a command. The whole model is on the card: that
//! is what the word `gpu` asks for.
use crate::command::{Options, Stop};
use crate::hybrid;
use tacosgpu_core::{KvStorage, Resolved};
use tacosgpu_gpu::{Choices, Home, Setting};

/// What the settings of the engine do not hold yet, and that a plan asks for: one `name=value`
/// a line, the defaults of this command line on a card.
const CONFIG: &str = include_str!("../../card.settings");

/// The choices of a model of `blocks` blocks.
pub(super) fn of(resolved: &Resolved<'_>, blocks: usize) -> Result<Choices, Stop> {
    let options = Options::of(resolved);
    Ok(Choices {
        context: options.context as u64,
        steps: count(Setting::STEPS)?,
        batch: None,
        activation: hybrid::activation(resolved)?,
        // The one format that the kernels have.
        kv_format: KvStorage::F32,
        kv_home: Home::Card,
        homes: vec![Home::Card; blocks],
        budget: options.budget.map(|bytes| bytes as u64),
        lanes: count(Setting::LANES)?,
        separate: false,
        timed: false,
    })
}

/// The count that the configuration gives. A line that is missing is a fault of the program, not
/// of the command.
fn count(setting: Setting) -> Result<u64, Stop> {
    let mut written = CONFIG.lines().filter_map(|line| line.split_once('='));
    let value = written.find(|(name, _)| *name == setting.name);
    let value = value.and_then(|(_, value)| value.parse().ok());
    value.ok_or_else(|| Stop::Failed(format!("card.settings: no count for {}", setting.name)))
}

#[cfg(test)]
mod tests {
    use super::{count, CONFIG};
    use tacosgpu_gpu::Setting;

    #[test]
    fn the_configuration_has_one_line_for_each_count_of_a_plan() {
        for setting in [Setting::STEPS, Setting::LANES] {
            assert!(count(setting).is_ok_and(|value| value > 0), "{}", setting.name);
        }
        assert_eq!(CONFIG.lines().count(), 2);
        assert!(count(Setting::CONTEXT).is_err());
    }
}
