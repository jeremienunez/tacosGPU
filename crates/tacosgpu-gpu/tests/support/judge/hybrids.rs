//! The two small hybrids, held to the record of their states: every first choice, the scores
//! after each token, the memories after the last one, and the text that follows. Then to the
//! processor, for every kernel of every token up to the end of the context.
use super::follow::Follow;
use super::gaps::{bound, near};
use super::hybrid_steps::{by_channel, Steps};
use super::small::Small;
use super::small_files::{self, hybrid};
use super::Machine;
use hybrid::parts::state;
use tacosgpu_core::{BlockKind, GenerationStep, HybridConfiguration, HybridWeights};
use tacosgpu_gpu::Choices;

/// The places of the longest text of a small hybrid: what its file declares.
const CONTEXT: u64 = 32;
/// The tokens of a submission, beside one at a time.
const MANY: u64 = 16;

/// The small hybrid `name` against its record.
pub fn as_recorded<M: Machine>(machine: &M, name: &str) {
    let (.., record) = hybrid::RECORDS
        .into_iter()
        .find(|(model, rule, _)| (*model, *rule) == (name, "int8/32"))
        .expect("a record");
    let list = |kind| hybrid::tokens(record, kind);
    let (text, choices, generated) = (list("text"), list("choices"), list("generated"));
    let bytes = small_files::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        let configuration = HybridConfiguration::read(gguf).expect("its figures");
        let channels = configuration.recurrent().projected_len();
        let limit = bound("states", "scaled");
        let of = |steps| Choices { steps, ..small_files::choices(model, CONTEXT) };
        let mut small = Small::open(machine, (gguf, &bytes), model, &of(1));
        let scores = state(record, "scores");
        for (place, (wanted, &best)) in
            scores.chunks(scores.len() / text.len()).zip(&choices).enumerate()
        {
            let chosen = small.choice(&text[..=place]);
            machine.say(chosen == best, &format!("{name}, token {place}: {chosen} for {best}"));
            let what = format!("{name}, token {place}, scores");
            near(machine, &what, &small.row(None, "logits"), wanted, limit);
        }
        for block in 0..configuration.shape().blocks() {
            if configuration.block_kind(block) == Some(BlockKind::Recurrent) {
                let wanted = |memory| state(record, &format!("memory.{block}.{memory}"));
                let last = small.row(Some(block), "convolution");
                let recorded = by_channel(&wanted("convolution"), channels);
                let what = format!("{name}, block {block}, convolution");
                near(machine, &what, &last, &recorded, limit);
                let what = format!("{name}, block {block}, recurrence");
                near(
                    machine,
                    &what,
                    &small.row(Some(block), "recurrent"),
                    &wanted("recurrence"),
                    limit,
                );
            }
        }
        let (follows, _) = small.answer(&text, generated.len());
        machine.say(follows == generated, &format!("{name}, what follows: {follows:?}"));
        // To the end of the context, by one token then by many at a time.
        let one = small.answer(&text, usize::MAX);
        drop(small);
        let many = Small::open(machine, (gguf, &bytes), model, &of(MANY)).answer(&text, usize::MAX);
        let full = one.1 == GenerationStep::ContextFull
            && one.0.len() as u64 == CONTEXT - text.len() as u64;
        machine.say(full, &format!("{name}, to the end: {} tokens, {:?}", one.0.len(), one.1));
        machine.say(one == many, &format!("{name}, {MANY} tokens at a time: the same {many:?}"));
    });
}

/// Every row that the kernels leave for the small hybrid `name`, block by block and token by
/// token, against the processor: its text, then what follows to the end of the context.
pub fn beside_the_processor<M: Machine>(machine: &M, name: &str) {
    beside(machine, (name, &small_files::file(name)), CONTEXT, None);
}

/// The same for a file of this model, in a context of `context` places. The bindings of the card
/// see no more than `binding` bytes: its keys and values then take several pieces.
pub fn beside<M: Machine>(
    machine: &M,
    (name, bytes): (&str, &[u8]),
    context: u64,
    binding: Option<u64>,
) {
    let text = text(name);
    small_files::with(name, bytes, |gguf, model| {
        let weights = HybridWeights::read(gguf).expect("its weights");
        let choices = Choices { steps: 1, ..small_files::choices(model, context) };
        let mut small = Small::one_at_a_time(machine, (gguf, bytes), model, &choices, binding);
        small.calls();
        let (written, _) = small.answer(&text, usize::MAX);
        let whole = [&text[..], &written].concat();
        let follow = Follow::new(&small, bound("states", "scaled"), bound("near_tie", "within"));
        let places = small.plan().places();
        let pieces = places.whole.div_ceil(places.most);
        let mut steps = Steps::new(follow, &weights, [context as usize, places.most as usize]);
        let done = whole.iter().enumerate().try_for_each(|(place, &token)| {
            let (best, follows) = (steps.token(token)?, whole.get(place + 1));
            match (best, follows) {
                (Some(best), Some(&token)) if best != token => {
                    Err(format!("token {place}: {token} was chosen for {best}"))
                }
                _ => Ok(()),
            }
        });
        let name = format!(
            "{name}, {} tokens read, {} written, pieces: {pieces}",
            text.len(),
            written.len()
        );
        steps.follow.verdict(machine, &name, done);
    });
}

/// What a card writes after the text of the record, to the end of the context. `beside_the_processor`
/// holds every row that it comes from.
#[allow(dead_code)]
pub fn to_the_end<M: Machine>(machine: &M, name: &str) -> Vec<u32> {
    let bytes = small_files::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        let choices = small_files::choices(model, CONTEXT);
        Small::open(machine, (gguf, &bytes), model, &choices).answer(&text(name), usize::MAX).0
    })
}

/// The text of the record of the small hybrid `name`.
pub fn text(name: &str) -> Vec<u32> {
    let mut records = hybrid::RECORDS.into_iter();
    let (.., record) = records.find(|(model, ..)| *model == name).expect("a record");
    hybrid::tokens(record, "text")
}
