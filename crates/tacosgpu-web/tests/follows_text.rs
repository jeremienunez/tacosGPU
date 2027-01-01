//! Scenario W142 of features/worker.feature: on the processor a text takes its places as it goes
//! on, on a small model written in memory.
//!
//! For this test program alone, an allocator in front of the one of the system notes the largest
//! request of the thread, and refuses those past a number of bytes: a machine without more room.
//! It is the only `unsafe` code of this file.
#[path = "support/small.rs"]
mod small;

use small::{continued, Small};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use tacosgpu_core::{
    GenerationStep, Gguf, GgufLimits, Greedy, ModelWeights, SessionLayout, SessionRows,
};
use tacosgpu_web::{Failure, Stop};

/// The context of these texts, which is the length that the file declares.
const CONTEXT: usize = 64;

thread_local! {
    /// The largest request of this thread, those granted of at least `ROW` bytes, and the bytes
    /// past which a request is refused.
    static LARGEST: Cell<usize> = const { Cell::new(0) };
    static ROW: Cell<usize> = const { Cell::new(usize::MAX) };
    static TAKEN: Cell<usize> = const { Cell::new(0) };
    static MOST: Cell<usize> = const { Cell::new(usize::MAX) };
}

struct Bounded;

fn granted(bytes: usize) -> bool {
    // A thread that ends has no cell left: its requests pass.
    let _ = LARGEST.try_with(|largest| largest.set(largest.get().max(bytes)));
    let granted = MOST.try_with(|most| bytes <= most.get()).unwrap_or(true);
    if granted && ROW.try_with(|row| bytes >= row.get()).unwrap_or(false) {
        let _ = TAKEN.try_with(|taken| taken.set(taken.get() + 1));
    }
    granted
}

// SAFETY: a request goes to the allocator of the system as it came, and its answer comes back as
// it is, or the answer is the null pointer by which an allocator refuses.
unsafe impl GlobalAlloc for Bounded {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !granted(layout.size()) {
            return std::ptr::null_mut();
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Bounded = Bounded;

/// What some work gives, and the largest row that it asked for.
fn largest<T>(work: impl FnOnce() -> T) -> (usize, T) {
    LARGEST.set(0);
    let found = work();
    (LARGEST.get(), found)
}

/// A text of this many tokens: each letter is one.
fn letters(count: usize) -> String {
    ('a'..='z').cycle().take(count).collect()
}

/// The tokens that the core gives after each prompt when every place of the context is taken first.
fn witness(bytes: &[u8], prompt: &str) -> Vec<u32> {
    let limits = GgufLimits::default();
    let mut places = vec![0; Gguf::places(bytes, &limits).unwrap()];
    let gguf = Gguf::parse(bytes, &limits, &mut places).unwrap();
    let weights = ModelWeights::read(&gguf).unwrap();
    let layout = SessionLayout::new(&weights.configuration(), CONTEXT).unwrap();
    let mut arena = vec![0.0; layout.values()];
    let SessionRows { cache, state, work, scores } = layout.split(&mut arena).unwrap();
    let ids: Vec<u32> = prompt.bytes().map(u32::from).collect();
    let mut text = Greedy::new(&weights, &ids, 599, CONTEXT, cache, state, work).unwrap();
    let mut given = Vec::new();
    while let GenerationStep::Token(id) = text.step(work, scores).unwrap() {
        given.push(id);
    }
    given
}

#[test]
fn bdd_w142_processor_follows_the_text() {
    // Étant donné un fichier qui déclare un contexte, et le processeur
    let small = Small::new().declaring(CONTEXT as u32);
    let (bytes, model) = (small.bytes(), small.admitted().unwrap());
    let room = |tokens: usize| {
        let limits = GgufLimits::default();
        let mut places = vec![0; Gguf::places(&bytes, &limits).unwrap()];
        let gguf = Gguf::parse(&bytes, &limits, &mut places).unwrap();
        let configuration = ModelWeights::read(&gguf).unwrap().configuration();
        SessionLayout::new(&configuration, tokens).unwrap().bytes()
    };
    // Quand j'ouvre le modèle, puis que je demande des textes courts et longs
    // Alors l'ouverture ne prend la place d'aucun token, et le contexte est celui demandé
    let (taken, rows) = largest(|| model.rows(CONTEXT, None));
    let mut rows = rows.unwrap();
    assert_eq!(rows.context(), CONTEXT);
    assert!(taken < room(1), "{taken} bytes at the opening");
    // Et un texte prend au plus deux fois ses places
    for (prompt, quota) in [(1, 1), (1, 4), (12, 2)] {
        let (taken, _) = largest(|| continued(&mut rows, &letters(prompt), quota));
        assert!(taken <= room(2 * (prompt + quota)), "{taken} bytes for {prompt} and {quota}");
    }
    // Et des places pleines sont doublées, et non prises une à une
    ROW.set(room(1));
    let (_, ids, _) = continued(&mut model.rows(CONTEXT, None).unwrap(), "a", usize::MAX);
    assert_eq!(ids.len(), CONTEXT - 1);
    let taken = TAKEN.replace(0);
    assert!(taken <= CONTEXT.ilog2() as usize + 1, "{taken} rows for {CONTEXT} tokens");
    // Et chaque token est celui d'une session qui a pris toutes ses places d'abord
    let alone = witness(&bytes, &letters(20));
    for prompt in [1, 50, CONTEXT, 3] {
        let whole = witness(&bytes, &letters(prompt));
        assert_eq!(whole.len(), CONTEXT - prompt);
        let (stop, ids, _) = continued(&mut rows, &letters(prompt), usize::MAX);
        assert_eq!((stop, ids), (Ok(Stop::Context), whole), "{prompt}");
    }
    // Et quand la machine n'a plus de place, la réponse le dit et garde ce qui précède : toutes les
    // places que la machine avait ont servi
    let mut rows = model.rows(CONTEXT, None).unwrap();
    for most in [21, 40, 47] {
        MOST.set(room(most));
        TAKEN.set(0);
        let (stop, ids, _) = continued(&mut rows, &letters(20), usize::MAX);
        MOST.set(usize::MAX);
        // What is over is halved at each refusal: from 21 places to 40, four rows and not nineteen.
        let taken = TAKEN.get();
        assert!(taken <= CONTEXT.ilog2() as usize, "{taken} rows for {most} tokens");
        assert_eq!((stop, &ids[..]), (Ok(Stop::Memory), &alone[..most - 20]), "{most}");
    }
    // Et un prompt sans place est refusé, puis le modèle répond encore
    MOST.set(room(40));
    let refused = continued(&mut rows, &letters(48), 1);
    let (stop, ids, _) = continued(&mut rows, &letters(20), 5);
    MOST.set(usize::MAX);
    assert_eq!(refused, (Err(Failure::InsufficientMemory), vec![], String::new()));
    assert_eq!((stop, &ids[..]), (Ok(Stop::Limit), &alone[..5]));
    let (stop, ids, _) = continued(&mut rows, &letters(20), usize::MAX);
    assert_eq!((stop, ids), (Ok(Stop::Context), alone));
}
