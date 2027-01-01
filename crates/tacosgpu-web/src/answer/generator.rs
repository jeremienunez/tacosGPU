//! What computes the tokens of an answer. It knows neither text nor page.
use tacosgpu_core::{GenerationStep, GreedyRequest};
use tacosgpu_gpu::{Answer, Executor, Trouble};

/// What follows a prompt: each call gives the next token, or why none follows.
pub(crate) type Steps<'a> = Box<dyn FnMut() -> Result<GenerationStep, Trouble> + 'a>;

/// Something that continues a text.
pub(crate) trait Generator {
    /// Read the prompt of `asked`, which fits the context and holds tokens of the vocabulary.
    /// `cancelled` is asked as often as the work can stop.
    fn begin<'a>(
        &'a mut self,
        asked: &GreedyRequest<'a>,
        cancelled: &'a dyn Fn() -> bool,
    ) -> Result<Steps<'a>, Trouble>;
}

/// An executor gives the tokens of highest score, and `Answer` says where they stop.
pub(super) struct Executed<'e>(pub &'e mut dyn Executor);

impl Generator for Executed<'_> {
    fn begin<'a>(
        &'a mut self,
        asked: &GreedyRequest<'a>,
        cancelled: &'a dyn Fn() -> bool,
    ) -> Result<Steps<'a>, Trouble> {
        let mut answer = Answer::new(self.0, asked, cancelled)?;
        Ok(Box::new(move || answer.step()))
    }
}
