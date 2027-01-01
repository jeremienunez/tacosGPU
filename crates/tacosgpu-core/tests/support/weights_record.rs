//! Reads fixtures/weights/small_weights.tsv, which scripts/model_weights.py
//! writes with no code of the crate, and builds the file of the small model:
//! its directory, then the payload of each tensor, drawn as the record says.
//! fixtures/weights/README.md describes the lines.
//!
//! The views of some weights are walked here in the order of the table, each
//! under the name of its tensor, and written as the record writes them.
#[path = "position_fixture.rs"]
#[allow(dead_code)]
mod drawn;
#[path = "configuration_record.rs"]
#[allow(dead_code)]
pub mod record;

pub use record::words;

use record::directory::Directory;
use tacosgpu_core::{BlockWeights, Gains, ModelWeights, Q1Matrix};

pub const RECORD: &str = include_str!("../../../../fixtures/weights/small_weights.tsv");
/// The data section and each payload start at a multiple of this.
const ALIGNMENT: usize = 32;

/// The lines of one kind, each as its fields after the kind.
pub fn fields(kind: &str) -> Vec<Vec<&'static str>> {
    record::fields(RECORD, kind)
}

/// The lines of some kinds, whole, in the order of the record.
pub fn recorded(kinds: &[&str]) -> Vec<&'static str> {
    RECORD.lines().filter(|line| kinds.contains(&line.split('\t').next().unwrap())).collect()
}

/// 64 bits over the bytes, in order: FNV-1a.
pub fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |state, &byte| {
        (state ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The bytes that a source names: drawn bytes, or drawn values low byte first.
pub fn payload(field: &str) -> Vec<u8> {
    if field.starts_with("draw:") {
        words::row(field).iter().flat_map(|value| value.to_le_bytes()).collect()
    } else {
        drawn::payload(field)
    }
}

/// A directory and the payload of each of its tensors, in the order of the file.
#[derive(Clone)]
pub struct ModelFile {
    pub directory: Directory,
    pub payloads: Vec<Vec<u8>>,
}

impl ModelFile {
    /// The small model, with the payloads that the record says to draw.
    pub fn small() -> Self {
        let directory = record::directory(record::SMALL);
        let sources = fields("payload");
        let names: Vec<&str> =
            directory.tensors.iter().map(|tensor| tensor.name.as_str()).collect();
        assert_eq!(names, sources.iter().map(|source| source[0]).collect::<Vec<_>>());
        Self { directory, payloads: sources.iter().map(|source| payload(source[1])).collect() }
    }

    /// Every byte of the file: the directory, then each payload padded to the alignment.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = self.directory.bytes();
        for stored in &self.payloads {
            out.resize(out.len().next_multiple_of(ALIGNMENT), 0);
            out.extend_from_slice(stored);
        }
        out.resize(out.len().next_multiple_of(ALIGNMENT), 0);
        out
    }

    /// The place of a tensor among those of the file.
    pub fn place(&self, name: &str) -> usize {
        let found = self.directory.tensors.iter().position(|tensor| tensor.name == name);
        found.unwrap_or_else(|| panic!("no tensor {name}"))
    }

    /// Where the payload of a tensor ends in the bytes of the file.
    pub fn end(&self, name: &str) -> usize {
        let mut at = self.directory.bytes().len();
        for stored in &self.payloads[..=self.place(name)] {
            at = at.next_multiple_of(ALIGNMENT) + stored.len();
        }
        at
    }

    /// The payload of a tensor, to alter it.
    pub fn payload(&mut self, name: &str) -> &mut Vec<u8> {
        let place = self.place(name);
        &mut self.payloads[place]
    }

    /// The same model, its tensors in the opposite order in the file.
    pub fn reversed(&self) -> Self {
        let mut other = self.clone();
        other.directory.tensors.reverse();
        other.payloads.reverse();
        other
    }
}

/// One view of the weights: a table or gains.
#[derive(Clone, Copy)]
pub enum View<'a> {
    Table(Q1Matrix<'a>),
    Gains(Gains<'a>),
}

/// The eleven views of a block, each under the name of its tensor after the block.
pub fn block_views<'a>(block: &BlockWeights<'a>) -> [(&'static str, View<'a>); 11] {
    [
        ("attn_norm.weight", View::Gains(block.attention_gains())),
        ("attn_q.weight", View::Table(block.queries())),
        ("attn_k.weight", View::Table(block.keys())),
        ("attn_v.weight", View::Table(block.values())),
        ("attn_q_norm.weight", View::Gains(block.query_gains())),
        ("attn_k_norm.weight", View::Gains(block.key_gains())),
        ("attn_output.weight", View::Table(block.attention_output())),
        ("ffn_norm.weight", View::Gains(block.feed_forward_gains())),
        ("ffn_gate.weight", View::Table(block.gate())),
        ("ffn_up.weight", View::Table(block.up())),
        ("ffn_down.weight", View::Table(block.down())),
    ]
}

/// Every view of some weights, in the order of the table, under the name of its tensor.
pub fn views<'a>(weights: &ModelWeights<'a, '_>) -> Vec<(String, View<'a>)> {
    let mut all = vec![
        ("token_embd.weight".to_string(), View::Table(weights.tokens())),
        ("output_norm.weight".to_string(), View::Gains(weights.output_gains())),
    ];
    for index in 0..weights.configuration().shape().blocks {
        let block = weights.block(index).unwrap_or_else(|| panic!("block {index}"));
        all.extend(block_views(&block).map(|(name, view)| (format!("blk.{index}.{name}"), view)));
    }
    all
}

/// Every weight of a table, row after row.
pub fn decoded(table: &Q1Matrix<'_>) -> Vec<f32> {
    let mut weights = vec![f32::NAN; table.rows() * table.cols()];
    for (index, row) in weights.chunks_exact_mut(table.cols()).enumerate() {
        table.decode_row(index, row).unwrap();
    }
    weights
}

/// Every gain, in a row of its own.
pub fn written(gains: &Gains<'_>) -> Vec<f32> {
    let mut row = vec![f32::NAN; gains.len()];
    gains.write(&mut row).unwrap();
    row
}

/// The line of a view, as the record holds it: sizes and fingerprint.
pub fn line(name: &str, view: &View<'_>) -> String {
    match view {
        View::Table(table) => {
            let print = words::fingerprint(&decoded(table));
            format!("table\t{name}\t{}\t{}\tfnv:{print:016x}", table.rows(), table.cols())
        }
        View::Gains(gains) => {
            let print = words::fingerprint(&written(gains));
            format!("gains\t{name}\t{}\tfnv:{print:016x}", gains.len())
        }
    }
}
