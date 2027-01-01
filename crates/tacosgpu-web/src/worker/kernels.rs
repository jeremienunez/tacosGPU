//! The exports of the 1.7B on WebGPU: its kernels hold one context, and one call answers every
//! request.
use super::page::{emit, Given};
use crate::{device, resident, row, Bonsai, Failure};
use std::cell::RefCell;

#[derive(Default)]
struct Worker {
    model: Option<Bonsai>,
    input: Vec<u8>,
}

thread_local! {
    static WORKER: RefCell<Worker> = RefCell::default();
}

/// The length of context that the file declares. 0 before the file is loaded.
#[no_mangle]
pub extern "C" fn declared_context() -> usize {
    WORKER.with(|w| {
        let w = w.borrow();
        w.model.as_ref().and_then(|model| model.declared_context().ok()).unwrap_or(0)
    })
}

/// Bytes that one request may send: none before the file is loaded.
#[no_mangle]
pub extern "C" fn request_bytes() -> usize {
    WORKER.with(|w| w.borrow().input.len())
}

/// The device serves the context of its kernels: 0 for that one, or why any
/// other is refused. Asked before the device is prepared when a context is
/// given, and once the file is loaded when it is the one that it declares.
#[no_mangle]
pub extern "C" fn choose_context(context: usize) -> u32 {
    resident::admit(context).map_or_else(|error| error as u32, |()| 0)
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
        // The device holds the request row of its kernels.
        let taken =
            Bonsai::open(&Given(size)).and_then(|model| Ok((model, row(resident::REQUEST_BYTES)?)));
        match taken {
            Ok((model, input)) => {
                *w = Worker { model: Some(model), input };
                0
            }
            Err(error) => error as u32,
        }
    })
}

#[no_mangle]
pub extern "C" fn serve() -> u32 {
    WORKER.with(|w| {
        let Worker { model, input } = &mut *w.borrow_mut();
        let Some(model) = model else { return Failure::InvalidModel as u32 };
        match device::serve(model, input, emit) {
            Ok(()) => 0,
            Err(error) => error as u32,
        }
    })
}
