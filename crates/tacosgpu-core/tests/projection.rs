//! Exercise the caller's projection strategy on a complete two-block model.
#[path = "support/session_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;

use support::{bits, ModelFile};
use tacosgpu_core::{
    Error, GenerationStep, Gguf, GgufLimits, Greedy, ModelWeights, Projection, ProjectionKind,
    Q1Matrix,
};

#[test]
fn stripe_keeps_the_validated_row_order_and_rejects_bad_ranges() {
    let mut bytes = [0; 5 * 18];
    for (i, block) in bytes.chunks_exact_mut(18).enumerate() {
        block[..2].copy_from_slice(&(0x3000u16 + i as u16).to_le_bytes());
        block[2] = 1 << i;
    }
    let table = Q1Matrix::new(5, 128, &bytes).unwrap();
    let mut expected = [0.; 5];
    table.gemv_f32(&[1.; 128], &mut expected).unwrap();
    for first in 0..5 {
        for n in 1..=5 - first {
            let part = table.stripe(first, n).unwrap();
            let mut actual = vec![f32::NAN; n];
            part.gemv_f32_panel4(&[1.; 128], &mut actual).unwrap();
            assert_eq!(bits(&actual), bits(&expected[first..first + n]));
        }
    }
    for (first, length) in [(0, 0), (0, 6), (4, 2), (5, 1), (usize::MAX, 1), (1, usize::MAX)] {
        assert_eq!(table.stripe(first, length).err(), Some(Error::RowOutOfRange));
    }
}

#[derive(Default)]
struct Observed {
    blocks: usize,
    heads: usize,
    fail_at: Option<usize>,
}

impl<'a> Projection<'a> for Observed {
    fn project(
        &mut self,
        kind: ProjectionKind,
        m: Q1Matrix<'a>,
        x: &[f32],
        y: &mut [f32],
    ) -> Result<(), Error> {
        match kind {
            ProjectionKind::Block => self.blocks += 1,
            ProjectionKind::Head => self.heads += 1,
        }
        if Some(self.blocks + self.heads) == self.fail_at {
            return Err(Error::NonFiniteOutput);
        }
        m.gemv_f32_panel4(x, y)
    }
}

#[test]
fn greedy_routes_every_block_and_head_and_stops_on_a_failed_projection() {
    let file = ModelFile::small();
    let bytes = file.bytes();
    let mut index = [0; 64];
    let parsed = Gguf::parse(&bytes, &GgufLimits::default(), &mut index).unwrap();
    let weights = ModelWeights::read(&parsed).unwrap();
    let mut cache = vec![0.; 6 * 512];
    let mut state = [0.; 256];
    let mut work = [0.; 2688 + 6];
    let mut scores = [0.; 5];
    let mut strategy = Observed::default();
    let mut optimized =
        Greedy::new_with(&weights, &[1], 1, 3, (&mut cache, &mut state, &mut work), &mut strategy)
            .unwrap();
    assert_eq!((strategy.blocks, strategy.heads), (14, 0));
    let mut second = vec![0.; 6 * 512];
    let mut state2 = [0.; 256];
    let mut scalar =
        Greedy::new(&weights, &[1], 1, 3, &mut second, &mut state2, &mut work).unwrap();
    for expected in [GenerationStep::Token(2), GenerationStep::Token(3), GenerationStep::Eos] {
        let mut reference = [0.; 5];
        assert_eq!(scalar.step(&mut work, &mut reference), Ok(expected));
        assert_eq!(optimized.step_with(&mut work, &mut scores, &mut strategy), Ok(expected));
        assert_eq!(scores.map(f32::to_bits), reference.map(f32::to_bits));
        for n in 0..2 {
            assert_eq!(
                bits(optimized.cache().keys(n).unwrap()),
                bits(scalar.cache().keys(n).unwrap())
            );
            assert_eq!(
                bits(optimized.cache().values(n).unwrap()),
                bits(scalar.cache().values(n).unwrap())
            );
        }
    }
    assert_eq!((strategy.blocks, strategy.heads), (42, 3));
    assert_eq!(optimized.step_with(&mut [], &mut [], &mut strategy), Ok(GenerationStep::Eos));
    assert_eq!((strategy.blocks, strategy.heads), (42, 3));

    for fail in [1, 8, 15, 16, 29] {
        let mut strategy = Observed { fail_at: Some(fail), ..Observed::default() };
        let result = Greedy::new_with(
            &weights,
            &[1],
            1,
            3,
            (&mut cache, &mut state, &mut work),
            &mut strategy,
        );
        if fail <= 14 {
            assert_eq!(result.err(), Some(Error::NonFiniteOutput));
        } else {
            let mut generation = result.unwrap();
            for _ in 0..2 {
                assert_eq!(
                    generation.step_with(&mut work, &mut scores, &mut strategy),
                    Err(Error::NonFiniteOutput)
                );
                assert_eq!(generation.cache().tokens(), 1);
            }
        }
        assert_eq!(strategy.blocks + strategy.heads, fail);
    }
}
