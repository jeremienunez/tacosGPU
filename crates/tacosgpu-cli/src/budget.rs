//! Admission for the pinned CLI. Only the directory and tokenizer are
//! materialized here. Both are dropped before the full-file loader runs.
use crate::{engine, model, request::helper_shape, row, Model, Result};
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
const OVERFLOW: &str = "memory plan overflow";
/// What the output keeps beside its longest token: three pending bytes, each
/// written as a replacement character of three bytes.
const PENDING: usize = 9;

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
/// subsequent request. No thread stack or OS allocation is represented.
#[derive(Clone, Copy, Debug)]
pub struct NativePlan {
    pub threads: usize,
    pub ledger: MemoryPlan,
    pub arena_bytes: usize,
    pub helper_bytes: usize,
    pub text_bytes: usize,
    pub required_bytes: usize,
}

/// Give `run` the pinned directory, read from the start of `file` and held to
/// its SHA-256: no byte of a tensor is read with it.
fn with_directory<T>(
    mut file: impl Read,
    run: impl FnOnce(Gguf<'_, '_>) -> Result<T>,
) -> Result<T> {
    let mut bytes = row(DIRECTORY)?;
    file.read_exact(&mut bytes).map_err(|_| "incomplete GGUF directory")?;
    if sha256(&bytes) != PREFIX_SHA {
        return Err("unrecognized Bonsai directory");
    }
    let mut places = [0; model::PLACES];
    let gguf = Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut places)
        .map_err(|_| "invalid GGUF directory")?;
    if gguf.data_offset() != DIRECTORY {
        return Err("unexpected first tensor offset");
    }
    run(gguf)
}

/// The bounds that the pinned file gives to the settings: the context is the
/// length that its directory declares, the rest is what stands before it is read.
pub(crate) fn limits(path: &Path) -> Result<Limits> {
    with_directory(model::open(path)?, |gguf| {
        let read = ModelConfiguration::read(&gguf).map_err(|_| "invalid configuration")?;
        Ok(Limits { context: read.shape().trained_context as u64, ..model::OPEN })
    })
}

fn sum(values: &[usize]) -> Result<usize> {
    values.iter().copied().try_fold(0usize, usize::checked_add).ok_or(OVERFLOW)
}

fn words(n: usize) -> Result<usize> {
    n.checked_mul(4).ok_or(OVERFLOW)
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
        let budget = budget.unwrap_or(usize::MAX);
        if budget < model::SIZE + 1 {
            return Err(PlanError::Memory(Error::InsufficientMemory {
                required: model::SIZE + 1,
                budget,
            }));
        }
        let file = model::open(path).map_err(PlanError::Model)?;
        let plan = Self::directory(file, context, threads).map_err(PlanError::Model)?;
        plan.ledger.admit(budget).map_err(PlanError::Memory)?;
        Ok(plan)
    }

    fn directory(file: impl Read, context: usize, threads: usize) -> Result<Self> {
        with_directory(file, |gguf| {
            model::with_tokenizer(gguf, context, |model| Self::count(model, threads))
        })
    }

    fn count(model: &Model<'_, '_>, threads: usize) -> Result<Self> {
        let gguf = &model.gguf;
        let n = model.context;
        let config = ModelConfiguration::read(gguf).map_err(|_| "invalid configuration")?;
        let layout = SessionLayout::new(&config, n).map_err(|_| "invalid session layout")?;
        let fixed = ModelBytes::count(gguf, n, KvStorage::F32).map_err(|_| OVERFLOW)?;
        let arena_bytes = layout.bytes();
        let working =
            arena_bytes.checked_sub(sum(&[fixed.kv_cache, fixed.logits])?).ok_or(OVERFLOW)?;
        let (x, y) = helper_shape(&config, threads);
        let helper_bytes = words(sum(&[x, y])?)?.checked_mul(threads - 1).ok_or(OVERFLOW)?;

        // Reserve both input buffers at their maximum and enough space
        // for markers, IDs and replacement characters even in plain mode.
        let rows = Tokenizer::rows(gguf).map_err(|_| "invalid vocabulary")?;
        let template = ChatTemplate::read(gguf).map_err(|_| "unknown chat template")?;
        let limit = n.checked_mul(model.longest).ok_or(OVERFLOW)?;
        let merging = words(template.working_len(limit).ok_or(OVERFLOW)?)?;
        let stream = sum(&[words(model.longest)?, PENDING])?;
        let text_bytes = sum(&[limit, limit, 2, merging, words(n)?, stream])?;

        // Weights, scales and stored vocabulary are views into one file.
        let recorded = sum(&[fixed.weights, fixed.scales, fixed.tokenizer])?;
        let extra = (model::SIZE + 1).checked_sub(recorded).ok_or(OVERFLOW)?;
        let ledger = fixed.plan(WorkingBytes {
            scratch: sum(&[working, helper_bytes, text_bytes, words(rows.index)?])?,
            staging: sum(&[extra, words(rows.building)?])?,
            margin: 0,
        });
        let required_bytes = ledger.total_bytes().map_err(|_| OVERFLOW)?;
        Ok(Self { threads, ledger, arena_bytes, helper_bytes, text_bytes, required_bytes })
    }
}
