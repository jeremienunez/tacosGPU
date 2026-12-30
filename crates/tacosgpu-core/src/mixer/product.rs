//! What multiplies a ternary table by the row that it receives.
use crate::{Error, Ptq1Matrix};

/// The product of a ternary table of a hybrid model by a row, as a session
/// asks for it: once for each table that a token goes through, in the order
/// of the graph.
///
/// An implementation keeps the lengths, the refusals and the result of
/// [Ptq1Matrix::gemv_f32], to the rounding that it states. It writes every
/// row before it returns; when it fails, the caller discards the output. Only
/// the table borrows the model file.
pub trait TableProduct<'a> {
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error>;
}

impl<'a, P: TableProduct<'a> + ?Sized> TableProduct<'a> for &mut P {
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        (**self).product(table, input, output)
    }
}

/// Each row of the table times the input, one weight after the other:
/// [Ptq1Matrix::gemv_f32].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Direct;

impl<'a> TableProduct<'a> for Direct {
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        table.gemv_f32(input, output)
    }
}

/// The product through sums kept for each byte of digits:
/// [Ptq1Matrix::gemv_sums_f32]. It differs from [Direct] by the bound
/// `ternary_sums` of fixtures/hybrid/tolerances.tsv at most.
#[derive(Debug)]
pub struct BySums<'s> {
    sums: &'s mut [f32],
}

impl<'s> BySums<'s> {
    /// `sums` is the row that the sums are written in: as long as the widest
    /// table of the model needs, `HybridConfiguration::sums_len`, or longer.
    /// What it holds is not read, and means nothing afterwards.
    pub fn new(sums: &'s mut [f32]) -> Self {
        Self { sums }
    }
}

impl<'a> TableProduct<'a> for BySums<'_> {
    /// A row of sums too short for the table is refused (`InvalidLength`)
    /// before anything is written.
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        let sums = self.sums.get_mut(..table.sums_len()).ok_or(Error::InvalidLength)?;
        table.gemv_sums_f32(input, sums, output)
    }
}
