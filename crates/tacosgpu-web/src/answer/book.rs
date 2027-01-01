//! What every request reads of a model file: its directory, its vocabulary and its family.
use crate::{row, Failure};
use tacosgpu_core::{
    ChatTemplate, Gguf, GgufLimits, HybridConfiguration, Limits, ModelConfiguration, StopTokens,
    Tokenizer,
};
use tacosgpu_gpu::{Dense, Hybrid, Model};

/// The family of a model, with the figures that its file declares.
#[derive(Debug, Clone, Copy)]
pub enum Family {
    /// Every block attends: the 1.7B is one.
    Dense(ModelConfiguration),
    /// Most blocks keep a state instead.
    Hybrid(HybridConfiguration<'static>),
}

/// What a file says of itself, read once for every request.
pub struct Book {
    /// The start of the file, as it came.
    pub start: &'static [u8],
    /// Where each tensor is, and the values of the file.
    pub gguf: Gguf<'static, 'static>,
    /// Its vocabulary.
    pub tokenizer: Tokenizer<'static, 'static>,
    /// Its family.
    pub family: Family,
    /// The layout of its conversations. None when the engine does not know it: a text is still
    /// continued.
    pub template: Option<ChatTemplate>,
}

impl Book {
    /// Read the directory that starts `bytes`, whatever follows it. The readers are lent what
    /// the file asks for, so no valid file passes a capacity written here.
    ///
    /// `bytes` and what is read in them are never given back: they live as long as the module,
    /// even when the file is refused. One module serves one model, and its page drops both
    /// together.
    pub fn keep(bytes: Vec<u8>) -> Result<&'static Self, Failure> {
        let (bytes, limits): (&'static [u8], _) = (bytes.leak(), GgufLimits::default());
        let places = row(Gguf::places(bytes, &limits)?)?.leak();
        let gguf = Gguf::parse_directory(bytes, &limits, places)?;
        let rows = Tokenizer::rows(&gguf).map_err(|_| Failure::InvalidModel)?;
        let (index, mut building) = (row(rows.index)?.leak(), row(rows.building)?);
        let tokenizer = Tokenizer::read(&gguf, index, &mut building);
        let tokenizer = tokenizer.map_err(|_| Failure::InvalidModel)?;
        let dense = ModelConfiguration::read(&gguf).map(Family::Dense);
        let family = dense.or_else(|_| HybridConfiguration::read(&gguf).map(Family::Hybrid));
        let family = family.map_err(|_| Failure::InvalidModel)?;
        let template = ChatTemplate::read(&gguf).ok();
        Ok(Box::leak(Box::new(Self { start: bytes, gguf, tokenizer, family, template })))
    }

    /// Whether the answers of a conversation may think first.
    pub fn thinks(&self) -> bool {
        self.template.is_some_and(ChatTemplate::thinks)
    }

    /// The model, as a card plans it.
    pub fn model(&self) -> Box<dyn Model> {
        match self.family {
            Family::Dense(read) => Box::new(Dense::new(&read)),
            Family::Hybrid(read) => Box::new(Hybrid::new(read)),
        }
    }

    /// What the file and this machine allow to the settings.
    pub fn limits(&self) -> Limits {
        let (context, width, hybrid) = match &self.family {
            Family::Dense(read) => {
                let shape = read.shape();
                (shape.trained_context, shape.embedding, false)
            }
            Family::Hybrid(read) => {
                let shape = read.shape();
                (shape.trained_context(), shape.embedding(), true)
            }
        };
        let (context, width, machine) = (context as u64, width as u64, usize::MAX as u64);
        Limits { context, width, machine, hybrid, ..Limits::unknown() }
    }

    /// The tokens that end a text: those of the sessions of the processor. That of the first
    /// family knows the end that the file names, and no other.
    pub fn stops(&self) -> Result<Vec<u32>, Failure> {
        match self.family {
            Family::Dense(_) => Ok(vec![self.tokenizer.end_token()]),
            Family::Hybrid(_) => match StopTokens::read(&self.gguf) {
                Ok(stops) => Ok(stops.as_slice().to_vec()),
                Err(_) => Err(Failure::InvalidModel),
            },
        }
    }
}
