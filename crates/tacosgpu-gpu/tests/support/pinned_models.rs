//! The models of the record, from their configuration records, and a card with room for them.
// Both readers of records load the writer of directories.
#[path = "../../../tacosgpu-core/tests/support/configuration_record.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
pub mod dense;
#[path = "../../../tacosgpu-core/tests/support/hybrid_record.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
pub mod hybrid;

use super::plan_record::{settings, DENSE, HYBRIDS};
use tacosgpu_core::{Activation, Gguf, GgufLimits, KvStorage, ModelConfiguration};
use tacosgpu_gpu::{Choices, Dense, Home, Hybrid, Limit, Model, Offer};

/// The rule of activations that the kernels of every model take.
pub const INT8: Activation = Activation::Int8 { group: 32 };

/// The configuration record of a hybrid model, by its name in the record of the plans.
pub fn record(name: &str) -> &'static str {
    let pinned = hybrid::PINNED.into_iter().chain([("a", hybrid::A), ("b", hybrid::B)]);
    pinned.into_iter().find(|(known, _)| *known == name).expect("its record").1
}

/// Every hybrid model of the record, but for a file that this machine cannot address: 32 bits
/// are too few for the 27B.
pub fn hybrids() -> impl Iterator<Item = &'static str> {
    HYBRIDS.into_iter().filter(|name| hybrid::addressable(record(name)))
}

/// Every model of the record that this machine can address.
pub fn models() -> impl Iterator<Item = &'static str> {
    [DENSE].into_iter().chain(hybrids())
}

/// Gives `with` the model that bears this name in the record.
pub fn with<R>(name: &str, with: impl FnOnce(&dyn Model) -> R) -> R {
    match name {
        DENSE => of_dense(&dense::directory(dense::PINNED), with),
        _ => of_hybrid(&hybrid::directory(record(name)), with),
    }
}

/// Gives `with` the model of the first family that a directory describes.
pub fn of_dense<R>(
    directory: &dense::directory::Directory,
    with: impl FnOnce(&dyn Model) -> R,
) -> R {
    let (bytes, limits) = (directory.bytes(), GgufLimits::default());
    let mut index = vec![0; directory.pairs.len() + directory.tensors.len()];
    let gguf = Gguf::parse_directory(&bytes, &limits, &mut index).expect("a directory");
    let file = ModelConfiguration::read(&gguf).expect("a file of the first family");
    with(&Dense::new(&file))
}

/// Gives `with` the hybrid model that a directory describes.
pub fn of_hybrid<R>(
    directory: &hybrid::directory::Directory,
    with: impl FnOnce(&dyn Model) -> R,
) -> R {
    hybrid::read(directory, |file| with(&Hybrid::new(file.expect("a hybrid file"))))
}

/// The choices that the record was written with, for the whole model on the card.
pub fn choices(model: &dyn Model, context: u64) -> Choices {
    Choices {
        context,
        steps: settings().count("steps"),
        batch: None,
        activation: INT8,
        kv_format: KvStorage::F32,
        kv_home: Home::Card,
        homes: vec![Home::Card; model.blocks()],
        budget: None,
        lanes: settings().count("lanes"),
        separate: false,
        timed: false,
    }
}

/// A card that offers what the standard promises and nothing more, but for the size of its
/// buffers: room for any table. It has none of the functions that a card may lack.
pub fn card() -> Offer {
    Offer::new(
        |limit| match limit {
            Limit::BufferSize | Limit::BindingSize => Some(1 << 32),
            other => Some(other.guaranteed()),
        },
        &[],
    )
}

/// The same card with other limits, and nothing for one that it does not tell.
pub fn card_with(changed: &[(Limit, Option<u64>)]) -> Offer {
    let card = card();
    let changed = |limit| changed.iter().find(|(other, _)| *other == limit).map(|one| one.1);
    Offer::new(|limit| changed(limit).unwrap_or(card.limit(limit)), &[])
}
