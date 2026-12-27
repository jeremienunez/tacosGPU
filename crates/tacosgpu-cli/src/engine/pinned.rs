//! Untimed comparison to the independently captured TG-008 score rows.
//! See docs/NATIVE.md for the two device controls and the digest format.
use super::{with_engine, Rows};
use crate::with_model;
use std::path::PathBuf;
use tacosgpu_core::{sha256, GenerationStep, Greedy};

const RECORD: &str = include_str!("../../../../fixtures/bonsai-1.7b/reference_outputs.tsv");
const SCORES: &str = "06c82f7428c4d50e19882aa506a8fa57f7d3e005fc5b8b4de490015d5160c081";
const OUTPUT: &str = "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4";

fn hex(bytes: &[u8]) -> String {
    sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
fn every_decision_matches_the_pinned_four_thread_replay() {
    let path: PathBuf =
        std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("set the model path").into();
    let line =
        RECORD.lines().find_map(|s| s.strip_prefix("tokens\teven-numbers\tplain\t15\t")).unwrap();
    let ids: Vec<u32> = line.split_whitespace().map(|s| s.parse().unwrap()).collect();
    assert_eq!(ids.len(), 15);
    with_model(&path, 512, |model| {
        let weights = model.weights()?;
        let config = weights.configuration();
        let shape = config.shape();
        assert_eq!(shape.vocabulary, 151_669);
        let mut cache = vec![0.; config.cache_len(512).unwrap()];
        let mut state = vec![0.; shape.embedding];
        let mut work = vec![0.; config.block_working_len(512).unwrap()];
        let mut scores = vec![0.; shape.vocabulary];
        let mut bytes = Vec::with_capacity(shape.vocabulary * 4);
        let mut hashes = Vec::with_capacity(128 * 32);
        let mut choices = Vec::new();
        let (_, stats) = with_engine(
            4,
            || Rows::new(6144, shape.vocabulary.div_ceil(4)),
            |engine| {
                let mut session = Greedy::new_with(
                    &weights,
                    &ids,
                    model.tokenizer.end_token(),
                    128,
                    (&mut cache, &mut state, &mut work),
                    engine,
                )
                .unwrap();
                for _ in 0..128 {
                    scores.fill(f32::NAN);
                    let GenerationStep::Token(id) =
                        session.step_with(&mut work, &mut scores, engine).unwrap()
                    else {
                        panic!("early stop");
                    };
                    choices.push(id.to_string());
                    bytes.clear();
                    for &v in &scores {
                        assert!(v.is_finite());
                        bytes.extend_from_slice(&v.to_le_bytes());
                    }
                    hashes.extend_from_slice(&sha256(&bytes));
                }
                assert_eq!(
                    session.step_with(&mut work, &mut scores, engine),
                    Ok(GenerationStep::Limit)
                );
                Ok(())
            },
        )?;
        assert_eq!(stats.kernel, "panel4");
        assert_eq!((stats.threads, stats.helpers_created, stats.helpers_joined), (4, 3, 3));
        assert_eq!((stats.block_projections, stats.head_projections), (28028, 128));
        assert_eq!(hex(choices.join(" ").as_bytes()), OUTPUT);
        assert_eq!(hex(&hashes), SCORES);
        Ok(())
    })
    .unwrap();
}
