//! The calls of a batch, for the pieces that a text holds.
use super::token::develop;
use super::{Call, Plan};
use crate::kernel::batch::{BatchProduct, Follows};

impl Plan {
    /// What a batch of `count` tokens runs, in order, from two of them to `batch`. As for
    /// `token`, `pieces` says how many pieces of a block hold the text, these tokens included:
    /// the last one receives them.
    pub fn together(&self, pieces: impl Fn(usize) -> usize, count: u64) -> Vec<Call> {
        assert!((2..=self.batch()).contains(&count), "a batch of {count} tokens");
        // A plan counts the tokens of its batch on 32 bits, and one list for each packet.
        let (lines, packets) = (count as u32, count.div_ceil(BatchProduct::TOKENS) as usize);
        let mut calls = Vec::new();
        for computation in &self.work.batch {
            match computation {
                Follows::Lines(call) => {
                    calls.push(Call { groups: [call.groups[0], lines], ..call.clone() });
                }
                Follows::Once(call) => calls.push(call.clone()),
                Follows::Packets(all) => calls.push(all[packets - 1].clone()),
                Follows::Alone(tokens) => {
                    for step in tokens.iter().take(lines as usize).flatten() {
                        develop(step, &pieces, &mut calls);
                    }
                }
            }
        }
        calls
    }
}
