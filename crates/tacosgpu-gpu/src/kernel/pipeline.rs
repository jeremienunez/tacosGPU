//! What a card compiles once: an entry of a shader, and the values of its constants.
use super::{Access, Kernel, Shader};

/// One entry of a shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The shader.
    pub shader: Shader,
    /// The entry in its text.
    pub name: &'static str,
}

/// The value of a constant that a shader leaves open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Constant {
    /// A `u32`. A plan refuses a larger count: it never cuts one.
    Count(u64),
    /// An `f32`.
    Float(f32),
}

impl Constant {
    /// Its value, as a card takes every constant.
    pub fn value(self) -> f64 {
        match self {
            Self::Count(count) => count as f64,
            Self::Float(float) => float.into(),
        }
    }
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
    /// The text that a card compiles: that of the shader, where each binding says how the plan
    /// binds it. A plan may bind as written what a shader only reads, and a card takes the two
    /// only when they agree.
    pub fn source(&self) -> String {
        const READ: &str = "var<storage, read>";
        const WRITTEN: &str = "var<storage, read_write>";
        let written = |line: &str| {
            let number = line.split_once("@binding(")?.1.split_once(')')?.0.parse().ok()?;
            let slot = self.slots.iter().find(|slot| slot.binding == number)?;
            (slot.access == Access::Write).then(|| line.replacen(READ, WRITTEN, 1))
        };
        let lines = self.entry.shader.text.lines();
        lines.map(|line| written(line).unwrap_or_else(|| line.to_owned()) + "\n").collect()
    }
}
