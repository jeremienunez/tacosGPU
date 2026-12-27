//! Scope the helpers to the loaded file and close every queue before joining.
use super::{std, thread, Lab, Pool, CALLS, HELPERS, POOL, STACK, WORKERS};

pub(super) fn launched() {
    let (a, b) = WORKERS.get();
    WORKERS.set((a + 1, b));
}

pub(super) fn joined() {
    let (a, b) = WORKERS.get();
    WORKERS.set((a, b + 1));
}

// Also disconnect on unwinding. Otherwise thread::scope could wait forever
// for a helper that is waiting for a send from the panicking caller.
struct Disconnect;

impl Drop for Disconnect {
    fn drop(&mut self) {
        POOL.take();
    }
}

pub fn with_workers<T>(
    bytes: &[u8],
    run: impl FnOnce(&mut dyn FnMut() -> Lab<()>) -> Lab<T>,
) -> Lab<T> {
    let pool = match std::env::var("TG_KERNEL").as_deref() {
        Ok("panel4") => false,
        Ok("pool") => true,
        _ => return Err("select TG_KERNEL=panel4 or pool"),
    };
    execute(bytes, pool, run)
}

pub(super) fn execute<T>(
    bytes: &[u8],
    reuse: bool,
    run: impl FnOnce(&mut dyn FnMut() -> Lab<()>) -> Lab<T>,
) -> Lab<T> {
    if POOL.with_borrow(Option::is_some) {
        return Err("nested worker session");
    }
    CALLS.set((0, 0));
    WORKERS.set((0, 0));
    if !reuse {
        return run(&mut || Ok(()));
    }
    thread::scope(|scope| {
        let mut handles = [None, None, None];
        let mut pool = Pool::new(bytes);
        for slot in &mut handles {
            let serve = pool.add_helper();
            *slot = Some(
                thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(scope, move || serve(bytes))
                    .map_err(|_| "cannot start lab worker")?,
            );
            launched();
        }
        debug_assert_eq!(handles.len(), HELPERS);
        POOL.set(Some(pool));
        let _disconnect = Disconnect;
        let mut finish = || {
            POOL.take();
            let mut ok = true;
            for handle in handles.iter_mut().filter_map(Option::take) {
                ok &= handle.join().is_ok();
                joined();
            }
            if ok {
                Ok(())
            } else {
                Err("worker failed")
            }
        };
        let answer = run(&mut finish);
        // Early error before the timing boundary still closes every worker.
        finish()?;
        answer
    })
}
