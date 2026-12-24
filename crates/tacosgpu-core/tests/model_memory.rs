//! M08: the bytes that the pinned Bonsai 1.7B file fixes, against the lines
//! that scripts/model_memory.py computes from the reference manifest.
//!
//! Only the directory of the file is read, up to the first tensor. The
//! test is ignored by default, as G01 is. Fetch the file with
//! scripts/fetch_pinned_model.sh, then run:
//!
//! ```sh
//! TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
//!   cargo test --release -p tacosgpu-core --test model_memory -- --ignored
//! ```
use std::fs::File;
use std::io::{Read, Seek};
use tacosgpu_core::KvStorage::{F16, F32};
use tacosgpu_core::{
    Error, Gguf, GgufError, GgufLimits, ModelBytes, ModelRefusal, ModelShape, WorkingBytes,
};

const MANIFEST: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_directory.tsv");
const RECORDED: &str = include_str!("../../../fixtures/bonsai-1.7b/memory_plan.tsv");
const VARIABLE: &str = "TACOSGPU_BONSAI_GGUF";
const NOTHING: WorkingBytes = WorkingBytes { scratch: 0, staging: 0, margin: 0 };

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

/// Every line of the recorded file, computed again with this crate alone.
fn lines(gguf: &Gguf) -> Vec<String> {
    let shape = ModelShape::read(gguf).expect("the pinned model is a dense Qwen3");
    let mut lines = vec![format!(
        "shape\tblocks={}\tembedding={}\tkv_heads={}\tkey_length={}\tvalue_length={}\tvocabulary={}\ttrained_context={}",
        shape.blocks,
        shape.embedding,
        shape.kv_heads,
        shape.key_length,
        shape.value_length,
        shape.vocabulary,
        shape.trained_context
    )];
    let file = ModelBytes::count(gguf, 512, F32).expect("context 512");
    let items = [
        ("weights", file.weights),
        ("scales", file.scales),
        ("tokenizer", file.tokenizer),
        ("logits", file.logits),
    ];
    lines.extend(items.map(|(name, bytes)| format!("item\t{name}\t{bytes}")));
    for storage in [F32, F16] {
        for context in [512, 2048, shape.trained_context] {
            let counted = ModelBytes::count(gguf, context, storage).expect("a context in range");
            assert_eq!(ModelBytes { kv_cache: file.kv_cache, ..counted }, file, "{context}");
            lines.push(format!("kv\t{storage:?}\t{context}\t{}", counted.kv_cache));
        }
    }
    lines
}

/// Compare with the recorded lines; the first difference is named.
fn compare(lines: &[String], recorded: &str) -> Result<(), String> {
    let wanted: Vec<&str> = recorded.lines().filter(|line| !line.starts_with('#')).collect();
    if wanted.len() != lines.len() {
        return Err(format!("{} lines computed, {} recorded", lines.len(), wanted.len()));
    }
    match wanted.iter().zip(lines).find(|(wanted, computed)| *wanted != computed) {
        Some((wanted, computed)) => Err(format!("recorded `{wanted}`, computed `{computed}`")),
        None => Ok(()),
    }
}

#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_m08_pinned_model_bytes() {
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
    // A truncated buffer would hide a read past the first tensor's offset.
    assert_eq!(file.stream_position().unwrap(), gguf.data_offset() as u64);
    assert_eq!(prefix.len(), gguf.data_offset());

    // Quand je compte les octets pour les contextes 512, 2048 et le contexte appris
    let lines = lines(&gguf);

    // Alors les lignes sont celles que le script Python tire du manifeste de référence
    assert_eq!(compare(&lines, RECORDED), Ok(()));
    assert_eq!(lines.len(), 11);

    // Et un fichier de référence modifié est refusé en nommant la ligne en cause
    let altered = [
        ("blocks=28", "blocks=27"),
        ("item\tweights\t215483648", "item\tweights\t215483649"),
        ("item\tscales\t26873504", "item\tscales\t26873502"),
        ("item\ttokenizer\t5925480", "item\ttokenizer\t5925479"),
        ("item\tlogits\t606676", "item\tlogits\t606680"),
        ("kv\tF32\t512\t117440512", "kv\tF32\t512\t117440513"),
        ("kv\tF16\t32768\t3758096384", "kv\tF16\t32768\t7516192768"),
    ];
    for (from, to) in altered {
        assert_eq!(RECORDED.matches(from).count(), 1, "{from}");
        let refusal = compare(&lines, &RECORDED.replace(from, to)).unwrap_err();
        assert!(refusal.contains(from) && refusal.contains(to), "{refusal}");
    }
    let shorter = RECORDED.rsplit_once("kv\t").map_or("", |(head, _)| head);
    assert_eq!(compare(&lines, shorter).unwrap_err(), "11 lines computed, 10 recorded");

    // Et le plan du contexte 512 est admis à son total, celui de 2048 refusé sous ce budget
    let plan = |context| ModelBytes::count(&gguf, context, F32).map(|file| file.plan(NOTHING));
    let short = plan(512).expect("context 512");
    assert_eq!(short.admit(366_329_820), Ok(366_329_820));
    let refusal = Error::InsufficientMemory { required: 366_329_820, budget: 366_329_819 };
    assert_eq!(short.admit(366_329_819), Err(refusal));
    let refusal = Error::InsufficientMemory { required: 718_651_356, budget: 366_329_820 };
    assert_eq!(plan(2048).expect("context 2048").admit(366_329_820), Err(refusal));
    let beyond = ModelRefusal::ContextOutOfRange { requested: 32_769, trained: 32_768 };
    assert_eq!(plan(32_769).err(), Some(beyond));
}
