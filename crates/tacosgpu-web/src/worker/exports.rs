//! The exports of a module. The page calls one at a time: it lays the settings of a model in
//! the row that the module lends and has them taken, gives the file, then lays each request in
//! that row and has it answered.
//!
//! Each gives one word: an end, or the kind of a refusal, whose reason the page has just heard.
//! On a graphics card `load` and the requests suspend the module while they wait for the card:
//! the page enters it again only once they have answered.
use super::page::{ended, refuse, Given, Page};
use crate::prompt::Input;
use crate::served::{Asked, Served};
use crate::{Failure, Refusal};
use std::cell::RefCell;

/// What computes the tokens of this module.
#[cfg(not(feature = "webgpu"))]
type Model = crate::processor::Processor;
#[cfg(feature = "webgpu")]
type Model = crate::card::Graphics<crate::card::Found>;

#[derive(Default)]
struct Worker {
    model: Model,
    /// What the page writes: the settings of a model, or a request.
    input: Vec<u8>,
}

thread_local! {
    static WORKER: RefCell<Worker> = RefCell::default();
}

/// What the page wrote in the row lent, or a refusal when it says more than it asked room for.
fn written(row: &[u8], bytes: usize) -> Result<&[u8], Refusal> {
    row.get(..bytes).ok_or_else(|| Failure::InvalidPrompt.into())
}

/// The word of `act`. When it is a refusal, the page hears the reason first.
fn word(act: impl FnOnce(&mut Worker) -> Result<u32, Refusal>) -> u32 {
    WORKER.with(|worker| {
        act(&mut worker.borrow_mut()).unwrap_or_else(|refusal| {
            refuse(&refusal);
            refusal.code as u32
        })
    })
}

/// A request of the page. The largest quota means that it gives none.
fn ask(input: Input, bytes: usize, quota: u64) -> u32 {
    let quota = (quota != u64::MAX).then_some(quota);
    word(|worker| {
        let asked = Asked { input, bytes: written(&worker.input, bytes)?, quota };
        let end = worker.model.answer(&asked, &Page);
        // What held for the model goes with each result, whatever the end.
        if let Some(account) = worker.model.account() {
            ended(&account.ended(&asked, &end));
        }
        Ok(end? as u32)
    })
}

/// Lend a row of `bytes` bytes for what the page writes next: its place, or 0 when the machine
/// has no room for it.
#[no_mangle]
pub extern "C" fn prompt_buffer(bytes: usize) -> usize {
    WORKER.with(|worker| {
        let input = &mut worker.borrow_mut().input;
        input.clear();
        if input.try_reserve_exact(bytes).is_err() {
            return 0;
        }
        input.resize(bytes, 0);
        input.as_mut_ptr() as usize
    })
}

/// Whether this module serves a published file of `size` bytes.
#[no_mangle]
pub extern "C" fn takes(size: u64) -> bool {
    WORKER.with(|worker| worker.borrow().model.takes(size))
}

/// Take the settings of the model, lines `name=value` in the row lent. 0, or a refusal.
#[no_mangle]
pub extern "C" fn choose(bytes: usize) -> u32 {
    word(|worker| worker.model.choose(written(&worker.input, bytes)?).map(|()| 0))
}

/// Read the model file, of `size` bytes, once, and take the memory of its context. 0, or a
/// refusal: there is no model before the last byte came and the SHA-256 was the published one.
#[no_mangle]
pub extern "C" fn load(size: u64) -> u32 {
    word(|Worker { model, input }| {
        model.load(&Given(size))?;
        *input = model.row();
        Ok(0)
    })
}

/// The length of context that the file declares. 0 before the file is loaded.
#[no_mangle]
pub extern "C" fn declared_context() -> usize {
    WORKER.with(|worker| worker.borrow().model.declared_context()).unwrap_or(0) as usize
}

/// Whether the answers of a conversation may think first. Not before the file is loaded.
#[no_mangle]
pub extern "C" fn thinks() -> bool {
    WORKER.with(|worker| worker.borrow().model.thinks())
}

/// Bytes that one request may have: none before there is a model.
#[no_mangle]
pub extern "C" fn request_bytes() -> usize {
    WORKER.with(|worker| worker.borrow().model.request_bytes())
}

/// Continue the UTF-8 text in the row lent.
#[no_mangle]
pub extern "C" fn generate(bytes: usize, quota: u64) -> u32 {
    ask(Input::Text, bytes, quota)
}

/// Answer the conversation whose records are in the row lent. `think` is 0 when the page does not
/// choose whether the model thinks first, 1 when it asks for it and 2 when it refuses it.
#[no_mangle]
pub extern "C" fn chat(bytes: usize, quota: u64, think: u32) -> u32 {
    let think = (think != 0).then_some(think == 1);
    ask(Input::Chat(think), bytes, quota)
}

/// Continue the tokens whose numbers are in the row lent.
#[no_mangle]
pub extern "C" fn ids(bytes: usize, quota: u64) -> u32 {
    ask(Input::Ids, bytes, quota)
}
