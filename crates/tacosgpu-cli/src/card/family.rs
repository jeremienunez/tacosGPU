//! What the directory of a model says to a card: its family, and what follows from it.
use crate::{Model, Result};
use tacosgpu_core::{Gguf, HybridConfiguration, Limits, ModelConfiguration, StopTokens};
use tacosgpu_gpu::{Dense, Hybrid};

pub(super) enum Family<'a> {
    /// Every block attends: the 1.7B is one.
    Dense(ModelConfiguration),
    /// Most blocks keep a state instead.
    Hybrid(HybridConfiguration<'a>),
}

impl<'a> Family<'a> {
    pub(super) fn read(gguf: &Gguf<'a, '_>) -> Result<Self> {
        let dense = ModelConfiguration::read(gguf).map(Self::Dense);
        dense
            .or_else(|_| HybridConfiguration::read(gguf).map(Self::Hybrid))
            .map_err(|_| "invalid configuration")
    }

    /// The model, as a plan describes it.
    pub(super) fn described(&self) -> Box<dyn tacosgpu_gpu::Model + '_> {
        match self {
            Self::Dense(read) => Box::new(Dense::new(read)),
            Self::Hybrid(read) => Box::new(Hybrid::new(*read)),
        }
    }

    /// The bounds that the model and the machine give to the settings.
    pub(super) fn limits(&self) -> Limits {
        let (context, width, hybrid) = match self {
            Self::Dense(read) => (read.shape().trained_context, read.shape().embedding, false),
            Self::Hybrid(read) => (read.shape().trained_context(), read.shape().embedding(), true),
        };
        let (context, width, machine) = (context as u64, width as u64, usize::MAX as u64);
        Limits { context, width, machine, hybrid, ..Limits::unknown() }
    }

    /// The tokens that end a text: those of the sessions of the processor.
    pub(super) fn stops(&self, model: &Model<'_, '_>) -> Result<Vec<u32>> {
        match self {
            Self::Dense(_) => Ok(vec![model.tokenizer.end_token()]),
            Self::Hybrid(_) => {
                let read = StopTokens::read(&model.gguf).map_err(|_| "invalid end of text")?;
                Ok(read.as_slice().to_vec())
            }
        }
    }
}
