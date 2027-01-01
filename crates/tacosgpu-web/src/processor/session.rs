//! The greedy session of the core, as what gives the tokens of an answer.
use super::places::Places;
use crate::answer::{Book, Generator, Steps};
use crate::Failure;
use tacosgpu_core::{
    Error, GenerationStep, Greedy, GreedyRequest, KvCache, ModelConfiguration, ModelWeights,
    Projection, ProjectionKind, Q1Matrix, SessionRows,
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

/// The weights of a file, and the places of the text that is computed: each one forgets the text
/// before, and keeps its places for the next.
pub(super) struct Session {
    weights: ModelWeights<'static, 'static>,
    model: ModelConfiguration,
    /// The tokens that a text may have.
    context: usize,
    places: Option<Places>,
}

impl Session {
    /// No place is taken before a text asks for it.
    pub fn new(book: &'static Book, context: usize) -> Result<Self, Failure> {
        let weights = ModelWeights::read(&book.gguf).map_err(|_| Failure::InvalidModel)?;
        Ok(Self { weights, model: weights.configuration(), context, places: None })
    }

    /// Places for a prompt of `tokens` tokens. Those of an earlier text are given back before
    /// longer ones are taken: nothing of it is read again.
    fn room(&mut self, tokens: usize) -> Result<&mut Places, Trouble> {
        let held = self.places.take().filter(|places| places.tokens() >= tokens);
        let places = match held {
            Some(places) => places,
            None => taken(&self.model, tokens, self.context)?,
        };
        Ok(self.places.insert(places))
    }
}

/// Places for `least` tokens or more, up to `most`. A machine without room for `least` is a lack
/// of memory, with the bytes that it was asked for.
fn taken(model: &ModelConfiguration, least: usize, most: usize) -> Result<Places, Trouble> {
    Places::of(model, least, most).map_err(|_| {
        let bytes = |tokens| model.cache_len(tokens).map_or(u64::MAX, |values| values as u64 * 4);
        let (by, setting) = ("the keys and values of the text".to_owned(), None);
        Trouble::Memory { by, bytes: bytes(least), whole: bytes(most), setting }
    })
}

impl Generator for Session {
    fn begin<'a>(
        &'a mut self,
        asked: &GreedyRequest<'a>,
        cancelled: &'a dyn Fn() -> bool,
    ) -> Result<Steps<'a>, Trouble> {
        let (model, context) = (self.model, self.context);
        // A file of this family names one end of text, and the session asks for one.
        let &[end] = asked.stops else { return Err(Error::InvalidLength.into()) };
        self.room(asked.prompt.len())?;
        let Self { weights, places, .. } = self;
        let weights = &*weights;
        let places = places.as_mut().ok_or(Error::InvalidLength)?;
        let SessionRows { cache, state, work, .. } = places.rows()?;
        let rows = (cache, state, work);
        let (mut held, mut left) = (asked.prompt.len(), asked.limit);
        Greedy::new_interruptible(weights, asked.prompt, end, left, rows, &mut Engine, cancelled)?;
        Ok(Box::new(move || loop {
            let SessionRows { cache, state, work, scores } = places.rows()?;
            let cache = KvCache::resume(&model, cache, held)?;
            let mut text = Greedy::resume(weights, end, left, cache, state)?;
            match text.step_interruptible(work, scores, &mut Engine, cancelled)? {
                // The model chose a token, and only the places taken so far are full.
                GenerationStep::ContextFull if held < context => {
                    let mut longer = taken(&model, held + 1, context)?;
                    longer.take(&model, places)?;
                    *places = longer;
                }
                GenerationStep::Token(token) => {
                    (held, left) = (held + 1, left - 1);
                    return Ok(GenerationStep::Token(token));
                }
                end => return Ok(end),
            }
        }))
    }
}
