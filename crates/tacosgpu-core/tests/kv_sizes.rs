//! Scenario m18 of features/memory.feature: what the keys and values of each pinned file take at
//! its whole context, in each format.
//!
//! The figures below come from the rule of each format, worked out apart from the crate. The
//! directories are rebuilt from their records: no weight is read.
#[path = "support/hybrid_file.rs"]
mod file;

use file::record::{addressable, directory, PINNED};
use tacosgpu_core::{Gguf, GgufError, GgufLimits, HybridBytes, KvStorage, ModelShape};
use KvStorage::{F16, F32, H2, H4, M2, M4};

const FORMATS: [KvStorage; 4] = [F32, F16, M4, M2];
/// A format mixed without a file takes the place of the one of matrices with the same levels.
const ALIKE: [(KvStorage, KvStorage); 2] = [(H4, M4), (H2, M2)];
/// The whole context of the dense file, then of each hybrid file.
const CONTEXTS: (usize, usize) = (32_768, 262_144);
/// How many numbers a head of a hybrid file turns.
const HEAD: usize = 256;
/// The 27B declares as many tokens as the others and twice the heads that the 4B and the 9B keep.
const DENSE: [u64; 4] = [7_516_192_768, 3_758_096_384, 1_009_483_776, 541_556_736];
const HYBRID: [(&str, [u64; 4]); 4] = [
    ("2b", [6_442_450_944, 3_221_225_472, 844_265_472, 441_808_896]),
    ("4b", [17_179_869_184, 8_589_934_592, 2_251_374_592, 1_178_157_056]),
    ("9b", [17_179_869_184, 8_589_934_592, 2_251_374_592, 1_178_157_056]),
    ("27b", [34_359_738_368, 17_179_869_184, 4_502_749_184, 2_356_314_112]),
];

#[test]
fn bdd_m18_kv_sizes() {
    // Étant donné chaque fichier figé et tout le contexte qu'il déclare
    let dense = ModelShape {
        blocks: 28,
        embedding: 2048,
        kv_heads: 8,
        key_length: 128,
        value_length: 128,
        vocabulary: 151_669,
        trained_context: CONTEXTS.0,
    };
    // Quand je compte ses clés et ses valeurs dans chaque format
    // Alors chaque nombre d'octets est celui que la règle du format donne
    for (storage, wanted) in FORMATS.into_iter().zip(DENSE) {
        hold(dense.kv_cache_bytes(CONTEXTS.0, storage).ok(), wanted, "1.7b", storage);
    }
    for (storage, alike) in ALIKE {
        let count = |storage| dense.kv_cache_bytes(CONTEXTS.0, storage);
        assert_eq!(count(storage), count(alike), "1.7b {storage:?}");
    }
    for (name, record) in PINNED {
        if !addressable(record) {
            continue; // A 32-bit memory cannot hold the largest file, so it has no count.
        }
        let bytes = directory(record).bytes();
        let limits = GgufLimits::default();
        let Err(GgufError::IndexTooSmall { required }) =
            Gguf::parse_directory(&bytes, &limits, &mut [])
        else {
            panic!("{name}: a directory needs an index")
        };
        let mut places = vec![0; required];
        let gguf = Gguf::parse_directory(&bytes, &limits, &mut places).expect("a directory");
        let wanted = HYBRID.iter().find(|line| line.0 == name).expect("the figures").1;
        let count = |storage| HybridBytes::count_in(&gguf, CONTEXTS.1, storage).ok();
        for (storage, wanted) in FORMATS.into_iter().zip(wanted) {
            hold(count(storage).map(|bytes| bytes.attention_cache), wanted, name, storage);
        }
        for (storage, alike) in ALIKE {
            let kept = |storage| count(storage).map(|bytes| bytes.attention_cache);
            assert_eq!(kept(storage), kept(alike), "{name} {storage:?}");
        }
        // Et fermer une page emprunte trois lignes d'une tête, quel que soit le contexte
        for storage in [H4, H2, M4, M2] {
            if let (Some(half), Some(paged)) = (count(F16), count(storage)) {
                assert_eq!(paged.working - half.working, 3 * HEAD * 4, "{name} {storage:?}");
            }
        }
    }
}

/// A machine of 32 bits cannot hold the largest contexts: they are refused there, never miscounted.
fn hold(found: Option<usize>, wanted: u64, name: &str, storage: KvStorage) {
    match found {
        Some(bytes) => assert_eq!(bytes as u64, wanted, "{name} {storage:?}"),
        None => assert!(usize::BITS < 64 && wanted > i32::MAX as u64, "{name} {storage:?}"),
    }
}
