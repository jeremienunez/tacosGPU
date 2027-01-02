//! The choices of a caller, by their names, and what each one may change in a plan.
use super::Part;

/// A part of a plan that two plans are compared by. The buffers go by what they are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touched {
    /// The buffers that serve this.
    Buffers(Part),
    /// The kernels and their constants.
    Pipelines,
    /// The calls of a token, and those of a batch.
    Work,
    /// The places of the keys and values.
    Places,
    /// The limits to ask of the card.
    Limits,
    /// The functions to ask of the card.
    Features,
}

/// One choice of the caller. It says itself what another value of it may change in an accepted
/// plan, and it changes nothing else: a new choice is one more constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting {
    /// Its name, as the settings of the engine write theirs.
    pub name: &'static str,
    /// What it changes, for one model or another. Nothing for a choice that has one accepted
    /// value.
    pub touches: &'static [Touched],
}

use Touched::{Buffers, Features, Limits, Pipelines, Places, Work};

impl Setting {
    /// The places of the text, prompt and answer.
    pub const CONTEXT: Self = Self {
        name: "context",
        touches: &[Buffers(Part::Angles), Buffers(Part::Text), Pipelines, Places, Limits],
    };
    /// The most tokens of one submission. A batch longer than it is brought to it: what a batch
    /// holds then moves with it.
    pub const STEPS: Self = Self {
        name: "steps",
        touches: &[
            Buffers(Part::Working),
            Buffers(Part::Sent),
            Buffers(Part::Batch),
            Buffers(Part::Readers),
            Pipelines,
            Work,
            Places,
            Limits,
        ],
    };
    /// The most known tokens of a prompt that are read together.
    pub const BATCH: Self = Self {
        name: "batch",
        touches: &[Buffers(Part::Working), Buffers(Part::Batch), Pipelines, Work, Limits],
    };
    /// What a table receives.
    pub const ACTIVATION: Self = Self { name: "activation", touches: &[Pipelines] };
    /// The values that share one scale under that rule.
    pub const ACTIVATION_GROUP: Self = Self { name: "activation-group", touches: &[] };
    /// How a key or a value is stored: a hybrid keeps them as floats or in pages.
    pub const KV_FORMAT: Self = Self {
        name: "kv-format",
        touches: &[
            Buffers(Part::Weights),
            Buffers(Part::Working),
            Buffers(Part::Text),
            Pipelines,
            Work,
            Places,
            Limits,
        ],
    };
    /// Where the keys and values live.
    pub const KV_HOME: Self = Self { name: "kv-home", touches: &[] };
    /// Where each block is computed.
    pub const PLACEMENT: Self = Self { name: "placement", touches: &Self::EVERYTHING };
    /// The most bytes of all the buffers together.
    pub const BUDGET: Self = Self { name: "gpu-budget-bytes", touches: &[] };
    /// The lanes that share one row of a table.
    pub const LANES: Self = Self { name: "lanes", touches: &[Pipelines, Work, Limits] };
    /// Whether every buffer that changes is bound as written.
    pub const SEPARATE: Self = Self { name: "separate", touches: &[Pipelines] };
    /// Whether the time of each pass is taken.
    pub const TIMED: Self = Self { name: "timed", touches: &[Features] };

    /// Every choice, in the order of the fields of `Choices`.
    pub const ALL: [Self; 12] = [
        Self::CONTEXT,
        Self::STEPS,
        Self::BATCH,
        Self::ACTIVATION,
        Self::ACTIVATION_GROUP,
        Self::KV_FORMAT,
        Self::KV_HOME,
        Self::PLACEMENT,
        Self::BUDGET,
        Self::LANES,
        Self::SEPARATE,
        Self::TIMED,
    ];

    /// Everything that a plan holds.
    pub const EVERYTHING: [Touched; 13] = [
        Buffers(Part::Weights),
        Buffers(Part::Memories),
        Buffers(Part::Working),
        Buffers(Part::Angles),
        Buffers(Part::Text),
        Buffers(Part::Sent),
        Buffers(Part::Batch),
        Buffers(Part::Readers),
        Pipelines,
        Work,
        Places,
        Limits,
        Features,
    ];
}
