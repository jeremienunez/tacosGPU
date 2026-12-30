//! How tensors are stored and how many bytes they take.
use super::error::GgufError;
use crate::{PTQ1_BYTES, PTQ1_WEIGHTS, Q1_BYTES, Q1_WEIGHTS};

/// Tensor storage types this reader accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GgufTensorType {
    /// GGML type 0: little-endian IEEE binary32, four bytes per element.
    F32,
    /// GGML type 1: little-endian IEEE binary16, two bytes per element.
    F16,
    /// GGML type 41, `Q1_0`: 18 bytes per 128 elements of dimension 0.
    Q1,
    /// GGML type 143, `PTQ1_0`: 28 bytes per 128 elements of dimension 0.
    Ptq1,
}

impl GgufTensorType {
    pub(super) fn from_id(id: u32) -> Result<Self, GgufError> {
        match id {
            0 => Ok(Self::F32),
            1 => Ok(Self::F16),
            41 => Ok(Self::Q1),
            143 => Ok(Self::Ptq1),
            _ => Err(GgufError::UnsupportedTensorType(id)),
        }
    }

    /// Exact payload size. Dimension 0 is the row width that blocks divide.
    pub(super) fn byte_len(self, dims: &[usize]) -> Result<usize, GgufError> {
        let (&width, rest) = dims.split_first().ok_or(GgufError::InvalidRank)?;
        let row = match self {
            Self::F32 => width.checked_mul(4),
            Self::F16 => width.checked_mul(2),
            Self::Q1 if width % Q1_WEIGHTS != 0 => return Err(GgufError::InvalidDimensions),
            Self::Q1 => (width / Q1_WEIGHTS).checked_mul(Q1_BYTES),
            Self::Ptq1 if width % PTQ1_WEIGHTS != 0 => return Err(GgufError::InvalidDimensions),
            Self::Ptq1 => (width / PTQ1_WEIGHTS).checked_mul(PTQ1_BYTES),
        };
        let mut bytes = row.ok_or(GgufError::SizeOverflow)?;
        for &count in rest {
            bytes = bytes.checked_mul(count).ok_or(GgufError::SizeOverflow)?;
        }
        Ok(bytes)
    }
}
