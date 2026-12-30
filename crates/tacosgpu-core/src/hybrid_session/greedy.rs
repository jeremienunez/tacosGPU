//! The tokens of a text chosen one at a time, each the one of highest score.
use super::session::HybridSession;
use crate::mixer::{Direct, TableProduct};
use crate::session::{greedy_token, GenerationStep};
use crate::{Error, HybridWeights};

/// What is asked of a generation: the tokens to read first, the tokens that
/// end it, and how many tokens it may give at most.
#[derive(Debug, Clone, Copy)]
pub struct GreedyRequest<'t> {
    pub prompt: &'t [u32],
    /// A token of this list ends the generation when it is chosen, and is not
    /// given. `StopTokens` reads the list of a file.
    pub stops: &'t [u32],
    pub limit: usize,
}

/// A text that a hybrid model goes on with, token by token.
#[derive(Debug)]
pub struct HybridGreedy<'s, 'a, 'i> {
    weights: &'s HybridWeights<'a, 'i>,
    session: HybridSession<'s>,
    state: &'s mut [f32],
    stops: &'s [u32],
    left: usize,
    terminal: Option<Result<GenerationStep, Error>>,
}

impl<'s, 'a, 'i> HybridGreedy<'s, 'a, 'i> {
    /// Read the prompt into `session`, after the tokens that it holds.
    ///
    /// `state` is the state of the last token, one row of the width of the
    /// model, kept by the generation. `working` is the working row of
    /// `HybridWeights::advance` for the context of the session.
    ///
    /// Refused before the session changes, in this order: no prompt, a
    /// session cut for other figures, a state or a working row of the wrong
    /// length (`InvalidLength`); a prompt that the session has no room for
    /// (`ContextFull`, with its context); a token of the prompt or a stop
    /// token that is not in the vocabulary (`RowOutOfRange`). A stop token in
    /// the prompt is read as any other.
    pub fn new(
        weights: &'s HybridWeights<'a, 'i>,
        session: HybridSession<'s>,
        request: &GreedyRequest<'s>,
        state: &'s mut [f32],
        working: &mut [f32],
    ) -> Result<Self, Error> {
        Self::new_with(weights, session, request, state, working, &mut Direct)
    }

    /// The same, with the product of the caller's for the ternary tables.
    pub fn new_with(
        weights: &'s HybridWeights<'a, 'i>,
        session: HybridSession<'s>,
        request: &GreedyRequest<'s>,
        state: &'s mut [f32],
        working: &mut [f32],
        product: &mut impl TableProduct<'a>,
    ) -> Result<Self, Error> {
        Self::new_interruptible(weights, session, request, state, working, product, || false)
    }

    /// The same; `cancelled` is asked before each token of the prompt, and
    /// the reading stops with `Cancelled` as soon as it says yes.
    pub fn new_interruptible(
        weights: &'s HybridWeights<'a, 'i>,
        mut session: HybridSession<'s>,
        request: &GreedyRequest<'s>,
        state: &'s mut [f32],
        working: &mut [f32],
        product: &mut impl TableProduct<'a>,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Self, Error> {
        let configuration = weights.configuration();
        let shape = configuration.shape();
        let context = session.context();
        let needed = configuration.working_len(context).ok();
        if request.prompt.is_empty()
            || !session.fits(configuration)
            || state.len() != shape.embedding()
            || needed.map_or(true, |needed| working.len() < needed)
        {
            return Err(Error::InvalidLength);
        }
        if request.prompt.len() > context - session.tokens() {
            return Err(Error::ContextFull { context });
        }
        let outside = |token: &u32| u64::from(*token) >= shape.vocabulary() as u64;
        if request.prompt.iter().chain(request.stops).any(outside) {
            return Err(Error::RowOutOfRange);
        }
        for &token in request.prompt {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            weights.advance_with(token, &mut session, state, working, product)?;
        }
        Ok(Self {
            weights,
            session,
            state,
            stops: request.stops,
            left: request.limit,
            terminal: None,
        })
    }

    /// The session of the text: its tokens, its context, its memories.
    pub const fn session(&self) -> &HybridSession<'s> {
        &self.session
    }

    /// Choose the next token and take it through the model.
    ///
    /// `scores` receives the scores that the choice was made from, one for
    /// each token of the vocabulary. The answers, in this order: `Limit` when
    /// the quota is spent, before any score is computed; `Eos` when the token
    /// chosen is a stop token, which is not given; `ContextFull` when the
    /// session has no room for the token chosen; else the token. A stop and
    /// an arithmetic failure are final: they are given again at every call.
    /// Rows of the wrong length are refused (`InvalidLength`) and stop nothing.
    pub fn step(
        &mut self,
        working: &mut [f32],
        scores: &mut [f32],
    ) -> Result<GenerationStep, Error> {
        self.step_with(working, scores, &mut Direct)
    }

    /// The same, with the product of the caller's for the ternary tables.
    pub fn step_with(
        &mut self,
        working: &mut [f32],
        scores: &mut [f32],
        product: &mut impl TableProduct<'a>,
    ) -> Result<GenerationStep, Error> {
        self.step_interruptible(working, scores, product, || false)
    }

    /// The same; `cancelled` is asked once, after the quota and before any
    /// score: when it says yes the generation ends with `Cancelled`.
    pub fn step_interruptible(
        &mut self,
        working: &mut [f32],
        scores: &mut [f32],
        product: &mut impl TableProduct<'a>,
        cancelled: impl FnOnce() -> bool,
    ) -> Result<GenerationStep, Error> {
        if let Some(result) = self.terminal {
            return result;
        }
        if self.left == 0 {
            return Ok(GenerationStep::Limit);
        }
        if cancelled() {
            self.terminal = Some(Err(Error::Cancelled));
            return Err(Error::Cancelled);
        }
        let configuration = self.weights.configuration();
        let needed = configuration.working_len(self.session.context()).ok();
        if needed.map_or(true, |needed| working.len() < needed)
            || scores.len() != configuration.shape().vocabulary()
        {
            return Err(Error::InvalidLength);
        }
        let result = self.choose(working, scores, product);
        if !matches!(result, Ok(GenerationStep::Token(_))) {
            self.terminal = Some(result);
        }
        result
    }

    fn choose(
        &mut self,
        working: &mut [f32],
        scores: &mut [f32],
        product: &mut impl TableProduct<'a>,
    ) -> Result<GenerationStep, Error> {
        let rule = self.session.activation();
        self.weights.write_scores_with(rule, self.state, working, scores, product)?;
        let token = greedy_token(scores)?;
        if self.stops.contains(&token) {
            return Ok(GenerationStep::Eos);
        }
        if self.session.tokens() == self.session.context() {
            return Ok(GenerationStep::ContextFull);
        }
        self.weights.advance_with(token, &mut self.session, self.state, working, product)?;
        self.left -= 1;
        Ok(GenerationStep::Token(token))
    }
}
