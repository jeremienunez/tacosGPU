//! Scenario S07 of features/session.feature: a text goes through every block
//! and its scores are written without asking the system for memory.
//!
//! The crate cannot ask for any: it is built without the standard library
//! and without an allocator. This file shows it at work. For this test
//! program alone, it puts a counter in front of the allocator of the
//! system, as tests/pieces_allocation.rs does. The counter is the only
//! `unsafe` code of this file: it passes each request on unchanged, and
//! counts those of the thread that asks.
#[path = "support/session_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;

use support::{expected, text, ModelFile};
use tacosgpu_core::{Error, Gguf, GgufLimits, KvCache, ModelWeights};

thread_local! {
    /// How many times this thread asked for memory, or for more of it.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

fn count() {
    // A thread that ends has no counter left: its requests are not counted.
    let _ = ASKED.try_with(|asked| asked.set(asked.get() + 1));
}

// SAFETY: each request goes to the allocator of the system as it came, and
// its answer comes back as it is; the counter touches no memory of theirs.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        unsafe { System.realloc(pointer, layout, size) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// What some work gives, and how many times this thread asked for memory
/// while it ran.
fn asked_during<T>(work: impl FnOnce() -> T) -> (usize, T) {
    let before = ASKED.with(Cell::get);
    let found = work();
    (ASKED.with(Cell::get) - before, found)
}

#[test]
fn bdd_s07_nothing_allocated() {
    // Étant donné les octets du fichier du petit modèle, les quatre tokens du premier texte, les rangées prêtées pour un cache de quatre tokens, et un compteur des demandes de mémoire du test
    let file = ModelFile::small().bytes();
    let tokens = text("a");
    let wanted = expected("a", 2);
    assert_eq!((tokens.len(), wanted.len()), (4, 4));
    let mut places = [0_usize; 64];
    // The row of a cache of four tokens, the state, the working row of four
    // visible tokens and the scores: the lengths that S03 and the block hold.
    let (mut row, mut state) = (vec![f32::NAN; 4 * 512], vec![f32::NAN; 256]);
    let (mut working, mut scores) = (vec![f32::NAN; 2_688 + 4], [f32::NAN; 5]);
    let mut found = [[0_u32; 5]; 4];
    let (asked, vector) = asked_during(|| black_box(vec![0_u8; 64]));
    assert_eq!((asked, vector.len()), (1, 64));

    // Quand je lis les poids, que je coupe le cache, que chaque token avance et que ses scores sont écrits
    let (asked, done) = asked_during(|| {
        let gguf = Gguf::parse(black_box(&file), &GgufLimits::default(), &mut places).ok()?;
        let weights = ModelWeights::read(&gguf).ok()?;
        let configuration = weights.configuration();
        if (row.len(), working.len())
            != (configuration.cache_len(4).ok()?, configuration.block_working_len(4).ok()?)
        {
            return None;
        }
        let mut cache = KvCache::new(&configuration, &mut row).ok()?;
        for (&token, words) in tokens.iter().zip(&mut found) {
            weights.advance(black_box(token), &mut cache, &mut state, &mut working).ok()?;
            weights.write_scores(&state, &mut working, &mut scores).ok()?;
            *words = scores.map(f32::to_bits);
        }
        // Et qu'un cinquième token est refusé parce que le cache est plein
        let fifth = weights.advance(tokens[0], &mut cache, &mut state, &mut working);
        Some((cache.tokens(), fifth))
    });

    // Alors le compteur, qui voit la demande d'un vecteur, n'en voit aucune
    assert_eq!(asked, 0);
    assert_eq!(done, Some((4, Err(Error::ContextFull { context: 4 }))));

    // Et les scores de chaque token sont ceux du relevé, mot pour mot
    for (words, token) in found.iter().zip(&wanted) {
        assert_eq!(words[..], token.scores[..]);
    }
}

#[test]
fn bdd_s11_greedy_allocation() {
    use tacosgpu_core::GenerationStep::{Eos, Token};
    use tacosgpu_core::Greedy;

    let bytes = ModelFile::small().bytes();
    let mut index = [0; 64];
    let gguf = Gguf::parse(&bytes, &GgufLimits::default(), &mut index).unwrap();
    let weights = ModelWeights::read(&gguf).unwrap();
    let (mut row, mut state) = (vec![0.0; 3 * 512], [0.0; 256]);
    let (mut work, mut scores) = ([0.0; 2691], [0.0; 5]);
    let (asked, control) = asked_during(|| black_box(vec![0_u8; 64]));
    assert_eq!((asked, control.len()), (1, 64));
    let (asked, result) = asked_during(|| {
        let mut s = Greedy::new(&weights, black_box(&[1]), 1, 3, &mut row, &mut state, &mut work)?;
        let mut next = || s.step(&mut work, &mut scores);
        Ok::<_, Error>([next()?, next()?, next()?, next()?])
    });
    assert_eq!((asked, result), (0, Ok([Token(2), Token(3), Eos, Eos])));
}
