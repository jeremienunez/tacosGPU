//! One command on the 1.7B file, or on any file that is no admitted hybrid one.
//!
//! The settings, then a budget that cannot hold the file, are judged before it is
//! opened. Its directory is then read once: it bounds the context, gives the one that
//! the command does not, and serves the plan. A file that cannot say that length is
//! refused by the plan or by the generation.
use crate::arguments::Asked;
use crate::budget::{hold_file, Directory};
use crate::command::{write_plan, Options, Stop, MODEL};
use crate::defaults::Settings;
use crate::input::Given;
use crate::{engine, hybrid, kv, model, trace, NativePlan};
use std::io::{Read, Write};
use tacosgpu_core::SettingRefusal::OutOfBounds;

/// The settings that only a hybrid file takes.
const HYBRID_ONLY: [&str; 3] = ["ignore-end-of-text", "activation", "activation-group"];

pub(crate) fn command(
    asked: Asked<'_>,
    input: impl Read,
    out: &mut impl Write,
    log: &mut impl Write,
) -> Result<(), Stop> {
    let settings = Settings::of(asked, &HYBRID_ONLY)?;
    let path = settings.path(MODEL).ok_or("missing --model");
    let read = || path.and_then(Directory::open);
    let unread = match settings.under(&model::OPEN) {
        // This refusal quotes the bound of the file: it is read to say it.
        Err(OutOfBounds { name: "context", .. }) => settings.under(&Directory::limits(&read()))?,
        unread => unread?,
    };
    if let Some(name) = HYBRID_ONLY.iter().find(|name| settings.given(name)) {
        return Err(Stop::Refused(format!("--{name}: needs a hybrid model file")));
    }
    let Options { threads, budget, .. } = Options::of(&unread);
    let threads = engine::threads(threads)?;
    let directory = hold_file(budget).map(|()| read());
    let resolved = match &directory {
        Ok(directory) => settings.under(&Directory::limits(directory))?,
        Err(_) => unread,
    };
    if let (Some(true), Ok(Ok(directory))) = (resolved.switched("think"), &directory) {
        hybrid::may_think(directory.thinks()?)?;
    }
    let (options, storage) = (Options::of(&resolved), kv::format(&resolved)?);
    if options.settings {
        trace::write(log, &resolved, &settings, Some(threads))?;
    }
    // The directory ends with the plan: the loader takes the whole file.
    if let (true, directory) = (options.plan || options.budget.is_some(), directory?) {
        let held = (options.context, storage);
        let plan = NativePlan::of(&directory?, held, threads, options.budget)?;
        if options.plan {
            return write_plan(out, options.context, &plan);
        }
    }
    let given = Given::of(&resolved, input)?;
    model::with_dense(path?, options.context, |model| {
        let prompt = model.asked(&settings, &resolved, given)?;
        // The admitted count of threads is kept even if the CPU set changes.
        let prepared = model.prepare_in(storage, Some(threads))?;
        model.write(prepared, &prompt, options.limit, options.trace, out, log)
    })?;
    Ok(())
}
