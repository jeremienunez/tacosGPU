//! What the caller of a plan chooses. No choice has a value here.
use super::{PlanRefusal, Setting};
use tacosgpu_core::{Activation, KvStorage};

/// Where a block is computed, or where the keys and values live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Home {
    /// On the graphics card.
    Card,
    /// On the processor, in the memory of the machine.
    Processor,
}

/// Every choice, each given by the caller. `Setting` names them, in the same order.
#[derive(Debug, Clone, PartialEq)]
pub struct Choices {
    /// The places of the text, prompt and answer.
    pub context: u64,
    /// The most tokens of one submission.
    pub steps: u64,
    /// The most known tokens of a prompt that are read together: without it each token goes
    /// alone. A plan brings it back to `steps`, and `Plan::batch` says what it holds to.
    pub batch: Option<u64>,
    /// What a table receives.
    pub activation: Activation,
    /// How a key or a value is stored.
    pub kv_format: KvStorage,
    /// Where the keys and values live.
    pub kv_home: Home,
    /// Where each block is computed, in their order.
    pub homes: Vec<Home>,
    /// The most bytes of all the buffers together. Without it the card alone decides.
    pub budget: Option<u64>,
    /// The lanes that share one row of a table.
    pub lanes: u64,
    /// Bind as written every buffer that is not a weight, where a kernel only reads it. Some
    /// cards give stale values when a buffer that was bound to be read is then written.
    pub separate: bool,
    /// Take the time of each pass.
    pub timed: bool,
}

impl Choices {
    /// The lanes that share one row of a table, when its kernel takes as many. Refused by their
    /// setting, with those that it takes.
    pub(crate) fn lanes_among<const N: usize>(&self, taken: [u64; N]) -> Result<u64, PlanRefusal> {
        if taken.contains(&self.lanes) {
            return Ok(self.lanes);
        }
        let takes = taken.map(|lanes| lanes.to_string()).join(" or ");
        Err(PlanRefusal::value(Setting::LANES, takes + " lanes to a row"))
    }
}
