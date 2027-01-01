//! How a row reaches the binary tables of this family. This file alone picks the kernels that
//! bring a row to the form that they take, and that multiply them.
use super::arena::Arena;
use super::common::Common;
use crate::kernel::binary::{Form, Goal, Pack, Product, Table};
use crate::kernel::{Norm, Row, Steps};
use crate::plan::sizes::product;
use crate::plan::{full_name, Choices, Draft, Part, PlanRefusal, Setting};
use tacosgpu_core::Activation;

/// A binary table of the file. Its buffer holds the tensors that a row goes through together.
pub fn table(
    draft: &mut Draft,
    block: Option<usize>,
    name: &str,
    [columns, rows]: [u64; 2],
) -> Result<Table, PlanRefusal> {
    let part = Part::Weights;
    let used = product(&[columns / Table::BLOCK, rows, Table::BYTES]);
    let used = used.map_err(|over| over.of(full_name(block, name), part.setting()))?;
    Ok(Table { columns, rows, held: draft.buffer(part, block, name, used, Table::READ)? })
}

/// The way of a row to the tables: brought to the form that they take, then multiplied.
#[derive(Debug, Clone, Copy)]
pub struct Ready {
    form: Form,
    lanes: u64,
    text: Row,
    ready: Row,
}

impl Ready {
    /// The way that these choices ask for. Refuses one that has no kernel, by its setting.
    pub fn new(choices: &Choices, arena: &Arena) -> Result<Self, PlanRefusal> {
        let form = match choices.activation {
            Activation::Float => Form::Sums,
            Activation::Int8 { group } if group as u64 == Pack::GROUP => Form::Planes,
            Activation::Int8 { .. } => {
                let takes = format!("{} values to a scale", Pack::GROUP);
                return Err(PlanRefusal::value(Setting::ACTIVATION_GROUP, takes));
            }
        };
        let lanes = choices.lanes;
        if !Product::LANES.contains(&lanes) {
            let takes = Product::LANES.map(|lanes| lanes.to_string()).join(" or ");
            return Err(PlanRefusal::value(Setting::LANES, takes + " lanes to a row"));
        }
        Ok(Self { form, lanes, text: arena.tokens, ready: arena.ready })
    }

    /// What `table` gives for `row`, left in `into`.
    pub fn through(&self, row: Row, table: Table, into: Row, goal: Goal) -> Steps {
        let Self { form, lanes, text, ready } = *self;
        vec![
            Pack { form, row, into: ready, text }.into(),
            Product { form, ready, table, into, goal, lanes }.into(),
        ]
    }
}

/// The way into a stage: the row of the token, normalized, then its first table.
#[derive(Debug, Clone, Copy)]
pub struct Enter {
    norm: Norm,
    ready: Ready,
}

impl Enter {
    /// The way through the gains `name` of a block, or of the model.
    pub fn new(
        draft: &mut Draft,
        common: &Common,
        block: Option<usize>,
        name: &str,
    ) -> Result<Self, PlanRefusal> {
        let Common { figures, arena, gains, ready, .. } = *common;
        let wide = figures.embedding;
        let norm = Norm {
            row: arena.hidden,
            gain: draft.zone(gains, block, name, &[wide])?,
            into: arena.input.first(wide),
            epsilon: figures.epsilon,
            text: arena.tokens,
        };
        Ok(Self { norm, ready })
    }

    /// Its kernels, up to what `table` leaves in `into`.
    pub fn through(&self, table: Table, into: Row, goal: Goal) -> Steps {
        let mut steps: Steps = vec![self.norm.into()];
        steps.extend(self.ready.through(self.norm.into, table, into, goal));
        steps
    }
}
