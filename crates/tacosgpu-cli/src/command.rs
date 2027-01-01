//! One command, from its options to its exit code. What computes is asked first:
//! a graphics card goes to card, when the program has one. On the processor the file
//! says which path runs: a file that has the length of an admitted hybrid file goes to
//! hybrid, any other to dense, the loader of the 1.7B file, with the bounds, the
//! messages and the exit codes that it always had.
use crate::arguments::{parse, Asked};
use crate::usage::USAGE;
use crate::{backend, card, dense, hybrid, model, Admitted, NativePlan, PlanError};
use std::ffi::OsString;
use std::io::{Read, Write};
use tacosgpu_core::{Resolved, SettingRefusal};
use tacosgpu_gpu::Adapter;

const SUCCESS: u8 = 0;
const FAILURE: u8 = 1;
/// The exit code of a command refused for its options: the usage follows.
const REFUSED: u8 = 2;
pub(crate) const MODEL: &str = "model";

/// Why a command stops before its end.
pub(crate) enum Stop {
    /// Its options are refused: the reason, then the usage.
    Refused(String),
    /// It fails on its file, its text or its memory: the reason.
    Failed(String),
    /// Its output cannot be written: nothing can be said.
    Quiet,
}

impl From<&'static str> for Stop {
    fn from(reason: &'static str) -> Self {
        Self::Failed(reason.into())
    }
}

impl From<PlanError> for Stop {
    fn from(error: PlanError) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<SettingRefusal> for Stop {
    fn from(refusal: SettingRefusal) -> Self {
        Self::Refused(refusal.to_string())
    }
}

/// The settings of a request, as both paths read them.
pub(crate) struct Options {
    pub(crate) context: usize,
    pub(crate) limit: usize,
    pub(crate) trace: bool,
    pub(crate) budget: Option<usize>,
    pub(crate) plan: bool,
    pub(crate) threads: Option<usize>,
    pub(crate) settings: bool,
}

impl Options {
    /// A count was held to its bounds, which fit the machine.
    pub(crate) fn of(resolved: &Resolved<'_>) -> Self {
        let count = |name| resolved.count(name).and_then(|count| usize::try_from(count).ok());
        Self {
            context: count("context").unwrap_or(0),
            limit: count("max-new-tokens").unwrap_or(0),
            trace: resolved.switch("trace-ids"),
            budget: count("memory-budget-bytes"),
            plan: resolved.switch("memory-plan"),
            threads: count("threads"),
            settings: resolved.switch("trace-settings"),
        }
    }
}

/// Run one command: `args` are its options, without the name of the program,
/// and `admitted` the hybrid files that it admits. The exit code: 0, 1 when
/// the command fails, 2 when its options are refused. This program has no graphics card.
pub fn command(
    args: &[OsString],
    admitted: &[Admitted],
    input: impl Read,
    mut out: impl Write,
    mut log: impl Write,
) -> u8 {
    let done = asked(args, &mut out).and_then(|asked| match asked {
        Some(asked) if backend::is_card(&asked)? => Err(backend::no_card()),
        Some(asked) => processor(asked, admitted, input, &mut out, &mut log),
        None => Ok(()),
    });
    code(done, &mut log)
}

/// The same command, in a program that has graphics cards: `find` gives the one that computes
/// when `--backend gpu` asks for it. Nothing else differs.
pub fn command_on<A: Adapter>(
    args: &[OsString],
    admitted: &[Admitted],
    find: impl FnOnce() -> Option<A>,
    input: impl Read,
    mut out: impl Write,
    mut log: impl Write,
) -> u8 {
    let done = asked(args, &mut out).and_then(|asked| match asked {
        Some(asked) if backend::is_card(&asked)? => {
            card::command(asked, admitted, find, input, (&mut out, &mut log))
        }
        Some(asked) => processor(asked, admitted, input, &mut out, &mut log),
        None => Ok(()),
    });
    code(done, &mut log)
}

/// What a command asks for, or nothing once the help is written.
fn asked<'a>(args: &'a [OsString], out: &mut impl Write) -> Result<Option<Asked<'a>>, Stop> {
    let asked = parse(args)?;
    if asked.is_none() {
        writeln!(out, "{USAGE}").map_err(|_| Stop::Quiet)?;
    }
    Ok(asked)
}

/// Answer a command on the processor, by the path of its file.
fn processor(
    asked: Asked<'_>,
    admitted: &[Admitted],
    input: impl Read,
    out: &mut impl Write,
    log: &mut impl Write,
) -> Result<(), Stop> {
    match asked.path(MODEL).and_then(|path| model::hybrid_entry(path, admitted)) {
        Some(entry) => hybrid::command(asked, entry, input, out, log),
        None => dense::command(asked, input, out, log),
    }
}

/// The exit code of a command, once why it stopped is said.
fn code(done: Result<(), Stop>, log: &mut impl Write) -> u8 {
    match done {
        Ok(()) => SUCCESS,
        Err(Stop::Refused(reason)) => {
            let _ = writeln!(log, "{reason}\n{USAGE}");
            REFUSED
        }
        Err(Stop::Failed(reason)) => {
            let _ = writeln!(log, "tacosgpu: {reason}");
            FAILURE
        }
        Err(Stop::Quiet) => FAILURE,
    }
}

/// The plan of a request, as one line of JSON.
pub(crate) fn write_plan(
    out: &mut impl Write,
    context: usize,
    plan: &NativePlan,
) -> Result<(), Stop> {
    let m = plan.ledger;
    writeln!(
        out,
        concat!(
            "{{\"context\":{},\"threads\":{},\"required_bytes\":{},",
            "\"arena_bytes\":{},\"helper_bytes\":{},\"text_bytes\":{},",
            "\"ledger\":{{\"weights\":{},\"scales\":{},\"tokenizer\":{},",
            "\"scratch\":{},\"logits\":{},\"kv_cache\":{},",
            "\"recurrent_state\":{},\"staging\":{},\"margin\":{}}}}}"
        ),
        context,
        plan.threads,
        plan.required_bytes,
        plan.arena_bytes,
        plan.helper_bytes,
        plan.text_bytes,
        m.weights,
        m.scales,
        m.tokenizer,
        m.scratch,
        m.logits,
        m.kv_cache,
        m.recurrent_state,
        m.staging,
        m.margin
    )
    .map_err(|_| Stop::Quiet)
}
