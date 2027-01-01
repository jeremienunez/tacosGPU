//! One command on a graphics card, whatever drives the card.
//!
//! - pinned is an admitted file of either family: its directory, then the whole of it.
//! - family is what the directory of a model says to a card.
//! - choices gives to the plan what the settings say.
//! - words says why a card did not answer, with the names of the options.
//!
//! In this order: the directory is read, and gives the bounds of the settings; the card is
//! found; a conversation of several turns is read; the plan is made and opened, which takes its
//! memory; any other prompt is read; the file is proven, laid on the card and let go; only then
//! are the tokens computed. The processor computes none of them, whatever goes wrong.
mod choices;
mod family;
mod pinned;
mod words;

use crate::arguments::Asked;
use crate::command::{Options, Stop, MODEL};
use crate::defaults::Settings;
use crate::input::Given;
use crate::output::text_of;
use crate::{hybrid, trace, Admitted, Model};
use family::Family;
use pinned::Pinned;
use std::io::{Read, Write};
use tacosgpu_core::{GenerationStep, GreedyRequest, Limits, ReplyOut};
use tacosgpu_gpu::{open, Adapter, Answer, Plan, Trouble};

const NO_CARD: &str = "no graphics card was found on this machine";
const ALONE: &str = "--threads: needs --backend cpu";

/// Answer one command on the card that `find` gives.
pub(crate) fn command<A: Adapter>(
    asked: Asked<'_>,
    admitted: &[Admitted],
    find: impl FnOnce() -> Option<A>,
    input: impl Read,
    (out, log): (&mut impl Write, &mut impl Write),
) -> Result<(), Stop> {
    let settings = Settings::of(asked, &[])?;
    if settings.given("threads") {
        return Err(Stop::Refused(ALONE.into()));
    }
    let Some(path) = settings.path(MODEL) else {
        settings.under(&Limits::unknown())?;
        return Err("missing --model".into());
    };
    let file = Pinned::of(path, admitted);
    file.with_directory(|model| Ok(answer(&settings, &file, model, find, input, (out, log))))?
}

/// The same, once the directory of the file is read.
fn answer<A: Adapter>(
    settings: &Settings<'_>,
    file: &Pinned<'_>,
    model: &Model<'_, '_>,
    find: impl FnOnce() -> Option<A>,
    input: impl Read,
    (out, log): (&mut impl Write, &mut impl Write),
) -> Result<(), Stop> {
    let family = Family::read(&model.gguf)?;
    let resolved = settings.under(&family.limits())?;
    let options = Options::of(&resolved);
    hybrid::held(settings, &resolved, &model.gguf)?;
    if options.settings {
        trace::write(log, &resolved, settings, None)?;
    }
    let described = family.described();
    let choices = choices::of(&resolved, described.blocks())?;
    let found = find().ok_or_else(|| words::failed(NO_CARD))?;
    if options.plan {
        let plan = Plan::new(&*described, &choices, &found.offer());
        return write_plan(out, &plan.map_err(|refusal| words::stopped(&refusal.into()))?);
    }
    let given = Given::of(&resolved, input)?;
    let mut loading =
        open(&*described, &choices, &model.gguf, found).map_err(|why| words::stopped(&why))?;
    let model = model.at(options.context);
    let (prompt, reply) = (model.asked(settings, &resolved, given)?, model.reply(&resolved)?);
    let stops = match resolved.switch("ignore-end-of-text") {
        true => Vec::new(),
        false => family.stops(&model)?,
    };
    // The card has the weights: the file does not stay in the memory of the machine.
    loading.take(0, &file.proven()?).map_err(|why| words::stopped(&why))?;
    let mut card = loading.finish().map_err(|why| words::stopped(&why))?;
    let request = GreedyRequest { prompt: &prompt, stops: &stops, limit: options.limit };
    let answer = Answer::new(&mut card, &request, &|| false);
    let answer = answer.map_err(|why| words::stopped(&why))?;
    let stop = write_answer(&model, (options.trace, reply), answer, out, log)?;
    if options.settings {
        let whole = card.plan().whole().map_err(|no| words::stopped(&no.into()))?;
        trace::held(log, card.bytes(), whole)?;
    }
    writeln!(log, "{stop}").map_err(|_| "cannot report stop reason".into())
}

/// Write the tokens as they come, then give why none follows. A card that is full once the text
/// started ends it, as the context does: the tokens that were given stay, and the reason is told.
fn write_answer(
    model: &Model<'_, '_>,
    (trace, reply): (bool, ReplyOut),
    mut answer: Answer<'_>,
    out: &mut impl Write,
    log: &mut impl Write,
) -> Result<String, Stop> {
    let mut end = Ok(GenerationStep::Limit);
    let next = || {
        end = answer.step();
        Ok(match end {
            Ok(GenerationStep::Token(token)) => Some(token),
            _ => None,
        })
    };
    let decode = |id, bytes: &mut [u8]| model.tokenizer.token_bytes(id, bytes);
    text_of(model.longest, (trace, reply), out, log, next, decode)?;
    match end {
        Ok(stop) => Ok(format!("stop {stop:?}")),
        Err(why @ Trouble::Memory { .. }) => Ok(format!("{}\nstop Memory", words::said(&why))),
        Err(why) => Err(words::stopped(&why)),
    }
}

/// The plan of a request on a card, as one line of JSON: what it takes when the model opens, then
/// with the keys and values of the whole context.
fn write_plan(out: &mut impl Write, plan: &Plan) -> Result<(), Stop> {
    let counted = || Ok((plan.with(plan.places().least(1))?, plan.whole()?));
    let (opening, whole) = counted().map_err(|refusal| words::stopped(&Trouble::Plan(refusal)))?;
    writeln!(
        out,
        "{{\"backend\":\"gpu\",\"opening_bytes\":{opening},\"required_bytes\":{whole},\
         \"kv_bytes_per_token\":{}}}",
        plan.places().token()
    )
    .map_err(|_| Stop::Quiet)
}
