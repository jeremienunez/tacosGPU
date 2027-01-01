//! One kernel of a plan, alone on a card, with rows that a proof writes itself.
use super::Machine;
use tacosgpu_gpu::{
    Adapter, BufferId, Constant, Given, Kernels, Memory, Order, Pipeline, Plan, Queue, Span, User,
    Wanted,
};

/// The bytes of a word of the card.
const WORD: u64 = 4;

/// A card that holds a few kernels, and the rows of a proof.
pub struct Workbench<'m, M: Machine> {
    machine: &'m M,
    card: <M::Adapter as Adapter>::Card,
    kernels: Vec<Pipeline>,
}

/// A row on the card: its buffer and its words.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    buffer: BufferId,
    words: usize,
}

/// The kernel `entry` of a plan, whose constants take these counts.
pub fn kernel(plan: &Plan, entry: &str, counts: &[(&str, usize)]) -> Pipeline {
    let mut all = plan.pipelines().iter();
    let mut kernel = all.find(|one| one.entry.name == entry).expect("a kernel of the plan").clone();
    for (name, count) in counts {
        let mut all = kernel.constants.iter_mut();
        all.find(|(known, _)| known == name).expect("a constant of the kernel").1 =
            Constant::Count(*count as u64);
    }
    kernel
}

impl<'m, M: Machine> Workbench<'m, M> {
    /// A card that compiled these kernels.
    pub fn new(machine: &'m M, kernels: Vec<Pipeline>) -> Self {
        let mut card = machine.adapter().open(&[], &[]).expect("a card");
        card.compile(&kernels).expect("kernels that compile");
        Self { machine, card, kernels }
    }

    /// A row that holds these words.
    pub fn row(&mut self, words: &[u32]) -> Row {
        let wanted = Wanted { bytes: words.len() as u64 * WORD, user: User::Kernels };
        let buffer = self.card.take(&[wanted]).expect("a small buffer")[0];
        let row = Row { buffer, words: words.len() };
        self.write(row, words);
        row
    }

    /// Put these words in a row.
    pub fn write(&mut self, row: Row, words: &[u32]) {
        assert_eq!(words.len(), row.words, "the words of the row");
        let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        self.card.write(row.buffer, 0, &bytes);
    }

    /// Run a kernel once. The rows are given in the order of its bindings.
    pub fn run(&mut self, kernel: usize, groups: [u32; 2], rows: &[Row]) {
        let slots = &self.kernels[kernel].slots;
        assert_eq!(slots.len(), rows.len(), "one row for each binding");
        let given = slots.iter().zip(rows).map(|(slot, row)| Given {
            binding: slot.binding,
            span: Span { buffer: row.buffer, start: 0, bytes: row.words as u64 * WORD },
        });
        let list = self.card.ready(&[Order { kernel, groups, given: given.collect() }]);
        self.card.submit(&[list], None);
    }

    /// The words of a row, once everything that was asked is done.
    pub fn words(&mut self, row: Row) -> Vec<u32> {
        self.card.settle().expect("a card that works");
        let mut words = vec![0; row.words];
        self.machine.words(row.buffer, 0, &mut words);
        words
    }
}
