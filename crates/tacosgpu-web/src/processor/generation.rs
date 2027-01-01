use super::Rows;
use crate::prompt::encode;
use crate::served::{Asked, Listener};
use crate::{Bonsai, Failure, Refusal, Stop};
use tacosgpu_core::{Error, GenerationStep, Greedy, ModelWeights, SessionRows, TextOut};

mod cpu {
    use tacosgpu_core::{Error, Projection, ProjectionKind, Q1Matrix};
    pub(super) struct Engine;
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
}

impl Bonsai {
    /// Answer one request in the rows of the context of the module: that context bounds the
    /// prompt and what is added to it, and nothing else does. A token is given once the cache
    /// has it, up to the quota, to the end of the text or to the one of the context.
    pub fn answer(
        &self,
        rows: &mut Rows,
        asked: &Asked<'_>,
        page: &dyn Listener,
    ) -> Result<Stop, Refusal> {
        use Failure::*;
        // A quota past what this machine counts is past any context too.
        let limit =
            asked.quota.map_or(usize::MAX, |quota| usize::try_from(quota).unwrap_or(usize::MAX));
        crate::check_input(asked.bytes.len(), limit)?;
        // More bytes than the tokens of the context could ever write cannot fit.
        if asked.bytes.len() > rows.request {
            return Err(InvalidPrompt.into());
        }
        let stop = self.read(|gguf, tokenizer| {
            let Rows { ids, arena, layout, token, text, .. } = rows;
            let prompt = encode(gguf, tokenizer, (asked.bytes, asked.input), limit, ids)?;
            let weights = ModelWeights::read(gguf).map_err(|_| InvalidModel)?;
            let SessionRows { cache, state, work, scores } =
                layout.split(arena).map_err(|_| GenerationFailed)?;
            page.prefill(prompt);
            let mut session = Greedy::new_interruptible(
                &weights,
                &ids[..prompt],
                tokenizer.end_token(),
                limit,
                (cache, state, &mut *work),
                &mut cpu::Engine,
                || page.cancelled(),
            )
            .map_err(failure)?;

            let mut output = TextOut::new();
            let stop = loop {
                let step =
                    session.step_interruptible(work, scores, &mut cpu::Engine, || page.cancelled());
                match step.map_err(failure)? {
                    GenerationStep::Token(id) => {
                        let len = tokenizer.token_bytes(id, token).map_err(|_| InvalidModel)?;
                        let chunk =
                            output.push(&token[..len], text).map_err(|_| GenerationFailed)?;
                        page.fragment(Some(id), chunk);
                    }
                    GenerationStep::Limit => break Stop::Limit,
                    GenerationStep::Eos => break Stop::Eos,
                    GenerationStep::ContextFull => break Stop::Context,
                }
            };
            page.fragment(None, output.end());
            Ok(stop)
        });
        Ok(stop?)
    }
}

/// The request was read before the session: only the page stops it, or the computation fails.
fn failure(error: Error) -> Failure {
    match error {
        Error::Cancelled => Failure::Cancelled,
        _ => Failure::GenerationFailed,
    }
}
