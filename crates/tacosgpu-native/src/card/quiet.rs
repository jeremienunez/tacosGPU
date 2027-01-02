//! A panic of wgpu, caught without a word: its `poll` panics where it should give an error.
use std::cell::Cell;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;

thread_local!(static QUIET: Cell<bool> = const { Cell::new(false) });
static HOOK: Once = Once::new();

/// Run `what`, and give nothing when it panics. Such a panic writes nothing, so that the first line
/// of the diagnostics is the reason that the caller gives. The other threads keep their messages.
pub fn quietly<T>(what: impl FnOnce() -> T) -> Option<T> {
    HOOK.call_once(|| {
        let before = panic::take_hook();
        panic::set_hook(Box::new(move |panicked| {
            if !QUIET.get() {
                before(panicked);
            }
        }));
    });
    QUIET.set(true);
    let done = panic::catch_unwind(AssertUnwindSafe(what));
    QUIET.set(false);
    done.ok()
}
