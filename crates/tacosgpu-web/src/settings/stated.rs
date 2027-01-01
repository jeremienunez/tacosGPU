//! The settings that hold for a model, as they are told to whoever keeps a result. The words are
//! those of the command line: docs/CLI.md.
use super::lines::{OFF, ON};
use super::{Backend, Settled};
use tacosgpu_core::{setting, Standing, Value};
use tacosgpu_gpu::Setting;

/// The setting that each request gives for itself.
const QUOTA: &str = "max-new-tokens";
/// The page gave it, or nobody did.
const GIVEN: &str = "given";
const ABSENT: &str = "absent";

/// One setting: where its value comes from, and that value as the page writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stated {
    /// Its name.
    pub name: &'static str,
    /// `given` by the page, or by the `file`, or by the `context` of the model, or `absent`.
    pub origin: &'static str,
    /// None when nobody gives one.
    pub value: Option<String>,
}

impl Stated {
    /// The same setting, given by the page.
    pub(crate) fn given(&self, count: u64) -> Self {
        Self { name: self.name, origin: GIVEN, value: Some(count.to_string()) }
    }
}

impl Settled {
    /// Those that `backend` reads for a model, in the order of the tables.
    pub fn stated(&self, backend: Backend) -> Vec<Stated> {
        let table = backend.table().iter().map(|name| self.held(name));
        let plan = Setting::ALL.into_iter().filter(|known| setting(known.name).is_none());
        let plan = plan.filter(|known| backend.plan(known.name).is_some()).map(|known| {
            let (given, name) = (self.written(known), known.name);
            // A switch that nobody gives is off, as in the table of the engine.
            let off = [Setting::SEPARATE, Setting::TIMED].contains(&known).then_some(OFF);
            let origin = if given.is_some() { GIVEN } else { ABSENT };
            Stated { name, origin, value: given.or(off).map(str::to_owned) }
        });
        table.chain(plan).collect()
    }

    /// The quota of a request that gives none.
    pub fn quota(&self) -> Stated {
        self.held(QUOTA)
    }

    /// What the table of the engine holds for one of its settings.
    fn held(&self, name: &'static str) -> Stated {
        let value = self.resolved.each().find(|(known, _)| known.name == name);
        let (standing, value) = value.map_or((None, None), |(known, v)| (Some(known.standing), v));
        let origin = match (standing, value) {
            _ if self.resolved.given(name) => GIVEN,
            (Some(Standing::File), Some(_)) => "file",
            (Some(Standing::Context), Some(_)) => "context",
            _ => ABSENT,
        };
        let value = value.map(|value| match value {
            Value::Switch(on) => (if on { ON } else { OFF }).to_owned(),
            Value::Count(count) => count.to_string(),
            Value::Text(text) => text.to_owned(),
        });
        Stated { name, origin, value }
    }
}
