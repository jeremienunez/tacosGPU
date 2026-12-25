//! Scenarios of features/positions.feature: the logarithm, the sine and the
//! cosine, the tables of the rotary positions, the rotation and the embedding
//! lookup.
//!
//! The expected words are read from fixtures/positions/rotary_positions.tsv.
//! A Python oracle writes that file from docs/POSITIONS.md, with no code of
//! the crate, and checks each word against exact arithmetic. Each test counts
//! what it compared: a shortened fixture cannot pass.
#[path = "support/position_fixture.rs"]
mod fixture;
#[path = "support/operator_fixture.rs"]
#[allow(dead_code)]
mod words;

use fixture::{all_lines, drawn_bytes, lines, payload, plan, table, KINDS};
use tacosgpu_core::{
    cos_f32, embedding_f32, ln_f32, rope_f32, sin_f32, Error, Q1Matrix, RotaryPositions,
    RotaryScaling,
};
use words::{assert_expected, row, value, word};

/// The pinned model: heads of 128 values, base 1,000,000, YaRN by 4 from 8192.
const MODEL: RotaryScaling = RotaryScaling::Yarn { factor: 4.0, original_context: 8192 };
/// The eight 32-bit floats closest to a whole number of quarter turns.
const CLOSEST_TO_A_QUARTER_TURN: [u32; 8] = [
    0x6f79_be45,
    0x50a3_e87f,
    0x6ff9_be45,
    0x5123_e87f,
    0x437c_e5f1,
    0x7079_be45,
    0x6a19_76f1,
    0x53b1_46a6,
];

/// Compare the single values of one function; returns how many.
fn singles(kind: &str, function: fn(f32) -> f32) -> usize {
    let cases = lines(kind);
    for fields in &cases {
        assert_expected(fields[0], &[function(value(fields[0]))], fields[1]);
    }
    cases.len()
}

/// Compute the sweeps of one function again; returns how many sweeps and values.
fn sweeps(kind: &str, function: fn(f32) -> f32) -> (usize, usize) {
    let cases = lines(kind);
    let mut values = 0;
    for fields in &cases {
        let step: usize = fields[2].parse().unwrap();
        let results: Vec<f32> = (word(fields[0])..=word(fields[1]))
            .step_by(step)
            .map(|bits| function(f32::from_bits(bits)))
            .collect();
        assert_eq!(results.len().to_string(), fields[3], "{kind}");
        // A sine or a cosine is between -1 and 1; a logarithm of these is finite.
        let bound = if kind == "ln_sweep" { f32::MAX } else { 1.0 };
        assert!(results.iter().all(|y| y.abs() <= bound), "{kind}");
        assert_expected(kind, &results, fields[4]);
        values += results.len();
    }
    (cases.len(), values)
}

#[test]
fn bdd_p01_logarithm() {
    // Given the values of the oracle. When the logarithm is computed without
    // the standard library. Then every word is the expected one.
    assert_eq!(singles("ln", ln_f32), 47);
    assert_eq!(sweeps("ln_sweep", ln_f32), (1, 130_584));
    // And ln 1 is exactly zero, a positive one.
    assert_eq!(ln_f32(1.0).to_bits(), 0);
    // And the values that have no logarithm or an infinite one.
    assert_eq!(ln_f32(0.0), f32::NEG_INFINITY);
    assert_eq!(ln_f32(-0.0), f32::NEG_INFINITY);
    assert!(ln_f32(-1.0).is_nan() && ln_f32(f32::NEG_INFINITY).is_nan());
    assert!(ln_f32(f32::NAN).is_nan());
    assert_eq!(ln_f32(f32::INFINITY), f32::INFINITY);
}

#[test]
fn bdd_p02_sine_cosine() {
    // 77 angles for each function, and three sweeps: the positive floats, the
    // negative ones, and the angles from 0.5 to 65536.
    assert_eq!((singles("sin", sin_f32), singles("cos", cos_f32)), (77, 77));
    assert_eq!(sweeps("sin_sweep", sin_f32), (3, 116_558));
    assert_eq!(sweeps("cos_sweep", cos_f32), (3, 116_558));
    // Among the angles are the eight floats closest to a whole number of
    // quarter turns. The cosine of the closest is -1.6e-9 and not zero.
    let angles: Vec<u32> = lines("cos").iter().map(|fields| value(fields[0]).to_bits()).collect();
    assert!(CLOSEST_TO_A_QUARTER_TURN.iter().all(|word| angles.contains(word)));
    let closest = f32::from_bits(CLOSEST_TO_A_QUARTER_TURN[0]);
    assert_eq!((cos_f32(closest).to_bits(), sin_f32(closest)), (0xb0dd_eea9, 1.0));
    // The sine of a zero is that zero, its cosine exactly 1.
    assert_eq!((sin_f32(0.0).to_bits(), sin_f32(-0.0).to_bits()), (0, 0x8000_0000));
    assert_eq!((cos_f32(0.0), cos_f32(-0.0)), (1.0, 1.0));
    // An infinity and NaN have neither.
    for x in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        assert!(sin_f32(x).is_nan() && cos_f32(x).is_nan());
    }
}

#[test]
fn bdd_p03_position_tables() {
    let cases = lines("table");
    let (mut compared, mut at_zero) = (0, 0);
    for fields in &cases {
        // Given a plan and a position. When the table is written.
        let rotary = plan(&fields[1..4]);
        let entries = table(&rotary, fields[4].parse().unwrap());
        // Then every word is the expected one.
        assert_expected(fields[0], &entries, fields[5]);
        compared += entries.len();
        // And at position 0 nothing turns: each pair is the magnitude and a
        // positive zero; without extension the magnitude is 1.
        if fields[4] == "0" {
            let magnitude = if fields[3] == "none" { 1.0 } else { entries[0] };
            for pair in entries.chunks_exact(2) {
                assert_eq!((pair[0], pair[1].to_bits()), (magnitude, 0), "{}", fields[0]);
            }
            at_zero += 1;
        }
    }
    assert_eq!((cases.len(), compared, at_zero), (38, 1_816, 4));
    // A row that is not as long as a head is refused, untouched.
    let rotary = RotaryPositions::new(4, 10_000.0, RotaryScaling::None).unwrap();
    assert_eq!(rotary.head(), 4);
    for length in [0, 2, 3, 5, 8] {
        let mut short = vec![7.0_f32; length];
        assert_eq!(rotary.write_table(1, &mut short), Err(Error::InvalidLength));
        assert!(short.iter().all(|&entry| entry == 7.0));
    }
    // A position is rounded to a 32-bit float first: 16777217 is not one, and
    // its table is that of 16777216.
    assert_eq!(table(&rotary, 16_777_217), table(&rotary, 16_777_216));
    assert_ne!(table(&rotary, 16_777_218), table(&rotary, 16_777_216));
    // A base one word over 1 with a head of 8: the step between pairs rounds
    // to exactly 1, so every pair has the angle of the position. At position
    // 1 that is the cosine and the sine of 1.
    let flat = RotaryPositions::new(8, f32::from_bits(0x3F80_0001), RotaryScaling::None).unwrap();
    let words: Vec<u32> = table(&flat, 1).iter().map(|entry| entry.to_bits()).collect();
    assert_eq!(words, [0x3F0A_5140, 0x3F57_6AA4].repeat(4));
    let far = table(&flat, 32_767);
    assert!(far.chunks_exact(2).all(|pair| pair == &far[..2]));
}

#[test]
fn bdd_p04_pinned_model_table() {
    // Given the plan of the pinned model, and the same without extension.
    let model = RotaryPositions::new(128, 1_000_000.0, MODEL).unwrap();
    let plain = RotaryPositions::new(128, 1_000_000.0, RotaryScaling::None).unwrap();
    // Then the pairs that the oracle wrote out are found word for word.
    let cases = lines("pairs");
    let mut written = 0;
    for fields in &cases {
        assert_eq!(plan(&fields[1..4]), model, "{}", fields[0]);
        let entries = table(&model, fields[4].parse().unwrap());
        let chosen: Vec<f32> = fields[5]
            .split(',')
            .map(|pair| pair.parse::<usize>().unwrap())
            .flat_map(|pair| [entries[2 * pair], entries[2 * pair + 1]])
            .collect();
        assert_expected(fields[0], &chosen, fields[6]);
        written += chosen.len() / 2;
    }
    assert_eq!((cases.len(), written), (2, 12));
    // And the magnitude is 1.1386294, the cosine of every pair at position 0.
    let magnitude = table(&model, 0)[0];
    assert_eq!(magnitude.to_bits(), 0x3f91_be9c);
    let (mut full, mut slower) = (0, 0);
    for position in [1, 2, 17, 100, 8191] {
        let (same, fourth) = (table(&model, position), table(&model, 4 * position));
        let expected: Vec<f32> = table(&plain, position).iter().map(|e| e * magnitude).collect();
        for entry in 0..128 {
            let pair = entry / 2;
            // Pairs 0 to 17 keep their full speed: the plan without extension
            // gives the same angle.
            if pair <= 17 {
                assert_eq!(same[entry].to_bits(), expected[entry].to_bits(), "{position} {pair}");
                full += 1;
            }
            // Pairs 34 to 63 turn four times slower: at four times the
            // position they are where the plan without extension is.
            if pair >= 34 {
                let words = (fourth[entry].to_bits(), expected[entry].to_bits());
                assert_eq!(words.0, words.1, "{position} {pair}");
                slower += 1;
            }
            // Between the two the speed is a mix: neither of the two angles.
            if (18..34).contains(&pair) && entry % 2 == 1 {
                assert_ne!(same[entry].to_bits(), expected[entry].to_bits(), "{position} {pair}");
                assert_ne!(fourth[entry].to_bits(), expected[entry].to_bits(), "{position} {pair}");
            }
        }
    }
    assert_eq!((full, slower), (5 * 36, 5 * 60));
}

#[test]
fn bdd_p05_rotation() {
    let (from_plans, with_tables) = (lines("rotate"), lines("rotate_with"));
    let (mut compared, mut heads) = (0, Vec::new());
    for fields in &from_plans {
        // Given the table of a position and rows of one head each.
        let entries = table(&plan(&fields[1..4]), fields[4].parse().unwrap());
        // When they are rotated in place. Then every word is the expected one.
        let mut values = row(fields[5]);
        rope_f32(&mut values, &entries).unwrap();
        assert_expected(fields[0], &values, fields[6]);
        compared += values.len();
        heads.push((values.len() / entries.len(), entries.len()));
    }
    // Among them the 16 heads of the queries of the pinned model and the 8 of its keys.
    assert_eq!(heads, [(1, 4), (2, 4), (1, 128), (16, 128), (8, 128), (16, 128)]);
    for fields in &with_tables {
        let (entries, before) = (row(fields[1]), row(fields[2]));
        let mut values = before.clone();
        rope_f32(&mut values, &entries).unwrap();
        assert_expected(fields[0], &values, fields[3]);
        compared += values.len();
        let words = |row: &[f32]| row.iter().map(|x| x.to_bits()).collect::<Vec<u32>>();
        match fields[0] {
            // The table 1, 0 turns nothing: the values come back as they are.
            "no_turn" => assert_eq!(words(&values), words(&before)),
            // Except that a negative zero can come back positive.
            "no_turn_signed_zeros" => {
                assert_eq!((before[0].to_bits(), values[0].to_bits()), (0x8000_0000, 0));
                assert_eq!((before[1].to_bits(), values[1].to_bits()), (0x8000_0000, 0x8000_0000));
                assert_eq!(values[3..5], before[3..5]);
            }
            // The table 0, 1 is a quarter turn: 3, -4 becomes 4, 3.
            "quarter_turn" => assert_eq!(
                (before.as_slice(), values.as_slice()),
                (&[3.0, -4.0][..], &[4.0, 3.0][..])
            ),
            _ => {}
        }
    }
    assert_eq!((from_plans.len(), with_tables.len(), compared), (6, 10, 5_284));
}

#[test]
fn bdd_p06_embedding_lookup() {
    let cases = lines("embedding");
    let mut compared = 0;
    for fields in &cases {
        // Given a 1-bit table and a list of tokens.
        let (rows, cols): (usize, usize) = (fields[1].parse().unwrap(), fields[2].parse().unwrap());
        let bytes = payload(fields[3]);
        let matrix = Q1Matrix::new(rows, cols, &bytes).unwrap();
        let tokens: Vec<u32> = fields[4].split(',').map(|token| token.parse().unwrap()).collect();
        // When their rows are read. Then every word is the expected one.
        let mut output = vec![f32::NAN; tokens.len() * cols];
        embedding_f32(&matrix, &tokens, &mut output).unwrap();
        assert_expected(fields[0], &output, fields[5]);
        compared += output.len();
        // And each row is the one that the table decodes for that token.
        for (&token, read) in tokens.iter().zip(output.chunks_exact(cols)) {
            let mut decoded = vec![0.0; cols];
            matrix.decode_row(token as usize, &mut decoded).unwrap();
            assert_eq!(read, decoded.as_slice(), "{} token {token}", fields[0]);
        }
    }
    assert_eq!((cases.len(), compared), (4, 5 * 128 + 3 * 128 + 128 + 4 * 2048));
}

/// The call must fail with `error` and leave the values as they were.
fn refused(before: &[f32], call: impl Fn(&mut [f32]) -> Result<(), Error>, error: Error) {
    let mut values = before.to_vec();
    assert_eq!(call(&mut values), Err(error), "{before:?}");
    let words = |row: &[f32]| row.iter().map(|x| x.to_bits()).collect::<Vec<u32>>();
    assert_eq!(words(&values), words(before), "{error:?}");
}

#[test]
fn bdd_p07_refusals() {
    let (nan, inf) = (f32::NAN, f32::INFINITY);
    let yarn = |factor, original_context| RotaryScaling::Yarn { factor, original_context };
    // A plan: the head, then the base, then the factor, then the context.
    for head in [0, 1, 3, 127] {
        assert_eq!(RotaryPositions::new(head, nan, yarn(nan, 0)), Err(Error::InvalidShape));
    }
    for base in [nan, inf, -inf, 1.0, 0.5, 0.0, -10_000.0] {
        assert_eq!(RotaryPositions::new(4, base, yarn(nan, 0)), Err(Error::InvalidFrequency));
        assert_eq!(
            RotaryPositions::new(4, base, RotaryScaling::None),
            Err(Error::InvalidFrequency)
        );
    }
    for factor in [nan, inf, -inf, 0.0, 0.5, -4.0, 0.999_999_94] {
        assert_eq!(RotaryPositions::new(4, 10_000.0, yarn(factor, 0)), Err(Error::InvalidScale));
    }
    // For the three largest floats, 1 / (1 / factor) is infinite: the magnitude
    // would not be a number.
    for word in [0x7f7f_fffd_u32, 0x7f7f_fffe, 0x7f7f_ffff] {
        for context in [0, 8192] {
            let scaling = yarn(f32::from_bits(word), context);
            assert_eq!(RotaryPositions::new(4, 10_000.0, scaling), Err(Error::InvalidScale));
        }
    }
    assert_eq!(RotaryPositions::new(4, 10_000.0, yarn(4.0, 0)), Err(Error::InvalidShape));
    assert!(RotaryPositions::new(4, 10_000.0, yarn(1.0, 1)).is_ok());
    // The largest factor that is accepted still gives tables of finite numbers.
    let largest = yarn(f32::from_bits(0x7f7f_fffc), 8192);
    let widest = RotaryPositions::new(4, 10_000.0, largest).unwrap();
    for position in [0, 1, 3, u32::MAX] {
        let mut table = [f32::NAN; 4];
        widest.write_table(position, &mut table).unwrap();
        assert!(table.iter().all(|entry| entry.is_finite()), "{position}: {table:?}");
    }

    // A rotation: lengths first, then the table, then the values.
    let turn = [0.6_f32, 0.8, 1.0, 0.0];
    let rows = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    refused(&[], |v| rope_f32(v, &turn), Error::InvalidLength);
    refused(&rows, |v| rope_f32(v, &[]), Error::InvalidLength);
    refused(&rows, |v| rope_f32(v, &turn[..3]), Error::InvalidLength);
    refused(&rows[..6], |v| rope_f32(v, &turn), Error::InvalidLength);
    // Six values are two whole rows of a table of three entries, but a table
    // holds a cosine and a sine for each pair: its length is even.
    refused(&rows[..6], |v| rope_f32(v, &turn[..3]), Error::InvalidLength);
    refused(&[nan, 2.0, 3.0], |v| rope_f32(v, &[nan, 0.8, 1.0, 0.0]), Error::InvalidLength);
    for bad in [nan, inf, -inf] {
        // The bad entry is the last of the table, the bad value in the second
        // row: both come after valid ones.
        refused(&rows, |v| rope_f32(v, &[0.6, 0.8, 1.0, bad]), Error::InvalidScale);
        refused(
            &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, bad],
            |v| rope_f32(v, &turn),
            Error::NonFiniteInput,
        );
        refused(
            &[1.0, 2.0, 3.0, 4.0, 5.0, bad, 7.0, 8.0],
            |v| rope_f32(v, &turn),
            Error::NonFiniteInput,
        );
        // A bad table is named before a bad value.
        refused(&[1.0, 2.0, 3.0, bad], |v| rope_f32(v, &[0.6, 0.8, bad, 0.0]), Error::InvalidScale);
    }
    // A result that leaves the 32-bit range: the values are to be discarded.
    // The first result of a pair alone, here in the last pair.
    let mut large = [1.0, f32::MAX, 1.0, f32::MAX];
    assert_eq!(rope_f32(&mut large, &[1.0, 1.0, 1.0, -1.0]), Err(Error::NonFiniteOutput));
    // The second result of a pair alone: the first one is 0.
    let mut values = [f32::MAX; 2];
    assert_eq!(rope_f32(&mut values, &[1.0, 1.0]), Err(Error::NonFiniteOutput));
    // The same after results that fit: in the last pair of the second row.
    let mut late = [1.0, 1.0, 1.0, 1.0, 1.0, f32::MAX, 1.0, f32::MAX];
    assert_eq!(rope_f32(&mut late, &[1.0; 4]), Err(Error::NonFiniteOutput));

    // An embedding lookup: lengths first, then the tokens.
    let bytes = payload(lines("embedding")[0][3]);
    let matrix = Q1Matrix::new(5, 128, &bytes).unwrap();
    let untouched = vec![7.0_f32; 3 * 128];
    refused(&untouched, |out| embedding_f32(&matrix, &[], out), Error::InvalidLength);
    refused(&untouched, |out| embedding_f32(&matrix, &[0, 1], out), Error::InvalidLength);
    refused(&untouched[..383], |out| embedding_f32(&matrix, &[0, 1, 2], out), Error::InvalidLength);
    refused(&[], |out| embedding_f32(&matrix, &[], out), Error::InvalidLength);
    refused(&untouched[..128], |out| embedding_f32(&matrix, &[5, 9], out), Error::InvalidLength);
    for token in [5, 6, u32::MAX] {
        // The token that is not a row comes last, after two valid ones.
        refused(
            &untouched,
            |out| embedding_f32(&matrix, &[0, 4, token], out),
            Error::RowOutOfRange,
        );
        refused(
            &untouched,
            |out| embedding_f32(&matrix, &[token, 4, 0], out),
            Error::RowOutOfRange,
        );
    }
}

#[test]
fn fixture_has_only_known_lines() {
    let all = all_lines();
    assert_eq!(all.len(), 268);
    assert!(all.iter().all(|fields| KINDS.contains(&fields[0])));
}

#[test]
fn drawn_bytes_are_the_documented_ones() {
    // The bytes of fixtures/positions/README.md, pinned in the Python test too:
    // the first four, and the second of the next block, which loses a bit.
    let bytes = drawn_bytes(20, 0x3c6e_f372);
    assert_eq!((&bytes[..4], bytes[19]), (&[0x8c, 0x2a, 0xb3, 0x70][..], 0x06));
}
