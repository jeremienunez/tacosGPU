//! Reads a record of configuration, as scripts/model_configuration.py writes
//! it from a manifest, with no code of the crate. A record holds the keys
//! and the sorts of tensors of a model, then what its configuration must
//! give. fixtures/configuration/README.md describes the lines.
//!
//! From a record this file builds the directory that it describes, without
//! any payload, and writes the lines of a configuration as the record holds
//! them.
#[path = "qwen3_directory.rs"]
#[allow(dead_code)]
pub mod directory;
#[path = "operator_fixture.rs"]
#[allow(dead_code)]
pub mod words;

use directory::{f32_value, text, texts, u32_value, Directory, Tensor, F32_ID, Q1_ID};
use std::collections::BTreeSet;
use tacosgpu_core::{ModelConfiguration, RotaryScaling};

/// The small model of the tests: four different sizes where the pinned model has one.
pub const SMALL: &str = include_str!("../../../../fixtures/configuration/small_model.tsv");
/// The pinned model, from the manifest that the reader of llama.cpp wrote.
pub const PINNED: &str = include_str!("../../../../fixtures/bonsai-1.7b/configuration.tsv");

/// The lines of one kind, each as its fields after the kind.
pub fn fields<'a>(record: &'a str, kind: &str) -> Vec<Vec<&'a str>> {
    record
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|fields| fields[0] == kind)
        .map(|fields| fields[1..].to_vec())
        .collect()
}

/// What a configuration must give: every line but the comments, the keys and the tensors.
pub fn expected(record: &str) -> Vec<&str> {
    let given =
        |line: &&str| ["#", "key\t", "tensor\t"].iter().any(|start| line.starts_with(start));
    record.lines().filter(|line| !given(line)).collect()
}

/// The directory that the keys and the tensors of a record describe: no payload.
/// The tensors of a block are written once per block, in the order of the record.
pub fn directory(record: &str) -> Directory {
    let mut blocks = 0;
    let mut pairs = Vec::new();
    for key in fields(record, "key") {
        let stored = match key[1] {
            "UINT32" => u32_value(key[2].parse().unwrap()),
            "FLOAT32" => f32_value(u32::from_str_radix(key[2], 16).unwrap()),
            "STRING" => text(key[2]),
            "STRINGS" => texts(&vec![""; key[2].parse().unwrap()]),
            other => panic!("{other}"),
        };
        if key[0] == "qwen3.block_count" {
            blocks = key[2].parse().unwrap();
        }
        pairs.push((key[0].to_string(), stored));
    }
    let (mut tensors, mut in_a_block) = (Vec::new(), Vec::new());
    for sort in fields(record, "tensor") {
        let kind = match sort[1] {
            "Q1_0" => Q1_ID,
            "F32" => F32_ID,
            other => panic!("{other}"),
        };
        let dims: Vec<u64> = sort[2].split('x').map(|dim| dim.parse().unwrap()).collect();
        match sort[0].strip_prefix("blk.N.") {
            Some(name) => in_a_block.push((name, kind, dims)),
            None => tensors.push(Tensor { name: sort[0].into(), kind, dims }),
        }
    }
    assert!(blocks > 0 && !in_a_block.is_empty(), "the record has blocks and their tensors");
    for block in 0..blocks {
        tensors.extend(in_a_block.iter().map(|(name, kind, dims)| Tensor {
            name: format!("blk.{block}.{name}"),
            kind: *kind,
            dims: dims.clone(),
        }));
    }
    Directory { pairs, tensors }
}

/// The lines of a configuration, as a record holds them. `tensors` is how
/// many tensors the directory holds.
pub fn computed(configuration: &ModelConfiguration, tensors: usize) -> Vec<String> {
    let (shape, attention) = (configuration.shape(), configuration.attention());
    let RotaryScaling::Yarn { factor, original_context } = configuration.scaling() else {
        panic!("a configuration extends its positions");
    };
    let mut lines = vec![
        format!(
            "figures\tblocks={}\tembedding={}\theads={}\tkv_heads={}\thead={}\tfeed_forward={}\tvocabulary={}\ttrained_context={}",
            shape.blocks,
            shape.embedding,
            attention.heads(),
            attention.kv_heads(),
            attention.head(),
            configuration.feed_forward(),
            shape.vocabulary,
            shape.trained_context
        ),
        format!("epsilon\t{:08x}", configuration.rms_epsilon().to_bits()),
        format!(
            "attention\tscale={:08x}\tqueries={}\tkeys={}",
            attention.scale().to_bits(),
            attention.query_len(),
            attention.key_len()
        ),
        format!(
            "positions\tfreq_base={:08x}\tfactor={:08x}\toriginal_context={original_context}",
            configuration.freq_base().to_bits(),
            factor.to_bits()
        ),
    ];
    // The first two positions, both sides of the trained context of the
    // extension, and the last position of the context of the model.
    let last = u32::try_from(shape.trained_context).unwrap() - 1;
    let plan = configuration.positions();
    for position in BTreeSet::from([0, 1, original_context - 1, original_context, last]) {
        let mut table = vec![0.0; plan.head()];
        plan.write_table(position, &mut table).unwrap();
        lines.push(format!("table\t{position}\tfnv:{:016x}", words::fingerprint(&table)));
    }
    lines.push(format!("census\ttensors={tensors}"));
    lines
}

/// Compare with the record; the first difference is named.
pub fn compare(lines: &[String], record: &str) -> Result<(), String> {
    let wanted = expected(record);
    if wanted.len() != lines.len() {
        return Err(format!("{} lines computed, {} recorded", lines.len(), wanted.len()));
    }
    match wanted.iter().zip(lines).find(|(wanted, computed)| *wanted != computed) {
        Some((wanted, computed)) => Err(format!("recorded `{wanted}`, computed `{computed}`")),
        None => Ok(()),
    }
}
