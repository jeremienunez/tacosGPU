//! What a card compiles once: an entry of a shader, and the values of its constants.
use super::{Access, Kernel};

/// One entry of a shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The file, without its ending.
    pub file: &'static str,
    /// The entry in that file.
    pub name: &'static str,
}

impl Entry {
    /// The entry that bears the name of its file.
    pub const fn named(file: &'static str) -> Self {
        Self { file, name: file }
    }
}

/// The value of a constant that a shader leaves open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Constant {
    /// A `u32`. A plan refuses a larger count: it never cuts one.
    Count(u64),
    /// An `f32`.
    Float(f32),
}

/// One binding of a pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// Its number in the shader.
    pub binding: u32,
    /// How the shader uses it.
    pub access: Access,
}

/// One kernel, as a card compiles it. Every call of the same entry with the same constants
/// runs the same one.
#[derive(Debug, Clone, PartialEq)]
pub struct Pipeline {
    /// Its name in the plan, which no other bears: the one that the kernel says, and its rank
    /// when others say the same.
    pub name: String,
    /// The shader.
    pub entry: Entry,
    /// The lanes of one group.
    pub lanes: u64,
    /// The bytes that the lanes of one group share.
    pub memory: u64,
    /// Its bindings, by their numbers.
    pub slots: Vec<Slot>,
    /// Every constant that the entry reads, by its name in the shader.
    pub constants: Vec<(&'static str, Constant)>,
}

impl Pipeline {
    /// What `kernel` says of itself.
    pub fn of(kernel: &dyn Kernel) -> Self {
        let bindings = kernel.bindings().into_iter();
        Self {
            name: kernel.name(),
            entry: kernel.entry(),
            lanes: kernel.lanes(),
            memory: kernel.memory(),
            slots: bindings.map(|one| Slot { binding: one.number, access: one.access }).collect(),
            constants: kernel.constants(),
        }
    }
}
