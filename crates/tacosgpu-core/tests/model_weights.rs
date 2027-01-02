//! V04: the weights of the pinned Bonsai 1.7B file, against the reference
//! manifest that scripts/model_reference.py writes with another project's
//! reader.
//!
//! Every table is decoded row by row through its view, then packed again as
//! the format packs it; every gain is written into a row. These bytes must
//! have the CRC-32 that the reference reader computed for the payload of the
//! tensor. The test is ignored by default, as G01, M08 and R05 are. Fetch the
//! file with scripts/fetch_pinned_model.sh, then run:
//!
//! ```sh
//! TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
//!   cargo test --release -p tacosgpu-core --test model_weights -- --ignored
//! ```
#[path = "support/weights_record.rs"]
#[allow(dead_code)]
mod support;

use std::collections::BTreeMap;
use support::{views, written, View};
use tacosgpu_core::{Gguf, GgufLimits, ModelConfiguration, ModelRefusal, ModelWeights};

const MANIFEST: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_directory.tsv");
const VARIABLE: &str = "TACOSGPU_BONSAI_GGUF";
/// Room for the 32 pairs and the 310 tensors of the pinned file.
const INDEX: usize = 512;

/// CRC-32 as `zlib.crc32` computes it for the reference.
struct Crc([u32; 256]);

impl Crc {
    fn new() -> Self {
        let mut table = [0_u32; 256];
        for (entry, byte) in table.iter_mut().zip(0_u32..) {
            *entry =
                (0..8).fold(byte, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 });
        }
        Self(table)
    }

    /// The state after more bytes. It starts as `!0`; the checksum is its opposite.
    fn more(&self, state: u32, bytes: &[u8]) -> u32 {
        bytes.iter().fold(state, |s, &byte| self.0[usize::from((s as u8) ^ byte)] ^ (s >> 8))
    }

    fn of(&self, bytes: &[u8]) -> u32 {
        !self.more(!0, bytes)
    }
}

/// The 16 bits of a scale that is zero or more, as the file stores it.
fn half(scale: f32) -> u16 {
    let bits = scale.to_bits();
    let (exponent, fraction) = (bits >> 23, bits & 0x007f_ffff);
    if exponent >= 113 {
        // 2^-14 or more: an exponent of 5 bits, and the first 10 bits of the fraction.
        assert!(exponent <= 142 && fraction % 8192 == 0, "{scale:e} is no half-float");
        ((exponent - 112) << 10 | fraction >> 13) as u16
    } else {
        // Under 2^-14 a half-float is a whole number of steps of 2^-24.
        let steps = scale * 16_777_216.0;
        assert!((0.0..1024.0).contains(&steps) && steps.fract() == 0.0, "{scale:e}");
        steps as u16
    }
}

/// One row of weights, packed again as the format packs it: for each 128
/// weights, their size as a half-float, then one bit per weight, set when the
/// weight has no minus sign. The pinned file stores every scale over zero: a
/// negative scale would give other bytes than the file holds.
fn pack(row: &[f32], out: &mut Vec<u8>) {
    out.clear();
    for block in row.chunks_exact(128) {
        let scale = block[0].abs();
        out.extend_from_slice(&half(scale).to_le_bytes());
        for eight in block.chunks_exact(8) {
            let mut byte = 0_u8;
            for (bit, weight) in eight.iter().enumerate() {
                assert_eq!(weight.abs().to_bits(), scale.to_bits(), "one size in a block");
                byte |= u8::from(weight.is_sign_positive()) << bit;
            }
            out.push(byte);
        }
    }
}

/// What a view gives for its tensor, written as the manifest writes it:
/// storage, dimensions, bytes and checksums.
fn computed(view: &View<'_>, crc: &Crc) -> (usize, String) {
    match view {
        View::Gains(gains) => {
            let stored: Vec<u8> =
                written(gains).iter().flat_map(|gain| gain.to_le_bytes()).collect();
            let sum = crc.of(&stored);
            (stored.len(), format!("F32\t{}\t{}\tpayload={sum:08x}", gains.len(), stored.len()))
        }
        View::Table(table) => {
            let (mut row, mut packed) = (vec![0.0_f32; table.cols()], Vec::new());
            let (mut state, mut first, mut len) = (!0_u32, 0, 0);
            for index in 0..table.rows() {
                table.decode_row(index, &mut row).unwrap();
                if index == 0 {
                    let words: Vec<u8> =
                        row.iter().flat_map(|weight| weight.to_le_bytes()).collect();
                    first = crc.of(&words);
                }
                pack(&row, &mut packed);
                state = crc.more(state, &packed);
                len += packed.len();
            }
            let (sizes, blocks) = (format!("{}x{}", table.cols(), table.rows()), len / 18);
            let sum = !state;
            (
                len,
                format!(
                    "Q1_0\t{sizes}\t{len}\tpayload={sum:08x}\tblocks={blocks}\trow0={first:08x}"
                ),
            )
        }
    }
}

/// The same fields of a tensor line of the manifest, without its position
/// and without the checksum of its scales alone.
fn stated(tensor: &[&str]) -> String {
    let kept = tensor
        .iter()
        .enumerate()
        .filter(|(place, field)| ![0, 1, 4].contains(place) && !field.starts_with("scales="));
    kept.map(|(_, field)| *field).collect::<Vec<_>>().join("\t")
}

#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_v04_pinned_model_weights() {
    // Étant donné le GGUF Bonsai 1.7B figé, en entier
    let path = std::env::var(VARIABLE)
        .unwrap_or_else(|_| panic!("set {VARIABLE} to the pinned Bonsai-1.7B-Q1_0.gguf"));
    let file = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let limits = GgufLimits::default();
    let mut index = vec![0_usize; INDEX];
    let gguf = Gguf::parse(&file, &limits, &mut index).expect("the pinned file is accepted");

    // Quand je lis ses poids
    let weights = ModelWeights::read(&gguf).expect("the weights of the pinned model");

    // Alors je reçois 197 tables et 113 gains, autant que le manifeste de référence a de tenseurs
    let all: BTreeMap<String, View<'_>> = views(&weights).into_iter().collect();
    let lines = MANIFEST.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    let tensors: Vec<Vec<&str>> = lines.filter(|fields| fields[0] == "tensor").collect();
    assert_eq!((all.len(), tensors.len(), gguf.tensor_len()), (310, 310, 310));
    let tables = all.values().filter(|view| matches!(view, View::Table(_))).count();
    assert_eq!((tables, all.len() - tables), (197, 113));

    // Et leurs tailles sont celles du manifeste, pour 242 357 152 octets, 13 436 752 échelles et 123 904 gains
    // Et chaque gain a la somme de contrôle que le lecteur de référence a relevée
    // Et chaque table, décodée ligne par ligne puis rangée de nouveau, a la somme de contrôle relevée
    // Et la première ligne de chaque table a la somme de contrôle relevée
    let crc = Crc::new();
    let (mut bytes, mut scales, mut gains, mut problems) = (0, 0, 0, Vec::new());
    for tensor in &tensors {
        let name = tensor[1];
        let view = all.get(name).unwrap_or_else(|| panic!("{name}: no view"));
        let (len, line) = computed(view, &crc);
        bytes += len;
        match view {
            View::Table(table) => scales += table.rows() * table.cols() / 128,
            View::Gains(values) => gains += values.len(),
        }
        if line != stated(tensor) {
            problems.push(format!("{name}: manifest `{}`, views `{line}`", stated(tensor)));
        }
    }
    assert_eq!(problems, Vec::<String>::new());
    let header = MANIFEST.lines().find(|line| line.starts_with("header\t")).expect("a header");
    assert!(header.split('\t').any(|field| field == "tensor_bytes=242357152"), "{header}");
    assert_eq!((bytes, gguf.tensor_bytes()), (242_357_152, 242_357_152));
    assert_eq!((scales, gains), (13_436_752, 123_904));
    assert_eq!(scales * 18 + gains * 4, bytes);

    // Et le répertoire seul donne la configuration, mais aucun poids
    let directory = usize::try_from(gguf.data_offset()).expect("a length in memory");
    let prefix = file.get(..directory).expect("the directory is in the file");
    let mut other = vec![0_usize; INDEX];
    let dry = Gguf::parse_directory(prefix, &limits, &mut other).expect("directory alone");
    assert_eq!(ModelConfiguration::read(&dry), Ok(weights.configuration()));
    let cut = ModelRefusal::TensorTruncated { block: None, tensor: "token_embd.weight" };
    assert_eq!(ModelWeights::read(&dry).err(), Some(cut));
}
