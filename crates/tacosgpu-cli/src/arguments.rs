//! Validate all options before reading the model, system file or stdin.
use std::ffi::OsString;
use std::path::PathBuf;
use tacosgpu_cli::{Mode, Result};

pub const USAGE: &str = "\
Usage: tacosgpu --model PATH --context N --max-new-tokens K [--chat [--system-file PATH]] [--trace-ids] [--threads T] [--memory-budget-bytes B]
       tacosgpu --model PATH --context N --memory-plan [--threads T] [--memory-budget-bytes B]
Read one UTF-8 prompt from stdin to EOF. Use the pinned Bonsai 1.7B Q1_0 GGUF.
N is the prompt and output capacity (1..=2048). K is the output quota (0 or more).
--chat formats one user message and an optional system message.
--threads selects 1..=4 CPU threads including the caller. 1 uses the scalar reference.
Without it, use up to 4 threads on supported ARM64 hosts, otherwise the scalar reference.
--memory-budget-bytes checks a buffer budget before reading the model weights.
--memory-plan prints the plan as JSON without reading weights or stdin.
--trace-ids reports generated token IDs on stderr before the stop reason.";

pub struct Options {
    pub model: PathBuf,
    pub context: usize,
    pub limit: usize,
    pub mode: Mode,
    pub trace: bool,
    pub budget: Option<usize>,
    pub plan: bool,
    pub threads: Option<usize>,
}

fn number(value: Option<OsString>) -> Result<usize> {
    let error = "expected an unsigned decimal integer";
    let value = value.as_deref().and_then(|v| v.to_str()).ok_or(error)?;
    if !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error);
    }
    value.parse().map_err(|_| error)
}

fn path(value: Option<OsString>) -> Result<PathBuf> {
    value
        .filter(|v| !v.is_empty() && !v.as_encoded_bytes().starts_with(b"-"))
        .map(PathBuf::from)
        .ok_or("expected a file path")
}

/// A standalone help flag has no invocation.
pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Option<Options>> {
    let (mut model, mut system) = (None, None);
    let (mut context, mut limit) = (None, None);
    let (mut chat, mut trace) = (false, false);
    let (mut plan, mut budget) = (false, None);
    let mut threads = None;
    let mut first = true;
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--help" | "-h") if first && args.next().is_none() => return Ok(None),
            Some("--model") if model.is_none() => model = Some(path(args.next())?),
            Some("--system-file") if system.is_none() => system = Some(path(args.next())?),
            Some("--context") if context.is_none() => context = Some(number(args.next())?),
            Some("--max-new-tokens") if limit.is_none() => limit = Some(number(args.next())?),
            Some("--threads") if threads.is_none() => {
                let n = number(args.next())?;
                if !(1..=4).contains(&n) {
                    return Err("expected --threads 1..=4");
                }
                threads = Some(n);
            }
            Some("--memory-budget-bytes") if budget.is_none() => {
                budget = Some(number(args.next())?)
            }
            Some("--memory-plan") if !plan => plan = true,
            Some("--chat") if !chat => chat = true,
            Some("--trace-ids") if !trace => trace = true,
            _ => return Err("unknown, misplaced or repeated argument"),
        }
        first = false;
    }
    if plan && (chat || trace || limit.is_some()) {
        return Err("--memory-plan cannot be combined with generation options");
    }
    let mode = match (chat, system) {
        (true, file) => Mode::Chat(file),
        (false, None) => Mode::Plain,
        (false, Some(_)) => return Err("--system-file requires --chat"),
    };
    Ok(Some(Options {
        model: model.ok_or("missing --model")?,
        context: context.filter(|n| (1..=2048).contains(n)).ok_or("expected --context 1..=2048")?,
        limit: if plan { 0 } else { limit.ok_or("missing --max-new-tokens")? },
        plan,
        budget,
        mode,
        trace,
        threads,
    }))
}
