use super::{check_request, row, Bonsai, Failure, Stop, CONTEXT};
use tacosgpu_core::{
    GenerationStep, Gguf, GgufLimits, Greedy, Markers, ModelWeights, TextOut, Tokenizer,
};

#[cfg(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown"))]
use super::device::Device as Engine;

#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
use cpu::Cpu as Engine;

#[cfg(not(all(feature = "webgpu", target_arch = "wasm32", target_os = "unknown")))]
mod cpu {
    use tacosgpu_core::{Error, Projection, ProjectionKind, Q1Matrix};

    pub(super) struct Cpu;

    impl<'a> Projection<'a> for Cpu {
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
        text: &str,
        limit: usize,
        mut emit: impl FnMut(Option<u32>, &str),
    ) -> Result<Stop, Failure> {
        use Failure::*;
        super::check_input(text.len(), limit)?;
        let mut places = [0; 512];
        let gguf =
            Gguf::parse(&self.0, &GgufLimits::default(), &mut places).map_err(|_| InvalidModel)?;
        let rows = Tokenizer::rows(&gguf).map_err(|_| InvalidModel)?;
        let mut index = row(rows.index)?;
        let tokenizer = Tokenizer::read(&gguf, &mut index, &mut row(rows.building)?)
            .map_err(|_| InvalidModel)?;
        let mut ids = [0; CONTEXT];
        let prompt = tokenizer
            .encode(
                text,
                Markers::AsText,
                &mut row(Tokenizer::working_len(text.len()).ok_or(InvalidPrompt)?)?,
                &mut ids,
            )
            .map_err(|_| InvalidPrompt)?;
        check_request(text.len(), prompt, limit)?;

        let weights = ModelWeights::read(&gguf).map_err(|_| InvalidModel)?;
        let config = weights.configuration();
        let mut cache = row(config.cache_len(CONTEXT).map_err(|_| InvalidModel)?)?;
        let mut state = row(config.shape().embedding)?;
        let mut work = row(config.block_working_len(CONTEXT).map_err(|_| InvalidModel)?)?;
        let mut scores = row(config.shape().vocabulary)?;
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        super::worker::start(prompt);
        let mut session = Greedy::new_with(
            &weights,
            &ids[..prompt],
            tokenizer.end_token(),
            limit,
            (&mut cache, &mut state, &mut work),
            &mut Engine,
        )
        .map_err(|_| GenerationFailed)?;

        // Larger than every token in this pinned vocabulary. A longer token
        // is refused by token_bytes before the slice below can be formed.
        let mut piece = [0; 512];
        let mut whole = [0; (512 + 3) * 3];
        let mut output = TextOut::new();
        let stop = loop {
            let step = session
                .step_with(&mut work, &mut scores, &mut Engine)
                .map_err(|_| GenerationFailed)?;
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
