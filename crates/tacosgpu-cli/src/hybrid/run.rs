//! One generation of a hybrid model: the rows of its session, its helpers,
//! and the steps that a consumer asks for.
use crate::{at_context, context_row, engine, kv::KvRows, row, Result};
use tacosgpu_core::{
    Activation, Error, GenerationStep, GreedyRequest, HybridConfiguration, HybridGreedy,
    HybridSession, HybridWeights, KvStorage,
};

type Step<'s> = dyn FnMut() -> std::result::Result<GenerationStep, Error> + 's;

/// The longest row that a helper receives, and the most rows that it gives
/// back, for a request of `threads` threads: the widest input of a table of
/// the model, and its share of the tallest table.
pub(crate) fn helper_shape(
    configuration: &HybridConfiguration<'_>,
    threads: usize,
) -> (usize, usize) {
    let (shape, heads, memory) =
        (configuration.shape(), configuration.attention(), configuration.recurrent());
    let columns =
        shape.embedding().max(shape.feed_forward()).max(heads.query_len()).max(memory.inner_len());
    let rows = columns.max(shape.vocabulary()).max(memory.projected_len());
    (columns, rows.div_ceil(threads))
}

/// The rows of one request on a hybrid model, asked for before any token.
pub struct HybridPrepared<'w, 'a, 'i> {
    weights: &'w HybridWeights<'a, 'i>,
    activation: Activation,
    context: usize,
    threads: usize,
    session: Vec<f32>,
    /// The keys and values, when they are not in the row of the session.
    kept: Option<KvRows>,
    state: Vec<f32>,
    working: Vec<f32>,
    scores: Vec<f32>,
}

impl<'w, 'a, 'i> HybridPrepared<'w, 'a, 'i> {
    /// Rows for a text of `context` tokens at most, under `activation`, on
    /// `threads` threads, the caller included.
    pub fn new(
        weights: &'w HybridWeights<'a, 'i>,
        activation: Activation,
        context: usize,
        threads: usize,
    ) -> Result<Self> {
        Self::stored(weights, activation, (context, KvStorage::F32), threads)
    }

    /// The same, with the keys and values of the text in a format of the caller's.
    pub fn stored(
        weights: &'w HybridWeights<'a, 'i>,
        activation: Activation,
        (context, storage): (usize, KvStorage),
        threads: usize,
    ) -> Result<Self> {
        let configuration = weights.configuration();
        let refused = |refusal| at_context(refusal, "invalid session layout");
        let kept = KvRows::beside(configuration.kv_layout(storage, context).map_err(refused)?)?;
        let session = match kept {
            None => configuration.session_len(context),
            Some(_) => configuration.memories_len(),
        };
        let session = session.map_err(refused)?;
        let working = configuration.working_len(context).map_err(refused)?;
        let shape = configuration.shape();
        Ok(Self {
            weights,
            activation,
            context,
            threads: threads.max(1),
            session: context_row(session)?,
            kept,
            state: row(shape.embedding())?,
            working: context_row(working)?,
            scores: row(shape.vocabulary())?,
        })
    }

    /// Read the prompt, then give `consume` the step of the generation. After
    /// each step that computed scores, `watch` sees them: one for each token
    /// of the vocabulary, those that the choice was made from.
    pub fn run<T>(
        &mut self,
        request: &GreedyRequest<'_>,
        watch: impl FnMut(&[f32]),
        consume: impl FnOnce(&mut Step<'_>) -> Result<T>,
    ) -> Result<T> {
        self.run_on(request, watch, |_, step| consume(step))
    }

    /// As `run`, and `consume` is told first how many threads compute, the
    /// caller included: fewer than were asked for when helpers did not all
    /// start. The tokens are the same at every count.
    pub fn run_on<T>(
        &mut self,
        request: &GreedyRequest<'_>,
        mut watch: impl FnMut(&[f32]),
        consume: impl FnOnce(usize, &mut Step<'_>) -> Result<T>,
    ) -> Result<T> {
        let configuration = self.weights.configuration();
        let (columns, rows) = helper_shape(configuration, self.threads);
        let (weights, activation, context) = (self.weights, self.activation, self.context);
        let (state, working, scores) = (&mut self.state, &mut self.working, &mut self.scores);
        let (rows_of, kept) = (&mut self.session, &mut self.kept);
        engine::with_ternary(
            self.threads,
            || engine::Rows::new(columns, rows),
            |product| {
                let session = match kept {
                    None => HybridSession::new(configuration, activation, context, rows_of),
                    Some(kept) => kept.room().and_then(|room| {
                        HybridSession::stored(configuration, activation, rows_of, room)
                    }),
                };
                let session = session.map_err(|error| match error {
                    Error::InvalidShape => super::NO_GROUP,
                    _ => "invalid session layout",
                })?;
                let mut greedy =
                    HybridGreedy::new_with(weights, session, request, state, working, product)
                        .map_err(|error| match error {
                            Error::ContextFull { .. } => "prompt exceeds context",
                            Error::RowOutOfRange => "a token is outside the vocabulary",
                            _ => "cannot prefill prompt",
                        })?;
                let threads = product.threads();
                consume(threads, &mut || {
                    let step = greedy.step_with(working, scores, product)?;
                    if step != GenerationStep::Limit {
                        watch(scores);
                    }
                    Ok(step)
                })
            },
        )
    }
}
