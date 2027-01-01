//! The imports that drive the card of a browser. web/gpu/card.mjs answers them.
//!
//! Those that wait for the card suspend the module, which is not entered again meanwhile: its
//! rows stay where they are.
#![allow(unsafe_code)] // Imports only: each is lent live rows, and keeps none after its call.
use tacosgpu_gpu::CardFault;

#[link(wasm_import_module = "card")]
extern "C" {
    fn limit(name: *const u8, size: usize) -> f64;
    fn has(name: *const u8, size: usize) -> bool;
    fn speaks(name: *const u8, size: usize) -> bool;
    fn open(demand: *const u8, size: usize) -> u32;
    fn take(demand: *const u8, size: usize) -> u32;
    fn write(buffer: u32, at: u64, bytes: *const u8, size: usize);
    fn clear(buffers: *const u32, count: usize);
    fn copy(from: u32, into: u32, size: u64);
    fn give_back(buffer: u32);
    fn settle() -> u32;
    fn compile(demand: *const u8, size: usize) -> u32;
    fn ready(demand: *const u8, size: usize) -> u32;
    fn forget();
    fn submit(lists: *const u32, count: usize, parts: *const u64, words: usize, into: u32);
    fn read(from: u32, words: *mut u32, count: usize) -> u32;
    fn says(text: *mut u8, room: usize) -> usize;
    fn close();
}

/// What a demand that waits answers. From `NO_ROOM` on, the card has no room for the buffer at
/// the place that is added to it.
const DONE: u32 = 0;
const LOST: u32 = 1;
const REFUSED: u32 = 2;
const NO_ROOM: u32 = 3;
/// The bytes of a reason that are kept: the first sentence of a driver says the most.
const REASON: usize = 1024;

fn answered(status: u32) -> Result<(), CardFault> {
    match status {
        DONE => Ok(()),
        LOST => Err(CardFault::Lost),
        REFUSED => Err(CardFault::Refused(reason())),
        place => Err(CardFault::Memory((place - NO_ROOM) as usize)),
    }
}

fn reason() -> String {
    let mut row = vec![0; REASON];
    // SAFETY: the import writes at most `row.len()` bytes of UTF-8 there, and says how many.
    let size = unsafe { says(row.as_mut_ptr(), row.len()) };
    row.truncate(size);
    String::from_utf8_lossy(&row).into_owned()
}

/// A limit of the card that was found, by its name in WebGPU.
pub fn offered(name: &str) -> Option<u64> {
    // SAFETY: the import reads this live text during its call.
    let value = unsafe { limit(name.as_ptr(), name.len()) };
    (value >= 0.0).then_some(value as u64)
}

/// Whether the card that was found has this function, by its name in WebGPU.
pub fn offers(feature: &str) -> bool {
    // SAFETY: the import reads this live text during its call.
    unsafe { has(feature.as_ptr(), feature.len()) }
}

/// Whether the language of the shaders has this, by its name in WebGPU.
pub fn spoken(feature: &str) -> bool {
    // SAFETY: the import reads this live text during its call.
    unsafe { speaks(feature.as_ptr(), feature.len()) }
}

/// Open the card that was found.
pub fn open_card(demand: &str) -> Result<(), CardFault> {
    // SAFETY: the import reads this text before it suspends.
    answered(unsafe { open(demand.as_ptr(), demand.len()) })
}

/// Take buffers. They are numbered one after the other, from the first that was ever taken.
pub fn take_buffers(demand: &str) -> Result<(), CardFault> {
    // SAFETY: the import reads this text before it suspends.
    answered(unsafe { take(demand.as_ptr(), demand.len()) })
}

/// Write in a buffer, from byte `at`.
pub fn write_bytes(buffer: u32, at: u64, bytes: &[u8]) {
    // SAFETY: the import copies this live row during its call.
    unsafe { write(buffer, at, bytes.as_ptr(), bytes.len()) }
}

/// Put zeros in whole buffers.
pub fn clear_buffers(buffers: &[u32]) {
    // SAFETY: the import reads this live row during its call.
    unsafe { clear(buffers.as_ptr(), buffers.len()) }
}

/// Copy the first bytes of a buffer to the start of another one.
pub fn copy_start(from: u32, into: u32, bytes: u64) {
    // SAFETY: nothing is lent.
    unsafe { copy(from, into, bytes) }
}

/// Give a buffer back. Its number goes to no other one.
pub fn return_buffer(buffer: u32) {
    // SAFETY: nothing is lent.
    unsafe { give_back(buffer) }
}

/// Wait until everything asked so far is done.
pub fn settled() -> Result<(), CardFault> {
    // SAFETY: nothing is lent.
    answered(unsafe { settle() })
}

/// Compile every kernel. They are numbered in the order of the demand.
pub fn compile_all(demand: &str) -> Result<(), CardFault> {
    // SAFETY: the import reads this text before it suspends.
    answered(unsafe { compile(demand.as_ptr(), demand.len()) })
}

/// Hold calls ready, and give the number of their list.
pub fn hold_ready(demand: &str) -> u32 {
    // SAFETY: the import reads this live text during its call.
    unsafe { ready(demand.as_ptr(), demand.len()) }
}

/// Let go of every list. Their numbers go to no other one.
pub fn forget_lists() {
    // SAFETY: nothing is lent.
    unsafe { forget() }
}

/// Run these lists, then bring parts back in the buffer `into`: for each its buffer, its start
/// and its length.
pub fn submit_lists(lists: &[u32], parts: &[u64], into: u32) {
    // SAFETY: the import reads both live rows during its call.
    unsafe { submit(lists.as_ptr(), lists.len(), parts.as_ptr(), parts.len(), into) }
}

/// Wait for the words that were brought back in a buffer.
pub fn read_words(from: u32, words: &mut [u32]) -> Result<(), CardFault> {
    // SAFETY: the import writes `words.len()` words there before it gives back control. The
    // module is suspended meanwhile, and nothing else reads this row.
    answered(unsafe { read(from, words.as_mut_ptr(), words.len()) })
}

/// Give back all that was taken.
pub fn close_card() {
    // SAFETY: nothing is lent.
    unsafe { close() }
}
