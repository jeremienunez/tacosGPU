//! The scores of the output, from the last state of a token.
use crate::block::projection::Scalar;
use crate::operators::all_finite;
use crate::{rms_norm_f32, Error, ModelWeights, Projection, ProjectionKind};

impl<'a> ModelWeights<'a, '_> {
    /// Write into `scores` one score per token of the vocabulary, from the
    /// state of a token after the last block.
    ///
    /// The state is normalized with the gains of the output, then multiplied
    /// by the table of tokens, which is also the output table. The state is
    /// only read. `working` is working space of at least twice the width of
    /// the model; what it holds on the way in is not read.
    ///
    /// Refused before anything is written: a state that is not as wide as
    /// the model, scores that are not one per token of the vocabulary, or a
    /// working row that is too short (`InvalidLength`); an infinite or NaN
    /// value in the state (`NonFiniteInput`). On `NonFiniteOutput` a result
    /// has left the 32-bit range; the scores and the working row may be
    /// partly written: discard them.
    pub fn write_scores(
        &self,
        state: &[f32],
        working: &mut [f32],
        scores: &mut [f32],
    ) -> Result<(), Error> {
        self.write_scores_with(state, working, scores, &mut Scalar)
    }

    pub(crate) fn write_scores_with(
        &self,
        state: &[f32],
        working: &mut [f32],
        scores: &mut [f32],
        projection: &mut impl Projection<'a>,
    ) -> Result<(), Error> {
        let (tokens, width) = (self.tokens(), state.len());
        // A state of the width exists: twice its length is a length too.
        if width != tokens.cols() || scores.len() != tokens.rows() || working.len() / 2 < width {
            return Err(Error::InvalidLength);
        }
        if !all_finite(state) {
            return Err(Error::NonFiniteInput);
        }
        let (gains, rest) = working.split_at_mut(width);
        let normalized = &mut rest[..width];
        normalized.copy_from_slice(state);
        self.output_gains().write(gains)?;
        rms_norm_f32(normalized, gains, self.configuration().rms_epsilon())?;
        projection.project(ProjectionKind::Head, tokens, normalized, scores)
    }
}
