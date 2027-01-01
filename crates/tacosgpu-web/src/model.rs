//! The admitted file, whole in the memory of the module.
use super::answer::{Book, Family};
use super::file::{Admitted, Arrival, File, DENSE};
use super::{row, Failure};
use tacosgpu_core::{Limits, ModelConfiguration};

/// The whole file, in the memory of the module: the processor computes from it. It is immutable
/// once it was admitted. A request borrows the rows of the context of its module, and reads
/// nothing that an earlier one left there.
pub struct Bonsai {
    name: &'static str,
    pub(super) book: &'static Book,
    pub(super) configuration: ModelConfiguration,
}

impl Bonsai {
    /// Read the published 1.7B file, and no other.
    pub fn open(file: &dyn File) -> Result<Self, Failure> {
        Self::admitted(file, &[DENSE])
    }

    /// Read a file of `list`. Each piece goes to its place as it comes, and its SHA-256 is counted
    /// on the way: there is no model before the last byte was checked. The processor computes one
    /// family, and refuses the file of another.
    pub fn admitted(file: &dyn File, list: &[Admitted]) -> Result<Self, Failure> {
        let mut arrival = Arrival::new(file, list)?;
        let size = usize::try_from(arrival.left()).map_err(|_| Failure::ModelTooLarge)?;
        let mut bytes = row(size)?;
        arrival.fill(&mut bytes)?;
        arrival.check()?;
        let book = Book::keep(bytes)?;
        let Family::Dense(configuration) = book.family else { return Err(Failure::InvalidModel) };
        Ok(Self { name: arrival.admitted().name, book, configuration })
    }

    /// The name under which the file is published.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The longest context that the file declares: the high bound of the
    /// setting, and the context of a module that is given none.
    pub fn declared_context(&self) -> Result<usize, Failure> {
        Ok(self.configuration.shape().trained_context)
    }

    /// What the file and this machine allow to the settings.
    pub fn limits(&self) -> Limits {
        self.book.limits()
    }

    /// Give `run` the directory of the file and its vocabulary.
    #[cfg(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown"))]
    pub(super) fn read<T>(
        &self,
        run: impl FnOnce(
            &tacosgpu_core::Gguf<'_, '_>,
            &tacosgpu_core::Tokenizer<'_, '_>,
        ) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        run(&self.book.gguf, &self.book.tokenizer)
    }
}
