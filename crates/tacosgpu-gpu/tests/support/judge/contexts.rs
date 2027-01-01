//! The place that is kept for a text changes nothing: the keys and values held in several pieces,
//! then the same request at every context.
use super::first_family::{beside, prompt};
use super::hybrids;
use super::small::Small;
use super::small_files::{self, hybrid, DENSE};
use super::Machine;
use hybrid::file::{directory, record, written};
use tacosgpu_core::{Activation, ModelWeights};
use tacosgpu_gpu::{Choices, Model, Plan};

/// What the files of the large hybrids declare: a small one that declares as much has the same
/// kernels, with more places.
const DECLARED: u32 = 262_144;
/// The places beside the last whole piece of a text that fills three of them.
const BESIDE: u64 = 7;
/// The tokens of a request, before those that follow it.
pub const FIRST: u64 = 5;

/// The file of a small model. A hybrid declares a long context there, the other one has its own.
pub fn file(name: &str) -> Vec<u8> {
    if name == DENSE {
        return small_files::file(name);
    }
    let mut directory = directory(name);
    directory.set("qwen35.context_length", record::directory::u32_value(DECLARED));
    written(name, &directory)
}

/// A text of `length` tokens of this model.
pub fn text(name: &str, model: &dyn Model, length: usize) -> Vec<u32> {
    match name {
        DENSE => prompt(length, model.vocabulary() as usize),
        _ => hybrids::text(name).into_iter().cycle().take(length).collect(),
    }
}

/// A card whose bindings are as small as a model allows.
pub struct Narrow {
    /// The bytes of a binding, and the places that a piece of keys and values then holds.
    pub binding: u64,
    pub piece: u64,
    /// The places of a text that fills two pieces and a part of a third.
    pub text: u64,
}

/// The card that holds the keys and values of this model in the smallest pieces, for contexts of
/// up to twice its text. The rows that follow the context are small beside a table.
pub fn narrow(model: &dyn Model, of: impl Fn(u64) -> Choices) -> Narrow {
    let at = |context| {
        let plan = Plan::new(model, &of(context), &small_files::offer()).expect("a plan");
        let largest = plan.buffers().iter().map(|buffer| buffer.bytes).max().expect("a buffer");
        let (bytes, step) = (plan.places().bytes, plan.places().step);
        let binding = largest.max(bytes * step);
        (binding, binding / bytes / step * step)
    };
    let (_, piece) = at(1);
    let text = 2 * piece + BESIDE;
    let (binding, same) = at(2 * text);
    assert_eq!(piece, same, "a row that follows the context made the pieces larger");
    Narrow { binding, piece, text }
}

/// The lengths of a text before, on and after the end of a piece of this many places.
fn around(piece: u64) -> [u64; 5] {
    [piece - 1, piece, piece + 1, 2 * piece, 2 * piece + 1]
}

/// The words of the scores after each of these texts.
fn scores<M: Machine>(small: &mut Small<'_, M>, texts: &[Vec<u32>]) -> Vec<Vec<u32>> {
    let after = |text: &Vec<u32>| {
        small.choice(text);
        small.words(None, "logits")
    };
    texts.iter().map(after).collect()
}

/// A text that fills two pieces and a part of a third, kernel by kernel beside the processor.
/// Then its scores beside those of a card that holds it in one piece, to the last bit.
pub fn in_pieces<M: Machine>(machine: &M, name: &str) {
    let bytes = file(name);
    small_files::with(name, &bytes, |gguf, model| {
        let of = |context| Choices { steps: 1, ..small_files::choices(model, context) };
        let Narrow { binding, piece, text: context } = narrow(model, of);
        let file = (gguf, &bytes[..]);
        if name == DENSE {
            let weights = ModelWeights::read(gguf).expect("its weights");
            let choices = Choices { activation: Activation::Float, ..of(context) };
            let mut small = Small::one_at_a_time(machine, file, model, &choices, Some(binding));
            small.calls();
            let read = text(name, model, FIRST as usize);
            let (written, _) = small.answer(&read, usize::MAX);
            let weights = (&weights, context as usize);
            let label = format!("{name}, pieces of {piece}");
            beside((machine, &small, &label), weights, choices.activation, (&read, &written));
        } else {
            hybrids::beside(machine, (name, &bytes), context, Some(binding));
        }
        let lengths: Vec<_> = around(piece).into_iter().chain([context]).collect();
        let texts = lengths.iter().map(|&length| text(name, model, length as usize));
        let texts: Vec<_> = texts.collect();
        let mut found = [Some(binding), None].map(|binding| {
            scores(&mut Small::narrow(machine, file, model, &of(context), binding), &texts)
        });
        let [pieces, whole] = [0, 1].map(|at| std::mem::take(&mut found[at]));
        for ((length, pieces), whole) in lengths.iter().zip(pieces).zip(whole) {
            let line = format!("{name}, {length} tokens, pieces of {piece} or one: the same bits");
            machine.say(pieces == whole, &line);
        }
    });
}

/// A request that fills the smallest context, then the same in larger ones up to the one that
/// the file declares: the same tokens, and after each token the same scores to the last bit.
pub fn at_every_context<M: Machine>(machine: &M, name: &str) {
    let bytes = file(name);
    small_files::with(name, &bytes, |gguf, model| {
        let of = |context| Choices { steps: 1, ..small_files::choices(model, context) };
        let (Narrow { binding, piece, text: least }, most) = (narrow(model, of), model.context());
        let mut contexts = vec![least, least + 1, 2 * least];
        contexts.extend((0..).map(|n| 1024 << (2 * n)).take_while(|&context| context < most));
        contexts.push(most);
        let read = text(name, model, FIRST as usize);
        let lengths = (1..=FIRST).chain(around(piece)).chain([least]);
        let texts: Vec<_> = lengths.map(|length| text(name, model, length as usize)).collect();
        for binding in [Some(binding), None] {
            let mut first = None;
            for &context in &contexts {
                // A piece for every few places of a long context is more buffers than any card
                // has use for.
                if binding.is_some() && context > 2 * least {
                    continue;
                }
                let mut small =
                    Small::narrow(machine, (gguf, &bytes), model, &of(context), binding);
                let (written, _) = small.answer(&read, least as usize - read.len());
                let found = (written, scores(&mut small, &texts));
                let places = small.plan().places();
                let pieces = places.whole.div_ceil(places.most);
                let wanted = first.get_or_insert_with(|| found.clone());
                let apart =
                    found.1.iter().zip(&wanted.1).position(|(found, wanted)| found != wanted);
                let line = format!(
                    "{name}, context {context}, pieces: {pieces}: {} tokens written, the scores of \
                     {} texts, the first with other bits: {apart:?}",
                    found.0.len(),
                    texts.len(),
                );
                machine.say(found.0 == wanted.0 && apart.is_none(), &line);
            }
        }
    });
}
