//! Greedy generation. S01 compares a shared model against the independent
//! arithmetic record and a replay that never asks Greedy for a token.
#[path = "support/session_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;

use support::{bits, ModelFile};
use tacosgpu_core::GenerationStep::{ContextFull, Eos, Limit, Token};
use tacosgpu_core::{greedy_token, Error, Gguf, GgufLimits, Greedy, KvCache, ModelWeights};

const RECORD: &str = include_str!("../../../fixtures/session/greedy.tsv");
const CACHE: usize = 6 * 512;
const WORK: usize = 2688 + 6;

fn with_model(file: &ModelFile, check: impl FnOnce(&ModelWeights<'_, '_>)) {
    let bytes = file.bytes();
    let mut places = [0; 64];
    let parsed = Gguf::parse(&bytes, &GgufLimits::default(), &mut places).unwrap();
    let weights = ModelWeights::read(&parsed).unwrap();
    check(&weights);
}

fn held(cache: &KvCache<'_>) -> Vec<u32> {
    (0..2).flat_map(|b| [cache.keys(b).unwrap(), cache.values(b).unwrap()]).flat_map(bits).collect()
}

// The complete visible KV words for each prefix, using only fixed input
// tokens, separate scratch and the original single-token primitive.
fn replay(weights: &ModelWeights<'_, '_>, text: &[u32]) -> Vec<Vec<u32>> {
    let mut row = vec![0.0; CACHE];
    let mut cache = KvCache::new(&weights.configuration(), &mut row).unwrap();
    let (mut state, mut work) = ([0.0; 256], [0.0; WORK]);
    text.iter()
        .map(|&id| {
            weights.advance(id, &mut cache, &mut state, &mut work).unwrap();
            held(&cache)
        })
        .collect()
}

#[test]
fn bdd_s01() {
    // Étant donné les poids lus une fois et deux historiques distincts
    with_model(&ModelFile::small(), |weights| {
        let prompts: [&[u32]; 2] = [&[4, 0, 2], &[1]];
        let expected = [replay(weights, &[4, 0, 2, 0, 4, 4]), replay(weights, &[1, 2, 3])];
        let lines: Vec<_> = RECORD.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(lines.len(), 6);

        // Quand elles génèrent en alternance, en commençant par chacune
        for first in [0, 1] {
            let (mut a, mut b) = (vec![f32::NAN; CACHE], vec![-7.5; CACHE]);
            let (mut x, mut y) = ([f32::NAN; 256], [-7.5; 256]);
            let (mut work, mut scores) = ([f32::NAN; WORK], [f32::NAN; 5]);
            let mut sessions = [
                Greedy::new(weights, prompts[0], 1, 3, &mut a, &mut x, &mut work).unwrap(),
                Greedy::new(weights, prompts[1], 1, 3, &mut b, &mut y, &mut work).unwrap(),
            ];
            let mut counts = prompts.map(<[u32]>::len);
            for pos in 0..3 {
                for which in [first, 1 - first] {
                    let before = held(sessions[1 - which].cache());
                    let line = lines[which * 3 + pos].split('\t').collect::<Vec<_>>();
                    assert_eq!(line.len(), 4);
                    assert_eq!(line[0], ["a", "b"][which]);
                    assert_eq!(line[1], pos.to_string());
                    let id = line[2].parse::<u32>().unwrap();
                    let words: Vec<_> =
                        line[3].split(',').map(|w| u32::from_str_radix(w, 16).unwrap()).collect();
                    let want = if which == 1 && pos == 2 { Eos } else { Token(id) };
                    if want == Eos {
                        assert_eq!(id, 1);
                    } else {
                        counts[which] += 1;
                    }
                    // Alors les cinq scores et le choix sont ceux du calcul Python
                    let step = sessions[which].step(&mut work, &mut scores);
                    assert_eq!(step, Ok(want));
                    assert_eq!(scores.map(f32::to_bits).as_slice(), words);
                    // Et l'autre cache reste intact, chaque cache égale sa relecture isolée
                    assert_eq!(held(sessions[1 - which].cache()), before);
                    for i in 0..2 {
                        let cache = sessions[i].cache();
                        assert_eq!(cache.tokens(), counts[i]);
                        assert_eq!(held(cache), expected[i][counts[i] - 1]);
                    }
                }
            }
            assert_eq!(counts, [6, 3]);
            for _ in 0..2 {
                assert_eq!(sessions[0].step(&mut [], &mut []), Ok(Limit));
                assert_eq!(sessions[1].step(&mut [], &mut []), Ok(Eos));
            }
        }
    });
}

#[test]
fn bdd_s09_first_maximum() {
    assert_eq!(greedy_token(&[]), Err(Error::InvalidLength));
    assert_eq!(greedy_token(&[f32::MIN]), Ok(0));
    assert_eq!(greedy_token(&[-9.0, -4.0, -4.0, -8.0]), Ok(1));
    assert_eq!(greedy_token(&[-0.0, 0.0]), Ok(0));
    assert_eq!(greedy_token(&[0.0, -0.0]), Ok(0));
    assert_eq!(greedy_token(&[1.0, 1.0, f32::from_bits(1.0_f32.to_bits() + 1)]), Ok(2));
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for at in 0..3 {
            let mut row = [f32::MAX, 1.0, -2.0];
            row[at] = bad;
            assert_eq!(greedy_token(&row), Err(Error::NonFiniteInput));
        }
    }
}

#[test]
fn bdd_s10_stops_and_refusals() {
    with_model(&ModelFile::small(), |weights| {
        let (mut row, mut state, mut work) = (vec![9.0; 1024], [9.0; 256], [9.0; 2690]);
        // A bad ID at the end must not feed the first token.
        for (prompt, eos, error) in [
            (&[][..], 1, Error::InvalidLength),
            (&[4, 0, 2], 1, Error::ContextFull { context: 2 }),
            (&[1, 5], 1, Error::RowOutOfRange),
            (&[1], u32::MAX, Error::RowOutOfRange),
        ] {
            let failed = Greedy::new(weights, prompt, eos, 2, &mut row, &mut state, &mut work);
            assert_eq!(failed.err(), Some(error));
        }
        for (n, width, scratch) in [(1023, 256, 2690), (1024, 255, 2690), (1024, 256, 2689)] {
            let bad = Greedy::new(
                weights,
                &[1],
                1,
                2,
                &mut row[..n],
                &mut state[..width],
                &mut work[..scratch],
            );
            assert_eq!(bad.err(), Some(Error::InvalidLength));
        }
        assert!(row.iter().chain(&state).chain(&work).all(|&x| x == 9.0));
        let mut scores = [9.0; 5];
        // The model chooses 2 after [1]. EOS wins over a full cache.
        for (eos, quota, expected) in [(2, 0, Limit), (2, 1, Eos), (4, 1, ContextFull)] {
            let mut s =
                Greedy::new(weights, &[1], eos, quota, &mut row[..512], &mut state, &mut work)
                    .unwrap();
            let original = held(s.cache());
            let got =
                if quota == 0 { s.step(&mut [], &mut []) } else { s.step(&mut work, &mut scores) };
            assert_eq!(got, Ok(expected));
            assert_eq!(s.step(&mut [], &mut []), got);
            assert_eq!(held(s.cache()), original);
        }
        let mut s =
            Greedy::new(weights, &[1], 1, usize::MAX, &mut row, &mut state, &mut work).unwrap();
        let original = held(s.cache());
        work.fill(-7.5);
        scores.fill(-7.5);
        assert_eq!(s.step(&mut work, &mut scores[..4]), Err(Error::InvalidLength));
        assert_eq!(s.step(&mut work, &mut [0.0; 6]), Err(Error::InvalidLength));
        assert_eq!(s.step(&mut work[..2689], &mut scores), Err(Error::InvalidLength));
        assert_eq!(held(s.cache()), original);
        assert!(scores.iter().chain(&work).all(|&x| x == -7.5));
        assert_eq!(s.step(&mut work, &mut scores), Ok(Token(2)));
        assert_eq!(s.step(&mut work, &mut scores), Ok(ContextFull));
        assert_eq!(s.cache().tokens(), 2);
    });

    // A finite but extreme output gain makes scoring fail after valid prefill.
    let mut file = ModelFile::small();
    for gain in file.payload("output_norm.weight").chunks_exact_mut(4) {
        gain.copy_from_slice(&f32::MAX.to_le_bytes());
    }
    with_model(&file, |weights| {
        let (mut row, mut state, mut work) = (vec![0.0; CACHE], [0.0; 256], [0.0; WORK]);
        let mut s = Greedy::new(weights, &[1], 1, 2, &mut row, &mut state, &mut work).unwrap();
        let before = held(s.cache());
        assert_eq!(s.step(&mut work, &mut [0.0; 5]), Err(Error::NonFiniteOutput));
        assert_eq!(s.step(&mut [], &mut []), Err(Error::NonFiniteOutput));
        assert_eq!(held(s.cache()), before);
    });
}
