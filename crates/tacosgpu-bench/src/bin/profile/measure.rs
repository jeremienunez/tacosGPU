//! Replay the production block with one clock per projection and one for attention.
//! The caller checks the resulting F32 words against BlockWeights::advance.
use std::time::Instant;
use tacosgpu_core::{add_f32, rms_norm_f32, rope_f32, swiglu_f32, BlockWeights, Error, Q1Matrix};

pub type Times = [u128; 8];

#[derive(Clone, Copy)]
pub enum Kernel {
    Scalar,
    Panel4,
}

impl Kernel {
    fn project(
        self,
        table: Q1Matrix<'_>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<u128, Error> {
        match self {
            Self::Scalar => elapsed(|| table.gemv_f32(input, output)),
            Self::Panel4 => elapsed(|| table.gemv_f32_panel4(input, output)),
        }
    }
}

fn elapsed(call: impl FnOnce() -> Result<(), Error>) -> Result<u128, Error> {
    let start = Instant::now();
    call()?;
    Ok(start.elapsed().as_nanos())
}

pub fn measure(
    kernel: Kernel,
    block: &BlockWeights<'_>,
    position: u32,
    state: &mut [f32],
    keys: &mut [f32],
    values: &mut [f32],
    work: &mut [f32],
) -> Result<Times, Error> {
    let config = block.configuration();
    let (eps, plan) = (config.rms_epsilon(), config.attention());
    let width = config.shape().embedding;
    let visible = position as usize + 1;
    let before = plan.key_len() * (visible - 1);
    if work.len() != config.block_working_len(visible)?
        || state.len() != width
        || keys.len() != before + plan.key_len()
        || values.len() != keys.len()
    {
        return Err(Error::InvalidLength);
    }
    let (gains, rest) = work.split_at_mut(width);
    let (norm, rest) = rest.split_at_mut(width);
    let (update, rest) = rest.split_at_mut(width);
    let (queries, rest) = rest.split_at_mut(plan.query_len());
    let (mixed, rest) = rest.split_at_mut(plan.query_len());
    let (head, rest) = rest.split_at_mut(plan.head());
    let (table, rest) = rest.split_at_mut(plan.head());
    let (gate, rest) = rest.split_at_mut(config.feed_forward());
    let (up, shares) = rest.split_at_mut(config.feed_forward());

    norm.copy_from_slice(state);
    block.attention_gains().write(gains)?;
    rms_norm_f32(norm, gains, eps)?;
    let q = kernel.project(block.queries(), norm, queries)?;
    let k = kernel.project(block.keys(), norm, &mut keys[before..])?;
    let v = kernel.project(block.values(), norm, &mut values[before..])?;

    config.positions().write_table(position, table)?;
    block.query_gains().write(head)?;
    rms_norm_f32(queries, head, eps)?;
    rope_f32(queries, table)?;
    block.key_gains().write(head)?;
    rms_norm_f32(&mut keys[before..], head, eps)?;
    rope_f32(&mut keys[before..], table)?;

    let attention = elapsed(|| plan.attend(queries, keys, values, shares, mixed))?;
    let out = kernel.project(block.attention_output(), mixed, update)?;
    add_f32(state, update)?;
    norm.copy_from_slice(state);
    block.feed_forward_gains().write(gains)?;
    rms_norm_f32(norm, gains, eps)?;
    let gating = kernel.project(block.gate(), norm, gate)?;
    let widen = kernel.project(block.up(), norm, up)?;
    swiglu_f32(gate, up)?;
    let narrow = kernel.project(block.down(), gate, update)?;
    add_f32(state, update)?;
    Ok([q, k, v, out, gating, widen, narrow, attention])
}
