//! Extended positions (YaRN): where the speed changes, and the magnitude.
//!
//! A model trained with a context of 8192 tokens and used up to 32768 turns
//! its slow pairs four times slower, so that they stay within the angles they
//! were trained with. The fast pairs keep their speed: they made many turns
//! over the trained context already. Between the two, the speed is a mix.
use crate::elementary::ln_f32;
use core::f32::consts::PI;

/// A pair that makes this many turns or more over the trained context keeps
/// its full speed; one that makes this many or fewer gets the slower one.
const FAST_TURNS: f32 = 32.0;
const SLOW_TURNS: f32 = 1.0;
const TENTH: f32 = 0.1;

/// The pair that makes `turns` turns over the trained context. It is not a
/// whole number yet.
fn pair_of(head: usize, context: u32, turns: f32, freq_base: f32) -> f32 {
    let span = context as f32 / (turns * 2.0 * PI);
    head as f32 * ln_f32(span) / (2.0 * ln_f32(freq_base))
}

/// `x` cut to a whole number, towards zero. From 2^23 on, a 32-bit float is
/// a whole number already.
fn cut(x: f32) -> Option<f32> {
    if x > -8_388_608.0 && x < 8_388_608.0 {
        Some(x as i32 as f32)
    } else {
        None
    }
}

/// The whole number under `x`, or `x` itself.
fn whole_under(x: f32) -> f32 {
    match cut(x) {
        Some(whole) if whole > x => whole - 1.0,
        Some(whole) => whole,
        None => x,
    }
}

/// The whole number over `x`, or `x` itself.
fn whole_over(x: f32) -> f32 {
    match cut(x) {
        Some(whole) if whole < x => whole + 1.0,
        Some(whole) => whole,
        None => x,
    }
}

/// The two pairs between which the speed changes: full speed up to the first,
/// the slower one from the second on. The first is not under 0 and the second
/// not over `head - 1`, the bound that the reference runtime gives it.
pub(super) fn speed_change(head: usize, original_context: u32, freq_base: f32) -> (f32, f32) {
    let start = whole_under(pair_of(head, original_context, FAST_TURNS, freq_base));
    let end = whole_over(pair_of(head, original_context, SLOW_TURNS, freq_base));
    let low = if 0.0 > start { 0.0 } else { start };
    let last = (head - 1) as f32;
    let high = if last < end { last } else { end };
    (low, high)
}

/// What cosines and sines are multiplied by. With w = 1 + 0.1 ln(1 / speed)
/// it is w, reached as the reference runtime reaches it: w, times 1 / w,
/// times w.
pub(super) fn magnitude(freq_scale: f32) -> f32 {
    let stretch = 1.0 / freq_scale;
    let w = 1.0 + TENTH * ln_f32(stretch);
    let first = if stretch <= 1.0 { 1.0 } else { TENTH * ln_f32(stretch) + 1.0 };
    first * (1.0 / w) * w
}
