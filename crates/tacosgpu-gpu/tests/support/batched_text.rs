//! What the tests of a batched reading share: small models whose context holds prompts of more
//! than two batches, a card whose language has the product of a batch, and what it answers.
use crate::small_files::hybrid::file::record::directory::u32_value;
use crate::small_files::strict_card::{words, Script, Seen, StrictCard, Submission};
use crate::small_files::{choices, hybrid, loaded, offer, script, with, HYBRIDS};
use tacosgpu_core::{GenerationStep, GreedyRequest};
use tacosgpu_gpu::{Answer, Choices, LanguageFeature, Limit, Model, Offer, OnCard, Plan};
use tacosgpu_gpu::{Trouble, Words};

/// The context of these models: more than two batches of a submission.
pub const CONTEXT: u64 = 96;
/// The tokens of a submission.
pub const SUBMISSION: u64 = 40;
/// The batches that are tried.
pub const BATCHES: [u64; 4] = [2, 8, 32, SUBMISSION];
/// The tokens of a short answer.
pub const ANSWER: usize = 3;

pub type Ready = OnCard<StrictCard>;

/// The file of a small hybrid model whose context holds `CONTEXT` places.
pub fn long_file(name: &str) -> Vec<u8> {
    let mut directory = hybrid::file::directory(name);
    directory.set("qwen35.context_length", u32_value(CONTEXT as u32));
    hybrid::file::written(name, &directory)
}

/// Runs `test` with each small hybrid model: its name, its file and the model.
pub fn each(mut test: impl FnMut(&str, &dyn Model, &[u8])) {
    for name in HYBRIDS {
        let bytes = long_file(name);
        with(name, &bytes, |_, model| test(name, model, &bytes));
    }
}

/// This card, with the product of a batch in the language of its shaders.
pub fn speaking(card: Offer) -> Offer {
    card.with_language(&[LanguageFeature::PackedDotProduct])
}

/// The whole model on the card, the known tokens of a prompt read by batches of `batch`.
pub fn batched(model: &dyn Model, batch: Option<u64>) -> Choices {
    Choices { steps: SUBMISSION, batch, ..choices(model, CONTEXT) }
}

/// The model on a card of `offer`, its file loaded.
pub fn ready(
    name: &str,
    bytes: &[u8],
    choices: &Choices,
    offer: &Offer,
    script: Script,
) -> (Result<Ready, Trouble>, Seen) {
    with(name, bytes, |gguf, model| loaded((gguf, bytes), model, choices, offer, script))
}

/// A model on a card that holds what WebGPU promises, with what the card saw.
pub fn card(name: &str, bytes: &[u8], model: &dyn Model, choices: &Choices) -> (Ready, Seen) {
    let (card, seen) = ready(name, bytes, choices, &speaking(offer()), script(model));
    (card.expect("a model on its card"), seen)
}

/// A card whose bindings are no larger than the largest buffer of the plan, and the places of
/// a piece of the keys and values there.
fn narrow(model: &dyn Model, choices: &Choices) -> (Offer, u64) {
    let plan = Plan::new(model, choices, &speaking(offer())).expect("a plan");
    let largest = plan.buffers().iter().map(|buffer| buffer.bytes).max().unwrap_or(0);
    let limit = move |limit: Limit| match limit {
        Limit::BufferSize | Limit::BindingSize => Some(largest),
        other => Some(other.guaranteed()),
    };
    let narrow = speaking(Offer::new(limit, &[]));
    let most = Plan::new(model, choices, &narrow).expect("a narrow plan").places().most;
    (narrow, most)
}

/// Batches to try for a cut, the largest first. A piece often holds a power of two of places:
/// some of these do not divide it.
const CUT: [u64; 7] = [SUBMISSION, 32, 8, 7, 5, 3, 2];

/// Choices and a narrow card where a piece cuts a batch, with the places of a piece there: the
/// batch leaves two tokens or more before the end, and two or more follow, so both sides of the
/// end are batches.
pub fn cut(model: &dyn Model, separate: bool) -> (Choices, Offer, u64) {
    let found = CUT.into_iter().find_map(|batch| {
        let choices = Choices { separate, ..batched(model, Some(batch)) };
        let (offer, most) = narrow(model, &choices);
        (most + 2 < CONTEXT && most % batch >= 2).then_some((choices, offer, most))
    });
    found.expect("a batch that a piece cuts")
}

/// A prompt of this model: its tokens are all different from one place to the next.
pub fn prompt(model: &dyn Model, seed: u32, length: u64) -> Vec<u32> {
    (0..length as u32).map(|at| (seed + 3 * at) % model.vocabulary() as u32).collect()
}

/// A request that stops at no token, for `limit` tokens.
pub fn request(prompt: &[u32], limit: usize) -> GreedyRequest<'_> {
    GreedyRequest { prompt, stops: &[], limit }
}

/// Every token of an answer, and how it ended.
pub fn answered(
    card: &mut Ready,
    request: &GreedyRequest<'_>,
) -> (Vec<u32>, Result<GenerationStep, Trouble>) {
    let mut tokens = Vec::new();
    let mut answer = match Answer::new(card, request, &|| false) {
        Ok(answer) => answer,
        Err(trouble) => return (tokens, Err(trouble)),
    };
    loop {
        match answer.step() {
            Ok(GenerationStep::Token(token)) => tokens.push(token),
            end => {
                assert_eq!(answer.step(), end, "an end is said again");
                return (tokens, end);
            }
        }
    }
}

/// The same, from the script alone.
pub fn expected(
    script: &Script,
    request: &GreedyRequest<'_>,
) -> (Vec<u32>, Result<GenerationStep, Trouble>) {
    let (mut text, mut tokens) = (request.prompt.to_vec(), Vec::new());
    loop {
        if tokens.len() == request.limit {
            return (tokens, Ok(GenerationStep::Limit));
        }
        let token = script.chosen(&text);
        if request.stops.contains(&token) {
            return (tokens, Ok(GenerationStep::Eos));
        }
        if text.len() as u64 == CONTEXT {
            return (tokens, Ok(GenerationStep::ContextFull));
        }
        text.push(token);
        tokens.push(token);
    }
}

/// The submissions that the card ran since there were `start` of them.
pub fn since(seen: &Seen, start: usize) -> Vec<Submission> {
    seen.borrow().submissions[start..].to_vec()
}

/// The tokens of each batch of these submissions.
pub fn batches(submissions: &[Submission]) -> Vec<u64> {
    let batches = submissions.iter().filter(|submission| submission.batch);
    batches.map(|submission| submission.tokens.len() as u64).collect()
}

/// The words of the text on the card: the first `length` tokens of it.
pub fn text_of(card: &Ready, seen: &Seen, length: usize) -> Vec<u32> {
    let spot = card.plan().words().expect("a model on a card keeps its text there");
    let held = words(&seen.borrow().buffers[spot.buffer].bytes[spot.start as usize..]);
    held[Words::TOKENS as usize..][..length].to_vec()
}
