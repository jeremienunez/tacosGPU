//! The page of the module: the file that it gives, and what it hears.
use crate::file::File;
#[cfg(not(feature = "webgpu"))]
use crate::{account, served::Listener, Refusal};

#[link(wasm_import_module = "env")]
extern "C" {
    fn prefill(tokens: usize);
    fn fragment(id: i32, offset: *const u8, size: usize);
    fn read(start: u64, offset: *mut u8, size: usize) -> usize;
    #[cfg(not(feature = "webgpu"))]
    fn refused(offset: *const u8, size: usize);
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
        unsafe { read(start, row.as_mut_ptr(), row.len()) }
    }
}

pub(crate) fn start(tokens: usize) {
    // SAFETY: the matching import receives only a validated token count
    // and posts a notification without entering WASM again.
    unsafe { prefill(tokens) }
}

pub(super) fn emit(id: Option<u32>, piece: &str) {
    // SAFETY: the matching import reads exactly this live UTF-8 slice during the
    // synchronous call. It does not write, retain pointers or reenter WASM.
    unsafe { fragment(id.map_or(-1, |n| n as i32), piece.as_ptr(), piece.len()) }
}

/// The page, while it hears an answer. It ends the worker when it wants no more of one.
#[cfg(not(feature = "webgpu"))]
pub(super) struct Page;

#[cfg(not(feature = "webgpu"))]
impl Listener for Page {
    fn prefill(&self, tokens: usize) {
        start(tokens);
    }

    fn fragment(&self, token: Option<u32>, text: &str) {
        emit(token, text);
    }

    fn cancelled(&self) -> bool {
        false
    }
}

/// Say to the page why nothing comes of what it asked.
#[cfg(not(feature = "webgpu"))]
pub(super) fn refuse(refusal: &Refusal) {
    let told = account::refused(refusal);
    // SAFETY: the matching import reads exactly this live UTF-8 slice during the
    // synchronous call. It does not write, retain pointers or reenter WASM.
    unsafe { refused(told.as_ptr(), told.len()) }
}
