//! What the weights of a plan are filled with, said where each of their buffers is asked for:
//! a tensor of the file, or a row that the engine computes once.
use super::buffer::full_name;
use super::{Draft, Part, PlanRefusal, Shelf};
use crate::kernel::Row;
use crate::weights::{Format, Landing, Spot, PLAIN};

/// A row that the engine computes once for the whole model. The plan counts it, and the model
/// gives its values when they are written: a refusal computes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Made {
    /// The buffer that receives it, by its place in the plan.
    pub buffer: usize,
    /// How many values it has.
    pub values: u64,
}

/// Everything that fills the weights of a plan.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fills {
    /// The tensors of the file, and where each of them goes.
    pub landings: Vec<Landing>,
    /// The rows that the engine computes.
    pub made: Vec<Made>,
}

impl Draft {
    /// The tensor `name` of a block, or of the whole model, lands there: one spot for each
    /// plane of its format.
    pub fn land(
        &mut self,
        block: Option<usize>,
        name: &str,
        (format, values): (&'static dyn Format, u64),
        planes: Vec<Spot>,
    ) {
        let tensor = full_name(block, name);
        self.fills.landings.push(Landing { tensor, format, values, planes });
    }

    /// A row of floats that the file holds as the kernels take it, under its own name.
    pub fn weight(
        &mut self,
        block: Option<usize>,
        name: &str,
        counts: &[u64],
    ) -> Result<Row, PlanRefusal> {
        let row = self.row(Part::Weights, block, name, counts)?;
        self.land(block, name, (&PLAIN, row.values()), vec![self.spot(row)]);
        Ok(row)
    }

    /// The same, laid in a buffer that several rows share.
    pub fn weight_zone(
        &mut self,
        shelf: Shelf,
        block: Option<usize>,
        name: &str,
        counts: &[u64],
    ) -> Result<Row, PlanRefusal> {
        let row = self.zone(shelf, block, name, counts)?;
        self.land(block, name, (&PLAIN, row.values()), vec![self.spot(row)]);
        Ok(row)
    }

    /// A row of `values` values that the stages share by its name. `Model::made` computes it.
    pub fn made(&mut self, name: &str, values: u64) -> Result<Row, PlanRefusal> {
        let known = self.buffers.len();
        let row = self.shared(Part::Weights, name, &[values])?;
        if self.buffers.len() > known {
            self.fills.made.push(Made { buffer: known, values });
        }
        Ok(row)
    }
}
