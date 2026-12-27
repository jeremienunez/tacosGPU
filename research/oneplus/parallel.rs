//! Native bench experiment only, compiled as a child of q1 in a disposable tree.
//! The calling thread owns one stripe. Workers share only immutable input.
extern crate std;
use super::{Error, Q1Matrix};
use std::sync::OnceLock;
use std::thread;

pub(super) fn project(
    matrix: &Q1Matrix<'_>,
    input: &[f32],
    output: &mut [f32],
) -> Result<(), Error> {
    static THREADS: OnceLock<usize> = OnceLock::new();
    let threads = *THREADS.get_or_init(|| match std::env::var("TG_THREADS").as_deref() {
        Ok("2") => 2,
        Ok("4") => 4,
        Ok("1") | Err(_) => 1,
        _ => 0,
    });
    split(matrix, input, output, threads)
}

fn split(
    matrix: &Q1Matrix<'_>,
    input: &[f32],
    output: &mut [f32],
    threads: usize,
) -> Result<(), Error> {
    if !matches!(threads, 1 | 2 | 4) {
        return Err(Error::InvalidShape);
    }
    if threads == 1 || matrix.rows < threads {
        return matrix.serial(input, output);
    }
    if output.len() != matrix.rows || input.len() != matrix.cols {
        return Err(Error::InvalidLength);
    }
    let stripe = |start: usize, count: usize| Q1Matrix {
        rows: count,
        bytes: &matrix.bytes[start * matrix.stride..(start + count) * matrix.stride],
        ..*matrix
    };
    thread::scope(|scope| {
        let mut handles = [None, None, None];
        let mut left = output;
        let mut offset = 0;
        for (i, slot) in handles.iter_mut().take(threads - 1).enumerate() {
            let count = left.len() / (threads - i);
            let block = stripe(offset, count);
            let (owned, rest) = left.split_at_mut(count);
            *slot = Some(
                thread::Builder::new()
                    .stack_size(256 * 1024)
                    .spawn_scoped(scope, move || block.serial(input, owned))
                    .map_err(|_| Error::InsufficientMemory { required: 256 * 1024, budget: 0 })?,
            );
            left = rest;
            offset += count;
        }
        stripe(offset, left.len()).serial(input, left)?;
        for handle in handles.into_iter().flatten() {
            handle.join().map_err(|_| Error::InvalidShape)??;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;

    #[test]
    fn stripes_preserve_each_scalar_word() {
        let x: std::vec::Vec<_> = (0..256).map(|i| (i as f32 - 40.0) / 17.0).collect();
        for rows in [1, 2, 3, 4, 5, 17, 103] {
            let mut data = vec![0u8; rows * 36];
            for (i, block) in data.chunks_exact_mut(18).enumerate() {
                block[..2].copy_from_slice(&(0x3000u16 + i as u16).to_le_bytes());
                for (j, byte) in block[2..].iter_mut().enumerate() {
                    *byte = (i * 13 + j * 31) as u8;
                }
            }
            let m = Q1Matrix::new(rows, 256, &data).unwrap();
            let mut expected = vec![0.; rows];
            m.serial(&x, &mut expected).unwrap();
            for n in [1, 2, 4] {
                let mut actual = vec![f32::NAN; rows];
                split(&m, &x, &mut actual, n).unwrap();
                for (a, b) in actual.iter().zip(&expected) {
                    assert_eq!(a.to_bits(), b.to_bits());
                }
                assert_eq!(split(&m, &x, &mut [], n), Err(Error::InvalidLength));
            }
            assert_eq!(split(&m, &x, &mut expected, 8), Err(Error::InvalidShape));
        }
    }
}
