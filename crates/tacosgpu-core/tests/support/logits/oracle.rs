//! Scalar Bonsai forward pass for fixed prefixes. This file and weights.rs
//! use only std. Evaluate the whole sequence layer by layer without a KV cache.
use super::weights::{dot, Rows, Tables};

fn normalize(rows: &mut [Vec<f32>], gain: &[f32]) {
    for row in rows {
        assert_eq!(row.len() % gain.len(), 0);
        for head in row.chunks_exact_mut(gain.len()) {
            let square_sum = head.iter().map(|x| f64::from(x * x)).sum::<f64>();
            let mean = (square_sum / head.len() as f64) as f32;
            let inverse_rms = (mean + 1e-6).sqrt().recip();
            for (x, g) in head.iter_mut().zip(gain) {
                *x = *x * inverse_rms * g;
            }
        }
    }
}

// Closed form for the pinned YaRN schedule. For 8192 training slots,
// base 10^6 and 64 pairs, the 32-turn and 1-turn cuts round to 17 and 34.
fn rotate(rows: &mut [Vec<f32>]) {
    let magnitude = 1.0 + 0.1 * 4_f32.ln();
    for (position, row) in rows.iter_mut().enumerate() {
        for pair in 0..64 {
            let slow = ((pair as f32 - 17.) / 17.).clamp(0., 1.);
            let frequency = 1_000_000_f64.powf(-(pair as f64) / 64.) as f32;
            let angle = position as f32 * frequency * (1. - 0.75 * slow);
            let (sin, cos) = angle.sin_cos();
            let (s, c) = (sin * magnitude, cos * magnitude);
            for head in row.chunks_exact_mut(128) {
                let (x, y) = (head[pair], head[pair + 64]);
                head[pair] = c * x - s * y;
                head[pair + 64] = s * x + c * y;
            }
        }
    }
}

fn attend(queries: &Rows, keys: &Rows, values: &Rows) -> Rows {
    let mut result = vec![vec![0.; 2048]; queries.len()];
    for (i, query) in queries.iter().enumerate() {
        for (h, q) in query.chunks_exact(128).enumerate() {
            let first = (h / 2) * 128;
            let mut probabilities: Vec<_> = keys[..=i]
                .iter()
                .map(|k| dot(q, &k[first..first + 128]) * 128_f32.sqrt().recip())
                .collect();
            let largest = probabilities.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let mut sum = 0_f64;
            for x in &mut probabilities {
                *x = (*x - largest).exp();
                sum += f64::from(*x);
            }
            let mut mixed = [0_f64; 128];
            for (p, value) in probabilities.iter().zip(&values[..=i]) {
                let weight = p * sum.recip() as f32;
                for (j, out) in mixed.iter_mut().enumerate() {
                    *out += f64::from(weight * value[first + j]);
                }
            }
            for (j, value) in mixed.iter().enumerate() {
                result[i][128 * h + j] = *value as f32;
            }
        }
    }
    result
}

fn residual(states: &mut Rows, updates: Rows) {
    assert_eq!(states.len(), updates.len());
    for (row, update) in states.iter_mut().zip(updates) {
        assert_eq!(row.len(), update.len());
        for (x, delta) in row.iter_mut().zip(update) {
            *x += delta;
            assert!(x.is_finite());
        }
    }
}

pub fn scores(model: &Tables<'_>, ids: &[u32]) -> Rows {
    // S13 replays at most 34 positions. The offline benchmark check may need
    // 33 input IDs and 255 earlier outputs to verify the last decision.
    assert!((1..=288).contains(&ids.len()));
    let mut states = model.embeddings(ids);
    for layer in 0..28 {
        let table = |role: &str| format!("blk.{layer}.{role}.weight");
        let mut input = states.clone();
        normalize(&mut input, &model.gain(&table("attn_norm")));
        let mut q = model.project(&table("attn_q"), &input, 2048);
        let mut k = model.project(&table("attn_k"), &input, 1024);
        let v = model.project(&table("attn_v"), &input, 1024);
        normalize(&mut q, &model.gain(&table("attn_q_norm")));
        normalize(&mut k, &model.gain(&table("attn_k_norm")));
        rotate(&mut q);
        rotate(&mut k);
        let mixed = attend(&q, &k, &v);
        residual(&mut states, model.project(&table("attn_output"), &mixed, 2048));

        input.clone_from(&states);
        normalize(&mut input, &model.gain(&table("ffn_norm")));
        let mut hidden = model.project(&table("ffn_gate"), &input, 6144);
        let up = model.project(&table("ffn_up"), &input, 6144);
        for (gate, factor) in hidden.iter_mut().flatten().zip(up.iter().flatten()) {
            *gate = (*gate / (1. + (-*gate).exp())) * factor;
        }
        residual(&mut states, model.project(&table("ffn_down"), &hidden, 2048));
    }
    normalize(&mut states, &model.gain("output_norm.weight"));
    model.project("token_embd.weight", &states, 151669)
}

#[test]
fn no_future_values_and_two_queries_per_key() {
    let q = vec![vec![0.; 2048]; 2];
    let k = vec![vec![0.; 1024]; 2];
    let mut v = vec![vec![1.; 1024], vec![3.; 1024]];
    v[0][128] = 9.;
    let out = attend(&q, &k, &v);
    assert_eq!((out[0][0], out[0][128], out[0][256]), (1., 1., 9.));
    assert_eq!((out[1][0], out[1][128], out[1][256]), (2., 2., 6.));
}
