use super::prompt::{encode, Input};
use super::{row, Bonsai, Failure, Rows, Stop, PLACES};
use tacosgpu_core::{Gguf, GgufLimits, ModelWeights, SessionRows, Tokenizer};

/// Larger than every token in this pinned vocabulary. A longer token is
/// refused by token_bytes before a slice of its bytes can be formed.
const PIECE: usize = 512;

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
    /// Plain UTF-8 prompt. IDs are emitted after feedback into the cache.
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
        emit: impl FnMut(Option<u32>, &str),
    ) -> Result<Stop, Failure> {
        use Failure::*;
        super::check_input(bytes.len(), limit)?;
        // More bytes than the tokens of the context could ever write cannot fit.
        if bytes.len() > rows.request {
            return Err(InvalidPrompt);
        }
        let mut places = [0; PLACES];
        let gguf =
            Gguf::parse(&self.0, &GgufLimits::default(), &mut places).map_err(|_| InvalidModel)?;
        let sizes = Tokenizer::rows(&gguf).map_err(|_| InvalidModel)?;
        let mut index = row(sizes.index)?;
        let tokenizer = Tokenizer::read(&gguf, &mut index, &mut row(sizes.building)?)
            .map_err(|_| InvalidModel)?;
        let Rows { ids, arena, layout, .. } = rows;
        let prompt = encode(&gguf, &tokenizer, (bytes, input), limit, ids)?;

        let weights = ModelWeights::read(&gguf).map_err(|_| InvalidModel)?;
        use self::cpu::Engine;
        use tacosgpu_core::{GenerationStep, Greedy, TextOut};
        let mut emit = emit;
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
            &mut Engine,
        )
        .map_err(|_| GenerationFailed)?;

        let mut piece = [0; PIECE];
        let mut whole = [0; (PIECE + 3) * 3];
        let mut output = TextOut::new();
        let stop = loop {
            let step =
                session.step_with(work, scores, &mut Engine).map_err(|_| GenerationFailed)?;
            match step {
                GenerationStep::Token(id) => {
                    let len = tokenizer.token_bytes(id, &mut piece).map_err(|_| InvalidModel)?;
                    let chunk =
                        output.push(&piece[..len], &mut whole).map_err(|_| GenerationFailed)?;
                    emit(Some(id), chunk);
                }
                GenerationStep::Limit => break Stop::Limit,
                GenerationStep::Eos => break Stop::Eos,
                GenerationStep::ContextFull => return Err(GenerationFailed),
            }
        };
        emit(None, output.end());
        Ok(stop)
    }
}
