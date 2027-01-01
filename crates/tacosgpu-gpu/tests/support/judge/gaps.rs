//! How far two rows are, and the bounds that a gap is held to.
use super::Machine;

/// The bounds of the hybrid reference, each with its reason.
const BOUNDS: &str = include_str!("../../../../../fixtures/hybrid/tolerances.tsv");

/// The bound of this name in fixtures/hybrid/tolerances.tsv, held as `operator` says there.
pub fn bound(name: &str, operator: &str) -> f64 {
    let mut lines = BOUNDS.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    let line = lines.find(|fields| fields[0] == name).expect("a named bound");
    assert_eq!(line[1], operator, "{name}: not held as {operator}");
    line[2].parse().expect("a number")
}

/// The largest gap between two rows, by the largest magnitude of the wanted one. A value that is
/// not finite, or a row of another length, is as far as can be.
pub fn gap(found: &[f32], wanted: &[f32]) -> f64 {
    if found.len() != wanted.len() || !found.iter().all(|value| value.is_finite()) {
        return f64::INFINITY;
    }
    let largest = wanted.iter().fold(0.0_f64, |all, value| all.max(f64::from(value.abs())));
    let apart = |(found, wanted): (&f32, &f32)| (f64::from(*found) - f64::from(*wanted)).abs();
    let gap = found.iter().zip(wanted).map(apart).fold(0.0, f64::max);
    gap / if largest > 0.0 { largest } else { 1.0 }
}

/// Say how far `found` is from `wanted`, which is right within `bound`.
pub fn near<M: Machine>(machine: &M, what: &str, found: &[f32], wanted: &[f32], bound: f64) {
    let gap = gap(found, wanted);
    machine.say(gap <= bound, &format!("{what}: {} values, a gap of {gap:.1e}", wanted.len()));
}
