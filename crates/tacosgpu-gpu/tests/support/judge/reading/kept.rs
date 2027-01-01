//! What a card keeps of a text, read from outside, and where two readings part.
use super::super::small::Small;
use super::super::Machine;
use tacosgpu_gpu::Words;

/// The bytes of a word of the card.
const WORD: u64 = 4;

/// A row that a card keeps: its name and its words.
pub struct Row {
    name: String,
    words: Vec<u32>,
}

/// Every buffer of the plan that remembers the text, the scores, then each piece of the keys and
/// values. Without `sent`, the word where the last submission started is left as zero: it says
/// how the text was cut, not what the card computed.
pub fn kept<M: Machine>(small: &Small<'_, M>, sent: bool) -> Vec<Row> {
    let plan = small.plan();
    let text = plan.words().expect("a text on the card");
    let mut all = Vec::new();
    for (place, buffer) in plan.buffers().iter().enumerate() {
        if !(buffer.part.remembers() || buffer.name == "logits") {
            continue;
        }
        let mut words = small.words(buffer.block, &buffer.name);
        if !sent && place == text.buffer {
            words[(text.start / WORD + Words::START) as usize] = 0;
        }
        all.push(Row { name: buffer.full_name(), words });
    }
    for (place, (id, bytes)) in small.pieces().into_iter().enumerate() {
        let name = format!("piece {place} of the keys and values");
        all.push(Row { name, words: small.read(id, (bytes / WORD) as usize) });
    }
    all
}

/// The hidden row that the last token read left, the one of rank `rank` in its submission. No
/// buffer that remembers the text holds what the last block gives for it.
pub fn hidden<M: Machine>(small: &Small<'_, M>, rank: usize) -> Row {
    let words = small.words(None, "hidden");
    let width = words.len() / small.plan().batch() as usize;
    let words = words[rank * width..(rank + 1) * width].to_vec();
    Row { name: "hidden of the last token read".to_owned(), words }
}

/// The first word of `found` that is not the one of `wanted`: its row, its place and both words.
pub fn apart(found: &[Row], wanted: &[Row]) -> Option<String> {
    if found.len() != wanted.len() {
        return Some(format!("{} rows for {}", found.len(), wanted.len()));
    }
    found.iter().zip(wanted).find_map(|(found, wanted)| {
        let (name, length) = (&found.name, found.words.len());
        if *name != wanted.name || length != wanted.words.len() {
            let (other, longer) = (&wanted.name, wanted.words.len());
            return Some(format!("{name} of {length} words for {other} of {longer}"));
        }
        let at = found.words.iter().zip(&wanted.words).position(|(one, other)| one != other)?;
        let (one, other) = (found.words[at], wanted.words[at]);
        let values = [one, other].map(f32::from_bits);
        Some(format!("{name}, word {at}: {one:#010x} for {other:#010x}, {values:?}"))
    })
}
