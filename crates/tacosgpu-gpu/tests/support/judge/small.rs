//! A small model on a card, and what the card holds of it.
use super::watched::{Left, Seen, Watched};
use super::Machine;
use std::rc::Rc;
use tacosgpu_core::{GenerationStep, Gguf, GreedyRequest};
use tacosgpu_gpu::{open, Adapter, Answer, BufferId, Choices, Executor, Model, OnCard, Plan};

/// The file is given by parts of this many bytes: none of them ends where a tensor does.
const PART: usize = 1009;
/// The bytes of a word of the card.
const WORD: u64 = 4;

/// The card of a machine, once it is open and watched.
type CardOf<'m, M> = Watched<'m, <<M as Machine>::Adapter as Adapter>::Card>;

/// A small model that is whole on a card.
pub struct Small<'m, M: Machine> {
    machine: &'m M,
    /// The model, which follows its plan.
    pub ready: OnCard<CardOf<'m, M>>,
    seen: Rc<Seen<'m>>,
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
        let request = GreedyRequest { prompt, stops: &[], limit };
        let mut answer =
            Answer::new(&mut self.ready, &request, &|| false).unwrap_or_else(|why| panic!("{why}"));
        let mut tokens = Vec::new();
        loop {
            match answer.step().unwrap_or_else(|why| panic!("{why}")) {
                GenerationStep::Token(token) => tokens.push(token),
                end => return (tokens, end),
            }
        }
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
