//! The choices of a text on the processor, its keys and values in the same format.
use tacosgpu_core::{greedy_token, Gguf, HybridSession, HybridWeights, KvRoom};
use tacosgpu_gpu::Choices;

/// The token that the processor chooses after each token of `text`.
pub fn choices(gguf: &Gguf<'_, '_>, choices: &Choices, text: &[u32]) -> Vec<u32> {
    let weights = HybridWeights::read(gguf).expect("its weights");
    let configuration = weights.configuration();
    let (shape, context) = (configuration.shape(), choices.context as usize);
    let layout = configuration.kv_layout(choices.kv_format, context).expect("a layout");
    let (mut words, mut desk) = (vec![0; layout.words()], vec![0.0; layout.desk_len()]);
    let mut memories = vec![0.0; configuration.memories_len().expect("a length")];
    let mut working = vec![0.0; configuration.working_len(context).expect("a length")];
    let (mut state, mut scores) = (vec![0.0; shape.embedding()], vec![0.0; shape.vocabulary()]);
    let room = KvRoom::new(layout, &mut words, &mut desk).expect("a room");
    let rule = choices.activation;
    let session = HybridSession::stored(configuration, rule, &mut memories, room);
    let mut session = session.expect("a session");
    text.iter()
        .map(|&token| {
            weights.advance(token, &mut session, &mut state, &mut working).expect("a state");
            weights.write_scores(rule, &state, &mut working, &mut scores).expect("scores");
            greedy_token(&scores).expect("a choice")
        })
        .collect()
}
