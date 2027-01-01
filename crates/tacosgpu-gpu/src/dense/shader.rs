//! One kernel of this family, written out.
use super::given::Given;
use crate::kernel::{Binding, Constant, Entry, Kernel, Misfit, Rule};

/// What a kernel of this family is. They differ by these facts alone, so they are one type:
/// `kernels` writes each of them in one place.
pub struct Shader {
    /// Its name in the plan. Products share an entry.
    pub name: &'static str,
    /// The shader.
    pub entry: Entry,
    /// The lanes of one group.
    pub lanes: u64,
    /// The bytes that they share.
    pub memory: u64,
    /// Its constants.
    pub constants: Vec<(&'static str, Constant)>,
    /// The groups of its call.
    pub groups: [u64; 2],
    /// The sizes that it takes, and no others: what each one is, in this file, and its rule.
    pub sizes: Vec<(&'static str, u64, Rule)>,
    /// What it is given.
    pub given: Given,
}

impl Kernel for Shader {
    fn entry(&self) -> Entry {
        self.entry
    }

    fn name(&self) -> String {
        self.name.to_owned()
    }

    fn lanes(&self) -> u64 {
        self.lanes
    }

    fn memory(&self) -> u64 {
        self.memory
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        self.constants.clone()
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        self.groups
    }

    fn bindings(&self) -> Vec<Binding> {
        self.given.bindings()
    }

    fn check(&self) -> Result<(), Misfit> {
        self.sizes.iter().try_for_each(|&(dimension, found, rule)| rule.check(dimension, found))
    }
}
