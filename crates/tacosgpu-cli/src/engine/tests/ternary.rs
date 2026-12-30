//! The ternary tables of a hybrid model on helpers: the reference rows at every
//! thread count, also when helpers do not all start, and after a refusal.
use super::super::*;
use tacosgpu_core::{Ptq1Matrix, TableProduct, PTQ1_BYTES, PTQ1_WEIGHTS};

/// The rows of the tallest table that these tests share.
const ROWS: usize = 1_003;

fn ternary_table(rows: usize) -> Vec<u8> {
    let mut bytes = vec![0; rows * PTQ1_BYTES];
    for (i, block) in bytes.chunks_exact_mut(PTQ1_BYTES).enumerate() {
        for (j, b) in block.iter_mut().enumerate() {
            *b = (i * 13 + j * 31) as u8;
        }
        block[PTQ1_BYTES - 2..].copy_from_slice(&(0x3000u16 + (i % 2048) as u16).to_le_bytes());
    }
    bytes
}

#[test]
#[cfg(not(target_family = "wasm"))]
fn ternary_helpers_give_the_reference_rows_and_its_refusals() {
    let file = ternary_table(ROWS);
    let table = Ptq1Matrix::new(ROWS, PTQ1_WEIGHTS, &file).unwrap();
    let x = std::array::from_fn::<_, PTQ1_WEIGHTS, _>(|i| (i as f32 - 40.) / 17.);
    for n in 1usize..=6 {
        let shared = with_ternary(
            n,
            || Rows::new(PTQ1_WEIGHTS, ROWS.div_ceil(n)),
            |product| {
                assert_eq!(product.threads(), n);
                for count in [1, 2, 5, 6, 7, 127, ROWS] {
                    let view = table.stripe(0, count).unwrap();
                    let (mut expected, mut actual) = (vec![f32::NAN; count], vec![f32::NAN; count]);
                    view.gemv_f32(&x, &mut expected).unwrap();
                    product.product(view, &x, &mut actual).unwrap();
                    assert!(actual.iter().zip(&expected).all(|(a, b)| a.to_bits() == b.to_bits()));
                }
                // A refusal writes nothing and leaves every helper ready.
                let (mut rows, mut bad) = (vec![7.0; ROWS], x);
                bad[3] = f32::NAN;
                assert_eq!(product.product(table, &bad, &mut rows), Err(Error::NonFiniteInput));
                let short = &mut rows[..ROWS - 1];
                assert_eq!(product.product(table, &x, short), Err(Error::InvalidLength));
                assert!(rows.iter().all(|&value| value == 7.0));
                product.product(table, &x, &mut rows).map_err(|_| "a product after a refusal")
            },
        );
        assert_eq!(shared, Ok(()));
    }
}

/// The rows of a helper are those planned for the threads asked. When fewer
/// helpers start, each keeps that share and the caller computes what is left.
#[test]
#[cfg(not(target_family = "wasm"))]
fn helpers_that_do_not_all_start_give_the_reference_rows() {
    let file = ternary_table(ROWS);
    let table = Ptq1Matrix::new(ROWS, PTQ1_WEIGHTS, &file).unwrap();
    let x = std::array::from_fn::<_, PTQ1_WEIGHTS, _>(|i| (i as f32 - 40.) / 17.);
    for asked in 2usize..=6 {
        for started in 0..asked - 1 {
            let mut given = 0;
            let allocate = || {
                given += 1;
                if given > started {
                    return Err("no rows for one more helper");
                }
                Rows::new(PTQ1_WEIGHTS, ROWS.div_ceil(asked))
            };
            let shared = with_ternary(asked, allocate, |product| {
                assert_eq!(product.threads(), started + 1);
                for count in [1, 2, 5, 6, 7, 127, ROWS] {
                    let view = table.stripe(0, count).unwrap();
                    let (mut expected, mut actual) = (vec![f32::NAN; count], vec![f32::NAN; count]);
                    view.gemv_f32(&x, &mut expected).unwrap();
                    product
                        .product(view, &x, &mut actual)
                        .map_err(|_| "a helper has too few rows")?;
                    assert!(actual.iter().zip(&expected).all(|(a, b)| a.to_bits() == b.to_bits()));
                }
                Ok(())
            });
            assert_eq!(shared, Ok(()), "{started} helpers of {asked} threads");
        }
    }
}

/// A helper that refuses a table does not keep the others waiting: every job
/// that was sent comes back, and the same table is refused the same way again.
#[test]
#[cfg(not(target_family = "wasm"))]
fn a_refusal_brings_every_sent_job_back() {
    let file = ternary_table(ROWS);
    let table = Ptq1Matrix::new(ROWS, PTQ1_WEIGHTS, &file).unwrap();
    let x = [1.0; PTQ1_WEIGHTS];
    let mut given = 0;
    // The second helper has a row too short for the input of the table.
    let allocate = || {
        given += 1;
        Rows::new(if given == 2 { 1 } else { PTQ1_WEIGHTS }, ROWS)
    };
    let shared = with_ternary(3, allocate, |product| {
        let mut rows = vec![7.0; ROWS];
        for _ in 0..2 {
            assert_eq!(product.product(table, &x, &mut rows), Err(Error::InvalidShape));
        }
        Ok(())
    });
    assert_eq!(shared, Ok(()));
}

/// The case of the review of pull request 68, under the name it gave it: 12
/// rows, 4 threads asked, a helper that holds 3 rows, and one helper started.
#[test]
#[cfg(not(target_family = "wasm"))]
fn review_partial_helper_start() {
    let (count, rows) = (4, 12);
    let weights = ternary_table(rows);
    let matrix = Ptq1Matrix::new(rows, PTQ1_WEIGHTS, &weights).unwrap();
    let mut started = 0;
    let allocate = || {
        started += 1;
        if started > 1 {
            return Err("allocation refused");
        }
        Rows::new(PTQ1_WEIGHTS, rows.div_ceil(count))
    };
    let result = with_ternary(count, allocate, |product| {
        assert_eq!(product.threads(), 2);
        let input = [1.; PTQ1_WEIGHTS];
        let (mut out, mut expected) = ([0.; 12], [0.; 12]);
        matrix.gemv_f32(&input, &mut expected).unwrap();
        product.product(matrix, &input, &mut out).map_err(|_| "reduced thread count failed")?;
        assert_eq!(out, expected);
        Ok(())
    });
    assert_eq!(result, Ok(()));
}
