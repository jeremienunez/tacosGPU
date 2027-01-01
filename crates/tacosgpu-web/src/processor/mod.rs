//! The 1.7B model on the processor.
//! - context counts and takes the rows of its context.
//! - generation runs the existing tokenizer, greedy session and text decoder.
mod context;
mod generation;

pub use context::Rows;

use super::file::{Admitted, File, DENSE};
use super::served::{Asked, Listener, Served};
use super::settings::{Backend, Settings};
use super::{Bonsai, Failure, Refusal, Stop};

/// The model that the processor computes, with the rows of its context.
pub struct Processor {
    /// The files that it takes.
    list: &'static [Admitted],
    settings: Settings,
    model: Option<(Bonsai, Rows)>,
}

impl Processor {
    /// It takes the files of `list` alone.
    pub fn admitting(list: &'static [Admitted]) -> Self {
        Self { list, settings: Settings::default(), model: None }
    }
}

impl Default for Processor {
    fn default() -> Self {
        Self::admitting(&[DENSE])
    }
}

impl Served for Processor {
    fn choose(&mut self, settings: &[u8]) -> Result<(), Refusal> {
        self.settings = Settings::read(settings, Backend::Processor)?;
        Ok(())
    }

    fn load(&mut self, file: &dyn File) -> Result<(), Refusal> {
        if self.model.is_some() {
            return Err(Failure::InvalidModel.into());
        }
        let model = Bonsai::admitted(file, self.list)?;
        let settled = self.settings.clone().settle(model.name(), model.limits()?)?;
        // A context past what this machine counts has no row either.
        let context = usize::try_from(settled.context()).unwrap_or(usize::MAX);
        let rows = model.rows(context, None).map_err(|code| Refusal::about("context", code))?;
        self.model = Some((model, rows));
        Ok(())
    }

    fn declared_context(&self) -> Option<u64> {
        let (model, _) = self.model.as_ref()?;
        model.declared_context().ok().map(|context| context as u64)
    }

    fn request_bytes(&self) -> usize {
        self.model.as_ref().map_or(0, |(_, rows)| rows.request_bytes())
    }

    fn answer(&mut self, asked: &Asked<'_>, page: &dyn Listener) -> Result<Stop, Refusal> {
        let (model, rows) = self.model.as_mut().ok_or(Failure::InvalidModel)?;
        model.answer(rows, asked, page)
    }
}
