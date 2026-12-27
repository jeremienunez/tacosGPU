//! The native caller can supply a bounded projection strategy per request.
use crate::{Error, Q1Matrix};

/// Distinguish the seven products in each block from the vocabulary head.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjectionKind {
    Block,
    Head,
}

/// A replacement for [Q1Matrix::gemv_f32] during greedy generation.
/// Implementations must preserve its numerical, error and length contracts.
/// Only the matrix borrows the model file. Finish writing all rows before
/// returning. On failure the caller discards the partial output.
pub trait Projection<'a> {
    fn project(
        &mut self,
        kind: ProjectionKind,
        matrix: Q1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error>;
}

pub(crate) struct Scalar;

impl<'a> Projection<'a> for Scalar {
    fn project(
        &mut self,
        _: ProjectionKind,
        matrix: Q1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        matrix.gemv_f32(input, output)
    }
}
