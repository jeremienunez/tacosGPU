//! A small model on a card, and what the card holds of it. `buffers` puts words in its buffers
//! and reads them back.
mod buffers;

use super::watched::{Left, Put, Seen, Spoil, Watched};
use super::Machine;
use std::rc::Rc;
use tacosgpu_core::{GenerationStep, Gguf, GreedyRequest};
use tacosgpu_gpu::{
    open, Adapter, Answer, BufferId, Choices, Executor, Model, OnCard, Plan, Trouble,
};

/// The file is given by parts of this many bytes: none of them ends where a tensor does.
const PART: usize = 1009;
/// The bytes of a word of the card.
const WORD: u64 = 4;

/// How an answer ended.
pub type Ended = Result<GenerationStep, Trouble>;

/// The card of a machine, once it is open and watched.
type CardOf<'m, M> = Watched<'m, <<M as Machine>::Adapter as Adapter>::Card>;

/// A small model that is whole on a card.
pub struct Small<'m, M: Machine> {
    machine: &'m M,
    /// The model, which follows its plan.
    pub ready: OnCard<CardOf<'m, M>>,
    seen: Rc<Seen<'m>>,
}

/// The tokens that an executor gives after `prompt`, at most `limit`, and why no other one comes.
/// An end is the last word: asking for one more token gives it again.
pub fn ended(executor: &mut dyn Executor, prompt: &[u32], limit: usize) -> (Vec<u32>, Ended) {
    let (request, mut tokens) = (GreedyRequest { prompt, stops: &[], limit }, Vec::new());
    let mut answer = match Answer::new(executor, &request, &|| false) {
        Ok(answer) => answer,
        Err(why) => return (tokens, Err(why)),
    };
    loop {
        match answer.step() {
            Ok(GenerationStep::Token(token)) => tokens.push(token),
            end => {
                assert_eq!(answer.step(), end, "an answer that ended goes on");
                return (tokens, end);
            }
        }
    }
}

impl<'m, M: Machine> Small<'m, M> {
    /// Open the model of a file on a card of `machine`, and give it the whole file.
    pub fn open(
        machine: &'m M,
        file: (&Gguf<'_, '_>, &[u8]),
        model: &dyn Model,
        choices: &Choices,
    ) -> Self {
        Self::narrow(machine, file, model, choices, None)
    }

    /// The same, on a card whose bindings see no more than `binding` bytes.
    pub fn narrow(
        machine: &'m M,
        file: (&Gguf<'_, '_>, &[u8]),
        model: &dyn Model,
        choices: &Choices,
        binding: Option<u64>,
    ) -> Self {
        Self::seen(machine, file, model, choices, Seen::default().narrow(binding))
    }

    /// The same, on a card that runs its calls one at a time and keeps what each one leaves.
    pub fn one_at_a_time(
        machine: &'m M,
        file: (&Gguf<'_, '_>, &[u8]),
        model: &dyn Model,
        choices: &Choices,
        binding: Option<u64>,
    ) -> Self {
        let read = |buffer, start, words: &mut [u32]| machine.words(buffer, start, words);
        let seen = Seen::one_at_a_time(Box::new(read)).narrow(binding);
        Self::seen(machine, file, model, choices, seen)
    }

    /// The same, where nobody looks at what a call leaves: a word can be spoiled between two.
    pub fn to_spoil(
        machine: &'m M,
        file: (&Gguf<'_, '_>, &[u8]),
        model: &dyn Model,
        choices: &Choices,
    ) -> Self {
        let seen = Seen::one_at_a_time(Box::new(|_, _, _| {}));
        Self::seen(machine, file, model, choices, seen)
    }

    fn seen(
        machine: &'m M,
        (gguf, bytes): (&Gguf<'_, '_>, &[u8]),
        model: &dyn Model,
        choices: &Choices,
        seen: Seen<'m>,
    ) -> Self {
        let seen = Rc::new(seen);
        let adapter = Watched::new(machine.adapter(), seen.clone());
        let mut loading = open(model, choices, gguf, adapter).unwrap_or_else(|why| panic!("{why}"));
        for (at, part) in bytes.chunks(PART).enumerate() {
            loading.take((at * PART) as u64, part).unwrap_or_else(|why| panic!("{why}"));
        }
        let ready = loading.finish().unwrap_or_else(|why| panic!("{why}"));
        Self { machine, ready, seen }
    }

    /// The plan that it follows.
    pub fn plan(&self) -> &Plan {
        self.ready.plan()
    }

    /// The tokens that follow `prompt`, at most `limit`, and why no other one does.
    pub fn answer(&mut self, prompt: &[u32], limit: usize) -> (Vec<u32>, GenerationStep) {
        let (tokens, end) = self.ended(prompt, limit);
        (tokens, end.unwrap_or_else(|why| panic!("{why}")))
    }

    /// The same, when a trouble may end the answer.
    pub fn ended(&mut self, prompt: &[u32], limit: usize) -> (Vec<u32>, Ended) {
        ended(&mut self.ready, prompt, limit)
    }

    /// Spoil a word in the next text, on a card that runs its calls one at a time.
    pub fn spoil(&self, spoil: Spoil) {
        *self.seen.spoil.borrow_mut() = Some(spoil);
    }

    /// Put a word in the row `name` of the card before its next submission.
    pub fn put(&self, name: &str, word: u64, bits: u32) {
        let (buffer, start, _) = self.place(None, name);
        let (start, bytes) = (start + word * WORD, bits.to_le_bytes().to_vec());
        self.seen.put.borrow_mut().push(Put { after: 0, buffer, start, bytes });
    }

    /// Whether the word to spoil was spoiled.
    pub fn is_spoiled(&self) -> bool {
        self.seen.spoil.borrow().is_none()
    }

    /// The token that follows `text`. The rows of the card are then those of the last token of
    /// `text`: none is computed ahead.
    pub fn choice(&mut self, text: &[u32]) -> u32 {
        let mut chosen = Vec::new();
        self.ready.start(text, 1, &|| false).unwrap_or_else(|why| panic!("{why}"));
        self.ready.next(&mut chosen).unwrap_or_else(|why| panic!("{why}"));
        chosen[0]
    }

    /// The calls that ran since the last time, when the card runs them one at a time. Those
    /// that opened the model are not a text: ask once before it.
    pub fn calls(&self) -> Vec<Left> {
        self.seen.calls.take()
    }

    /// Where a row of the card is, and its bytes: the buffer of `block`, else the one that the
    /// blocks share, else a zone.
    pub fn place(&self, block: Option<usize>, name: &str) -> (BufferId, u64, u64) {
        let (buffers, taken) = (self.plan().buffers(), self.seen.taken.borrow());
        let named = |of| buffers.iter().position(|one| one.block == of && one.name == name);
        if let Some(at) = named(block).or(named(None)) {
            return (taken[at], 0, buffers[at].used);
        }
        let zones = buffers.iter().zip(taken.iter());
        let mut zones = zones.flat_map(|(one, &id)| one.zones.iter().map(move |zone| (id, zone)));
        let (id, zone) = zones
            .find(|(_, zone)| zone.name == name)
            .unwrap_or_else(|| panic!("{name}: no such row in the plan"));
        (id, zone.start, zone.bytes)
    }

    /// The words of a row of the card.
    pub fn words(&self, block: Option<usize>, name: &str) -> Vec<u32> {
        let (buffer, start, bytes) = self.place(block, name);
        let mut words = vec![0; (bytes / WORD) as usize];
        self.machine.words(buffer, start, &mut words);
        words
    }

    /// The same, as floats.
    pub fn row(&self, block: Option<usize>, name: &str) -> Vec<f32> {
        self.words(block, name).into_iter().map(f32::from_bits).collect()
    }
}
