//! Admission for the pinned CLI. Only the directory and tokenizer are
//! materialized here. Both are dropped before the full-file loader runs.
use crate::kv::desk_bytes;
use crate::output::stream_len;
use crate::{
    at_context, engine, index_len, model, request::helper_shape, row, Model, Result, NO_ROOM,
};
use std::io::Read;
use std::path::Path;
use tacosgpu_core::{
    sha256, ChatTemplate, Error, Gguf, GgufLimits, KvStorage, Limits, MemoryPlan, ModelBytes,
    ModelConfiguration, SessionLayout, Tokenizer, WorkingBytes,
};

const DIRECTORY: usize = 5_945_120;
const PREFIX_SHA: [u8; 32] = [
    0x2d, 0x62, 0xb6, 0x51, 0x6b, 0x91, 0xaa, 0xcc, 0xa7, 0xc7, 0xd0, 0xae, 0xab, 0x72, 0xd2, 0xec,
    0x6a, 0x4f, 0xc6, 0x11, 0x0d, 0x7e, 0x65, 0x57, 0x74, 0x64, 0x72, 0x98, 0x21, 0x70, 0x88, 0x96,
];
/// A file whose parts count more than the whole.
const OVERFLOW: &str = "memory plan overflow";

#[derive(Debug)]
pub enum PlanError {
    Model(&'static str),
    Memory(Error),
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Model(reason) => f.write_str(reason),
            Self::Memory(reason) => write!(f, "{reason}"),
        }
    }
}

/// A conservative buffer budget. Use the resolved thread count for the
/// subsequent request. No thread stack or OS allocation is represented, nor is
/// the index of the reader: a word for each entry of the pinned directory.
#[derive(Clone, Copy, Debug)]
pub struct NativePlan {
    pub threads: usize,
    pub ledger: MemoryPlan,
    pub arena_bytes: usize,
    pub helper_bytes: usize,
    pub text_bytes: usize,
    pub required_bytes: usize,
}

/// The pinned directory, read once from the start of a file and held to its
/// SHA-256: no byte of a tensor is read with it. The bound of the context, then
/// the plan, are counted from these bytes.
pub(crate) struct Directory(Vec<u8>);

impl Directory {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let mut file = model::open(path)?;
        let mut bytes = row(DIRECTORY)?;
        file.read_exact(&mut bytes).map_err(|_| "incomplete GGUF directory")?;
        if sha256(&bytes) != PREFIX_SHA {
            return Err("unrecognized Bonsai directory");
        }
        Ok(Self(bytes))
    }

    fn parsed<T>(&self, run: impl FnOnce(Gguf<'_, '_>) -> Result<T>) -> Result<T> {
        let mut index = row(index_len(&self.0)?)?;
        let gguf = Gguf::parse_directory(&self.0, &GgufLimits::default(), &mut index)
            .map_err(|_| "invalid GGUF directory")?;
        if gguf.data_offset() != DIRECTORY as u64 {
            return Err("unexpected first tensor offset");
        }
        run(gguf)
    }

    /// Give `run` the directory as a model. No context is asked of it: the settings are not
    /// read yet.
    pub(crate) fn with_model<T>(&self, run: impl FnOnce(&Model<'_, '_>) -> Result<T>) -> Result<T> {
        self.parsed(|gguf| model::with_tokenizer(gguf, 0, run))
    }

    /// Whether the chat template of the file lets its model think before it answers.
    pub(crate) fn thinks(&self) -> Result<bool> {
        self.parsed(|gguf| Ok(ChatTemplate::read(&gguf).is_ok_and(ChatTemplate::thinks)))
    }

    /// The bounds that the pinned file gives to the settings: the context is the
    /// length that its directory declares, the rest is what stands before it is
    /// read. A file that was not read, or does not say it, leaves the context open.
    pub(crate) fn limits(read: &Result<Self>) -> Limits {
        let configuration = |gguf: Gguf<'_, '_>| {
            ModelConfiguration::read(&gguf)
                .map(|read| read.shape().trained_context as u64)
                .map_err(|_| "invalid configuration")
        };
        match read.as_ref().map(|directory| directory.parsed(configuration)) {
            Ok(Ok(context)) => Limits { context, ..model::OPEN },
            _ => model::OPEN,
        }
    }
}

/// Refuse a budget that cannot hold the file and its probe byte, with this
/// lower bound. The length is the one that admits the file: nothing is opened.
pub(crate) fn hold_file(budget: Option<usize>) -> std::result::Result<(), PlanError> {
    let required = model::SIZE + 1;
    match budget {
        Some(budget) if budget < required => {
            Err(PlanError::Memory(Error::InsufficientMemory { required, budget }))
        }
        _ => Ok(()),
    }
}

fn sum(values: &[usize]) -> Result<usize> {
    values.iter().copied().try_fold(0usize, usize::checked_add).ok_or(NO_ROOM)
}

fn words(n: usize) -> Result<usize> {
    n.checked_mul(4).ok_or(NO_ROOM)
}

impl NativePlan {
    /// A budget smaller than the file plus its read sentinel fails immediately
    /// with this lower bound. Otherwise inspect just the pinned directory.
    pub fn read(
        path: &Path,
        context: usize,
        requested: Option<usize>,
        budget: Option<usize>,
    ) -> std::result::Result<Self, PlanError> {
        let threads = engine::threads(requested).map_err(PlanError::Model)?;
        hold_file(budget)?;
        let directory = Directory::open(path).map_err(PlanError::Model)?;
        Self::of(&directory, (context, KvStorage::F32), threads, budget)
    }

    /// The plan of a directory that is already read, held to the budget, for a context whose
    /// keys and values are kept in this format.
    pub(crate) fn of(
        directory: &Directory,
        (context, storage): (usize, KvStorage),
        threads: usize,
        budget: Option<usize>,
    ) -> std::result::Result<Self, PlanError> {
        let plan = directory
            .parsed(|gguf| {
                model::with_tokenizer(gguf, context, |model| Self::count(model, storage, threads))
            })
            .map_err(PlanError::Model)?;
        plan.ledger.admit(budget.unwrap_or(usize::MAX)).map_err(PlanError::Memory)?;
        Ok(plan)
    }

    fn count(model: &Model<'_, '_>, storage: KvStorage, threads: usize) -> Result<Self> {
        let gguf = &model.gguf;
        let n = model.context;
        let config = ModelConfiguration::read(gguf).map_err(|_| "invalid configuration")?;
        let refused = |refusal| at_context(refusal, "invalid session layout");
        let kept = config.kv_layout(storage, n).map_err(refused)?;
        let fixed = ModelBytes::count(gguf, n, storage).map_err(refused)?;
        let beside = SessionLayout::beside(&config, &kept).map_err(refused)?.bytes();
        let arena_bytes = sum(&[beside, kept.bytes(), desk_bytes(&kept)])?;
        let working =
            arena_bytes.checked_sub(sum(&[fixed.kv_cache, fixed.logits])?).ok_or(OVERFLOW)?;
        let (x, y) = helper_shape(&config, threads);
        let helper_bytes = words(sum(&[x, y])?)?.checked_mul(threads - 1).ok_or(NO_ROOM)?;

        // Reserve both input buffers at their maximum and enough space
        // for markers, IDs and replacement characters even in plain mode.
        let rows = Tokenizer::rows(gguf).map_err(|_| "invalid vocabulary")?;
        let template = ChatTemplate::read(gguf).map_err(|_| "unknown chat template")?;
        let limit = n.checked_mul(model.longest).ok_or(NO_ROOM)?;
        let merging = words(template.working_len(limit).ok_or(NO_ROOM)?)?;
        let stream = stream_len(model.longest).ok_or(NO_ROOM)?;
        let text_bytes = sum(&[limit, limit, 2, merging, words(n)?, stream])?;

        // Weights, scales and stored vocabulary are views into one file.
        let recorded = sum(&[fixed.weights, fixed.scales, fixed.tokenizer])?;
        let extra = (model::SIZE + 1).checked_sub(recorded).ok_or(OVERFLOW)?;
        let ledger = fixed.plan(WorkingBytes {
            scratch: sum(&[working, helper_bytes, text_bytes, words(rows.index)?])?,
            staging: sum(&[extra, words(rows.building)?])?,
            margin: 0,
        });
        let required_bytes = ledger.total_bytes().map_err(|_| NO_ROOM)?;
        Ok(Self { threads, ledger, arena_bytes, helper_bytes, text_bytes, required_bytes })
    }
}
