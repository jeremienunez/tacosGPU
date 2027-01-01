//! A plan followed on a card, one text after another.
//!
//! - `port` says what an executor asks of a card. A browser, a native driver and the simulated
//!   card of the tests answer it: the rest is written once for all of them.
//! - `steady` keeps the first fault of a card, and asks it nothing after that.
//! - `opening` takes the kernels and the buffers of a plan, and nothing else.
//! - `taken` knows which buffer of the card stands for each one of the plan.
//! - `pieces` holds the keys and values of a text, and `growing` gives them more places while it
//!   goes on. No other file knows how they are held.
//! - `source` says where the file holds each tensor.
//! - `coming` finds there every tensor that the plan waits for, before the card is opened.
//! - `loading` lays the weights while the file arrives, cut anywhere.
//! - `angles` writes the angles of the places.
//! - `lists` holds the calls of a token or of a batch ready, and `flights` the submissions to
//!   read back.
//! - `on_card` runs the tokens of a text.
//! - `answer` decides where a text stops, whatever computes it.
//! - `trouble` says why something could not be done.
//!
//! The plan has every size, every order and every place: an executor chooses none.
mod angles;
mod answer;
mod coming;
mod flights;
mod growing;
mod lists;
mod loading;
mod on_card;
mod opening;
mod pieces;
mod port;
mod source;
mod steady;
mod taken;
mod trouble;

pub use answer::{Answer, Executor};
pub use loading::Loading;
pub use on_card::{OnCard, Tally};
pub use opening::open;
pub use port::{
    Adapter, Back, BufferId, Card, CardFault, Given, Kernels, ListId, Memory, Order, Queue, Span,
    User, Wanted,
};
pub use source::{Source, Stored};
pub use trouble::Trouble;

/// Values of 32 bits as the card takes them.
fn bytes_of(values: impl IntoIterator<Item = u32>) -> Vec<u8> {
    values.into_iter().flat_map(u32::to_le_bytes).collect()
}
