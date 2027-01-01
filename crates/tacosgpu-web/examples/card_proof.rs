//! The proofs of a card, in a page: web/tests/card-browser.mjs serves and runs them.
//!
//! The card is the one of the product, web/gpu/card.mjs and what drives it. What the proofs ask
//! beside it is imported under the name `page`. Nothing here belongs to the product, and the
//! other targets have none of it.
#![cfg(all(target_arch = "wasm32", target_os = "unknown"))]

#[path = "../../tacosgpu-gpu/tests/support/judge/mod.rs"]
mod judge;
#[path = "card_proof/placement.rs"]
mod placement;

use judge::{Machine, Mishap, Proof};
use tacosgpu_gpu::BufferId;
use tacosgpu_web::card::Found;

#[link(wasm_import_module = "page")]
extern "C" {
    /// The imports under the name `card` are another card from now on.
    fn another();
    fn words(buffer: u32, start: u64, words: *mut u32, count: usize);
    fn say(right: bool, line: *const u8, size: usize);
    /// What goes wrong on the next cards, and when: no kind is zero.
    fn mishap(kind: u32, at: u64);
    /// The buffers that the last card was asked for.
    fn asked() -> u32;
    /// Those that it has not given back, and what it was asked once closed.
    fn left() -> u32;
    fn late() -> u32;
}

/// The page, which finds a card and reads its buffers.
struct Page;

impl Machine for Page {
    type Adapter = Found;

    fn adapter(&self) -> Found {
        // SAFETY: nothing is lent.
        unsafe { another() }
        Found
    }

    fn words(&self, buffer: BufferId, start: u64, row: &mut [u32]) {
        // SAFETY: the import writes `row.len()` words there before it gives back control. The
        // module is suspended meanwhile, and nothing else reads this row.
        unsafe { words(buffer.0, start, row.as_mut_ptr(), row.len()) }
    }

    fn mishap(&self, wanted: Option<Mishap>) {
        let (kind, at) = match wanted {
            None => (0, 0),
            Some(Mishap::NoRoom(rank)) => (1, rank),
            Some(Mishap::Room(bytes)) => (2, bytes),
            Some(Mishap::Late(wait)) => (3, wait),
            Some(Mishap::Lost(ask)) => (4, ask),
        };
        // SAFETY: nothing is lent.
        unsafe { mishap(kind, at) }
    }

    fn asked(&self) -> u64 {
        // SAFETY: nothing is lent.
        u64::from(unsafe { asked() })
    }

    fn left(&self) -> [u32; 2] {
        // SAFETY: nothing is lent.
        unsafe { [left(), late()] }
    }

    fn say(&self, right: bool, line: &str) {
        // SAFETY: the import reads this live text during its call.
        unsafe { say(right, line.as_ptr(), line.len()) }
    }
}

/// The proofs of a card, then the one of the models that the module of a page serves.
fn proofs() -> Vec<Proof<Page>> {
    let mut all = judge::proofs();
    all.push(("processor-then-card", placement::same_answers));
    all
}

/// Say the name of each proof, a line for each.
#[no_mangle]
pub extern "C" fn names() {
    for (name, _) in proofs() {
        Page.say(true, name);
    }
}

/// Run the proof at this place among the names. A panic is a wrong line, then a trap.
#[no_mangle]
pub extern "C" fn prove(at: usize) {
    std::panic::set_hook(Box::new(|told| Page.say(false, &told.to_string())));
    let (_, proof) = proofs()[at];
    proof(&Page);
}
