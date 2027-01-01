//! The page of the module: the file that it gives, and what it hears.
use crate::file::File;
use crate::{account, served::Listener, Refusal};
use tacosgpu_core::{ReplyPart, ReplyPiece};

mod import {
    #[link(wasm_import_module = "env")]
    extern "C" {
        pub(super) fn prefill(tokens: usize);
        pub(super) fn fragment(id: i32, offset: *const u8, size: usize, thinking: bool);
        pub(super) fn read(start: u64, offset: *mut u8, size: usize) -> usize;
        pub(super) fn refused(offset: *const u8, size: usize);
        pub(super) fn ended(offset: *const u8, size: usize);
        pub(super) fn cancelled() -> bool;
    }
}

/// The file of the page, by its length.
pub(super) struct Given(pub(super) u64);

impl File for Given {
    fn size(&self) -> u64 {
        self.0
    }

    fn read(&self, start: u64, row: &mut [u8]) -> usize {
        // SAFETY: the matching import writes at most `size` bytes in this live row
        // during the synchronous call, and says how many. It does not retain the
        // pointer or reenter WASM.
        unsafe { import::read(start, row.as_mut_ptr(), row.len()) }
    }
}

/// The page, while it hears an answer.
pub(super) struct Page;

impl Listener for Page {
    fn prefill(&self, tokens: usize) {
        // SAFETY: the matching import receives only a validated token count
        // and posts a notification without entering WASM again.
        unsafe { import::prefill(tokens) }
    }

    fn fragment(&self, token: Option<u32>, ReplyPiece { part, text }: ReplyPiece<'_>) {
        let (id, thinking) = (token.map_or(-1, |n| n as i32), part == ReplyPart::Thinking);
        // SAFETY: the matching import reads exactly this live UTF-8 slice during the
        // synchronous call. It does not write, retain pointers or reenter WASM.
        unsafe { import::fragment(id, text.as_ptr(), text.len(), thinking) }
    }

    /// The page says so while the module waits for a card. Nothing reaches a module that
    /// computes by itself: its page ends the worker.
    fn cancelled(&self) -> bool {
        // SAFETY: nothing is lent.
        unsafe { import::cancelled() }
    }
}

/// Say to the page why nothing comes of what it asked.
pub(super) fn refuse(refusal: &Refusal) {
    let told = account::refused(refusal);
    // SAFETY: the matching import reads exactly this live UTF-8 slice during the
    // synchronous call. It does not write, retain pointers or reenter WASM.
    unsafe { import::refused(told.as_ptr(), told.len()) }
}

/// Say to the page what held for a request that ended, and how.
pub(super) fn ended(told: &str) {
    // SAFETY: as for a refusal: this live UTF-8 slice is read during the call, and not kept.
    unsafe { import::ended(told.as_ptr(), told.len()) }
}
