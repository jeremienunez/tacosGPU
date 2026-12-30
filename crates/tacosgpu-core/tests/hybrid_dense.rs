//! R06: the dense models are read as before the hybrid ones were added.
//!
//! The small dense model and the pinned Bonsai 1.7B are rebuilt from their
//! records, as tests/configuration.rs does. A key of the rotation or of a
//! hybrid model in such a file is still refused, and the reader of the hybrid
//! models gives nothing for a dense file.
#[path = "support/configuration_record.rs"]
#[allow(dead_code)]
mod dense;

use tacosgpu_core::ModelRefusal::{self, UnknownKey, UnsupportedArchitecture};
use tacosgpu_core::{Gguf, GgufLimits, HybridConfiguration, ModelConfiguration};

/// What the dense reader and the hybrid reader make of a dense directory.
fn dense_read(
    model: &dense::directory::Directory,
) -> (Result<Vec<String>, ModelRefusal>, Option<ModelRefusal>) {
    let bytes = model.bytes();
    let mut index = vec![0_usize; model.pairs.len() + model.tensors.len()];
    let gguf =
        Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index).expect("a directory");
    let lines =
        ModelConfiguration::read(&gguf).map(|read| dense::computed(&read, model.tensors.len()));
    (lines, HybridConfiguration::read(&gguf).err())
}

#[test]
fn bdd_r06_dense_still_strict() {
    // Étant donné le petit modèle dense et le répertoire figé du 1.7B
    for (name, record) in [("small", dense::SMALL), ("pinned", dense::PINNED)] {
        let model = dense::directory(record);
        // Quand je lis leur configuration après l'ajout des hybrides
        let (lines, hybrid) = dense_read(&model);
        // Alors chaque ligne est celle d'avant
        assert_eq!(dense::compare(&lines.expect("a dense model"), record), Ok(()), "{name}");
        assert_eq!(hybrid, Some(UnsupportedArchitecture), "{name}");
        // Et une clé de rotation ou une clé hybride dans un fichier dense est
        // refusée, comme avant
        for key in [
            "prism.hadamard.version",
            "prism.hadamard.weight_names",
            "prism.hadamard.sign_mode",
            "qwen3.full_attention_interval",
            "qwen3.ssm.state_size",
            "qwen3.rope.dimension_sections",
            "qwen3.rope.dimension_count",
        ] {
            let mut edited = model.clone();
            edited.set(key, dense::directory::u32_value(1));
            let found = dense_read(&edited).0;
            assert_eq!(found, Err(UnknownKey { pair: model.pairs.len() }), "{name}: {key}");
        }
        let mut edited = model.clone();
        edited.set("general.architecture", dense::directory::text("qwen35"));
        assert_eq!(dense_read(&edited).0, Err(UnsupportedArchitecture), "{name}");
    }
}
