//! Private WASM ABI for web/worker.mjs. Only one owner and no shared memory.
//! JS supplies lengths, never addresses. It writes the pieces of the file, and
//! nothing else, in the rows that the module lends it while it reads.
#![allow(unsafe_code)] // Export names and the synchronous host imports only.

use super::file::File;
use super::{row, Bonsai, Failure};
use std::cell::RefCell;

#[derive(Default)]
struct Worker {
    model: Option<Bonsai>,
    #[cfg(not(feature = "webgpu"))]
    rows: Option<super::Rows>,
    input: Vec<u8>,
}

thread_local! {
    static WORKER: RefCell<Worker> = RefCell::new(Worker::default());
}

#[link(wasm_import_module = "env")]
extern "C" {
    fn prefill(tokens: usize);
    fn fragment(id: i32, offset: *const u8, size: usize);
    fn read(start: u64, offset: *mut u8, size: usize) -> usize;
}

/// The file of the page, by its length.
struct Given(u64);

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

pub(super) fn start(tokens: usize) {
    // SAFETY: the matching import receives only a validated token count
    // and posts a notification without entering WASM again.
    unsafe { prefill(tokens) }
}

fn emit(id: Option<u32>, piece: &str) {
    // SAFETY: the matching import reads exactly this live UTF-8 slice during the
    // synchronous call. It does not write, retain pointers or reenter WASM.
    unsafe { fragment(id.map_or(-1, |n| n as i32), piece.as_ptr(), piece.len()) }
}

#[no_mangle]
pub extern "C" fn simd() -> bool {
    cfg!(target_feature = "simd128")
}

/// The length of context that the file declares: the context of a module that
/// is given none. 0 before the file is loaded.
#[no_mangle]
pub extern "C" fn declared_context() -> usize {
    WORKER.with(|w| {
        let w = w.borrow();
        w.model.as_ref().and_then(|model| model.declared_context().ok()).unwrap_or(0)
    })
}

/// Take the rows of the context of this module, once, after the file is
/// loaded. 0, or why the context is refused: nothing smaller is taken.
#[cfg(not(feature = "webgpu"))]
#[no_mangle]
pub extern "C" fn choose_context(context: usize) -> u32 {
    WORKER.with(|w| {
        let mut w = w.borrow_mut();
        let Worker { model: Some(model), rows: rows @ None, input, .. } = &mut *w else {
            return Failure::InvalidModel as u32;
        };
        // The row of a request is counted from the context too: it is taken with it.
        let taken = model.rows(context, None).and_then(|taken| {
            let request = row(taken.request_bytes())?;
            Ok((taken, request))
        });
        match taken {
            Ok((taken, request)) => {
                (*rows, *input) = (Some(taken), request);
                0
            }
            Err(error) => error as u32,
        }
    })
}

/// Bytes that one request may send: none before the context is chosen.
#[no_mangle]
pub extern "C" fn request_bytes() -> usize {
    WORKER.with(|w| w.borrow().input.len())
}

/// The device serves the context of its kernels: 0 for that one, or why any
/// other is refused. Asked before the device is prepared when a context is
/// given, and once the file is loaded when it is the one that it declares.
#[cfg(feature = "webgpu")]
#[no_mangle]
pub extern "C" fn choose_context(context: usize) -> u32 {
    super::resident::admit(context).map_or_else(|error| error as u32, |()| 0)
}

/// What the device answers for `context`, from the same rule: 0 when its kernels
/// hold it. The host asks before this module stands in for a device that was
/// asked by name and could not serve, whatever kept it away.
#[cfg(not(feature = "webgpu"))]
#[no_mangle]
pub extern "C" fn device_admits(context: usize) -> u32 {
    super::resident::admit(context).map_or_else(|error| error as u32, |()| 0)
}

/// Read the model file, of `size` bytes, once. 0, or why it is refused: there is
/// no model before its last byte came and its SHA-256 was the published one.
#[no_mangle]
pub extern "C" fn load(size: u64) -> u32 {
    WORKER.with(|w| {
        let mut w = w.borrow_mut();
        if w.model.is_some() {
            return Failure::InvalidModel as u32;
        }
        let model = match Bonsai::open(&Given(size)) {
            Ok(model) => model,
            Err(error) => return error as u32,
        };
        // The device holds the request row of its kernels. The processor takes
        // its own with the context, when one is chosen.
        #[cfg(feature = "webgpu")]
        match row(super::resident::REQUEST_BYTES) {
            Ok(input) => w.input = input,
            Err(error) => return error as u32,
        }
        w.model = Some(model);
        0
    })
}

#[cfg(feature = "webgpu")]
#[no_mangle]
pub extern "C" fn serve() -> u32 {
    WORKER.with(|w| {
        let mut w = w.borrow_mut();
        let Worker { model, input, .. } = &mut *w;
        let Some(model) = model else { return Failure::InvalidModel as u32 };
        match super::device::serve(model, input, emit) {
            Ok(()) => 0,
            Err(error) => error as u32,
        }
    })
}

#[cfg(not(feature = "webgpu"))]
#[no_mangle]
pub extern "C" fn prompt_buffer(bytes: usize) -> usize {
    WORKER.with(|w| {
        let mut w = w.borrow_mut();
        if w.model.is_none() || !(1..=w.input.len()).contains(&bytes) {
            return 0;
        }
        w.input.as_mut_ptr() as usize
    })
}

#[cfg(not(feature = "webgpu"))]
fn run(bytes: usize, input: super::prompt::Input, limit: usize) -> u32 {
    WORKER.with(|w| {
        let mut w = w.borrow_mut();
        let Worker { model: Some(model), rows: Some(rows), input: request, .. } = &mut *w else {
            return Failure::InvalidModel as u32;
        };
        let Some(request) = request.get(..bytes) else { return Failure::InvalidPrompt as u32 };
        match model.run(rows, request, input, limit, emit) {
            Ok(stop) => stop as u32,
            Err(error) => error as u32,
        }
    })
}

/// Continue the UTF-8 text in the prompt buffer.
#[cfg(not(feature = "webgpu"))]
#[no_mangle]
pub extern "C" fn generate(bytes: usize, limit: usize) -> u32 {
    run(bytes, super::prompt::Input::Text, limit)
}

/// Answer the conversation whose records are in the prompt buffer.
#[cfg(not(feature = "webgpu"))]
#[no_mangle]
pub extern "C" fn chat(bytes: usize, limit: usize) -> u32 {
    run(bytes, super::prompt::Input::Chat, limit)
}
