//! The greedy session of the core, as what gives the tokens of an answer.
use crate::answer::{Book, Generator, Steps};
use crate::{row, Failure};
use tacosgpu_core::{
    Error, Greedy, GreedyRequest, ModelWeights, Projection, ProjectionKind, Q1Matrix,
    SessionLayout, SessionRows,
};
use tacosgpu_gpu::Trouble;

/// The product of a matrix, with the vectors of 128 bits when the module is built for them.
struct Engine;

impl<'a> Projection<'a> for Engine {
    fn project(
        &mut self,
        _: ProjectionKind,
        matrix: Q1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        if cfg!(all(target_arch = "wasm32", target_feature = "simd128")) {
            matrix.gemv_f32_panel4(input, output)
        } else {
            matrix.gemv_f32(input, output)
        }
    }
}

/// The weights of a file, and the row that every text is computed in: each one forgets the text
/// before.
pub(super) struct Session {
    weights: ModelWeights<'static, 'static>,
    layout: SessionLayout,
    arena: Vec<f32>,
}

impl Session {
    /// Take the row of a context that was counted from the file of `book`.
    pub fn new(book: &'static Book, layout: SessionLayout) -> Result<Self, Failure> {
        let weights = ModelWeights::read(&book.gguf).map_err(|_| Failure::InvalidModel)?;
        Ok(Self { weights, layout, arena: row(layout.values())? })
    }
}

impl Generator for Session {
    fn begin<'a>(
        &'a mut self,
        asked: &GreedyRequest<'a>,
        cancelled: &'a dyn Fn() -> bool,
    ) -> Result<Steps<'a>, Trouble> {
        let Self { weights, layout, arena } = self;
        let SessionRows { cache, state, work, scores } = layout.split(arena)?;
        // A file of this family names one end of text, and the session asks for one.
        let &[end] = asked.stops else { return Err(Error::InvalidLength.into()) };
        let rows = (cache, state, &mut *work);
        let mut session = Greedy::new_interruptible(
            weights,
            asked.prompt,
            end,
            asked.limit,
            rows,
            &mut Engine,
            cancelled,
        )?;
        Ok(Box::new(move || {
            Ok(session.step_interruptible(work, scores, &mut Engine, cancelled)?)
        }))
    }
}
