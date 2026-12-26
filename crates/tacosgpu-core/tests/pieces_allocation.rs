//! Scenario D10 of features/tokenizer.feature: the tokenizer asks the system
//! for no memory.
//!
//! The crate cannot ask for any: it is built without the standard library
//! and without an allocator. This file shows it at work. For this test
//! program alone, it puts a counter in front of the allocator of the
//! system. The counter is the only `unsafe` code of the tests: it passes
//! each request on unchanged, and counts those of the thread that asks.
#[path = "support/piece_record.rs"]
#[allow(dead_code)]
mod record;
#[path = "support/vocabulary_record.rs"]
#[allow(dead_code)]
mod support;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;

use record::cuts;
use support::{recorded, Vocabulary, SMALL_TOKENS};
use tacosgpu_core::{text_pieces, Gguf, GgufLimits, Markers, Tokenizer};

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
fn bdd_d10_no_memory_asked() {
    // Étant donné les 52 textes du relevé des morceaux, le petit vocabulaire, et un compteur des demandes de mémoire du test
    let cuts = cuts();
    let file = Vocabulary::small().bytes();
    let texts = recorded(SMALL_TOKENS);
    let sentence = texts
        .iter()
        .find(|text| text.name == "sentence" && text.markers == Markers::AsTokens)
        .unwrap();
    let mut places = [0_usize; 16];
    let (mut index, mut building) = (vec![0_u32; 803], vec![0_u32; 1024]);
    let (mut working, mut tokens) = (vec![0_u32; 7 * 47], vec![0_u32; 47]);
    let mut bytes = [0_u8; 16];
    let (asked, vector) = asked_during(|| black_box(vec![0_u8; 64]));
    assert_eq!((asked, vector.len()), (1, 64));

    // Quand je découpe chaque texte en morceaux
    let (asked, found) = asked_during(|| {
        let pieces = cuts.iter().flat_map(|cut| text_pieces(black_box(&cut.text)));
        pieces.fold((0, 0), |(count, bytes), piece| (count + 1, bytes + piece.len()))
    });

    // Alors le compteur, qui voit la demande d'un vecteur, n'en voit aucune pendant le découpage des 205 morceaux
    let length: usize = cuts.iter().map(|cut| cut.text.len()).sum();
    assert_eq!((asked, found), (0, (205, length)));

    // Et il n'en voit aucune non plus pour lire le vocabulaire dans les rangées prêtées, découper la phrase du relevé en tokens et redonner leurs octets
    let (asked, found) = asked_during(|| {
        let gguf = Gguf::parse(black_box(&file), &GgufLimits::default(), &mut places).ok()?;
        let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building).ok()?;
        let count =
            tokenizer.encode(&sentence.text, Markers::AsTokens, &mut working, &mut tokens).ok()?;
        let mut length = 0;
        for &token in tokens.get(..count)? {
            length += tokenizer.token_bytes(token, &mut bytes).ok()?;
        }
        Some((tokens.get(..count)? == sentence.tokens, length))
    });
    assert_eq!((asked, found), (0, Some((true, 47))));
}
