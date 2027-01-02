//! The computations of a card, one object each.
//!
//! A kernel is made from the rows that it reads and writes. It names its shader, and counts
//! from its rows the constants, the groups and the bindings of its call: no other file writes
//! them. The type of a shader is in the file of the same name. To add a kernel, add its
//! shader in `kernels/` and its type here: what is written already does not change.
//!
//! No kernel belongs to a model. Those of `binary` serve any table of one sign for each weight,
//! those of `striped` any keys laid by stripes; the others take ternary tables, or neither.
#[macro_use]
mod shader;

mod activations;
mod attention;
pub mod batch;
pub mod binary;
mod choice;
mod convolution;
mod embedding;
mod fit;
mod gate;
mod heads;
#[cfg(test)]
mod lengths;
mod look;
mod norm;
pub mod paged;
mod pipeline;
mod positions;
mod product;
mod rates;
mod recurrence;
mod rotation;
mod row;
mod step;
pub mod striped;
mod table;
#[cfg(test)]
mod tests;
mod words;

pub use activations::Pack;
pub use attention::{Mix, Score, Share, Whole};
pub use choice::{Next, Shortlist, Winner};
pub use convolution::Convolution;
pub use embedding::Embedding;
pub use fit::{Misfit, Rule};
pub use gate::Gate;
pub use heads::Heads;
pub use look::Look;
pub use norm::Norm;
pub use pipeline::{Constant, Entry, Pipeline, Slot};
pub use positions::{Head, Keys, Queries};
pub use product::Product;
pub use rates::Rates;
pub use recurrence::Recurrence;
pub use rotation::{Turn, Way};
pub use row::{Access, Binding, Held, Row, WORD};
pub use shader::Shader;
pub use step::{Attention, Step, Steps};
pub use table::Table;
pub use words::Words;

/// One computation of a card, with the rows that it works on.
pub trait Kernel {
    /// The shader that it runs.
    fn entry(&self) -> Entry;

    /// Its name in a plan: the entry, and what tells it from others of the same entry. A plan
    /// gives a rank to those that differ under one name: `gate`, then `gate:2`.
    fn name(&self) -> String {
        self.entry().name.to_owned()
    }

    /// The lanes of one group.
    fn lanes(&self) -> u64;

    /// The bytes that the lanes of one group share.
    fn memory(&self) -> u64 {
        0
    }

    /// Every constant that its entry leaves open, by its name in the shader.
    fn constants(&self) -> Vec<(&'static str, Constant)> {
        Vec::new()
    }

    /// The groups of its call along two axes, on a card that takes `most` along one.
    fn groups(&self, most: u64) -> [u64; 2] {
        let _ = most;
        [1, 1]
    }

    /// What it reads and what it writes, by the numbers of the shader.
    fn bindings(&self) -> Vec<Binding>;

    /// Whether its shader takes these sizes.
    fn check(&self) -> Result<(), Misfit> {
        Ok(())
    }
}

/// The groups that cover `values` along one axis, `each` of them in one group.
pub fn along(values: u64, each: u64) -> [u64; 2] {
    [values.div_ceil(each), 1]
}

/// The `groups` of a call on a card that takes `most` along one axis: one line of them, or
/// several, the last one with groups to spare.
pub fn spread(groups: u64, most: u64) -> [u64; 2] {
    let across = groups.min(most).max(1);
    [across, groups.div_ceil(across)]
}

/// One over the square root of a count: the scale of a sum of so many squares.
pub fn inverse_root(count: u64) -> f32 {
    // Counted on 64 bits, then rounded once.
    (count as f64).sqrt().recip() as f32
}
