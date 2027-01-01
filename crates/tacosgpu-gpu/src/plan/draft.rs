//! A plan while it is written: each buffer and each kernel once, in the order of their use.
use super::sizes::{product, rounded, sum, word};
use super::{Buffer, Call, Part, Place, PlanRefusal, Work, Zone};
use crate::card::{Limit, Offer};
use crate::kernel::{Constant, Held, Kernel, Pipeline, Row, Step, Steps, WORD};

/// The buffers, the kernels and the calls written so far. A model and its stages ask it for
/// their rows, then give it their kernels.
pub struct Draft {
    /// The groups that the card takes along one axis.
    most: u64,
    pub(super) buffers: Vec<Buffer>,
    pub(super) pipelines: Vec<Pipeline>,
    pub(super) work: Work,
    /// The blocks that keep the keys and values of a text, and what one token takes there.
    pub(super) keepers: Vec<usize>,
    pub(super) place: Option<Place>,
}

impl Draft {
    /// An empty draft for a card.
    pub(super) fn new(offer: &Offer) -> Self {
        Self {
            most: offer.limit(Limit::GroupsOnAxis).unwrap_or(1),
            buffers: Vec::new(),
            pipelines: Vec::new(),
            work: Work::default(),
            keepers: Vec::new(),
            place: None,
        }
    }

    /// A buffer of `used` bytes, and what is left up to a multiple of `step`.
    pub fn buffer(
        &mut self,
        part: Part,
        block: Option<usize>,
        name: impl Into<String>,
        used: u64,
        step: u64,
    ) -> Result<Row, PlanRefusal> {
        let bytes = rounded(used, step)?;
        let name = name.into();
        self.buffers.push(Buffer { name, part, block, bytes, used, zones: Vec::new() });
        Ok(Row::new(Held::Buffer(self.buffers.len() - 1), words(bytes)?))
    }

    /// A row of one block, or of the whole model: as many values as the product of `counts`.
    pub fn row(
        &mut self,
        part: Part,
        block: Option<usize>,
        name: impl Into<String>,
        counts: &[u64],
    ) -> Result<Row, PlanRefusal> {
        let used = product(&[product(counts)?, WORD])?;
        self.buffer(part, block, name, used, WORD)
    }

    /// A row that the stages share by its name. Each one is given the values that it asks for,
    /// and the longest ask gives the size of the buffer.
    pub fn shared(
        &mut self,
        part: Part,
        name: impl Into<String>,
        counts: &[u64],
    ) -> Result<Row, PlanRefusal> {
        let name = name.into();
        let known =
            self.buffers.iter().position(|other| other.block.is_none() && other.name == name);
        let Some(known) = known else { return self.row(part, None, name, counts) };
        let used = product(&[product(counts)?, WORD])?;
        let values = words(used)?;
        let buffer = &mut self.buffers[known];
        debug_assert_eq!(buffer.part, part, "{}: one row serves one thing", buffer.name);
        buffer.used = buffer.used.max(used);
        buffer.bytes = buffer.bytes.max(used);
        Ok(Row::new(Held::Buffer(known), values))
    }

    /// A buffer that holds these zones one after the other, and what a kernel is given for each.
    /// A zone starts where every card lets one start: what is left before it is padding.
    pub fn zones(
        &mut self,
        part: Part,
        name: impl Into<String>,
        zones: impl IntoIterator<Item = (String, u64)>,
    ) -> Result<Vec<Held>, PlanRefusal> {
        let (mut all, mut end) = (Vec::new(), 0);
        for (name, bytes) in zones {
            let start = rounded(end, Limit::OffsetAlignment.guaranteed())?;
            all.push(Zone { name, start, bytes });
            end = sum([start, bytes])?;
        }
        self.buffer(part, None, name, end, WORD)?;
        let buffer = self.buffers.len() - 1;
        let held = (0..all.len()).map(|zone| Held::Zone { buffer, zone }).collect();
        self.buffers[buffer].zones = all;
        Ok(held)
    }

    /// The keys and values that `block` keeps of each token, `place` for one. Gives what a
    /// kernel is given for them: the piece that it works on.
    pub fn keep(&mut self, block: usize, place: Place) -> Held {
        self.keepers.push(block);
        self.place = Some(place);
        Held::Piece { block, piece: 0 }
    }

    /// What runs before the first block.
    pub fn start(&mut self, steps: &Steps) -> Result<(), PlanRefusal> {
        self.work.start = self.calls(steps)?;
        Ok(())
    }

    /// What the next block runs.
    pub fn block(&mut self, steps: &Steps) -> Result<(), PlanRefusal> {
        let calls = self.calls(steps)?;
        self.work.blocks.push(calls);
        Ok(())
    }

    /// What runs after the last block: when the scores choose the next token, and when it is
    /// known.
    pub fn end(&mut self, choice: &Steps, no_choice: &Steps) -> Result<(), PlanRefusal> {
        self.work.choice = self.calls(choice)?;
        self.work.no_choice = self.calls(no_choice)?;
        Ok(())
    }

    fn calls(&mut self, steps: &Steps) -> Result<Vec<Step<Call>>, PlanRefusal> {
        steps.iter().map(|step| step.map(|kernel| self.call(kernel.as_ref()))).collect()
    }

    /// A call of `kernel`, whose pipeline enters the plan the first time that it is called.
    fn call(&mut self, kernel: &dyn Kernel) -> Result<Call, PlanRefusal> {
        kernel.check()?;
        let pipeline = Pipeline::of(kernel);
        for (_, constant) in &pipeline.constants {
            if let Constant::Count(count) = constant {
                word(*count)?;
            }
        }
        let known = self.pipelines.iter().position(|other| *other == pipeline);
        let pipeline = known.unwrap_or_else(|| {
            self.pipelines.push(pipeline);
            self.pipelines.len() - 1
        });
        let [across, down] = kernel.groups(self.most);
        let held = kernel.bindings().into_iter().map(|binding| binding.held).collect();
        Ok(Call { pipeline, groups: [word(across)?, word(down)?], held })
    }
}

/// The 32-bit values of a buffer: a shader counts them on 32 bits too.
fn words(bytes: u64) -> Result<u64, PlanRefusal> {
    word(bytes / WORD).map(u64::from)
}
