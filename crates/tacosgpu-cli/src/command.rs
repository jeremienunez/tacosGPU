//! One command, from its options to its exit code. The file says which path
//! runs: a file that has the length of an admitted hybrid file goes to hybrid,
//! any other to dense, the loader of the 1.7B file, with the bounds, the messages
//! and the exit codes that it always had.
use crate::arguments::parse;
use crate::usage::USAGE;
use crate::{dense, hybrid, model, Admitted, NativePlan, PlanError};
use std::ffi::OsString;
use std::io::{Read, Write};
use tacosgpu_core::{Resolved, SettingRefusal};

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
    pub(crate) ids: bool,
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
            ids: resolved.switch("prompt-ids"),
            settings: resolved.switch("trace-settings"),
        }
    }
}

/// Run one command: `args` are its options, without the name of the program,
/// and `admitted` the hybrid files that it admits. The exit code: 0, 1 when
/// the command fails, 2 when its options are refused.
pub fn command(
    args: &[OsString],
    admitted: &[Admitted],
    input: impl Read,
    mut out: impl Write,
    mut log: impl Write,
) -> u8 {
    let result = match parse(args) {
        Ok(None) => writeln!(out, "{USAGE}").map_err(|_| Stop::Quiet),
        Ok(Some(asked)) => {
            match asked.path(MODEL).and_then(|path| model::hybrid_entry(path, admitted)) {
                Some(entry) => hybrid::command(&asked, entry, input, &mut out, &mut log),
                None => dense::command(&asked, input, &mut out, &mut log),
            }
        }
        Err(stop) => Err(stop),
    };
    match result {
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
