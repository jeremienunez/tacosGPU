//! The models of the record, from their configuration records, and a card with room for them.
// Both readers of records load the writer of directories.
#[path = "../../../tacosgpu-core/tests/support/configuration_record.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod dense;
#[path = "../../../tacosgpu-core/tests/support/hybrid_record.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod hybrid;

use super::plan_record::{settings, DENSE};
use tacosgpu_core::{Activation, Gguf, GgufLimits, KvStorage, ModelConfiguration};
use tacosgpu_gpu::{Choices, Dense, Home, Hybrid, Limit, Model, Offer};

/// The rule of activations that the kernels of every model take.
pub const INT8: Activation = Activation::Int8 { group: 32 };

/// Gives `with` the model that bears this name in the record.
pub fn with<R>(name: &str, with: impl FnOnce(&dyn Model) -> R) -> R {
    if name == DENSE {
        let directory = dense::directory(dense::PINNED);
        let (bytes, limits) = (directory.bytes(), GgufLimits::default());
        let mut index = vec![0; directory.pairs.len() + directory.tensors.len()];
        let gguf = Gguf::parse_directory(&bytes, &limits, &mut index).expect("a directory");
        let file = ModelConfiguration::read(&gguf).expect("a file of the first family");
        return with(&Dense::new(&file));
    }
    let pinned = hybrid::PINNED.into_iter().chain([("a", hybrid::A), ("b", hybrid::B)]);
    let (_, record) = pinned.into_iter().find(|(known, _)| *known == name).expect("its record");
    let directory = hybrid::directory(record);
    hybrid::read(&directory, |file| with(&Hybrid::new(file.expect("a hybrid file"))))
}

/// The choices that the record was written with, for the whole model on the card.
pub fn choices(model: &dyn Model, context: u64) -> Choices {
    Choices {
        context,
        steps: settings().count("steps"),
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
