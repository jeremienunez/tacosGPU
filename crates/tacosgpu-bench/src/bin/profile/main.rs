//! Profile block zero on the last token of a public repeated ID sequence.
//! measure.rs brackets each GEMV and grouped attention in the replay.
//! report.rs emits separate sample durations and byte counts.
#![forbid(unsafe_code)]
mod measure;
mod report;
use measure::Kernel;
use std::path::PathBuf;
use tacosgpu_cli::{with_model, Result};
use tacosgpu_core::{embedding_f32, ModelWeights};

const REFERENCE: &str = include_str!("../../../../../fixtures/bonsai-1.7b/reference_outputs.tsv");
const WARMUPS: usize = 3;
const SAMPLES: usize = 5;

fn input() -> Result<[u32; 15]> {
    let row = REFERENCE
        .lines()
        .find_map(|s| s.strip_prefix("tokens\teven-numbers\tplain\t15\t"))
        .ok_or("missing input fixture")?;
    let mut ids = [0; 15];
    let mut fields = row.split_whitespace();
    for token in &mut ids {
        *token = fields.next().and_then(|s| s.parse().ok()).ok_or("bad input fixture")?;
    }
    if fields.next().is_some() {
        return Err("extra fixture ID");
    }
    Ok(ids)
}

fn row(len: usize) -> Result<Vec<f32>> {
    let mut data = Vec::new();
    data.try_reserve_exact(len).map_err(|_| "cannot allocate block rows")?;
    data.resize(len, f32::NAN);
    Ok(data)
}

fn equal(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.is_finite() && x.to_bits() == y.to_bits())
}

fn profile(weights: ModelWeights<'_, '_>, visible: usize, compare: bool) -> Result<()> {
    let ids = input()?;
    let block = weights.block(0).ok_or("missing first block")?;
    let config = block.configuration();
    let stride = config.attention().key_len();
    let width = config.shape().embedding;
    let mut keys = row(stride * visible)?;
    let mut values = row(stride * visible)?;
    let mut state = row(width)?;
    let mut work = row(config.block_working_len(visible).map_err(|_| "invalid working row")?)?;
    // Run production on the entire sequence, including the target token.
    let lookup = |i: usize, state: &mut [f32]| {
        embedding_f32(&weights.tokens(), &[ids[i % ids.len()]], state)
            .map_err(|_| "invalid embedding")
    };
    for i in 0..visible {
        lookup(i, &mut state)?;
        let end = (i + 1) * stride;
        block
            .advance(i as u32, &mut state, &mut keys[..end], &mut values[..end], &mut work)
            .map_err(|_| "production block failed")?;
    }
    let last = visible - 1;
    let before = last * stride;
    let mut reference_key = row(stride)?;
    let mut reference_value = row(stride)?;
    reference_key.copy_from_slice(&keys[before..]);
    reference_value.copy_from_slice(&values[before..]);
    let mut replay = row(width)?;
    let mut samples = [[0; 8]; WARMUPS + SAMPLES];
    let mut panels = [[0; 8]; WARMUPS + SAMPLES];
    let mut run = |kernel| {
        lookup(last, &mut replay)?;
        work.fill(f32::NAN);
        keys[before..].fill(f32::NAN);
        values[before..].fill(f32::NAN);
        let times = measure::measure(
            kernel,
            &block,
            last as u32,
            &mut replay,
            &mut keys,
            &mut values,
            &mut work,
        )
        .map_err(|_| "profiled block failed")?;
        if !(equal(&state, &replay)
            && equal(&reference_key, &keys[before..])
            && equal(&reference_value, &values[before..]))
        {
            return Err("profiled block diverged");
        }
        Ok(times)
    };
    for (i, sample) in samples.iter_mut().enumerate() {
        // Alternate the leading kernel, including across the warm-up boundary.
        if compare && i % 2 == 1 {
            panels[i] = run(Kernel::Panel4)?;
        }
        *sample = run(Kernel::Scalar)?;
        if compare && i % 2 == 0 {
            panels[i] = run(Kernel::Panel4)?;
        }
    }
    report::write(visible, stride, width, work.len(), &samples, compare.then_some(&panels[..]))
}

fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let visible = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("32") => 32,
        Some("512") => 512,
        _ => return Err("expected 32 or 512 visible tokens"),
    };
    let compare = match args.next() {
        None => false,
        Some(arg) if arg == "--compare-panels" => true,
        _ => return Err("unexpected argument"),
    };
    if args.next().is_some() {
        return Err("unexpected argument");
    }
    let path = PathBuf::from(std::env::var_os("TACOSGPU_BONSAI_GGUF").ok_or("missing model path")?);
    with_model(&path, visible, |model| profile(model.weights()?, visible, compare))
}

fn main() -> Result<()> {
    run()
}

#[test]
fn comparison_rejects_stale_or_invalid_words() {
    assert!(equal(&[1., 2.], &[1., 2.]));
    assert!(!equal(&[1., 2.], &[1.]));
    assert!(!equal(&[1., 2.], &[1., 3.]));
    assert!(!equal(&[-0.], &[0.]));
    assert!(!equal(&[f32::NAN], &[f32::NAN]));
    assert!(!equal(&[f32::INFINITY], &[f32::INFINITY]));
}
