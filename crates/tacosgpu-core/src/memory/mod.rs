//! Memory accounting: what a model needs, counted before anything is loaded.
//!
//! The file of a model fixes some figures: its weights, its scales, the
//! stored tokenizer, one row of logits and, for a chosen context, the KV
//! cache. They are counted here from the directory alone. What the engine
//! needs to work is not in the file: the caller states it. The figures and
//! what they leave out are described in docs/MEMORY.md.
//!
//! What each file of this folder holds:
//!
//! - `arena`: partition one borrowed F32 slice for a session.
//! - `ledger`: the nine items of a plan, their total and the admission
//!   against a budget.
//! - `refusal`: every reason a model gives no figure.
//! - `kv_storage`: how the values of the KV cache are stored.
//! - `model_shape`: the figures a dense Qwen3 directory declares, and the KV
//!   cache and the row of logits they lead to.
//! - `shape_check`: these figures checked against the tensors of the directory.
//! - `block_name`: the name of a tensor of one block, built without allocation.
//! - `tokenizer_bytes`: the bytes of the stored tokenizer.
//! - `model_bytes`: the bytes that the file fixes, item by item, and the plan
//!   they start.
//! - `hybrid_bytes`: the same for a hybrid file: the attention cache, which
//!   follows the context, and the two memories of the recurrent blocks, which
//!   do not.
mod arena;
mod block_name;
mod hybrid_bytes;
mod kv_storage;
mod ledger;
mod model_bytes;
mod model_shape;
mod refusal;
mod shape_check;
mod tokenizer_bytes;

pub use arena::{SessionLayout, SessionRows};
pub(crate) use block_name::BlockName;
pub use hybrid_bytes::HybridBytes;
pub use kv_storage::KvStorage;
pub use ledger::MemoryPlan;
pub use model_bytes::{ModelBytes, WorkingBytes};
pub use model_shape::ModelShape;
pub use refusal::ModelRefusal;
