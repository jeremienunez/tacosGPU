//! Where a text stops, whatever computes its tokens.
//!
//! The engine decides it: an executor gives the tokens of highest score, one after the other,
//! and knows neither the quota nor the tokens that end a text. The rule is the one of the
//! sessions of the core, which compute on the processor.
use super::Trouble;
use core::fmt;
use std::collections::VecDeque;
use tacosgpu_core::{Error, GenerationStep, GreedyRequest};

/// What computes the tokens of a text.
pub trait Executor {
    /// The places of its context.
    fn context(&self) -> u64;

    /// The tokens that it knows: every one below this.
    fn vocabulary(&self) -> u64;

    /// Forget the text before, and read `prompt`, which is not empty and fits the context. At
    /// most `most` tokens are chosen after it, the last one past the context by one place.
    /// `cancelled` is asked as often as the reading can stop.
    fn start(
        &mut self,
        prompt: &[u32],
        most: usize,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), Trouble>;

    /// Add the next tokens to `tokens`: one at least, and no more than are left to choose.
    fn next(&mut self, tokens: &mut Vec<u32>) -> Result<(), Trouble>;
}

/// The answer to a prompt, token by token.
pub struct Answer<'e> {
    executor: &'e mut dyn Executor,
    stops: &'e [u32],
    cancelled: &'e dyn Fn() -> bool,
    /// The tokens that the quota leaves, then those that the context leaves.
    left: usize,
    room: u64,
    /// The tokens that the executor has still to choose, and those that it gave ahead.
    unseen: usize,
    ahead: VecDeque<u32>,
    ended: Option<Result<GenerationStep, Trouble>>,
}

impl<'e> Answer<'e> {
    /// Read the prompt of `request`.
    ///
    /// Refused before the executor receives anything, in this order: no prompt
    /// (`InvalidLength`); a prompt longer than the context (`ContextFull`); a token of the
    /// prompt or a stop token out of the vocabulary (`RowOutOfRange`).
    pub fn new(
        executor: &'e mut dyn Executor,
        request: &GreedyRequest<'e>,
        cancelled: &'e dyn Fn() -> bool,
    ) -> Result<Self, Trouble> {
        let GreedyRequest { prompt, stops, limit } = *request;
        let (context, vocabulary) = (executor.context(), executor.vocabulary());
        if prompt.is_empty() {
            return Err(Error::InvalidLength.into());
        }
        let Some(room) = context.checked_sub(prompt.len() as u64) else {
            let context = usize::try_from(context).unwrap_or(usize::MAX);
            return Err(Error::ContextFull { context }.into());
        };
        if prompt.iter().chain(stops).any(|&token| u64::from(token) >= vocabulary) {
            return Err(Error::RowOutOfRange.into());
        }
        // One token more than the room: it tells whether the text ends where the context does.
        let past = usize::try_from(room).map_or(usize::MAX, |room| room.saturating_add(1));
        let unseen = limit.min(past);
        executor.start(prompt, unseen, cancelled)?;
        let (ahead, ended) = (VecDeque::new(), None);
        Ok(Self { executor, stops, cancelled, left: limit, room, unseen, ahead, ended })
    }

    /// The next token, or why none follows. In this order: `Limit` when the quota is spent;
    /// `Eos` on a stop token, which is not given; `ContextFull` when no place is left for the
    /// token chosen; else the token. An end and a trouble are final: every call repeats them.
    pub fn step(&mut self) -> Result<GenerationStep, Trouble> {
        if let Some(ended) = &self.ended {
            return ended.clone();
        }
        let step = self.choose();
        if !matches!(step, Ok(GenerationStep::Token(_))) {
            self.ended = Some(step.clone());
        }
        step
    }

    fn choose(&mut self) -> Result<GenerationStep, Trouble> {
        if self.left == 0 {
            return Ok(GenerationStep::Limit);
        }
        let token = self.token()?;
        if self.stops.contains(&token) {
            return Ok(GenerationStep::Eos);
        }
        if self.room == 0 {
            return Ok(GenerationStep::ContextFull);
        }
        self.room -= 1;
        self.left -= 1;
        Ok(GenerationStep::Token(token))
    }

    /// The next token that the executor chose, unless nobody wants it any more.
    fn token(&mut self) -> Result<u32, Trouble> {
        self.wanted()?;
        if self.ahead.is_empty() {
            self.ask()?;
            self.wanted()?;
        }
        self.ahead.pop_front().ok_or(Trouble::Answer)
    }

    fn wanted(&self) -> Result<(), Trouble> {
        match (self.cancelled)() {
            true => Err(Error::Cancelled.into()),
            false => Ok(()),
        }
    }

    /// Have the executor choose the next tokens, and check its answer whole.
    fn ask(&mut self) -> Result<(), Trouble> {
        let mut tokens = Vec::new();
        self.executor.next(&mut tokens)?;
        let vocabulary = self.executor.vocabulary();
        let known = tokens.iter().all(|&token| u64::from(token) < vocabulary);
        let Some(unseen) = self.unseen.checked_sub(tokens.len()).filter(|_| known) else {
            return Err(Trouble::Answer);
        };
        self.unseen = unseen;
        self.ahead.extend(tokens);
        Ok(())
    }
}

impl fmt::Debug for Answer<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut shown = f.debug_struct("Answer");
        shown.field("left", &self.left).field("room", &self.room).field("ended", &self.ended);
        shown.finish_non_exhaustive()
    }
}
