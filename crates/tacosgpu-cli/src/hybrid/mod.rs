//! One command on an admitted hybrid file.
//!
//! - open reads the directory alone, then the whole file, with an index of
//!   the length that the reader asks for.
//! - plan counts the memory of a request from the directory.
//! - rules says which settings a file takes, on the processor as on a card.
//! - run holds the rows of a generation and gives its steps.
//!
//! In this order: a budget that cannot hold the file is refused, before the
//! file is opened; the directory is read, and gives the context that the command
//! does not; the settings are held to the bounds of the model and of the machine,
//! the activation rule to the widths of the model; the plan is counted and held to
//! the budget; only then are the weights read, the prompt read, and the tokens
//! computed. A plan is counted from a directory that is not held to a SHA-256:
//! only a generation proves that a file is the admitted one.
pub(crate) mod open;
mod plan;
mod rules;
pub(crate) mod run;

pub(crate) use rules::{activation, held, may_think};

use crate::arguments::Asked;
use crate::command::{write_plan, Options, Stop, MODEL};
use crate::defaults::Settings;
use crate::input::Given;
use crate::{kv, stream, trace, Admitted, PlanError, Result};
use run::HybridPrepared;
use std::io::{Read, Write};
use std::thread;
use tacosgpu_core::{Activation, Error, GreedyRequest, HybridConfiguration, Limits, Resolved};

/// What a rule says when its groups leave a remainder in a width of the model.
pub(crate) const NO_GROUP: &str = "the activation group does not divide the model";

/// What the directory settles: the settings, the activation rule, the
/// threads, and whether the plan was all that was asked.
struct Settled<'a> {
    resolved: Resolved<'a>,
    rule: Activation,
    threads: usize,
    done: bool,
}

/// The bounds that the machine gives to the settings, before any model is read.
fn machine() -> Limits {
    Limits {
        threads: thread::available_parallelism().map_or(1, usize::from) as u64,
        machine: usize::MAX as u64,
        hybrid: true,
        ..Limits::unknown()
    }
}

/// The bounds that the model and the machine give to the settings.
fn limits(configuration: &HybridConfiguration<'_>) -> Limits {
    let shape = configuration.shape();
    let (context, width) = (shape.trained_context() as u64, shape.embedding() as u64);
    Limits { context, width, ..machine() }
}

/// Refuse a budget that cannot hold the file and its read sentinel, with this
/// lower bound, as the 1.7B file does: before the file is opened.
///
/// The budget is read from the settings, held to the bounds of the machine: a
/// request that these refuse is an invalid command, whatever its budget, and
/// is refused once the directory gives the bounds of the model too. A context
/// or a group that only the model bounds is judged after this budget.
fn hold_file(settings: &Settings<'_>, size: usize) -> std::result::Result<(), Stop> {
    let Ok(resolved) = settings.under(&machine()) else {
        return Ok(());
    };
    let required = size.checked_add(1).ok_or("memory plan overflow")?;
    match Options::of(&resolved).budget {
        Some(budget) if budget < required => {
            let error = Error::InsufficientMemory { required, budget };
            Err(Stop::Failed(PlanError::Memory(error).to_string()))
        }
        _ => Ok(()),
    }
}

pub(crate) fn command(
    asked: Asked<'_>,
    entry: &Admitted,
    input: impl Read,
    out: &mut impl Write,
    log: &mut impl Write,
) -> std::result::Result<(), Stop> {
    let settings = Settings::of(asked, &[])?;
    let path = settings.path(MODEL).ok_or("missing --model")?;
    let size = usize::try_from(entry.size).map_err(|_| "model too large")?;
    hold_file(&settings, size)?;
    let settled = open::with_directory(path, entry, |model, places| {
        Ok(settle(&settings, model, (size, places), out, log))
    })??;
    if settled.done {
        return Ok(());
    }
    let given = Given::of(&settled.resolved, input)?;
    generate(&settings, entry, &settled, given, out, log)?;
    Ok(())
}

/// Hold the settings to the directory, write them if asked, count the plan.
fn settle<'a>(
    settings: &Settings<'a>,
    model: &crate::Model<'_, '_>,
    file: (usize, usize),
    out: &mut impl Write,
    log: &mut impl Write,
) -> std::result::Result<Settled<'a>, Stop> {
    let configuration =
        HybridConfiguration::read(&model.gguf).map_err(|_| "invalid configuration")?;
    let limits = limits(&configuration);
    let resolved = settings.under(&limits)?;
    let options = Options::of(&resolved);
    held(settings, &resolved, &model.gguf)?;
    // A plan is not counted, and no weight is read, for a rule that cannot run.
    let rule = activation(&resolved)?;
    rule.fits(&configuration).map_err(|_| NO_GROUP)?;
    // Every thread that the machine offers: any count gives the same tokens.
    let offered = usize::try_from(limits.threads).unwrap_or(usize::MAX);
    let threads = options.threads.unwrap_or(offered);
    if options.settings {
        trace::write(log, &resolved, settings, Some(threads))?;
    }
    let done = options.plan;
    if done || options.budget.is_some() {
        let request = (options.context, kv::format(&resolved)?, threads, resolved.switch("chat"));
        let plan = plan::count(model, request, file)?;
        let budget = options.budget.unwrap_or(usize::MAX);
        plan.ledger
            .admit(budget)
            .map_err(|error| Stop::Failed(PlanError::Memory(error).to_string()))?;
        if done {
            write_plan(out, options.context, &plan)?;
        }
    }
    Ok(Settled { resolved, rule, threads, done })
}

/// Read the weights, then the prompt, then compute the tokens.
fn generate(
    settings: &Settings<'_>,
    entry: &Admitted,
    settled: &Settled<'_>,
    given: Given<impl Read>,
    out: &mut impl Write,
    log: &mut impl Write,
) -> Result<()> {
    let (resolved, options) = (&settled.resolved, Options::of(&settled.resolved));
    let path = settings.path(MODEL).ok_or("missing --model")?;
    open::with_file(path, entry, options.context, |model| {
        let weights = model.hybrid_weights()?;
        let prompt = model.asked(settings, resolved, given)?;
        let reply = model.reply(resolved)?;
        let stops = weights.stops();
        let stops = match resolved.switch("ignore-end-of-text") {
            true => &[][..],
            false => stops.as_slice(),
        };
        let request = GreedyRequest { prompt: &prompt, stops, limit: options.limit };
        let held = (options.context, kv::format(resolved)?);
        let mut prepared = HybridPrepared::stored(&weights, settled.rule, held, settled.threads)?;
        prepared.run_on(
            &request,
            |_| (),
            |threads, step| {
                if options.settings {
                    trace::started(log, settled.threads, threads)?;
                }
                stream(model.longest, options.trace, reply, out, log, step, |id, bytes| {
                    model.tokenizer.token_bytes(id, bytes)
                })
            },
        )
    })
}
