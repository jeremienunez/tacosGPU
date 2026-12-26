//! S08: 12 tokens through the 28 blocks of the pinned Bonsai 1.7B file, in a
//! cache, against the scores that another engine computes for the same file.
//!
//! fixtures/bonsai-1.7b/all_blocks.tsv holds scores of the reference
//! computation of BitGPU, a NumPy script that shares no code with this crate
//! nor with llama.cpp. scripts/session_reference.py wrote the record from its
//! files and computed nothing but the size of each row of scores and the
//! order of the highest. The test is ignored by default, as G01, M08, R05,
//! V04 and B07 are. Fetch the file with scripts/fetch_pinned_model.sh, then
//! run:
//!
//! ```sh
//! TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
//!   cargo test --release -p tacosgpu-core --test model_session -- --ignored
//! ```
#[path = "support/block_record.rs"]
#[allow(dead_code)]
mod support;

use support::record::fields;
use support::words::{row, word};
use support::{numbers, stated};
use tacosgpu_core::{Gguf, GgufLimits, KvCache, ModelWeights};

const RECORD: &str = include_str!("../../../fixtures/bonsai-1.7b/all_blocks.tsv");
const VARIABLE: &str = "TACOSGPU_BONSAI_GGUF";
/// Room for the 32 pairs and the 310 tensors of the pinned file.
const INDEX: usize = 512;
/// The context of the cache: the one of the memory plan.
const CONTEXT: usize = 512;
/// The record holds one score in this many, and the highest of each token.
const PROBE_STEP: usize = 1024;
const HIGHEST: usize = 5;
/// How far a score may be from the recorded one, and the size of a row of
/// scores from the recorded size. Two engines that add in other orders do
/// not give the same words. The largest distances measured are 2.9e-5 for a
/// score, among scores as large as 24, and 4.9e-4 for a size, among sizes
/// between 667 and 1,521: these are four times as large or more.
const SCORE_TOLERANCE: f32 = 2.0e-4;
const SIZE_TOLERANCE: f32 = 2.0e-3;

/// One token of the record: the token, its position, the size of the row of
/// its scores, its highest scores with the tokens that they name, the
/// highest first, and one of its scores in 1,024.
struct Recorded {
    token: u32,
    position: u32,
    size: f32,
    highest: Vec<(usize, f32)>,
    probes: Vec<f32>,
}

fn recorded() -> Vec<Recorded> {
    let read = |line: &Vec<&str>| {
        let [token, position, size, top, every, probes] = line[..] else { panic!("{line:?}") };
        assert_eq!(stated(every, "every"), PROBE_STEP.to_string());
        let named = |pair: &str| {
            let (token, score) = pair.split_once(':').unwrap_or_else(|| panic!("{pair}"));
            (token.parse().unwrap(), f32::from_bits(word(score)))
        };
        Recorded {
            token: stated(token, "token").parse().unwrap(),
            position: stated(position, "position").parse().unwrap(),
            size: f32::from_bits(word(stated(size, "size"))),
            highest: stated(top, "top").split(',').map(named).collect(),
            probes: row(probes),
        }
    };
    fields(RECORD, "scores").iter().map(read).collect()
}

/// The larger of two distances. A distance that is no number is never the
/// smaller one: `f32::max` would drop it, and a recorded value that is no
/// number would then pass.
fn farthest(largest: f32, distance: f32) -> f32 {
    assert!(distance.is_finite(), "a distance is {distance}");
    largest.max(distance)
}

/// The tokens of `text`, one after the other, into an empty cache cut in
/// `row`: the largest distance of a score to the recorded one, then of the
/// size of a row of scores to the recorded size, and whether the highest
/// scores of each token name the recorded tokens, in the recorded order.
fn distances(
    weights: &ModelWeights<'_, '_>,
    text: &[Recorded],
    row: &mut [f32],
) -> (f32, f32, bool) {
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let mut cache = KvCache::new(&configuration, row).expect("a row of the pinned model");
    assert_eq!((cache.context(), cache.tokens()), (CONTEXT, 0));
    let mut state = vec![f32::NAN; shape.embedding];
    // The working row of the whole context, lent once.
    let mut working = vec![f32::NAN; configuration.block_working_len(CONTEXT).unwrap()];
    let mut scores = vec![f32::NAN; shape.vocabulary];
    let (mut score, mut size, mut same_order) = (0.0_f32, 0.0_f32, true);
    for (held, wanted) in text.iter().enumerate() {
        weights.advance(wanted.token, &mut cache, &mut state, &mut working).unwrap();
        assert_eq!(cache.tokens(), held + 1);
        weights.write_scores(&state, &mut working, &mut scores).unwrap();
        assert_eq!(wanted.probes.len(), shape.vocabulary.div_ceil(PROBE_STEP));
        for (ours, theirs) in scores.iter().step_by(PROBE_STEP).zip(&wanted.probes) {
            score = farthest(score, (ours - theirs).abs());
        }
        assert_eq!(wanted.highest.len(), HIGHEST);
        for &(named, theirs) in &wanted.highest {
            score = farthest(score, (scores[named] - theirs).abs());
        }
        let mut order: Vec<usize> = (0..scores.len()).collect();
        order.sort_by(|first, second| scores[*second].total_cmp(&scores[*first]));
        same_order &= order.iter().take(HIGHEST).eq(wanted.highest.iter().map(|(named, _)| named));
        let squares: f64 = scores.iter().map(|x| f64::from(*x) * f64::from(*x)).sum();
        size = farthest(size, (squares.sqrt() as f32 - wanted.size).abs());
    }
    (score, size, same_order)
}

#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_s08_pinned_all_blocks() {
    // Étant donné le GGUF Bonsai 1.7B figé, en entier, et les scores qu'un autre moteur donne pour 12 tokens après ses 28 blocs
    let path = std::env::var(VARIABLE)
        .unwrap_or_else(|_| panic!("set {VARIABLE} to the pinned Bonsai-1.7B-Q1_0.gguf"));
    let file = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let mut index = vec![0_usize; INDEX];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut index);
    let gguf = gguf.expect("the pinned file is accepted");
    let weights = ModelWeights::read(&gguf).expect("the weights of the pinned model");
    let text = recorded();
    let texts = fields(RECORD, "text");
    let [[tokens, positions]] = [&texts[0][..]].map(|line| [line[0], line[1]]);
    let tokens = numbers(stated(tokens, "tokens"));
    assert_eq!(tokens, [785, 6722, 315, 9625, 374, 12095, 13, 576, 6722, 315, 6323, 374]);
    assert_eq!(numbers(stated(positions, "positions")), (0..12).collect::<Vec<u32>>());
    assert_eq!(text.iter().map(|line| line.token).collect::<Vec<_>>(), tokens);
    assert_eq!(
        text.iter().map(|line| line.position).collect::<Vec<_>>(),
        (0..12).collect::<Vec<_>>()
    );

    // Et un cache de contexte 512, dont la rangée fait les 117 440 512 octets du plan mémoire
    let configuration = weights.configuration();
    let mut row = vec![f32::NAN; configuration.cache_len(CONTEXT).unwrap()];
    assert_eq!(std::mem::size_of_val(&row[..]), 117_440_512);

    // Quand chaque token avance dans le cache, l'un après l'autre, et que ses scores sont écrits
    let (score, size, same_order) = distances(&weights, &text, &mut row);
    println!("largest distance of a score: {score:e}; of a size: {size:e}");

    // Alors chaque score relevé, un sur 1 024 et les cinq plus hauts de chaque token, est à moins de deux dix-millièmes du nôtre
    assert!(score < SCORE_TOLERANCE, "{score:e}");

    // Et nos cinq plus hauts scores, parmi les 151 669 de chaque token, nomment les mêmes tokens dans le même ordre
    assert!(same_order);

    // Et la taille de chaque rangée de scores est à moins de deux millièmes de la taille relevée
    assert!(size < SIZE_TOLERANCE, "{size:e}");

    // Et le dernier token, seul dans le cache remis à vide, s'écarte de plus de mille fois ces distances
    let (score, size, _) = distances(&weights, &text[text.len() - 1..], &mut row);
    println!("the last token alone: {score:e}; of a size: {size:e}");
    assert!(
        score > 1000.0 * SCORE_TOLERANCE && size > 1000.0 * SIZE_TOLERANCE,
        "{score:e} {size:e}"
    );
}
