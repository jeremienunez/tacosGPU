//! One small file, served by the processor alone, then by a card alone: the two models that the
//! module of a page has. Each request has the same tokens, the same text and the same end.
//!
//! The processor serves the first family only, and computes it without rounding: the file is one
//! of that family, and the card is given the same rule. No tolerance stands here, since a token
//! is the same or is another.
#[path = "../../tests/support/small.rs"]
mod small;

use super::judge::Machine;
use small::heard::Heard;
use small::paper::{published, Paper};
use small::Small;
use tacosgpu_web::card::Graphics;
use tacosgpu_web::file::{Admitted, PIECE};
use tacosgpu_web::processor::Processor;
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::{Asked, Served};
use tacosgpu_web::{Refusal, Stop};

/// The places of the text, which the file declares: more than two stripes of 32, the places that
/// the kernels of a card lay together.
const CONTEXT: u32 = 70;
/// A text of one token. The fourth token of its answer ends the texts of a second file.
const SHORT: &str = "a";
const ENDING: usize = 3;
/// Letters of one, two and three bytes, past the first stripe.
const LETTERS: &str = "Où est passé le café ? Près de l’été, à côté.";
/// What the page gives for a card, beside the tokens of a submission. The processor reads the
/// context alone, and takes it from the file as the card does.
const GIVEN: &str =
    "activation=float\nkv-format=f32\nkv-home=card\nplacement=card\nlanes=16\nsteps=";
const STEPS: [u32; 2] = [1, 16];

/// What a page hears of an answer: its end, the tokens of the prompt that were taken, the tokens
/// given, the text of each, and how many times that text was ended.
type Told = (Result<Stop, Refusal>, Vec<usize>, Vec<u32>, Vec<String>, usize);

/// What is asked of each model, in this order: every quota around an end, prompts that fill the
/// context or pass it, and a text again after the others.
fn requests() -> Vec<(Input, String, Option<u64>)> {
    let places = CONTEXT as usize;
    let text = |text: &str, quota| (Input::Text, text.to_owned(), quota);
    let short = [Some(1), Some(3), Some(4), Some(40), Some(u64::from(CONTEXT)), None];
    let mut all: Vec<_> = short.into_iter().map(|quota| text(SHORT, quota)).collect();
    all.extend([
        text(LETTERS, Some(8)),
        text(LETTERS, None),
        text(&SHORT.repeat(places - 1), None),
        text(&SHORT.repeat(places), None),
        text(&SHORT.repeat(places + 1), None),
        (Input::Ids, "63,322,598,0".to_owned(), None),
        (Input::Ids, "63,600".to_owned(), None),
        text(SHORT, None),
    ]);
    all
}

/// Open the file with these settings, then have every request answered. Says what the page hears,
/// and the blocks that each account names.
fn answers(module: &mut dyn Served, settings: &str, file: &[u8]) -> Vec<(Told, String)> {
    module.choose(settings.as_bytes()).expect("the settings");
    module.load(&Paper::by(PIECE, file)).expect("the file");
    let answer = |(input, bytes, quota): (Input, String, Option<u64>)| {
        let (heard, asked) = (Heard::all(), Asked { input, bytes: bytes.as_bytes(), quota });
        let end = module.answer(&asked, &heard);
        let account = module.account().expect("a model").ended(&asked, &end);
        let blocks = account.split_once("\"blocks\":[").and_then(|(_, rest)| rest.split_once(']'));
        let blocks = blocks.expect("the homes of the blocks").0.to_owned();
        let Heard { prompts, ids, pieces, ends, .. } = heard;
        ((end, prompts.take(), ids.take(), pieces.take(), ends.get()), blocks)
    };
    requests().into_iter().map(answer).collect()
}

/// The processor for the whole file, then a card for the whole file.
pub fn same_answers<M: Machine>(machine: &M) {
    let mut end = None;
    for name in ["free", "ending"] {
        let model = Small::new().square().declaring(CONTEXT);
        let model = if let Some(token) = end { model.ending(token) } else { model };
        let file = model.bytes();
        let list: &'static [Admitted] = vec![published(&file)].leak();
        let right = answers(&mut Processor::admitting(list), "", &file);
        // The answer to the last request, which is `SHORT` without a quota.
        end = right.last().and_then(|(told, _)| told.2.get(ENDING).copied());
        let count = |end: fn(&Told) -> bool| right.iter().filter(|(told, _)| end(told)).count();
        let ends = [
            count(|told| told.0 == Ok(Stop::Limit)),
            count(|told| told.0 == Ok(Stop::Eos)),
            count(|told| told.0 == Ok(Stop::Context)),
            count(|told| told.0.is_err()),
        ];
        let tokens: usize = right.iter().map(|(told, _)| told.2.len()).sum();
        // The text of `ending` is the only one that meets its end.
        let every = ends[0] > 0 && (ends[1] > 0) == (name == "ending") && ends[2] > 0;
        let line = format!(
            "{name}: the processor gives {tokens} tokens; its requests end {ends:?} times at the \
             quota, at the end of the text, at the one of the context, and refused"
        );
        machine.say(every && ends[3] == 2, &line);
        for steps in STEPS {
            let mut card = Graphics::new(machine.adapter(), list);
            let given = answers(&mut card, &format!("{GIVEN}{steps}\n"), &file);
            let mut same = 0;
            for (at, ((told, on), (wanted, off))) in given.iter().zip(&right).enumerate() {
                let homes = (on.as_str(), off.as_str());
                let homes = homes == (r#""card","card""#, r#""processor","processor""#);
                same += usize::from(told == wanted && homes);
                if !(told == wanted && homes) {
                    let line = format!("{name}, by {steps}, request {at}: {told:?} for {wanted:?}");
                    machine.say(false, &line);
                }
            }
            drop(card);
            let whole = same == right.len() && machine.left() == [0, 0];
            let line = format!(
                "{name}: by {steps} tokens a submission, {same} requests of {} have on the card \
                 the tokens, the text and the end of the processor",
                right.len()
            );
            machine.say(whole, &line);
        }
    }
}
