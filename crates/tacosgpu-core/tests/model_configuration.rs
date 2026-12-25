//! R05: the configuration of the pinned Bonsai 1.7B file, against the lines
//! that scripts/model_configuration.py computes from the reference manifest.
//!
//! Only the directory of the file is read, up to the first tensor. The test
//! is ignored by default, as G01 and M08 are. Fetch the file with
//! scripts/fetch_pinned_model.sh, then run:
//!
//! ```sh
//! TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
//!   cargo test --release -p tacosgpu-core --test model_configuration -- --ignored
//! ```
#[path = "support/configuration_record.rs"]
#[allow(dead_code)]
mod record;

use record::{compare, computed, expected, PINNED};
use std::fs::File;
use std::io::{Read, Seek};
use tacosgpu_core::{Gguf, GgufError, GgufLimits, ModelConfiguration, ModelShape};

const MANIFEST: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_directory.tsv");
const VARIABLE: &str = "TACOSGPU_BONSAI_GGUF";

/// The independent manifest fixes the read limit before we touch the file.
fn read_directory(file: &mut File, path: &str) -> (Vec<u8>, Vec<usize>) {
    let end = MANIFEST
        .lines()
        .find(|line| line.starts_with("header\t"))
        .and_then(|line| line.split('\t').find_map(|field| field.strip_prefix("data_offset=")))
        .and_then(|value| value.parse::<usize>().ok())
        .expect("data_offset in the pinned manifest");
    assert_eq!(end, 5_945_120, "unexpected directory size for the pinned file");
    let mut prefix = vec![0; end];
    file.read_exact(&mut prefix).unwrap_or_else(|error| panic!("{path}: {error}"));
    let required = match Gguf::parse_directory(&prefix, &GgufLimits::default(), &mut []) {
        Err(GgufError::IndexTooSmall { required }) => required,
        _ => panic!("{path}: expected the directory to require an index"),
    };
    (prefix, vec![0; required])
}

#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_r05_pinned_model_configuration() {
    // Étant donné le répertoire du GGUF Bonsai 1.7B figé, sans ses poids
    let path = std::env::var(VARIABLE)
        .unwrap_or_else(|_| panic!("set {VARIABLE} to the pinned Bonsai-1.7B-Q1_0.gguf"));
    let mut file = File::open(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let file_len = file.metadata().unwrap().len();
    let (prefix, mut index) = read_directory(&mut file, &path);
    assert!((prefix.len() as u64) < file_len / 10, "{} bytes read of {file_len}", prefix.len());
    let limits = GgufLimits::default();
    assert_eq!(Gguf::parse(&prefix, &limits, &mut index).err(), Some(GgufError::DataOutOfBounds));
    let gguf = Gguf::parse_directory(&prefix, &limits, &mut index).expect("directory alone");
    // Et la lecture s'arrête exactement au début du premier tenseur
    assert_eq!(file.stream_position().unwrap(), gguf.data_offset() as u64);
    assert_eq!(prefix.len(), gguf.data_offset());

    // Quand je lis sa configuration
    let configuration = ModelConfiguration::read(&gguf).expect("the pinned model is a dense Qwen3");

    // Alors les lignes sont celles que le script Python tire du manifeste de référence
    let lines = computed(&configuration, gguf.tensor_len());
    assert_eq!(compare(&lines, PINNED), Ok(()));
    assert_eq!((lines.len(), gguf.metadata_len(), gguf.tensor_len()), (10, 32, 310));
    assert_eq!(lines[9], "census\ttensors=310");

    // Et un relevé modifié est refusé en nommant la ligne en cause
    for line in expected(PINNED) {
        let (from, to) = (format!("{line}\n"), format!("{line}0\n"));
        assert_eq!(PINNED.matches(&from).count(), 1, "{line}");
        let refusal = compare(&lines, &PINNED.replace(&from, &to)).unwrap_err();
        assert!(refusal.contains(&format!("`{line}0`, computed `{line}`")), "{refusal}");
    }

    // Et le plan mémoire lit les mêmes sept chiffres dans le même répertoire
    assert_eq!(ModelShape::read(&gguf), Ok(configuration.shape()));
}
