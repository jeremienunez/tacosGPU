//! Scenario q30 of features/quantization.feature: the levels of a code of 4 or of 2 bits.
//!
//! The expected words are read from fixtures/kv/levels.tsv, which a Python script computes with
//! no code of the crate. What defines the levels is then checked here, on the normal law.
use tacosgpu_core::KvLevels;

const EXPECTED: &str = include_str!("../../../fixtures/kv/levels.tsv");
const BOTH: [KvLevels; 2] = [KvLevels::FOUR_BITS, KvLevels::TWO_BITS];
/// The reference moves a cut from one place of its grid to the next.
const GRID: f64 = 1e-4;

fn recorded(kind: &str, bits: u32) -> Vec<u32> {
    let start = format!("{kind}\t{bits}\t");
    let words = EXPECTED.lines().find_map(|line| line.strip_prefix(&start)).expect("a line");
    let word = |at: usize| u32::from_str_radix(&words[at..at + 8], 16).unwrap();
    (0..words.len()).step_by(8).map(word).collect()
}

fn words(row: &[f32]) -> Vec<u32> {
    row.iter().map(|value| value.to_bits()).collect()
}

/// The mean size of the numbers of a normal law between two sizes.
fn centre(from: f64, to: f64) -> f64 {
    const PARTS: usize = 100_000;
    let wide = (to - from) / PARTS as f64;
    let sizes = (0..PARTS).map(|part| from + (part as f64 + 0.5) * wide);
    let (mut count, mut moment) = (0.0, 0.0);
    for size in sizes {
        let mass = (-size * size / 2.0).exp();
        (count, moment) = (count + mass, moment + mass * size);
    }
    moment / count
}

#[test]
fn bdd_q30_levels_of_a_code() {
    // Étant donné les niveaux d'un code, pour des nombres qui suivent une loi normale
    for levels in BOTH {
        // Alors ce sont au bit ceux que la référence Python recalcule
        let (cuts, sizes, bits) = (levels.cuts(), levels.sizes(), levels.bits());
        assert_eq!(words(cuts), recorded("cuts", bits));
        assert_eq!(words(sizes), recorded("sizes", bits));
        // Et chaque limite est à mi-chemin de deux niveaux, chaque niveau au centre de sa part
        assert_eq!((sizes.len(), cuts.len()), (1 << (bits - 1), sizes.len() - 1));
        for (cut, pair) in cuts.iter().zip(sizes.windows(2)) {
            let midway = (f64::from(pair[0]) + f64::from(pair[1])) / 2.0;
            assert!((f64::from(*cut) - midway).abs() < 1e-6, "{cut}");
        }
        let inner = cuts.iter().copied().map(f64::from);
        let edges: Vec<f64> = [0.0].into_iter().chain(inner).chain([12.0]).collect();
        for (size, edge) in sizes.iter().zip(edges.windows(2)) {
            let found = centre(edge[0], edge[1]);
            assert!((f64::from(*size) - found).abs() < GRID, "{size} {found}");
        }
    }
}

#[test]
fn a_number_takes_the_level_of_its_cell() {
    // Et un nombre prend le signe et le niveau de sa part, à la limite celui du dessous
    for levels in BOTH {
        let high = 1 << (levels.bits() - 1);
        for spread in [1.0_f32, 0.25, 4096.0] {
            for (rank, &size) in levels.sizes().iter().enumerate() {
                let rank = rank as u32;
                assert_eq!(levels.code(size * spread, spread), rank);
                assert_eq!(levels.code(-size * spread, spread), high | rank);
                assert_eq!((levels.value(rank), levels.value(high | rank)), (size, -size));
            }
            for (rank, &cut) in levels.cuts().iter().enumerate() {
                let above = f32::from_bits(cut.to_bits() + 1);
                let codes = [cut, above].map(|number| levels.code(number * spread, spread));
                assert_eq!(codes, [rank as u32, rank as u32 + 1]);
            }
        }
        let most = high - 1;
        assert_eq!(
            [0.0, -0.0, 1e30, -1e30].map(|x| levels.code(x, 1.0)),
            [0, 0, most, high | most]
        );
        // What a neighbour leaves in the bits above is not read.
        assert_eq!(levels.value(high << 1 | 1), levels.value(1));
    }
}
