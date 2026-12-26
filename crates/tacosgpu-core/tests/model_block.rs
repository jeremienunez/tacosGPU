//! B07: the first block of the pinned Bonsai 1.7B file on 12 tokens, against
//! what another engine computes for the same file.
//!
//! fixtures/bonsai-1.7b/first_block.tsv holds values of the reference
//! computation of BitGPU, a NumPy script that shares no code with this crate
//! nor with llama.cpp. scripts/block_reference.py wrote the record from its
//! files and computed nothing. The test is ignored by default, as G01, M08,
//! R05 and V04 are. Fetch the file with scripts/fetch_pinned_model.sh, then
//! run:
//!
//! ```sh
//! TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
//!   cargo test --release -p tacosgpu-core --test model_block -- --ignored
//! ```
#[path = "support/block_record.rs"]
#[allow(dead_code)]
mod support;

use support::record::fields;
use support::words::{fingerprint, row, word};
use support::{numbers, stated};
use tacosgpu_core::{embedding_f32, Gguf, GgufLimits, ModelWeights};

const RECORD: &str = include_str!("../../../fixtures/bonsai-1.7b/first_block.tsv");
const VARIABLE: &str = "TACOSGPU_BONSAI_GGUF";
/// Room for the 32 pairs and the 310 tensors of the pinned file.
const INDEX: usize = 512;
/// The record holds one value of a state in this many.
const PROBE_STEP: usize = 32;
/// How far a value of a state may be from the recorded one, and the size of
/// a state from the recorded size. Two engines that add in other orders do
/// not give the same words. The largest distances measured are 1.29e-5 for a
/// value, among values as large as 37, and 4.6e-5 for a size: these are four
/// times as large or more.
const VALUE_TOLERANCE: f32 = 1.0e-4;
const SIZE_TOLERANCE: f32 = 2.0e-4;

/// One token of the record: the token, its position, the fingerprint of its
/// row in the table of tokens, the size of its state after the first block
/// and one value of that state in 32.
struct Recorded {
    token: u32,
    position: u32,
    lookup: String,
    size: f32,
    values: Vec<f32>,
}

fn recorded() -> Vec<Recorded> {
    let rows = fields(RECORD, "row");
    let read = |line: &Vec<&str>| {
        let [token, position, lookup, size, values] = line[..] else { panic!("{line:?}") };
        Recorded {
            token: stated(token, "token").parse().unwrap(),
            position: stated(position, "position").parse().unwrap(),
            lookup: stated(lookup, "lookup").to_string(),
            size: f32::from_bits(word(stated(size, "size"))),
            values: row(values),
        }
    };
    rows.iter().map(read).collect()
}

/// The larger of two distances. A distance that is no number is never the
/// smaller one: `f32::max` would drop it, and a recorded value that is no
/// number would then pass.
fn farthest(largest: f32, distance: f32) -> f32 {
    assert!(distance.is_finite(), "a distance is {distance}");
    largest.max(distance)
}

/// The largest distance of a value of each state to the recorded one, then
/// of the size of each state to the recorded size, and whether each row of
/// the table of tokens has the recorded fingerprint. Each token goes through
/// the first block, seeing those before it, at the position that `placed`
/// gives for its recorded one.
fn distances(
    weights: &ModelWeights<'_, '_>,
    text: &[Recorded],
    placed: fn(u32) -> u32,
) -> (f32, f32, bool) {
    let configuration = weights.configuration();
    let (width, row) = (configuration.shape().embedding, configuration.attention().key_len());
    let block = weights.block(0).expect("the first block");
    let mut keys = vec![f32::NAN; row * text.len()];
    let mut values = keys.clone();
    let (mut value, mut size, mut lookups) = (0.0_f32, 0.0_f32, true);
    for (before, wanted) in text.iter().enumerate() {
        let mut state = vec![f32::NAN; width];
        embedding_f32(&weights.tokens(), &[wanted.token], &mut state).unwrap();
        lookups &= format!("fnv:{:016x}", fingerprint(&state)) == wanted.lookup;
        let visible = before + 1;
        let mut working = vec![f32::NAN; configuration.block_working_len(visible).unwrap()];
        let (seen_keys, seen_values) = (&mut keys[..visible * row], &mut values[..visible * row]);
        let position = placed(wanted.position);
        block.advance(position, &mut state, seen_keys, seen_values, &mut working).unwrap();
        assert_eq!(wanted.values.len() * PROBE_STEP, width);
        for (ours, theirs) in state.iter().step_by(PROBE_STEP).zip(&wanted.values) {
            value = farthest(value, (ours - theirs).abs());
        }
        let squares: f64 = state.iter().map(|x| f64::from(*x) * f64::from(*x)).sum();
        size = farthest(size, (squares.sqrt() as f32 - wanted.size).abs());
    }
    (value, size, lookups)
}

#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_b07_pinned_first_block() {
    // Étant donné le GGUF Bonsai 1.7B figé, en entier, et les 12 tokens des valeurs de référence d'un autre moteur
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
    assert_eq!(text.iter().map(|row| row.token).collect::<Vec<_>>(), tokens);
    assert_eq!(
        text.iter().map(|row| row.position).collect::<Vec<_>>(),
        (0..12).collect::<Vec<_>>()
    );

    // Quand chaque token traverse le premier bloc à sa position, en voyant ceux qui le précèdent
    let (value, size, lookups) = distances(&weights, &text, |position| position);
    println!("largest distance of a value: {value:e}; of a size: {size:e}");

    // Alors la rangée de chaque token dans la table des tokens a, mot pour mot, l'empreinte relevée
    assert!(lookups);

    // Et chaque valeur relevée de son état après le bloc, une sur 32, est à moins d'un dix-millième de la nôtre
    assert!(value < VALUE_TOLERANCE, "{value:e}");

    // Et la taille de son état est à moins de deux dix-millièmes de la taille relevée
    assert!(size < SIZE_TOLERANCE, "{size:e}");

    // Et les mêmes tokens, tous une position plus loin, restent à ces distances : seuls les écarts entre positions comptent
    let (value, size, _) = distances(&weights, &text, |position| position + 1);
    println!("one position further: {value:e}; of a size: {size:e}");
    assert!(value < VALUE_TOLERANCE && size < SIZE_TOLERANCE, "{value:e} {size:e}");

    // Et les mêmes tokens, deux fois plus espacés, s'écartent de plus de mille fois ces distances
    let (value, size, _) = distances(&weights, &text, |position| 2 * position);
    println!("twice as far apart: {value:e}; of a size: {size:e}");
    assert!(
        value > 1000.0 * VALUE_TOLERANCE && size > 1000.0 * SIZE_TOLERANCE,
        "{value:e} {size:e}"
    );
}
