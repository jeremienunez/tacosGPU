use super::lifetime::execute;
use super::std::{panic, sync::mpsc::channel, time::Duration, vec, vec::Vec};
use super::*;

fn make(rows: usize) -> Vec<u8> {
    let mut data = vec![0u8; 113 + rows * 18];
    for (i, block) in data[113..].chunks_exact_mut(18).enumerate() {
        block[..2].copy_from_slice(&(0x3000u16 + (i % 2048) as u16).to_le_bytes());
        for (j, b) in block[2..].iter_mut().enumerate() {
            *b = (i * 13 + j * 31) as u8;
        }
    }
    data
}

#[test]
fn same_rows_and_vocabulary_tail_reuse_three_helpers() {
    let file = make(151_669);
    let x: [f32; 128] = core::array::from_fn(|i| (i as f32 - 40.) / 17.);
    for reuse in [false, true] {
        execute(&file, reuse, |finish| {
            let mut spawned = 0;
            for rows in [1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 151_669, 64] {
                let m = Q1Matrix::new(rows, 128, &file[113..113 + rows * 18]).unwrap();
                let mut expected = vec![0.; rows];
                let mut actual = vec![f32::NAN; rows];
                m.gemv_f32(&x, &mut expected).unwrap();
                m.project_four(&x, &mut actual).unwrap();
                if rows > HELPERS {
                    spawned += HELPERS;
                }
                for (a, b) in actual.iter().zip(&expected) {
                    assert_eq!(a.to_bits(), b.to_bits());
                }
                assert_eq!(m.project_four(&x, &mut []), Err(Error::InvalidLength));
                assert_eq!(workers(), if reuse { (3, 0) } else { (spawned, spawned) });
            }
            assert_eq!(counts(), (12, 1));
            finish()?;
            assert_eq!(workers(), if reuse { (3, 3) } else { (spawned, spawned) });
            Ok(())
        })
        .unwrap();
        assert!(POOL.with_borrow(Option::is_none));
    }
}

#[test]
fn errors_and_unwind_disconnect_every_worker() {
    let (tx, rx) = channel();
    let test = thread::spawn(move || {
        let file = make(100);
        let other = file.clone();
        let m = Q1Matrix::new(100, 128, &file[113..]).unwrap();
        let unrelated = Q1Matrix::new(100, 128, &other[113..]).unwrap();
        let result = execute(&file, true, |_| {
            let mut y = [0.; 100];
            assert_eq!(unrelated.project_four(&[0.; 128], &mut y), Err(Error::InvalidLength));
            assert_eq!(m.project_four(&[f32::NAN; 128], &mut y), Err(Error::NonFiniteInput));
            assert_eq!(m.project_four(&[1.; 128], &mut y), Ok(()));
            Err::<(), _>("interrupted")
        });
        assert_eq!(result, Err("interrupted"));
        assert_eq!(workers(), (3, 3));
        assert!(POOL.with_borrow(Option::is_none));
        let result = panic::catch_unwind(|| {
            let _: Lab<()> = execute(&file, true, |_| panic!("unwind lab session"));
        });
        assert!(result.is_err());
        assert!(POOL.with_borrow(Option::is_none));
        // A new session on the same thread can safely run and join.
        execute(&file, true, |_| Ok(())).unwrap();
        assert_eq!(workers(), (3, 3));
        tx.send(()).unwrap();
    });
    rx.recv_timeout(Duration::from_secs(10)).unwrap();
    test.join().unwrap();
}
