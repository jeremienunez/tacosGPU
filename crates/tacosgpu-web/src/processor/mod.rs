//! The 1.7B model on the processor.
//! - context counts and takes the rows of its context.
//! - session computes the tokens of a text.
//! - places holds those tokens, and grows with the text.
mod context;
mod places;
mod session;

pub use context::Rows;
use session::Session;

use super::account::Account;
use super::file::{Admitted, File, DENSE};
use super::served::{Asked, Listener, Served};
use super::settings::{Backend, Settings};
use super::{Bonsai, Failure, Refusal, Stop};
use tacosgpu_gpu::Home;

/// The model that the processor computes, with the rows of its context and what holds for it.
pub struct Processor {
    /// The files that it takes.
    list: &'static [Admitted],
    settings: Settings,
    model: Option<(Bonsai, Rows, Account)>,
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
    fn takes(&self, size: u64) -> bool {
        self.list.iter().any(|file| file.size == size)
    }

    fn choose(&mut self, settings: &[u8]) -> Result<(), Refusal> {
        self.settings = Settings::read(settings, Backend::Processor)?;
        Ok(())
    }

    fn load(&mut self, file: &dyn File) -> Result<(), Refusal> {
        if self.model.is_some() {
            return Err(Failure::InvalidModel.into());
        }
        let model = Bonsai::admitted(file, self.list)?;
        let settled = self.settings.clone().settle(model.name(), model.limits())?;
        settled.keeps_exact()?;
        // A context past what this machine counts has no row for its requests either.
        let context = usize::try_from(settled.context()).unwrap_or(usize::MAX);
        let rows = model.rows(context, None).map_err(|code| Refusal::about("context", code))?;
        let homes = vec![Home::Processor; model.book.model().blocks()];
        let account = Account::of(Backend::Processor, &settled, &homes);
        self.model = Some((model, rows, account));
        Ok(())
    }

    fn declared_context(&self) -> Option<u64> {
        let (model, ..) = self.model.as_ref()?;
        Some(model.limits().context)
    }

    fn thinks(&self) -> bool {
        self.model.as_ref().is_some_and(|(model, ..)| model.book.thinks())
    }

    fn request_bytes(&self) -> usize {
        self.model.as_ref().map_or(0, |(_, rows, _)| rows.request_bytes())
    }

    fn row(&mut self) -> Vec<u8> {
        self.model.as_mut().map(|(_, rows, _)| rows.row()).unwrap_or_default()
    }

    fn account(&self) -> Option<&Account> {
        self.model.as_ref().map(|(.., account)| account)
    }

    fn answer(&mut self, asked: &Asked<'_>, page: &dyn Listener) -> Result<Stop, Refusal> {
        let (_, rows, _) = self.model.as_mut().ok_or(Failure::InvalidModel)?;
        rows.answer(asked, page)
    }
}
