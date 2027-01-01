//! What the host writes for a batch, beyond the words of the text.
use super::OnCard;
use crate::kernel::Words;
use crate::plan::{Part, Zone};
use crate::run::{bytes_of, Card, Memory};
use core::ops::Range;

impl<C: Card> OnCard<C> {
    /// Write how many tokens the batch of `places` has, then for each of them the words that
    /// its kernels read in the place of those of the text: its place, no fault, the place
    /// `end` where the pieces end, and the place where the submission starts. One write holds
    /// them all, each in the zone that the plan gave it.
    pub(super) fn write_batch(&mut self, places: Range<u64>, end: u64) {
        let row = self.taken.each(&self.plan).find(|(buffer, _)| buffer.part == Part::Batch);
        let (row, buffer) = row.expect("a plan with a batch has its row");
        let mut bytes = Vec::new();
        // The zones are in order, and what lies between two of them is padding.
        let mut put = |zone: &Zone, words: &[u32]| {
            bytes.resize(zone.start as usize, 0);
            bytes.extend(bytes_of(words.iter().copied()));
        };
        let (count, tokens) = row.zones.split_first().expect("the zone of the count");
        // A text is counted on 32 bits by the kernels: the plan refused a longer context.
        put(count, &[(places.end - places.start) as u32]);
        let start = places.start as u32;
        for (zone, place) in tokens.iter().zip(places) {
            let mut words = [0; Words::TOKENS as usize];
            words[Words::PLACE as usize] = place as u32;
            words[Words::END as usize] = end as u32;
            words[Words::START as usize] = start;
            put(zone, &words);
        }
        self.card.write(buffer, 0, &bytes);
    }
}
