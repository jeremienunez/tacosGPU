//! Scenarios of features/attention.feature: the scale of the scores, the
//! shares of one head, the attention, the heads that are shared, the chain of
//! a model block and the refusals.
//!
//! The expected words are read from fixtures/attention/grouped_attention.tsv.
//! A Python oracle writes that file from docs/ATTENTION.md, with no code of
//! the crate, and checks each word against exact arithmetic. Each test counts
//! what it compared: a shortened fixture cannot pass.
#[path = "support/attention_fixture.rs"]
mod fixture;
#[path = "support/position_fixture.rs"]
#[allow(dead_code)]
mod positions;
#[path = "support/operator_fixture.rs"]
#[allow(dead_code)]
mod words;

use fixture::{all_lines, attend, lines, shape, shares, KINDS};
use tacosgpu_core::{
    exp_f32, rms_norm_f32, rope_f32, sqrt_f32, Error, GroupedAttention, RotaryPositions,
    RotaryScaling,
};
use words::{assert_expected, row, value};

/// A value that no result of these tests is: a row still full of it was not written.
const UNWRITTEN: f32 = -7.5;

fn bits(row: &[f32]) -> Vec<u32> {
    row.iter().map(|x| x.to_bits()).collect()
}

/// 2^60, a product next to which a 64-bit sum loses a 1.
const TWO_60: f32 = 1_152_921_504_606_846_976.0;

/// What the attention adds for one value: the value of each token times its share.
fn products(values: &[f32], shares: &[f32]) -> Vec<f32> {
    assert_eq!(shares, [0.25; 4]);
    values.iter().zip(shares).map(|(value, share)| value * share).collect()
}

fn unwritten(row: &[f32]) -> bool {
    row.iter().all(|x| x.to_bits() == UNWRITTEN.to_bits())
}

/// The case of the attention that has this name.
fn attend_case(name: &str) -> Vec<&'static str> {
    lines("attend").into_iter().find(|fields| fields[0] == name).unwrap()
}

#[test]
fn bdd_c01_score_scale() {
    // Given the size of a head. When the shape is built. Then the scale of
    // the scores is the expected word.
    let cases = lines("scale");
    for fields in &cases {
        let heads = GroupedAttention::new(1, 1, fields[0].parse().unwrap()).unwrap();
        assert_expected(fields[0], &[heads.scale()], fields[1]);
    }
    assert_eq!(cases.len(), 13);
    // And it is the inverse of the root: for heads of 6 and 7 values the root
    // of the inverse is one word over and one word under.
    for (head, word) in [(6_usize, 0x3ed1_05eb_u32), (7, 0x3ec1_8490)] {
        let scale = GroupedAttention::new(1, 1, head).unwrap().scale();
        assert_eq!(scale.to_bits(), (1.0 / sqrt_f32(head as f32)).to_bits());
        assert_eq!(scale.to_bits(), word);
        assert_eq!(
            sqrt_f32(1.0 / head as f32).to_bits(),
            if head == 6 { word + 1 } else { word - 1 }
        );
    }
    // And a head of 4^k values gives exactly 2^-k.
    for (head, scale) in [(1, 1.0), (4, 0.5), (16, 0.25), (64, 0.125), (256, 0.0625)] {
        assert_eq!(GroupedAttention::new(1, 1, head).unwrap().scale(), scale);
    }
    // And a size past 16,777,216 is rounded to a 32-bit float first: the
    // scale of 17,236,289 values is the one of 17,236,288.
    let far = GroupedAttention::new(1, 1, 17_236_289).unwrap().scale();
    assert_eq!(far.to_bits(), 0x397c_915f);
    assert_eq!(far.to_bits(), GroupedAttention::new(1, 1, 17_236_288).unwrap().scale().to_bits());
    assert_eq!((17_236_289_usize as f32, 17_236_288_usize as f32), (17_236_288.0, 17_236_288.0));
    // And the size is rounded once. 2^53 + 2^29 + 1 values fall to 2^53 + 2^30;
    // through a 64-bit float they would fall to 2^53, which has another scale.
    // A size of WASM32 stops under 2^32 and is a 64-bit float as it is.
    #[cfg(target_pointer_width = "64")]
    {
        let scale = |head: usize| GroupedAttention::new(1, 1, head).unwrap().scale().to_bits();
        let (low, high) = (1_usize << 53, (1_usize << 53) + (1 << 30));
        let between = low + (1 << 29) + 1;
        assert_eq!(
            (scale(low), scale(between), scale(high)),
            (0x3235_04f3, 0x3235_04f2, 0x3235_04f2)
        );
        assert_eq!((between as f32, between as f64 as f32), (high as f32, low as f32));
        // And the largest size is 2^64, of scale 2^-32; the last one under it is not.
        assert_eq!((scale(usize::MAX), scale(usize::MAX - (1 << 39))), (0x2f80_0000, 0x2f80_0001));
    }
    // And the pinned model, 16 heads on 8 of 128 values: its scale and its rows.
    let model = GroupedAttention::new(16, 8, 128).unwrap();
    assert_eq!(model.scale().to_bits(), 0x3db5_04f3);
    assert_eq!((model.heads(), model.kv_heads(), model.head()), (16, 8, 128));
    assert_eq!((model.query_len(), model.key_len()), (2048, 1024));
}

#[test]
fn bdd_c02_shares_of_one_head() {
    let cases = lines("shares");
    let (mut compared, mut tokens) = (0, Vec::new());
    for fields in &cases {
        // Given the queries of one token and the keys of the tokens it sees.
        let heads = shape(&fields[1..4]);
        let (queries, keys) = (row(fields[5]), row(fields[6]));
        // When the shares of one head are written. Then every word is the
        // expected one.
        let head: usize = fields[4].parse().unwrap();
        let taken = shares(&heads, head, &queries, &keys);
        assert_expected(fields[0], &taken, fields[7]);
        compared += taken.len();
        tokens.push((heads.heads(), heads.kv_heads(), heads.head(), head, taken.len()));
        // And each share is between 0 and 1; together they are 1 within 2^-22.
        assert!(taken.iter().all(|share| (0.0..=1.0).contains(share)), "{}", fields[0]);
        let sum: f64 = taken.iter().map(|&share| f64::from(share)).sum();
        assert!((sum - 1.0).abs() <= 1.0 / 4_194_304.0, "{}: {sum}", fields[0]);
        // What is added for the score of the first token: its key times the query.
        let first_products =
            || -> Vec<f32> { keys.iter().zip(&queries).map(|(key, query)| key * query).collect() };
        match fields[0] {
            // One visible token takes everything.
            "one_token" => assert_eq!(bits(&taken), [0x3f80_0000]),
            // n tokens with the same score: the float nearest to 1 / n.
            "same_keys_3_tokens" | "zero_scores" => assert_eq!(taken, [1.0 / 3.0; 3]),
            "same_keys_7_tokens" => assert_eq!(taken, [1.0 / 7.0; 7]),
            // Products 2^24, 1 and -2^24: the 64-bit sum keeps the 1, so the
            // first score is not the zero of the second.
            "sum_kept_in_64_bits" => {
                assert_eq!(first_products(), [16_777_216.0, 1.0, -16_777_216.0, 0.0]);
                assert_eq!(bits(&taken), [0x3f1f_597f, 0x3ec1_4d03])
            }
            // Products 2^60, 1 and -2^60, added in order: the 1 is lost.
            "additions_in_order" => {
                assert_eq!(first_products(), [TWO_60, 1.0, -TWO_60, 0.0]);
                assert_eq!(taken, [0.5, 0.5])
            }
            // Products 2^60, -2^60 and 1, then 1, 2^60, -2^60 and 1: from the
            // first one on and one by one, a 1 is kept. The same shares as
            // with a 64-bit sum of 2^24, 1 and -2^24.
            "additions_from_the_first" => {
                assert_eq!(first_products(), [TWO_60, -TWO_60, 1.0, 0.0]);
                assert_eq!(bits(&taken), [0x3f1f_597f, 0x3ec1_4d03])
            }
            "additions_one_by_one" => {
                assert_eq!(first_products(), [1.0, TWO_60, -TWO_60, 1.0]);
                assert_eq!(bits(&taken), [0x3f1f_597f, 0x3ec1_4d03])
            }
            // Scores 0, -0.5045885 and -15.71312. The inverse of the sum of
            // their exponentials is rounded to 64 bits, then to 32 bits: in
            // 64 bits it is exactly halfway between two 32-bit floats and goes
            // to the even one, where the exact inverse is over the middle.
            "inverse_of_the_sum_rounded_twice" => {
                assert_eq!(bits(&keys), [0, 0xbf01_2cb6, 0xc17b_68f1]);
                let sum: f64 = keys.iter().map(|&score| f64::from(exp_f32(score))).sum();
                let inverse = 1.0 / sum;
                assert_eq!(inverse.to_bits() & 0x1fff_ffff, 0x1000_0000);
                assert!((-sum).mul_add(inverse, 1.0) > 0.0);
                assert_eq!((inverse as f32).to_bits(), 0x3f1f_a01e);
                assert_eq!(bits(&taken), [0x3f1f_a01e, 0x3ec0_bfbf, 0x33c8_c1c7])
            }
            // Scores far apart: exactly 1 and exactly zero.
            "far_apart_scores" | "largest_scores" => assert_eq!(bits(&taken), [0x3f80_0000, 0]),
            _ => {}
        }
    }
    assert_eq!((cases.len(), compared), (21, 101));
    // Among them the pinned model, 16 heads on 8 of 128 values: its first
    // and its last head with 9 visible tokens, its head 7 with 33.
    assert_eq!(tokens[18..], [(16, 8, 128, 0, 9), (16, 8, 128, 15, 9), (16, 8, 128, 7, 33)]);
}

#[test]
fn bdd_c03_attention() {
    let cases = lines("attend");
    let (mut compared, mut seen) = (0, Vec::new());
    for fields in &cases {
        // Given the queries of one token, and the keys and the values of the
        // tokens it sees.
        let heads = shape(&fields[1..4]);
        let (queries, keys, values) = (row(fields[4]), row(fields[5]), row(fields[6]));
        // When it attends. Then every word is the expected one.
        let (output, left) = attend(&heads, &queries, &keys, &values);
        assert_expected(fields[0], &output, fields[7]);
        compared += output.len();
        seen.push((heads.heads(), heads.kv_heads(), heads.head(), left.len()));
        // And the working row holds the shares of the last head.
        let last = shares(&heads, heads.heads() - 1, &queries, &keys);
        assert_eq!(bits(&left), bits(&last), "{}", fields[0]);
        match fields[0] {
            // One visible token: each head gives the values of that token.
            "one_token" => assert_eq!(bits(&output), bits(&[&values[..], &values[..]].concat())),
            // Except that a negative zero comes back positive.
            "one_token_negative_zero" => {
                assert_eq!((bits(&values), bits(&output)), (vec![0x8000_0000, 0], vec![0, 0]))
            }
            // Two tokens with the same score, values 1, 2 and 3, 4: their mean.
            "mean_of_two_tokens" => {
                assert_eq!((&values[..], &output[..]), (&[1.0, 2.0, 3.0, 4.0][..], &[2.0, 3.0][..]))
            }
            // A share of exactly 1: the values of that token, the second one.
            "one_token_takes_all" => assert_eq!(bits(&output), bits(&values[2..])),
            // Four shares of 1/4 and products 2^24, 1, -2^24, 0: the 64-bit
            // sum keeps the 1. With 2^60 in place of 2^24, added in order, it
            // is lost.
            "mix_kept_in_64_bits" => {
                assert_eq!(products(&values, &left), [16_777_216.0, 1.0, -16_777_216.0, 0.0]);
                assert_eq!(output, [1.0])
            }
            "mix_in_order" => {
                assert_eq!(products(&values, &left), [TWO_60, 1.0, -TWO_60, 0.0]);
                assert_eq!(bits(&output), [0])
            }
            // Products 2^60, -2^60, 1, 0, then 1, 2^60, -2^60, 1: from the
            // first one on and one by one, a 1 is kept.
            "mix_from_the_first" => {
                assert_eq!(products(&values, &left), [TWO_60, -TWO_60, 1.0, 0.0]);
                assert_eq!(output, [1.0])
            }
            "mix_one_by_one" => {
                assert_eq!(products(&values, &left), [1.0, TWO_60, -TWO_60, 1.0]);
                assert_eq!(output, [1.0])
            }
            // Two equal shares of the largest float: the largest float.
            "largest_values" => {
                assert_eq!((&values[..], &left[..]), (&[f32::MAX; 2][..], &[0.5; 2][..]));
                assert_eq!(output, [f32::MAX])
            }
            _ => {}
        }
    }
    assert_eq!((cases.len(), compared), (18, 4_154));
    // Among them the pinned model, with 9 and with 5 visible tokens.
    assert_eq!(seen[16..], [(16, 8, 128, 9), (16, 8, 128, 5)]);
}

#[test]
fn bdd_c04_shared_heads() {
    // Given 4 heads of queries on 2 heads of keys and values, and the same
    // query in heads 0, 1 and 2.
    let fields = attend_case("two_kv_heads");
    let heads = shape(&fields[1..4]);
    let (queries, keys, values) = (row(fields[4]), row(fields[5]), row(fields[6]));
    assert_eq!((heads.heads(), heads.kv_heads(), keys.len() / heads.key_len()), (4, 2, 3));
    assert_eq!((&queries[0..2], &queries[0..2]), (&queries[2..4], &queries[4..6]));
    let (output, _) = attend(&heads, &queries, &keys, &values);
    // Then heads 0 and 1, which share a head of keys, give the same words,
    // and head 2, which reads the other one, gives others.
    assert_eq!(bits(&output[0..2]), bits(&output[2..4]));
    assert_ne!(bits(&output[0..2]), bits(&output[4..6]));
    // When one head of keys and values changes in every token, the heads that
    // read the other one keep their words, and the heads that read it do not.
    let moved = |rows: &[f32], kv_head: usize| -> Vec<f32> {
        let change = |(at, &x): (usize, &f32)| if at % 4 / 2 == kv_head { x + 1.0 } else { x };
        rows.iter().enumerate().map(change).collect()
    };
    for (kv_head, kept, changed) in [(1, 0..4, [4, 6]), (0, 4..8, [0, 2])] {
        let (after, _) = attend(&heads, &queries, &moved(&keys, kv_head), &moved(&values, kv_head));
        assert_eq!(bits(&after[kept.clone()]), bits(&output[kept]));
        for head in changed {
            assert_ne!(bits(&after[head..head + 2]), bits(&output[head..head + 2]));
        }
    }
    // A head of queries for each head of keys: the words of heads 0 and 3.
    let fields = attend_case("each_head_its_own");
    let each = shape(&fields[1..4]);
    assert_eq!((each.heads(), each.kv_heads()), (2, 2));
    let (own, _) = attend(&each, &row(fields[4]), &row(fields[5]), &row(fields[6]));
    assert_eq!(bits(&own), bits(&[&output[0..2], &output[6..8]].concat()));
    // With the shape of the pinned model, each pair of heads computed alone
    // on its own head of keys and values gives the words of the whole.
    let fields = attend_case("model_9_tokens");
    let model = shape(&fields[1..4]);
    assert_eq!(model, GroupedAttention::new(16, 8, 128).unwrap());
    let (queries, keys, values) = (row(fields[4]), row(fields[5]), row(fields[6]));
    let (whole, _) = attend(&model, &queries, &keys, &values);
    let pair = GroupedAttention::new(2, 1, 128).unwrap();
    let head_of = |rows: &[f32], kv_head: usize| -> Vec<f32> {
        let head = |row: &[f32]| row[kv_head * 128..(kv_head + 1) * 128].to_vec();
        rows.chunks_exact(1024).flat_map(head).collect()
    };
    for kv_head in 0..8 {
        let own = kv_head * 256..(kv_head + 1) * 256;
        let (keys, values) = (head_of(&keys, kv_head), head_of(&values, kv_head));
        let (alone, _) = attend(&pair, &queries[own.clone()], &keys, &values);
        assert_eq!(bits(&alone), bits(&whole[own]), "head of keys {kv_head}");
    }
}

#[test]
fn bdd_c05_chain_of_a_block() {
    let cases = lines("chain");
    let mut seen = Vec::new();
    for fields in &cases {
        // Given the shape and the positions of the pinned model, gains, the
        // queries of the last token, and the keys and values of all of them.
        let heads = shape(&fields[1..4]);
        let rotary = positions::plan(&fields[3..6]);
        let (first, epsilon): (u32, f32) = (fields[6].parse().unwrap(), value(fields[7]));
        // Heads of 128 values, base 1,000,000, YaRN by 4 from 8192; epsilon 1e-6.
        let yarn = RotaryScaling::Yarn { factor: 4.0, original_context: 8192 };
        assert_eq!(rotary, RotaryPositions::new(128, 1_000_000.0, yarn).unwrap());
        assert_eq!(epsilon, 1e-6);
        let (query_gain, key_gain) = (row(fields[8]), row(fields[9]));
        let (mut queries, mut keys, values) = (row(fields[10]), row(fields[11]), row(fields[12]));
        let tokens = keys.len() / heads.key_len();
        // When the keys are normalized head by head, then turned by the
        // position of their token, and the queries likewise.
        rms_norm_f32(&mut keys, &key_gain, epsilon).unwrap();
        for (token, row) in keys.chunks_exact_mut(heads.key_len()).enumerate() {
            rope_f32(row, &positions::table(&rotary, first + token as u32)).unwrap();
        }
        rms_norm_f32(&mut queries, &query_gain, epsilon).unwrap();
        rope_f32(&mut queries, &positions::table(&rotary, first + tokens as u32 - 1)).unwrap();
        // Then the attention gives the expected words.
        let (output, _) = attend(&heads, &queries, &keys, &values);
        assert_expected(fields[0], &output, fields[13]);
        seen.push((heads.heads(), heads.kv_heads(), heads.head(), first, tokens, output.len()));
    }
    assert_eq!(seen, [(16, 8, 128, 0, 5, 2048), (16, 8, 128, 32_765, 3, 2048)]);
}

#[test]
fn bdd_c06_refusals() {
    use Error::{InvalidLength, InvalidShape, NonFiniteInput, NonFiniteOutput, RowOutOfRange};
    let (nan, inf, most) = (f32::NAN, f32::INFINITY, usize::MAX);
    // A shape: each count of zero alone, then heads that do not share evenly.
    for (heads, kv_heads, head) in [(0, 1, 1), (2, 0, 2), (2, 1, 0), (3, 2, 2), (2, 4, 2)] {
        assert_eq!(GroupedAttention::new(heads, kv_heads, head), Err(InvalidShape));
    }
    // The shape is looked at before the size of a row.
    for (heads, kv_heads, head) in [(most, 0, 2), (0, most, most), (most, 2, most)] {
        assert_eq!(GroupedAttention::new(heads, kv_heads, head), Err(InvalidShape));
    }
    for (heads, kv_heads, head) in
        [(most, 1, 2), (most, most, 2), (2, 1, most), (2, 2, most / 2 + 1)]
    {
        assert_eq!(GroupedAttention::new(heads, kv_heads, head), Err(Error::SizeOverflow));
    }
    // The longest rows that can be counted are accepted.
    assert!(
        GroupedAttention::new(2, 2, most / 2).is_ok() && GroupedAttention::new(1, 1, most).is_ok()
    );

    // 4 heads on 2 of 2 values, 3 visible tokens.
    let heads = GroupedAttention::new(4, 2, 2).unwrap();
    let (queries, keys, values) = ([1.0_f32; 8], [0.5_f32; 12], [2.0_f32; 12]);
    let no_shares = |head: usize, queries: &[f32], keys: &[f32], tokens: usize, error: Error| {
        let mut taken = vec![UNWRITTEN; tokens];
        assert_eq!(heads.write_shares(head, queries, keys, &mut taken), Err(error));
        assert!(unwritten(&taken), "{error:?}");
    };
    let no_result =
        |queries: &[f32], keys: &[f32], values: &[f32], rows: (usize, usize), error: Error| {
            let (mut taken, mut output) = (vec![UNWRITTEN; rows.0], vec![UNWRITTEN; rows.1]);
            assert_eq!(heads.attend(queries, keys, values, &mut taken, &mut output), Err(error));
            assert!(unwritten(&taken) && unwritten(&output), "{error:?}");
        };
    let mut bad_queries = queries;
    bad_queries[7] = nan;
    let long_queries = [1.0_f32; 9];
    // A head that is not one of the heads of queries, looked at first.
    for head in [4, 5, most] {
        no_shares(head, &queries, &keys, 3, RowOutOfRange);
        no_shares(head, &queries[..7], &keys, 2, RowOutOfRange);
        no_shares(head, &bad_queries, &keys, 3, RowOutOfRange);
    }
    // The lengths, one at a time: the queries, no key, keys that are not
    // whole rows, a row of shares that is not one value per visible token.
    for short in [&queries[..7], &long_queries[..], &[][..]] {
        no_shares(3, short, &keys, 3, InvalidLength);
        no_result(short, &keys, &values, (3, short.len()), InvalidLength);
    }
    no_shares(3, &queries, &[], 0, InvalidLength);
    no_result(&queries, &[], &[], (0, 8), InvalidLength);
    no_shares(3, &queries, &keys[..11], 2, InvalidLength);
    no_result(&queries, &keys[..11], &values[..11], (2, 8), InvalidLength);
    for tokens in [0, 2, 4] {
        no_shares(3, &queries, &keys, tokens, InvalidLength);
        no_result(&queries, &keys, &values, (tokens, 8), InvalidLength);
    }
    // For the attention: values that are not as many as the keys, a result
    // that is not as long as the queries.
    no_result(&queries, &keys, &values[..8], (3, 8), InvalidLength);
    no_result(&queries, &keys[..8], &values, (2, 8), InvalidLength);
    for length in [0, 7, 9] {
        no_result(&queries, &keys, &values, (3, length), InvalidLength);
    }
    // The lengths are looked at before the values.
    no_shares(3, &bad_queries, &[], 0, InvalidLength);
    no_shares(3, &bad_queries, &keys, 2, InvalidLength);
    no_result(&bad_queries, &[], &[], (0, 8), InvalidLength);
    no_result(&bad_queries, &keys, &values, (3, 7), InvalidLength);
    // A value that is not a number, the last of its row, one row at a time:
    // also in a head that the call does not read.
    for bad in [nan, inf, -inf] {
        let (mut q, mut k, mut v) = (queries, keys, values);
        (q[7], k[11], v[11]) = (bad, bad, bad);
        no_shares(0, &q, &keys, 3, NonFiniteInput);
        no_shares(0, &queries, &k, 3, NonFiniteInput);
        no_result(&q, &keys, &values, (3, 8), NonFiniteInput);
        no_result(&queries, &k, &values, (3, 8), NonFiniteInput);
        no_result(&queries, &keys, &v, (3, 8), NonFiniteInput);
    }

    // Once computing has started: a score that leaves the 32-bit range, in
    // the last visible token. A product that is infinite, two that are
    // infinite with opposite signs, then a sum that is too large.
    let one = GroupedAttention::new(1, 1, 2).unwrap();
    let big = f32::from_bits(0x5f80_0000); // 2^64
    for (query, key) in
        [([big, 0.0], [big, 0.0]), ([big, big], [big, -big]), ([big / 2.0; 2], [big; 2])]
    {
        let keys = [1.0, 1.0, key[0], key[1]];
        let (mut taken, mut output) = ([0.0; 2], [0.0; 2]);
        assert_eq!(one.write_shares(0, &query, &keys, &mut taken), Err(NonFiniteOutput));
        assert_eq!(
            one.attend(&query, &keys, &[1.0; 4], &mut taken, &mut output),
            Err(NonFiniteOutput)
        );
        // The score of the first token alone is a number.
        assert_eq!(one.write_shares(0, &query, &keys[..2], &mut taken[..1]), Ok(()));
    }
    // A result that leaves the 32-bit range: two shares that add up to a
    // little more than 1, and the largest float twice.
    let single = GroupedAttention::new(1, 1, 1).unwrap();
    let (mut taken, mut output) = ([0.0; 2], [0.0; 1]);
    let large = [f32::MAX; 2];
    assert_eq!(
        single.attend(&[1.0], &[0.023_437_5, 0.0], &large, &mut taken, &mut output),
        Err(NonFiniteOutput)
    );
    assert_eq!(bits(&taken), [0x3f01_7ffc, 0x3efd_000a]);
    // The same in the last value of the last head only: head 0 has equal
    // shares and its result is a number.
    let two = GroupedAttention::new(2, 1, 2).unwrap();
    let (queries, keys) = ([0.0, 0.0, 1.0, 0.0], [0.015_625, 0.0, 0.0, 0.0]);
    let values = [1.0, f32::MAX, 1.0, f32::MAX];
    let mut output = [0.0; 4];
    assert_eq!(two.attend(&queries, &keys, &values, &mut taken, &mut output), Err(NonFiniteOutput));
    assert_eq!(
        GroupedAttention::new(1, 1, 2).unwrap().attend(
            &queries[..2],
            &keys,
            &values,
            &mut taken,
            &mut output[..2]
        ),
        Ok(())
    );
    assert_eq!(output[..2], [1.0, f32::MAX]);
}

#[test]
fn fixture_has_only_known_lines() {
    let all = all_lines();
    assert_eq!(all.len(), 54);
    assert!(all.iter().all(|fields| KINDS.contains(&fields[0])));
}
