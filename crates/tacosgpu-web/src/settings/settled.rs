//! The settings of a model under what its file declares.
use super::Settings;
use crate::Refusal;
use tacosgpu_core::{Limits, Resolved, Value};
use tacosgpu_gpu::Setting;

/// What holds for a model that is open: each setting has the value of the page, the one of the
/// file, or none.
#[derive(Debug, Clone)]
pub struct Settled {
    pub(super) resolved: Resolved<'static>,
    /// Those of the plan of a card, as they were written.
    pub(super) plan: Vec<(Setting, String)>,
    limits: Limits,
}

impl Settled {
    /// Refused by its name: a setting that the model wants and that nobody gives, or a count
    /// outside what the file allows. Nothing is corrected.
    pub(super) fn of(
        given: Settings,
        model: &'static str,
        limits: Limits,
    ) -> Result<Self, Refusal> {
        let Settings { mut table, plan } = given;
        table.set("model", Value::Text(model))?;
        let resolved = table.resolve(&limits)?;
        Ok(Self { resolved, plan, limits })
    }

    /// Whether a text goes on past its end.
    pub fn ignores_end(&self) -> bool {
        self.resolved.switch("ignore-end-of-text")
    }

    /// The places of the text, prompt and answer.
    pub fn context(&self) -> u64 {
        self.resolved.count("context").unwrap_or(self.limits.context)
    }
}
