//! One validated tensor and its payload.
use super::error::GgufError;
use super::limits::GGUF_MAX_RANK;
use super::tensor_entry::Entry;
use super::tensor_type::GgufTensorType;
use crate::{Ptq1Matrix, Q1Matrix};

/// One validated tensor: its description and where its payload lies in the file.
#[derive(Debug, Clone, Copy)]
pub struct GgufTensor<'a> {
    file: &'a [u8],
    name: &'a str,
    kind: GgufTensorType,
    rank: usize,
    dims: [usize; GGUF_MAX_RANK],
    file_offset: u64,
    byte_len: usize,
}

impl<'a> GgufTensor<'a> {
    pub(super) fn locate(file: &'a [u8], entry: Entry<'a>, data_offset: u64) -> Option<Self> {
        Some(Self {
            file,
            name: entry.name,
            kind: entry.kind,
            rank: entry.rank,
            dims: entry.dims,
            file_offset: data_offset.checked_add(entry.offset)?,
            byte_len: entry.byte_len,
        })
    }

    pub const fn name(&self) -> &'a str {
        self.name
    }

    pub const fn kind(&self) -> GgufTensorType {
        self.kind
    }

    /// Dimensions in GGUF order: dimension 0 varies fastest in the payload.
    pub fn dims(&self) -> &[usize] {
        self.dims.get(..self.rank).unwrap_or(&[])
    }

    /// Position of the payload from the start of the file.
    pub const fn file_offset(&self) -> u64 {
        self.file_offset
    }

    pub const fn byte_len(&self) -> usize {
        self.byte_len
    }

    /// The exact payload bytes, borrowed from the file, if the tensor is stored as `kind`.
    pub fn payload(&self, kind: GgufTensorType) -> Result<&'a [u8], GgufError> {
        if kind != self.kind {
            return Err(GgufError::TypeMismatch);
        }
        // The one place where a position in the file becomes one in memory.
        let start = usize::try_from(self.file_offset).ok();
        let range = start.and_then(|start| Some(start..start.checked_add(self.byte_len)?));
        range.and_then(|range| self.file.get(range)).ok_or(GgufError::DataOutOfBounds)
    }

    /// View a rank 1 or 2 Q1_0 tensor as a matrix: dimension 0 gives the
    /// columns, dimension 1 the rows (one row when absent).
    pub fn q1_matrix(&self) -> Result<Q1Matrix<'a>, GgufError> {
        let bytes = self.payload(GgufTensorType::Q1)?;
        let (rows, cols) = match *self.dims() {
            [cols] => (1, cols),
            [cols, rows] => (rows, cols),
            _ => return Err(GgufError::InvalidRank),
        };
        Q1Matrix::new(rows, cols, bytes).map_err(GgufError::Payload)
    }

    /// View a rank 1 or 2 PTQ1_0 tensor as a ternary table, with the same reading of
    /// its dimensions. The bytes stay those of the file.
    pub fn ptq1_matrix(&self) -> Result<Ptq1Matrix<'a>, GgufError> {
        let bytes = self.payload(GgufTensorType::Ptq1)?;
        let (rows, cols) = match *self.dims() {
            [cols] => (1, cols),
            [cols, rows] => (rows, cols),
            _ => return Err(GgufError::InvalidRank),
        };
        Ptq1Matrix::new(rows, cols, bytes).map_err(GgufError::Payload)
    }
}
