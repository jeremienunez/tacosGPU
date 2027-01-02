//! The constants that a kernel takes from the levels of a code.
use crate::kernel::Constant;
use tacosgpu_core::KvLevels;

/// The names of the sizes and of the cuts, in their order: a shader names as many as a code of
/// 4 bits has.
const SIZES: [&str; 8] =
    ["SIZE_0", "SIZE_1", "SIZE_2", "SIZE_3", "SIZE_4", "SIZE_5", "SIZE_6", "SIZE_7"];
const CUTS: [&str; 7] = ["CUT_0", "CUT_1", "CUT_2", "CUT_3", "CUT_4", "CUT_5", "CUT_6"];

/// One constant for each size. A code of fewer bits never names the others, which are 0.
pub(super) fn sizes(levels: &KvLevels) -> Vec<(&'static str, Constant)> {
    named(&SIZES, levels.sizes(), 0.0)
}

/// One constant for each cut. A code of fewer bits gives the others a cut that no number passes.
pub(super) fn cuts(levels: &KvLevels) -> Vec<(&'static str, Constant)> {
    named(&CUTS, levels.cuts(), f32::MAX)
}

fn named(names: &[&'static str], values: &[f32], absent: f32) -> Vec<(&'static str, Constant)> {
    let value = |at: usize| values.get(at).copied().unwrap_or(absent);
    names.iter().enumerate().map(|(at, &name)| (name, Constant::Float(value(at)))).collect()
}
