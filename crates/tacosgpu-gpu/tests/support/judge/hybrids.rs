//! The two small hybrids, held to the record of their states: every first choice, the scores
//! after each token, the memories after the last one, and the text that follows.
use super::gaps::{bound, near};
use super::small::Small;
use super::small_files::{self, hybrid};
use super::Machine;
use hybrid::parts::state;
use tacosgpu_core::{BlockKind, GenerationStep, HybridConfiguration};
use tacosgpu_gpu::Choices;

/// The places of the longest text of a small hybrid: what its file declares.
const CONTEXT: u64 = 32;
/// The tokens of a submission, beside one at a time.
const MANY: u64 = 16;

/// What the convolution keeps, in the order of the record: token after token. A card keeps
/// channel after channel.
fn by_token(memory: &[f32], kept: usize) -> Vec<f32> {
    let channels = memory.len() / kept;
    (0..memory.len()).map(|at| memory[at % channels * kept + at / channels]).collect()
}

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
        let kept = configuration.recurrent().kernel() - 1;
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
                let last = by_token(&small.row(Some(block), "convolution"), kept);
                let what = format!("{name}, block {block}, convolution");
                near(machine, &what, &last, &wanted("convolution"), limit);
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
