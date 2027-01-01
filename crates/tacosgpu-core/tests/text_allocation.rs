//! Scenario X09 of features/text.feature: a conversation is written, a text
//! joined and a text given back without asking the system for memory.
//!
//! The crate cannot ask for any: it is built without the standard library
//! and without an allocator. This file shows it at work. For this test
//! program alone, it puts a counter in front of the allocator of the
//! system, as tests/pieces_allocation.rs does. The counter is the only
//! `unsafe` code of this file: it passes each request on unchanged, and
//! counts those of the thread that asks.
#[path = "support/conversation_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;

use support::{named, recorded, Vocabulary, FILL, ROWS, SMALL, TEMPLATE, VOCABULARY};
use tacosgpu_core::{
    Conversation, ConversationRefusal, Gguf, GgufLimits, JoinedText, Message, Role,
};
use tacosgpu_core::{TextOut, TextRefusal, Tokenizer};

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
fn bdd_x09_nothing_allocated() {
    // Étant donné les octets du fichier du petit vocabulaire, les rangées prêtées, et un compteur des demandes de mémoire du test
    let file = Vocabulary::read(VOCABULARY).bytes();
    let talks = recorded(SMALL);
    let wanted = named(&talks, "one-question");
    let mut places = [0_usize; 16];
    let (mut index, mut building) = (vec![FILL; ROWS.index], vec![FILL; ROWS.building]);
    // The working row of the word `assistant`, the 21 tokens of the
    // conversation, the bytes of the longest marker, and the 74 bytes of the
    // text that the template writes.
    let (mut working, mut tokens) = ([FILL; 63], [FILL; 21]);
    let (mut question, mut of_token, mut back) = ([0xA5_u8; 5], [0xA5_u8; 16], [0xA5_u8; 74]);
    let (asked, vector) = asked_during(|| black_box(vec![0_u8; 64]));
    assert_eq!((asked, vector.len()), (1, 64));

    // Quand je lis le vocabulaire, que j'écris une conversation dont la question arrive en deux morceaux, et que les octets de ses tokens redonnent un texte
    let (asked, done) = asked_during(|| {
        let gguf = Gguf::parse(black_box(&file), &GgufLimits::default(), &mut places).ok()?;
        let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building).ok()?;
        let mut joined = JoinedText::new(&mut question);
        joined.push(black_box(b"Hel")).ok()?;
        joined.push(black_box(b"lo")).ok()?;
        let messages = [Message::new(Role::User, joined.text().ok()?)];
        let count = TEMPLATE
            .write(&tokenizer, &Conversation::new(&messages), &mut working, &mut [])
            .ok()?;
        let written = TEMPLATE
            .write(&tokenizer, &Conversation::new(&messages), &mut working, &mut tokens)
            .ok()?;
        let mut out = TextOut::new();
        let mut length = 0;
        for &token in tokens.get(..written)? {
            let bytes = tokenizer.token_bytes(token, &mut of_token).ok()?;
            length += out.push(of_token.get(..bytes)?, back.get_mut(length..)?).ok()?.len();
        }
        // Three refusals: a conversation, a part and a text out.
        let none =
            TEMPLATE.write(&tokenizer, &Conversation::new(&[]), &mut working, &mut tokens).err()?;
        let too_long = joined.push(black_box(b"!")).err()?;
        let no_row = out.push(black_box(b"!"), &mut []).err()?;
        Some((count, written, length, out.end().len(), none, too_long, no_row))
    });

    // Alors le compteur, qui voit la demande d'un vecteur, n'en voit aucune
    assert_eq!(asked, 0);
    let refusals = (
        ConversationRefusal::NoMessage,
        TextRefusal::RowTooShort { bytes: 6 },
        TextRefusal::RowTooShort { bytes: 1 },
    );
    assert_eq!(done, Some((21, 21, 74, 0, refusals.0, refusals.1, refusals.2)));

    // Et les tokens sont ceux du relevé, et le texte redonné est celui que le gabarit a écrit
    assert_eq!(Some(tokens.to_vec()), wanted.text);
    assert_eq!(back.to_vec(), wanted.written());
    assert_eq!(question, *b"Hello");
}
