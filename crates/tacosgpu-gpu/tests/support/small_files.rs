//! The files of the small models, built in memory, and a strict card to open them on.
#[path = "../../../tacosgpu-core/tests/support/weights_record.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod dense;
#[path = "../../../tacosgpu-core/tests/support/hybrid_run.rs"]
#[allow(clippy::duplicate_mod)]
pub mod hybrid;
#[path = "strict_card.rs"]
pub mod strict_card;

use strict_card::{Script, Seen, StrictAdapter, StrictCard};
use tacosgpu_core::{Activation, Gguf, HybridConfiguration, KvStorage, ModelConfiguration};
use tacosgpu_gpu::{
    open, Choices, Dense, Home, Hybrid, Limit, Loading, Model, Offer, OnCard, Plan, Trouble,
};

/// Each payload of a file starts at a multiple of this.
const ALIGNMENT: usize = 32;

/// The small models: two hybrids, then one of the first family.
pub const HYBRIDS: [&str; 2] = ["a", "b"];
pub const DENSE: &str = "dense";

/// The whole file of a small model.
pub fn file(name: &str) -> Vec<u8> {
    match name {
        DENSE => dense_file(),
        _ => hybrid::file::file(name),
    }
}

/// The small model of the first family, with as many heads as the kernels of that family take:
/// its tables are 256 wide. Its weights are drawn.
fn dense_file() -> Vec<u8> {
    use dense::record::directory;
    let mut file = dense::record::directory(dense::record::SMALL);
    file.set("qwen3.attention.head_count", directory::u32_value(4));
    for tensor in &mut file.tensors {
        if tensor.name.ends_with("attn_q.weight") || tensor.name.ends_with("attn_output.weight") {
            tensor.dims = vec![256, 256];
        }
    }
    let (mut bytes, mut state) = (file.bytes(), 1_u32);
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    for tensor in &file.tensors {
        bytes.resize(bytes.len().next_multiple_of(ALIGNMENT), 0);
        let values: u64 = tensor.dims.iter().product();
        if tensor.kind == directory::F32_ID {
            // From 1 to 2: every value is finite.
            let row = (0..values).map(|_| 0x3f80_0000 | draw() >> 9);
            bytes.extend(row.flat_map(u32::to_le_bytes));
            continue;
        }
        for _ in 0..values / 128 {
            bytes.extend((0x3000 | (draw() >> 22) as u16).to_le_bytes());
            bytes.extend((0..4).map(|_| draw()).flat_map(u32::to_le_bytes));
        }
    }
    bytes.resize(bytes.len().next_multiple_of(ALIGNMENT), 0);
    bytes
}

/// Reads a file, and gives `with` its directory and its model.
pub fn with<R>(name: &str, bytes: &[u8], with: impl FnOnce(&Gguf<'_, '_>, &dyn Model) -> R) -> R {
    hybrid::opened(bytes, true, |gguf| match name {
        DENSE => with(gguf, &Dense::new(&ModelConfiguration::read(gguf).expect("its figures"))),
        _ => with(gguf, &Hybrid::new(HybridConfiguration::read(gguf).expect("its figures"))),
    })
}

/// The whole model on the card.
pub fn choices(model: &dyn Model, context: u64) -> Choices {
    Choices {
        context,
        steps: 4,
        batch: None,
        activation: Activation::Int8 { group: 32 },
        kv_format: KvStorage::F32,
        kv_home: Home::Card,
        homes: vec![Home::Card; model.blocks()],
        budget: None,
        lanes: 16,
        separate: false,
        timed: false,
    }
}

/// What the standard promises of every card, and nothing more.
pub fn offer() -> Offer {
    Offer::new(|limit: Limit| Some(limit.guaranteed()), &[])
}

/// A script that changes nothing, for this model.
pub fn script(model: &dyn Model) -> Script {
    Script { vocabulary: model.vocabulary() as u32, ..Script::default() }
}

/// Opens a model on a strict card: what it waits for, and the card seen from outside.
pub fn opened(
    gguf: &Gguf<'_, '_>,
    model: &dyn Model,
    choices: &Choices,
    offer: &Offer,
    script: Script,
) -> (Result<Loading<StrictCard>, Trouble>, Seen) {
    // Where there is a plan, the card follows the keys and values that it counts.
    let plan = Plan::new(model, choices, offer).ok();
    // Places kept in pages leave no row of their own to follow.
    let exact = choices.kv_format == KvStorage::F32;
    let kept = plan.filter(|_| exact).map(|plan| {
        let places = plan.places();
        (places.bytes / places.step.max(1), places.blocks.len())
    });
    let adapter = StrictAdapter::new(offer.clone(), Script { kept, ..script });
    let seen = adapter.seen.clone();
    (open(model, choices, gguf, adapter), seen)
}

/// The same, its whole file given at once.
pub fn loaded(
    (gguf, bytes): (&Gguf<'_, '_>, &[u8]),
    model: &dyn Model,
    choices: &Choices,
    offer: &Offer,
    script: Script,
) -> (Result<OnCard<StrictCard>, Trouble>, Seen) {
    let (loading, seen) = opened(gguf, model, choices, offer, script);
    let ready = loading.and_then(|mut loading| {
        loading.take(0, bytes)?;
        loading.finish()
    });
    (ready, seen)
}
