//! The keys and values that a card keeps in pages of 4 or of 2 bits, held to the processor.
//!
//! A card rounds some ties of its 8-bit products the other way: its rows are not those of the
//! processor to the bit. The pages, the scores and what the attention takes are thus held to
//! what the processor makes of the words that the card itself kept, and the choices to those of
//! the processor in the same format.
//!
//! - `calls`: the kernels of a text, looked at one call after the other.
//! - `expected`: what the processor makes of these words.
//! - `processor`: the choices of the processor.
mod calls;
mod expected;
mod processor;

use super::contexts::{self, Narrow};
use super::first_family::prompt;
use super::gaps::bound;
use super::small::Small;
use super::small_files;
use super::Machine;
use expected::{Shape, PAGE};
use tacosgpu_core::{HybridConfiguration, KvLevels, KvStorage};
use tacosgpu_gpu::Choices;

/// The formats kept in pages, each with the levels of its codes.
const FORMATS: [(KvStorage, KvLevels); 2] =
    [(KvStorage::H4, KvLevels::FOUR_BITS), (KvStorage::H2, KvLevels::TWO_BITS)];
/// The places of the text looked at call by call: two of its pages close.
const PLACES: u64 = 300;
/// The places of the last page of a text in two pieces, beside one whole page.
const BESIDE: u64 = 7;
/// The tokens that are read together.
const BATCH: u64 = 13;

/// Each page that closes, the scores of each token and what its attention takes, then the token
/// chosen at the end.
pub fn as_the_processor<M: Machine>(machine: &M, name: &str) {
    let bytes = contexts::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        let attention = HybridConfiguration::read(gguf).expect("its figures").attention();
        let text = prompt(PLACES as usize - 1, model.vocabulary() as usize);
        let limit = bound("states", "scaled");
        for (format, levels) in FORMATS {
            let choices =
                Choices { steps: 1, kv_format: format, ..small_files::choices(model, PLACES) };
            let mut small = Small::one_at_a_time(machine, (gguf, &bytes), model, &choices, None);
            small.calls();
            let chosen = small.choice(&text);
            let wanted = processor::choices(gguf, &choices, &text);
            let shape = Shape {
                head: attention.head(),
                heads: attention.heads(),
                kv_heads: attention.kv_heads(),
                levels,
                scale: attention.scale(),
            };
            let blocks = small.plan().places().blocks.len();
            let found = calls::walked(&small, shape);
            let label = format!("{name}, {format:?}");
            let all = [text.len() * blocks, text.len() / PAGE * blocks];
            let right = [found.keeps, found.closings] == all && found.wrong.is_none();
            let line = format!(
                "{label}: {} tokens kept, {} pages closed, {} codes on a cut, wrong: {:?}",
                found.keeps, found.closings, found.ties, found.wrong,
            );
            machine.say(right, &line);
            let line = format!("{label}: the scores, a gap of {:.1e}", found.scores);
            machine.say(found.scores <= limit, &line);
            let line = format!("{label}: what the attention takes, a gap of {:.1e}", found.taken);
            machine.say(found.taken <= limit, &line);
            let line = format!("{label}: {chosen} chosen for {:?}", wanted.last());
            machine.say(wanted.last() == Some(&chosen), &line);
        }
    });
}

/// A text that fills a piece and closes a page in the next one: the same scores to the last bit
/// in one piece, in two, and in two read by batches, and the choices of the processor.
pub fn in_pieces_and_batches<M: Machine>(machine: &M, name: &str) {
    let bytes = contexts::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        for (format, _) in FORMATS {
            let of = |context| Choices {
                steps: 1,
                kv_format: format,
                ..small_files::choices(model, context)
            };
            // This text ends soon after its first piece: the rows that follow a longer context
            // would outgrow pages this small, and are not read here.
            let Narrow { binding, piece, .. } = contexts::narrow(model, |_| of(1));
            let context = piece + PAGE as u64 + BESIDE;
            let text = prompt(context as usize - 1, model.vocabulary() as usize);
            let wanted = processor::choices(gguf, &of(context), &text);
            let lengths = [PAGE + 1, piece as usize + 1, text.len()];
            let batched = Choices { steps: BATCH, batch: Some(BATCH), ..of(context) };
            let cards = [(None, of(context)), (Some(binding), of(context))];
            let cards = cards.into_iter().chain([(Some(binding), batched)]);
            let found: Vec<_> = cards
                .map(|(binding, choices)| {
                    let file = (gguf, &bytes[..]);
                    let mut small = Small::narrow(machine, file, model, &choices, binding);
                    let after = lengths.map(|length| {
                        let chosen = small.choice(&text[..length]);
                        (chosen, small.words(None, "logits"))
                    });
                    let places = small.plan().places();
                    let pieces = places.whole.div_ceil(places.most);
                    (after, pieces, small.ready.tally().batches)
                })
                .collect();
            let [(whole, ..), (cut, pieces, _), (read, _, lots)] = &found[..] else {
                unreachable!("three cards")
            };
            let label = format!("{name}, {format:?}, pieces of {piece}");
            let line = format!("{label}: {pieces} pieces, {lots} batches");
            machine.say(*pieces > 1 && *lots > 0, &line);
            for (at, length) in lengths.into_iter().enumerate() {
                let line =
                    format!("{label}, {length} tokens: the same bits in one piece and in two");
                machine.say(whole[at] == cut[at], &line);
                let line = format!("{label}, {length} tokens: the same bits read by batches");
                machine.say(cut[at] == read[at], &line);
                let (chosen, wanted) = (cut[at].0, wanted[length - 1]);
                let line = format!("{label}, {length} tokens: {chosen} chosen for {wanted}");
                machine.say(chosen == wanted, &line);
            }
        }
    });
}
