//! The proofs that a card computes what the processor computes.
//!
//! They are written once for every card: a machine gives them one, and says what it holds.
//!
//! - `machine` is all that a proof asks of the machine that runs it.
//! - `watched` is a card seen from outside, and `small` a small model that is whole on it.
//! - `gaps` measures how far two rows are, and reads the named bounds. `levels` holds a rounded
//!   row to the values that it was rounded from.
//! - `follow` looks at the calls of a card one after the other, and names the first wrong one.
//! - `hybrids` holds the two small hybrids to the record of their states, then to the processor.
//!   `hybrid_steps` is that processor, kernel by kernel.
//! - `contexts` holds a text in several pieces, then in larger contexts: nothing changes.
//! - `growth` holds a text whose places came while it went on to one that had them all: the same.
//! - `workbench` runs one kernel alone. `choice` chooses among scores there, and `spoiled` puts a
//!   value that is not finite in the way of a text.
//! - `rounding` holds the activations of 8 bits to the processor, and the guards of a text.
//! - `troubles` runs a small model on a card that has no room, or that is lost, at every step.
//! - `trits` holds a ternary table to its exact products.
//! - `first_family` holds the small model of the first family to the processor, and `first_steps`
//!   is that processor, kernel by kernel.
//! - `batch` holds each kernel of a batch to `count` calls of that of one token.
//! - `reading` holds the small hybrids read in batches to the same read one token at a time.
//! - `pages` holds the keys and values kept in pages of 4 and of 2 bits to the processor.
mod batch;
mod choice;
mod contexts;
mod first_family;
mod first_steps;
mod follow;
mod gaps;
mod growth;
mod hybrid_steps;
pub mod hybrids;
mod levels;
mod machine;
mod pages;
mod reading;
mod rounding;
mod small;
#[path = "../small_files.rs"]
#[allow(dead_code)]
mod small_files;
mod spoiled;
mod trits;
mod troubles;
mod watched;
mod workbench;

pub use machine::{Machine, Mishap};

use small_files::DENSE;
use tacosgpu_core::Activation;

/// A proof: its name, and what it does. It says a wrong line when it fails, or panics.
pub type Proof<M> = (&'static str, fn(&M));

/// Every proof, in the order that they are worth running.
pub fn proofs<M: Machine>() -> Vec<Proof<M>> {
    vec![
        ("small-hybrid-a", |machine| hybrids::as_recorded(machine, "a")),
        ("small-hybrid-b", |machine| hybrids::as_recorded(machine, "b")),
        ("states-of-a", |machine| hybrids::beside_the_processor(machine, "a")),
        ("states-of-b", |machine| hybrids::beside_the_processor(machine, "b")),
        ("small-dense-float", |machine| first_family::as_computed(machine, Activation::Float)),
        ("small-dense-int8", |machine| {
            first_family::as_computed(machine, Activation::Int8 { group: 32 })
        }),
        ("pieces-of-a", |machine| contexts::in_pieces(machine, "a")),
        ("pieces-of-b", |machine| contexts::in_pieces(machine, "b")),
        ("pieces-of-dense", |machine| contexts::in_pieces(machine, DENSE)),
        ("contexts-of-a", |machine| contexts::at_every_context(machine, "a")),
        ("contexts-of-b", |machine| contexts::at_every_context(machine, "b")),
        ("contexts-of-dense", |machine| contexts::at_every_context(machine, DENSE)),
        ("growth-of-a", |machine| growth::same_scores(machine, "a")),
        ("growth-of-b", |machine| growth::same_scores(machine, "b")),
        ("growth-of-dense", |machine| growth::same_scores(machine, DENSE)),
        ("equal-scores", choice::as_the_processor),
        ("wrong-scores", choice::never_among_wrong_scores),
        ("spoiled-a", |machine| spoiled::stops(machine, "a")),
        ("spoiled-b", |machine| spoiled::stops(machine, "b")),
        ("spoiled-dense", |machine| spoiled::stops(machine, DENSE)),
        ("spoiled-place", spoiled::stops_inside_a_submission),
        ("rounding", rounding::as_the_processor),
        ("guards", rounding::guards),
        ("trits", trits::as_the_processor),
        ("no-room-for-a", |machine| troubles::no_room(machine, "a")),
        ("no-room-for-dense", |machine| troubles::no_room(machine, DENSE)),
        ("lost-with-a", |machine| troubles::lost(machine, "a")),
        ("lost-with-dense", |machine| troubles::lost(machine, DENSE)),
        ("batch-by-place", batch::by_place),
        ("batch-together", batch::in_their_order),
        ("batch-product", batch::products),
        ("batch-packing", batch::packing),
        ("batch-faults", batch::smallest_place),
        ("read-in-batches-of-a", |machine| reading::as_one_by_one(machine, "a")),
        ("read-in-batches-of-b", |machine| reading::as_one_by_one(machine, "b")),
        ("batches-at-both-ends-of-a", |machine| reading::untouched(machine, "a")),
        ("batches-at-both-ends-of-b", |machine| reading::untouched(machine, "b")),
        ("batches-see-no-later-token-of-a", |machine| reading::without_later(machine, "a")),
        ("batches-see-no-later-token-of-b", |machine| reading::without_later(machine, "b")),
        ("paged-kernels-of-a", |machine| pages::as_the_processor(machine, "a")),
        ("paged-kernels-of-b", |machine| pages::as_the_processor(machine, "b")),
        ("paged-pieces-of-a", |machine| pages::in_pieces_and_batches(machine, "a")),
        ("paged-pieces-of-b", |machine| pages::in_pieces_and_batches(machine, "b")),
    ]
}
