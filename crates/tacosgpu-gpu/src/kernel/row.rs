//! What a kernel reads and writes: rows on the card, and how each one is bound.

/// The bytes of a 32-bit value, and of a word of a shader.
pub const WORD: u64 = 4;

/// What a call gives to one binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    /// A whole buffer, by its place in the plan.
    Buffer(usize),
    /// One zone of a shared buffer.
    Zone {
        /// The buffer, by its place in the plan.
        buffer: usize,
        /// The zone, by its place in the buffer.
        zone: usize,
    },
    /// One piece of the keys and values of a block.
    Piece {
        /// The block.
        block: usize,
        /// The piece, by its place in the list of that block.
        piece: usize,
    },
}

/// Values of 32 bits on the card, one after the other: where they are, and how many of them
/// the kernels take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    held: Held,
    values: u64,
}

impl Row {
    /// The first `values` values of what is held there.
    pub const fn new(held: Held, values: u64) -> Self {
        Self { held, values }
    }

    /// How many values the kernels take.
    pub const fn values(&self) -> u64 {
        self.values
    }

    /// Its first `values` values, for a kernel that takes no more of them.
    pub fn first(self, values: u64) -> Self {
        debug_assert!(values <= self.values, "{values} values of {}", self.values);
        Self { values, ..self }
    }
}

impl From<Row> for Held {
    fn from(row: Row) -> Self {
        row.held
    }
}

/// How a kernel uses a binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// It only reads it: `read` in the shader.
    Read,
    /// It writes it: `read_write`.
    Write,
}

/// One binding of a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    /// Its number in the shader.
    pub number: u32,
    /// What it is given.
    pub held: Held,
    /// How the kernel uses it.
    pub access: Access,
}

impl Binding {
    /// A binding that the kernel only reads.
    pub fn read(number: u32, held: impl Into<Held>) -> Self {
        Self { number, held: held.into(), access: Access::Read }
    }

    /// A binding that the kernel writes.
    pub fn write(number: u32, held: impl Into<Held>) -> Self {
        Self { number, held: held.into(), access: Access::Write }
    }
}
