use super::prompt::{encode, Input};
use super::{Bonsai, Failure, Rows, Stop};
use tacosgpu_core::{GenerationStep, Greedy, ModelWeights, SessionRows, TextOut};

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
    /// Plain UTF-8 prompt. IDs are emitted after feedback into the cache, up
    /// to `limit` of them, to the end of the text or to that of the context.
    /// The final event has no ID and flushes any incomplete character.
    pub fn generate(
        &self,
        rows: &mut Rows,
        text: &str,
        limit: usize,
        emit: impl FnMut(Option<u32>, &str),
    ) -> Result<Stop, Failure> {
        self.run(rows, text.as_bytes(), Input::Text, limit, emit)
    }

    /// The same loop over a text or over the records of a conversation, in
    /// the rows of the context of the module: that context bounds the prompt
    /// and what is added to it, and nothing else does.
    pub fn run(
        &self,
        rows: &mut Rows,
        bytes: &[u8],
        input: Input,
        limit: usize,
        mut emit: impl FnMut(Option<u32>, &str),
    ) -> Result<Stop, Failure> {
        use Failure::*;
        super::check_input(bytes.len(), limit)?;
        // More bytes than the tokens of the context could ever write cannot fit.
        if bytes.len() > rows.request {
            return Err(InvalidPrompt);
        }
        self.read(|gguf, tokenizer| {
            let Rows { ids, arena, layout, token, text, .. } = rows;
            let prompt = encode(gguf, tokenizer, (bytes, input), limit, ids)?;
            let weights = ModelWeights::read(gguf).map_err(|_| InvalidModel)?;
            let SessionRows { cache, state, work, scores } =
                layout.split(arena).map_err(|_| GenerationFailed)?;
            #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
            super::worker::start(prompt);
            let mut session = Greedy::new_with(
                &weights,
                &ids[..prompt],
                tokenizer.end_token(),
                limit,
                (cache, state, &mut *work),
                &mut cpu::Engine,
            )
            .map_err(|_| GenerationFailed)?;

            let mut output = TextOut::new();
            let stop = loop {
                let step = session.step_with(work, scores, &mut cpu::Engine);
                match step.map_err(|_| GenerationFailed)? {
                    GenerationStep::Token(id) => {
                        let len = tokenizer.token_bytes(id, token).map_err(|_| InvalidModel)?;
                        let chunk =
                            output.push(&token[..len], text).map_err(|_| GenerationFailed)?;
                        emit(Some(id), chunk);
                    }
                    GenerationStep::Limit => break Stop::Limit,
                    GenerationStep::Eos => break Stop::Eos,
                    GenerationStep::ContextFull => break Stop::Context,
                }
            };
            emit(None, output.end());
            Ok(stop)
        })
    }
}
