//! A context that the machine cannot hold, or cannot even count, is an error that names the
//! setting to give, `--context`. The process that asked for it goes on.
//!
//! On a machine of 64 bits, the room that the cache of a context asks for can always be
//! counted: the text that may fill that context is what a count can miss.
#[path = "support/small.rs"]
mod small;

use small::file;
use small::file::record::directory::u32_value;
use small::{readable, set, written};
use tacosgpu_cli::{with_admitted, HybridPrepared, Mode, Model, Result};
use tacosgpu_core::Activation;

const TRAINED: &str = "qwen35.context_length";
const NAMED: &str = "cannot allocate the memory of this context: give a smaller --context";

#[test]
fn a_context_that_no_count_holds_is_named() {
    let model = small::small("a");
    // The longest token of this model has three bytes: the bytes of a text are past the
    // largest count, or are that count and leave none for the byte that proves the end.
    for context in [usize::MAX, usize::MAX / 3] {
        let asked = |prompt: &dyn Fn(&Model<'_, '_>) -> Result<Vec<u32>>| {
            with_admitted(&model.path, context, &model.list, prompt)
        };
        assert_eq!(asked(&|model| model.prompt(&b"a"[..], Mode::Plain)), Err(NAMED), "{context}");
        assert_eq!(asked(&|model| model.prompt_ids(&b"7"[..])), Err(NAMED), "{context}");
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[test]
fn requests_at_once_stop_no_process() {
    /// A context whose cache takes 1.6 GB: the room granted holds two of them, not three.
    const LONG: u32 = 3 << 20;
    const AT_ONCE: usize = 4;
    const EACH: usize = 1000;
    if !small::in_little_room("requests_at_once_stop_no_process") {
        return;
    }
    let mut directory = readable("a");
    set(&mut directory, TRAINED, u32_value(LONG));
    let model = written("a-long", &file::written("a", &directory));
    with_admitted(&model.path, 1, &model.list, |model| {
        let weights = model.hybrid_weights()?;
        // Each thread asks for a session, and gives it back at once.
        let ask =
            || HybridPrepared::new(&weights, Activation::Float, LONG as usize, 1).map(|_| ()).err();
        let refusals: Vec<_> = std::thread::scope(|scope| {
            let all: Vec<_> = (0..AT_ONCE)
                .map(|_| scope.spawn(|| (0..EACH).filter_map(|_| ask()).collect::<Vec<_>>()))
                .collect();
            all.into_iter().flat_map(|one| one.join().unwrap()).collect()
        });
        assert!(refusals.iter().all(|&reason| reason == NAMED), "{refusals:?}");
        Ok(())
    })
    .unwrap();
}
