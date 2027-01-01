//! The small model of the first family, held to the processor under the same rule: after every
//! kernel of every token, the rows of the card are those of the processor.
use super::first_steps::Steps;
use super::follow::Follow;
use super::gaps::bound;
use super::small::Small;
use super::small_files::{self, DENSE};
use super::Machine;
use tacosgpu_core::{Activation, GenerationStep, Greedy, ModelWeights};
use tacosgpu_gpu::Choices;

/// The places of the text: more than two stripes of 32, the places that the kernels lay together.
const CONTEXT: usize = 70;
/// The lengths of the prompts: before, on and after the end of a stripe, and the whole context.
const PROMPTS: [usize; 9] = [1, 2, 31, 32, 33, 37, 64, 69, 70];
/// The tokens that follow each of them, at most.
const WRITTEN: usize = 12;
/// The tokens of a submission, beside one at a time.
const MANY: u64 = 16;
/// The bound of a row, by its largest value. The processor adds 256 values of 32 bits in 64
/// bits, the card in 32: some 2^-24 for each of the sixteen sums that a value goes through.
const ROWS: f64 = 1e-5;

/// A prompt of this length, drawn.
fn prompt(length: usize, vocabulary: usize) -> Vec<u32> {
    (0..length).map(|n| ((n * n * 31 + 7 * length + 5 * n) % vocabulary) as u32).collect()
}

/// Take the processor through the text that `small` has just computed: `prompt`, then the tokens
/// `written`. Says whether every kernel is right, or the first one that is not.
fn beside<M: Machine>(
    (machine, small, name): (&M, &Small<'_, M>, &str),
    weights: &ModelWeights<'_, '_>,
    activation: Activation,
    (prompt, written): (&[u32], &[u32]),
) {
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let follow = Follow::new(small, ROWS, bound("near_tie", "within"));
    let (text, piece) = ([prompt, written].concat(), small.plan().places().most as usize);
    let mut steps = Steps::new(follow, weights, activation, &text, piece);
    let mut cache = vec![0.0; configuration.cache_len(CONTEXT).expect("a cache")];
    let mut state = vec![0.0; shape.embedding];
    let mut work = vec![0.0; configuration.block_working_len(CONTEXT).expect("a working row")];
    let rows = (&mut cache[..], &mut state[..], &mut work[..]);
    // The last token that was chosen goes through no block, unless it took the last place: the
    // card then looks for one more, and has no room for it.
    let gone = if text.len() == CONTEXT { text.len() } else { text.len() - 1 };
    let stopped = Greedy::new_with(weights, &text[..gone], 0, 0, rows, &mut steps).err();
    let Steps { mut follow, wrong, .. } = steps;
    let name = format!("{name}, {} tokens read, {} written", prompt.len(), written.len());
    let wrong = wrong.or(stopped.map(|why| why.to_string()));
    let wrong = wrong.or(follow.next().map(|kernel| format!("{kernel} came after the text")));
    if let Some(wrong) = wrong {
        return machine.say(false, &format!("{name}: {wrong}"));
    }
    let (worst, place) = &follow.worst;
    let line = format!(
        "{name}: {} calls, {} rows, the largest gap {worst:.1e} at {place}; {} values on the other \
         side of a tie, at most {:.1e} of a step from it",
        follow.ran, follow.rows, follow.beside.count, follow.beside.farthest,
    );
    machine.say(true, &line);
}

/// The small model of the first family against the processor.
pub fn as_computed<M: Machine>(machine: &M, activation: Activation) {
    let (name, bytes) = (format!("dense {activation:?}"), small_files::file(DENSE));
    small_files::with(DENSE, &bytes, |gguf, model| {
        let weights = ModelWeights::read(gguf).expect("its weights");
        let vocabulary = weights.configuration().shape().vocabulary;
        let file = (gguf, &bytes[..]);
        let of =
            |steps| Choices { steps, activation, ..small_files::choices(model, CONTEXT as u64) };
        let mut small = Small::one_at_a_time(machine, file, model, &of(1));
        let mut known = Vec::new();
        for length in PROMPTS {
            let prompt = prompt(length, vocabulary);
            small.calls();
            let (written, _) = small.answer(&prompt, WRITTEN);
            beside((machine, &small, &name), &weights, activation, (&prompt, &written));
            known.push((prompt, written));
        }
        // The same kernels, submitted together as the product does: the same tokens, and the
        // same scores to the last bit.
        let whole = prompt(CONTEXT, vocabulary);
        small.choice(&whole);
        let scores = small.words(None, "logits");
        drop(small);
        let mut small = Small::open(machine, file, model, &of(1));
        for (prompt, written) in &known {
            let (found, _) = small.answer(prompt, WRITTEN);
            let line =
                format!("{name}, {} tokens read: the same {} at one go", prompt.len(), found.len());
            machine.say(found == *written, &line);
        }
        small.choice(&whole);
        let same = small.words(None, "logits") == scores;
        machine.say(same, &format!("{name}, one call or a whole token at a time: the same bits"));
        let one = small.answer(&prompt(5, vocabulary), usize::MAX);
        drop(small);
        let mut small = Small::open(machine, file, model, &of(MANY));
        let many = small.answer(&prompt(5, vocabulary), usize::MAX);
        machine.say(
            one == many && one.1 == GenerationStep::ContextFull,
            &format!("{name}, {MANY} tokens at a time: the same {}, {:?}", many.0.len(), many.1),
        );
    });
}
