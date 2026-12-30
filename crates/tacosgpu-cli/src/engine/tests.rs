use super::*;
use std::panic;
use std::sync::mpsc::channel;
use std::time::Duration;
use tacosgpu_core::{Ptq1Matrix, TableProduct, PTQ1_BYTES, PTQ1_WEIGHTS};

#[test]
fn dispatch_respects_the_cap_and_scalar_override() {
    for n in [0, 5, usize::MAX] {
        assert!(threads(Some(n)).is_err());
    }
    assert_eq!(select(Some(1), true, 8), Ok(1));
    assert_eq!(select(None, false, 8), Ok(1));
    assert_eq!(select(None, true, 0), Ok(1));
    assert_eq!(select(None, true, 1), Ok(1));
    assert_eq!(select(None, true, 2), Ok(2));
    assert_eq!(select(None, true, 3), Ok(3));
    assert_eq!(select(None, true, 16), Ok(4));
    if cfg!(target_family = "wasm") {
        assert_eq!(threads(Some(4)), Ok(1));
    } else {
        for n in 2..=4 {
            assert_eq!(threads(Some(n)), Ok(n));
        }
    }
}

fn table(rows: usize) -> Vec<u8> {
    let mut bytes = vec![0; rows * 18];
    for (i, block) in bytes.chunks_exact_mut(18).enumerate() {
        block[..2].copy_from_slice(&(0x3000u16 + (i % 2048) as u16).to_le_bytes());
        for (j, b) in block[2..].iter_mut().enumerate() {
            *b = (i * 13 + j * 31) as u8;
        }
    }
    bytes
}

#[test]
#[cfg(not(target_family = "wasm"))]
fn reused_workers_preserve_uneven_stripes_and_every_score() {
    let file = table(151_669);
    let weights = Q1Matrix::new(151_669, 128, &file).unwrap();
    let x = std::array::from_fn::<_, 128, _>(|i| (i as f32 - 40.) / 17.);
    for n in 1usize..=4 {
        let (_, stats) = with_engine(
            n,
            || Rows::new(128, 151_669usize.div_ceil(n)),
            |engine| {
                assert_eq!(engine.stats.threads, n);
                assert_eq!(engine.stats.helpers_created, n - 1);
                for count in [1, 2, 3, 4, 5, 6, 7, 151_669, 32, 127] {
                    let view = weights.stripe(0, count).unwrap();
                    let kind =
                        if count == 151_669 { ProjectionKind::Head } else { ProjectionKind::Block };
                    let mut expected = vec![f32::NAN; count];
                    view.gemv_f32(&x, &mut expected).unwrap();
                    let mut actual = vec![f32::NAN; count];
                    engine.project(kind, view, &x, &mut actual).unwrap();
                    for (a, b) in actual.iter().zip(expected) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                }
                assert_eq!(engine.stats.helpers_joined, 0);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(stats.helpers_created, n - 1);
        assert_eq!(stats.helpers_joined, n - 1);
        assert_eq!(stats.head_projections, 1);
        assert_eq!(stats.block_projections, 9);
        assert_eq!(stats.kernel, if n == 1 { "scalar" } else { "panel4" });
    }
}

#[test]
#[cfg(not(target_family = "wasm"))]
fn partial_startup_is_joined_before_scalar_fallback() {
    let file = table(19);
    let matrix = Q1Matrix::new(19, 128, &file).unwrap();
    let mut attempts = 0;
    let mut calls = 0;
    let (_, stats) = with_engine(
        4,
        || {
            attempts += 1;
            if attempts == 2 {
                return Err("failed to obtain a second row");
            }
            Rows::new(128, 5)
        },
        |engine| {
            calls += 1;
            assert_eq!(engine.stats.kernel, "scalar");
            assert_eq!(engine.stats.threads, 1);
            assert_eq!(engine.stats.helpers_joined, 1);
            assert!(engine.ports.iter().all(Option::is_none));
            let input = [2.0; 128];
            let mut output = [0.; 19];
            engine.project(ProjectionKind::Block, matrix, &input, &mut output).unwrap();
            let mut expected = [0.; 19];
            matrix.gemv_f32(&input, &mut expected).unwrap();
            assert_eq!(expected.map(f32::to_bits), output.map(f32::to_bits));
            Ok(())
        },
    )
    .unwrap();
    assert_eq!((calls, attempts), (1, 2));
    assert_eq!(stats.helpers_created, 1);
    assert_eq!(stats.helpers_joined, 1);
}

#[test]
#[cfg(not(target_family = "wasm"))]
fn invalid_inputs_and_consumer_exit_do_not_leak_workers() {
    let (tx, rx) = channel();
    let handle = thread::spawn(move || {
        let file = table(64);
        let m = Q1Matrix::new(64, 128, &file).unwrap();
        let alloc = || Rows::new(128, 16);
        let result = with_engine(4, alloc, |engine| {
            let mut y = [0.; 64];
            let kind = ProjectionKind::Block;
            assert_eq!(engine.project(kind, m, &[1.; 128], &mut []), Err(Error::InvalidLength));
            assert_eq!(
                engine.project(kind, m, &[f32::NAN; 128], &mut y),
                Err(Error::NonFiniteInput)
            );
            assert_eq!(engine.project(kind, m, &[1.; 128], &mut y), Ok(()));
            Err::<(), _>("consumer failed")
        });
        assert_eq!(result, Err("consumer failed"));
        // Unwind with one outstanding reply. Scope exit must not wait on a
        // worker that is blocked on the request queue.
        let result = panic::catch_unwind(|| {
            let _: Result<((), EngineStats)> = with_engine(4, alloc, |engine| {
                engine.ports[0]
                    .as_mut()
                    .unwrap()
                    .send(m.stripe(0, 16).unwrap(), &[1.; 128])
                    .unwrap();
                panic!("consumer panic");
            });
        });
        assert!(result.is_err());
        let (_, stats) = with_engine(4, alloc, |_| Ok(())).unwrap();
        assert_eq!((stats.helpers_created, stats.helpers_joined), (3, 3));
        tx.send(()).unwrap();
    });
    rx.recv_timeout(Duration::from_secs(10)).unwrap();
    handle.join().unwrap();
}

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
    const ROWS: usize = 1_003;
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
