//! Lab-only adapter in q1. Keep gemv_f32 as the serial fallback for tails.
extern crate std;
use super::Q1Matrix;
use crate::Error;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::thread;

const THREADS: usize = 4;
static BLOCK_CALLS: AtomicUsize = AtomicUsize::new(0);
static HEAD_CALLS: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy)]
enum Kernel {
    Scalar,
    Panel,
}

fn selected() -> Result<Kernel, Error> {
    static KERNEL: OnceLock<Result<Kernel, Error>> = OnceLock::new();
    *KERNEL.get_or_init(|| match std::env::var("TG_KERNEL").as_deref() {
        Ok("scalar") => Ok(Kernel::Scalar),
        Ok("panel4") => Ok(Kernel::Panel),
        _ => Err(Error::InvalidCode),
    })
}

pub fn counts() -> (usize, usize) {
    (BLOCK_CALLS.load(Ordering::Relaxed), HEAD_CALLS.load(Ordering::Relaxed))
}

impl Q1Matrix<'_> {
    pub(crate) fn project_four(&self, x: &[f32], y: &mut [f32]) -> Result<(), Error> {
        let calls = if self.rows == 151_669 { &HEAD_CALLS } else { &BLOCK_CALLS };
        calls.fetch_add(1, Ordering::Relaxed);
        self.split_four(selected()?, x, y)
    }

    fn split_four(&self, kernel: Kernel, x: &[f32], y: &mut [f32]) -> Result<(), Error> {
        if y.len() != self.rows || x.len() != self.cols {
            return Err(Error::InvalidLength);
        }
        let apply = |start: usize, part: &mut [f32]| {
            let bytes = &self.bytes[start * self.stride..(start + part.len()) * self.stride];
            let matrix = Q1Matrix { rows: part.len(), bytes, ..*self };
            match kernel {
                Kernel::Scalar => matrix.gemv_f32(x, part),
                Kernel::Panel => matrix.gemv_f32_panel4(x, part),
            }
        };
        if self.rows < THREADS {
            return apply(0, y);
        }
        thread::scope(|scope| {
            let mut workers = [None, None, None];
            let mut left = y;
            let mut offset = 0;
            for (i, slot) in workers.iter_mut().enumerate() {
                let count = left.len() / (THREADS - i);
                let (owned, rest) = left.split_at_mut(count);
                *slot = Some(
                    thread::Builder::new()
                        .stack_size(256 * 1024)
                        .spawn_scoped(scope, move || apply(offset, owned))
                        .expect("cannot start lab thread"),
                );
                left = rest;
                offset += count;
            }
            apply(offset, left)?;
            for worker in workers.into_iter().flatten() {
                worker.join().expect("lab thread failed")?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;

    #[test]
    fn exact_stripes_and_vocabulary_tail() {
        for rows in [1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 151_669] {
            let mut data = vec![0u8; rows * 18];
            for (i, block) in data.chunks_exact_mut(18).enumerate() {
                block[..2].copy_from_slice(&(0x3000u16 + (i % 2048) as u16).to_le_bytes());
                for (j, b) in block[2..].iter_mut().enumerate() {
                    *b = (i * 13 + j * 31) as u8;
                }
            }
            let m = Q1Matrix::new(rows, 128, &data).unwrap();
            let x: [f32; 128] = core::array::from_fn(|i| (i as f32 - 40.) / 17.);
            let mut expected = vec![0.; rows];
            m.gemv_f32(&x, &mut expected).unwrap();
            for kernel in [Kernel::Scalar, Kernel::Panel] {
                let mut actual = vec![f32::NAN; rows];
                m.split_four(kernel, &x, &mut actual).unwrap();
                for (a, b) in actual.iter().zip(&expected) {
                    assert_eq!(a.to_bits(), b.to_bits());
                }
                assert_eq!(m.split_four(kernel, &x, &mut []), Err(Error::InvalidLength));
            }
        }
    }
}
