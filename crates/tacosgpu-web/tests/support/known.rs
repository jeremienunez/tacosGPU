//! An executor that computes nothing: it gives tokens that the test knows, and keeps what it
//! received.
#![allow(dead_code)]

use tacosgpu_gpu::{Executor, Trouble};

pub struct Known {
    context: u64,
    vocabulary: u64,
    /// What it chooses after every prompt.
    choices: Vec<u32>,
    /// How many tokens each call gives, in turn. It gives no more than are left to choose,
    /// unless it is unruly.
    handfuls: Vec<usize>,
    unruly: bool,
    /// The tokens given and the calls, since the last prompt.
    given: usize,
    calls: usize,
    /// Each prompt that it received, with the most tokens asked after it.
    pub started: Vec<(Vec<u32>, usize)>,
}

impl Known {
    /// An executor of this context, which knows the tokens below `vocabulary`.
    pub fn new(context: u64, vocabulary: u64, choices: &[u32], handfuls: &[usize]) -> Self {
        let (choices, handfuls) = (choices.to_vec(), handfuls.to_vec());
        let (given, calls, started) = Default::default();
        Self { context, vocabulary, choices, handfuls, unruly: false, given, calls, started }
    }

    /// The same, which gives its handfuls whatever it is asked for.
    pub fn unruly(mut self) -> Self {
        self.unruly = true;
        self
    }
}

impl Executor for Known {
    fn context(&self) -> u64 {
        self.context
    }

    fn vocabulary(&self) -> u64 {
        self.vocabulary
    }

    fn start(&mut self, prompt: &[u32], most: usize, _: &dyn Fn() -> bool) -> Result<(), Trouble> {
        self.started.push((prompt.to_vec(), most));
        (self.given, self.calls) = (0, 0);
        Ok(())
    }

    fn next(&mut self, tokens: &mut Vec<u32>) -> Result<(), Trouble> {
        let handful = self.handfuls[self.calls % self.handfuls.len()];
        let left = self.started.last().expect("a prompt first").1 - self.given;
        let count = if self.unruly { handful } else { handful.min(left) };
        tokens.extend(&self.choices[self.given..self.given + count]);
        self.given += count;
        self.calls += 1;
        Ok(())
    }
}
