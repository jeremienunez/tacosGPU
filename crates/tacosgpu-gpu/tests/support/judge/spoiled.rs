//! A value that is infinite, or no number, in the way of a text: in its scores, in what the model
//! remembers, then in the turns of one place. The tokens chosen before that place are given, and
//! none after it. The next answer is served as if nothing had been.
use super::contexts::text;
use super::small::{Ended, Small};
use super::small_files::{self, DENSE};
use super::watched::Spoil;
use super::Machine;
use tacosgpu_core::GenerationStep;
use tacosgpu_gpu::{Choices, Trouble};

/// The places of the text, the tokens of its prompt, and those that follow.
const CONTEXT: u64 = 20;
const PROMPT: usize = 5;
const WRITTEN: usize = 6;
/// The tokens of a submission: one, some of those that follow the prompt, or all of them.
const STEPS: [u64; 3] = [1, 4, 16];
/// The values that no kernel may take for a number.
const WRONG: [f32; 4] = [f32::NAN, -f32::NAN, f32::INFINITY, -f32::INFINITY];
/// What a model remembers: the kernel that reads it, its binding, and its name.
const MEMORIES: [(&str, u32, &str); 2] =
    [("recurrence", 2, "the state"), ("convolution", 2, "the convolution")];

/// A word to spoil: where it is, the place of the token that meets it, and the word.
struct Place {
    what: &'static str,
    kernel: &'static str,
    binding: u32,
    /// The calls of that kernel before the spoiled one.
    after: usize,
    token: usize,
    word: u64,
}

/// What an answer must be when the values of place `broken` are not finite.
fn wanted(right: &[u32], broken: usize) -> (Vec<u32>, Ended) {
    // The last token of the prompt chooses the first one that follows.
    let sound = (broken + 1).saturating_sub(PROMPT);
    match sound < WRITTEN {
        true => (right[..sound].to_vec(), Err(Trouble::NotFinite)),
        false => (right.to_vec(), Ok(GenerationStep::Limit)),
    }
}

/// The places to spoil in the scores of this model, then in each of its memories.
fn places<M: Machine>(small: &Small<'_, M>, right: &[u32], vocabulary: u64) -> Vec<Place> {
    let scores = [(0, 0), (1, vocabulary - 1), (4, right[4].into())];
    let scores = scores.map(|(after, word)| {
        let token = PROMPT - 1 + after;
        Place { what: "a score", kernel: "shortlist", binding: 1, after, token, word }
    });
    let mut places = Vec::from(scores);
    let plan = small.plan();
    for (kernel, binding, what) in MEMORIES {
        let calls = plan.work().calls().map(|call| plan.pipelines()[call.pipeline].entry.name);
        let blocks = calls.filter(|&name| name == kernel).count();
        // In the prompt, at the first token that follows it, then in the last block.
        for (token, block) in [(1, 0), (PROMPT, 0), (PROMPT + 2, 1)] {
            if block < blocks {
                let after = token * blocks + block;
                places.push(Place { what, kernel, binding, after, token, word: 1 });
            }
        }
    }
    places
}

/// The answer stops at the spoiled value, wherever it is, and gives every token before it.
pub fn stops<M: Machine>(machine: &M, name: &str) {
    let bytes = small_files::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        let prompt = text(name, model, PROMPT);
        for steps in STEPS {
            let choices = Choices { steps, ..small_files::choices(model, CONTEXT) };
            let mut small = Small::to_spoil(machine, (gguf, &bytes), model, &choices);
            let (right, end) = small.answer(&prompt, WRITTEN);
            assert_eq!((right.len(), end), (WRITTEN, GenerationStep::Limit), "{name}: whole");
            for place in places(&small, &right, model.vocabulary()) {
                let Place { what, kernel, binding, after, token, word } = place;
                for value in WRONG {
                    small.spoil(Spoil { kernel, after, binding, word, bits: value.to_bits() });
                    let found = small.ended(&prompt, WRITTEN);
                    let spoiled = small.is_spoiled();
                    let next = small.answer(&prompt, WRITTEN).0;
                    let line = format!(
                        "{name}, {value} in {what} at place {token}, {steps} at a time: {} tokens, \
                         then {:?}",
                        found.0.len(),
                        found.1,
                    );
                    let sound = spoiled && found == wanted(&right, token) && next == right;
                    machine.say(sound, &line);
                }
            }
        }
    });
}

/// The same in whole submissions, as the product makes them: the turns of one place are spoiled
/// on the card, and only the token at that place meets them.
pub fn stops_inside_a_submission<M: Machine>(machine: &M) {
    let bytes = small_files::file(DENSE);
    small_files::with(DENSE, &bytes, |gguf, model| {
        let prompt = text(DENSE, model, PROMPT);
        for steps in STEPS {
            let choices = Choices { steps, ..small_files::choices(model, CONTEXT) };
            let mut small = Small::open(machine, (gguf, &bytes), model, &choices);
            let (right, _) = small.answer(&prompt, WRITTEN);
            let turns = small.words(None, "turns");
            let head = turns.len() / CONTEXT as usize;
            for place in 0..PROMPT + WRITTEN {
                let word = place * head + 1;
                let mut sound = 0;
                for value in WRONG {
                    small.put("turns", word as u64, value.to_bits());
                    sound += usize::from(small.ended(&prompt, WRITTEN) == wanted(&right, place));
                    small.put("turns", word as u64, turns[word]);
                    sound += usize::from(small.answer(&prompt, WRITTEN).0 == right);
                }
                let (given, end) = wanted(&right, place);
                let line = format!(
                    "{DENSE}, place {place} spoiled, {steps} at a time: {} tokens, then {end:?}, and \
                     the next answer: {sound} right out of {}",
                    given.len(),
                    2 * WRONG.len(),
                );
                machine.say(sound == 2 * WRONG.len(), &line);
            }
        }
    });
}
