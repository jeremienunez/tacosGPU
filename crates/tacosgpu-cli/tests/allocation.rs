//! Test-only allocator for M12. Count requests on the scalar caller thread,
//! outside the harness and the lifetime of the loaded model.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::path::PathBuf;
use tacosgpu_cli::{with_model, Completion};
use tacosgpu_core::{GenerationStep, KvStorage};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Counts {
    calls: usize,
    bytes: usize,
    frees: usize,
    released: usize,
}

thread_local! {
    static ACTIVE: Cell<Option<Counts>> = const { Cell::new(None) };
}

fn record(size: usize, freed: bool) {
    let _ = ACTIVE.try_with(|cell| {
        if let Some(mut c) = cell.get() {
            if freed {
                c.frees = c.frees.wrapping_add(1);
                c.released = c.released.wrapping_add(size);
            } else {
                c.calls = c.calls.wrapping_add(1);
                c.bytes = c.bytes.wrapping_add(size);
            }
            cell.set(Some(c));
        }
    });
}

struct Counter;

// SAFETY: forward each request unchanged. The counter uses only inline TLS
// and layout sizes. GlobalAlloc defaults route zeroing and growth through
// these same methods. No address is retained or dereferenced here.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            record(layout.size(), false);
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        record(layout.size(), true);
        unsafe { System.dealloc(p, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counter = Counter;

fn counts() -> Counts {
    ACTIVE.with(|cell| cell.get().unwrap())
}

fn measure(f: impl FnOnce()) -> Counts {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            ACTIVE.with(|cell| cell.set(None));
        }
    }
    ACTIVE.with(|cell| cell.set(Some(Counts::default())));
    let _reset = Reset;
    f();
    counts()
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_m12_session_allocations() {
    let path: PathBuf = std::env::var_os("TACOSGPU_BONSAI_GGUF").unwrap().into();
    let expected = |calls, bytes| Counts { calls, bytes, frees: calls, released: bytes };
    assert_eq!(measure(|| drop(black_box(vec![0u8; 64]))), expected(1, 64));
    // One-token record in fixtures/bonsai-1.7b/reference_outputs.tsv.
    for n in [512usize, 2048] {
        let size = 4 * (57_344 * n + 2_048 + 22_784 + n + 151_669);
        // In 16 bits the cache is half as long, in a row of its own, and a token is computed in
        // another: a key and a value of eight heads of 128 numbers.
        let half = size - 2 * 57_344 * n + 4 * 2 * 8 * 128;
        with_model(&path, n, |model| {
            let asked = [(KvStorage::F32, 1, size), (KvStorage::F16, 3, half)];
            for (storage, rows, size) in asked.into_iter().flat_map(|one| [one; 10]) {
                let counted = measure(|| {
                    let mut request = model.prepare_in(storage, Some(1)).unwrap();
                    assert_eq!(request.arena_bytes(), size);
                    let allocated = counts();
                    let mut emitted = 0;
                    let (end, stats) = request
                        .run_cancellable(
                            &[9707],
                            1,
                            || false,
                            |id| {
                                assert_eq!(id, 25);
                                emitted += 1;
                            },
                        )
                        .unwrap();
                    assert_eq!(end, Completion::Stopped(GenerationStep::Limit));
                    assert_eq!((emitted, stats.head_projections), (1, 1));
                    assert_eq!(counts(), allocated);
                });
                // The room of each row is asked for and given back, then the row takes it.
                assert_eq!(counted, expected(2 * rows, 2 * size));
            }
            eprintln!("context={n} sessions=10 for each format, bytes={size} then {half}");

            // Check helper teardown separately. Thread runtimes are outside
            // the scope of the scalar allocation counter.
            let mut request = model.prepare_with_threads(Some(4))?;
            let mut polls = 0;
            let (end, stats) = request.run_cancellable(
                &[9707, 25],
                2,
                || {
                    polls += 1;
                    polls == 2
                },
                |_| panic!("unexpected output"),
            )?;
            assert_eq!(end, Completion::Cancelled);
            assert_eq!((stats.block_projections, stats.head_projections), (196, 0));
            assert_eq!((stats.helpers_created, stats.helpers_joined), (3, 3));
            let got = Cell::new(None);
            let (end, stats) = request.run_cancellable(
                &[9707],
                2,
                || got.get().is_some(),
                |id| got.set(Some(id)),
            )?;
            assert_eq!((end, got.get()), (Completion::Cancelled, Some(25)));
            assert_eq!((stats.helpers_created, stats.helpers_joined), (3, 3));
            assert_eq!(stats.head_projections, 1);
            let mut generated = 0;
            let (end, stats) = request.run_cancellable(
                &[9707],
                1,
                || false,
                |id| {
                    assert_eq!(id, 25);
                    generated += 1;
                },
            )?;
            assert_eq!((end, generated), (Completion::Stopped(GenerationStep::Limit), 1));
            assert_eq!((stats.helpers_created, stats.helpers_joined), (3, 3));
            Ok(())
        })
        .unwrap();
    }
}
