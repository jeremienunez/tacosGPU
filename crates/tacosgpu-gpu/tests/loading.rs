//! A file laid on a card while it arrives, cut anywhere.
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use small_files::{choices, file, offer, opened, script, strict_card, with, DENSE, HYBRIDS};
use std::collections::BTreeMap;
use tacosgpu_core::{Gguf, GgufTensorType};
use tacosgpu_gpu::{open, Landing, Model, Part, Plan, Source, Stored, Trouble};

/// The most bytes that a loading holds out of the card, whatever the chunks and the file.
const HELD: usize = 5 << 18;
/// The bytes of a ternary block, in the file then on the card: the format that grows the most.
const TERNARY: (usize, usize) = (28, 34);

/// What a card holds of the weights, buffer by buffer.
type Weights = BTreeMap<String, Vec<u8>>;

/// Loads a file by the chunks that `cut` gives, and brings back the weights.
fn loaded<'f>(
    gguf: &Gguf<'_, '_>,
    model: &dyn Model,
    chunks: impl IntoIterator<Item = (u64, &'f [u8])>,
) -> Weights {
    let (loading, seen) =
        opened(gguf, model, &choices(model, model.context()), &offer(), script(model));
    let mut loading = loading.expect("a card with room");
    let mut largest = 0;
    for (position, chunk) in chunks {
        loading.take(position, chunk).expect("the next bytes");
        largest = largest.max(chunk.len());
        // Two blocks that wait for their last byte, and a chunk as the card takes it.
        let chunk = 2 * TERNARY.0 + (largest.div_ceil(TERNARY.0) + 1) * TERNARY.1;
        assert!(loading.held() <= HELD.min(chunk), "{} held", loading.held());
    }
    let seen = seen.borrow();
    let weights = weights_of(loading.plan());
    weights.map(|(at, name)| (name, seen.buffers[at].bytes.clone())).collect()
}

fn weights_of(plan: &Plan) -> impl Iterator<Item = (usize, String)> + '_ {
    let buffers = plan.buffers().iter().enumerate();
    let weights = buffers.filter(|(_, buffer)| buffer.part == Part::Weights);
    weights.map(|(at, buffer)| (at, buffer.full_name()))
}

/// The file by chunks of `bytes`, the first one shorter.
fn by(bytes: usize, first: usize, file: &[u8]) -> Vec<(u64, &[u8])> {
    let (head, rest) = file.split_at(first);
    let chunks = rest.chunks(bytes).enumerate();
    let rest = chunks.map(|(at, chunk)| ((first + at * bytes) as u64, chunk));
    [(0, head)].into_iter().chain(rest).collect()
}

/// The first bytes of a tensor of the file, and the bytes of its blocks.
fn first_table(gguf: &Gguf<'_, '_>) -> (usize, usize) {
    let of = |kind| gguf.tensors().find(|tensor| tensor.kind() == kind);
    let ternary = of(GgufTensorType::Ptq1).map(|tensor| (tensor.file_offset() as usize, 28));
    let binary = of(GgufTensorType::Q1).map(|tensor| (tensor.file_offset() as usize, 18));
    ternary.or(binary).expect("a file with a table")
}

#[test]
fn bdd_w45_import_any_cut() {
    for name in HYBRIDS {
        let bytes = file(name);
        with(name, &bytes, |gguf, model| {
            let whole = loaded(gguf, model, by(bytes.len(), 0, &bytes));
            assert_eq!(loaded(gguf, model, by(1, 0, &bytes)), whole, "{name}: byte by byte");
            // Chunks of a block: each start cuts every block of the file at another place.
            let (start, block) = first_table(gguf);
            for cut in 0..block {
                let first = start % block + cut;
                let cut_there = loaded(gguf, model, by(block, first, &bytes));
                assert_eq!(cut_there, whole, "{name}: cut at {cut} of a block");
            }
        });
    }
}

/// The names of the files whose weights are checked against the core.
fn files() -> impl Iterator<Item = (&'static str, Vec<u8>)> {
    HYBRIDS.into_iter().chain([DENSE]).map(|name| (name, file(name)))
}

#[test]
fn every_word_of_the_weights_is_written_once() {
    for (name, bytes) in files() {
        with(name, &bytes, |gguf, model| {
            let choices = choices(model, model.context());
            let (loading, seen) = opened(gguf, model, &choices, &offer(), script(model));
            let mut loading = loading.expect("a card with room");
            loading.take(0, &bytes).expect("the whole file");
            let seen = seen.borrow();
            for (at, name) in weights_of(loading.plan()) {
                // The words after these are padding: no kernel takes one for a value.
                let used = loading.plan().buffers()[at].used.div_ceil(4) as usize;
                let (values, padding) = seen.buffers[at].written.split_at(used);
                assert!(values.iter().all(|&times| times == 1), "{name}: {values:?}");
                assert!(padding.iter().all(|&times| times == 0), "{name}: {padding:?}");
            }
        });
    }
}

/// A scale of 16 bits, as the core reads it.
fn half(bits: u16) -> f32 {
    let (sign, exponent, rest) = (bits >> 15, bits >> 10 & 31, f32::from(bits & 1023));
    assert!(exponent < 31, "a finite scale");
    let size = match exponent {
        0 => rest * 2_f32.powi(-24),
        _ => (1.0 + rest / 1024.0) * 2_f32.powi(i32::from(exponent) - 15),
    };
    if sign == 1 {
        -size
    } else {
        size
    }
}

/// The values of a block of a table: each from its bits on the card, then the scale.
fn block_on_card(landing: &Landing, weights: &[Vec<u8>], block: usize) -> Vec<f32> {
    let each = landing.format.planes();
    let plane = |at: usize| {
        let start = landing.planes[at].start as usize + block * each[at];
        &weights[landing.planes[at].buffer][start..][..each[at]]
    };
    let bits = |from: usize, value: usize| plane(0)[from + value / 8] >> (value % 8) & 1 == 1;
    let scale = half(u16::from_le_bytes(plane(1).try_into().unwrap()));
    let value = |value: usize| match landing.format.kind() {
        GgufTensorType::Ptq1 => f32::from(bits(0, value)) - f32::from(bits(16, value)),
        _ => f32::from(bits(0, value)) * 2.0 - 1.0,
    };
    (0..128).map(|at| value(at) * scale).collect()
}

/// The values of a tensor of the file, as the core reads them.
fn in_the_core(gguf: &Gguf<'_, '_>, landing: &Landing) -> Vec<f32> {
    let tensor = gguf.tensor(&landing.tensor).expect("a tensor of the file");
    let (columns, mut out) = (tensor.dims()[0], vec![0.0; landing.values as usize]);
    for (row, out) in out.chunks_exact_mut(columns).enumerate() {
        match tensor.kind() {
            GgufTensorType::Ptq1 => tensor.ptq1_matrix().unwrap().decode_row(row, out).unwrap(),
            _ => tensor.q1_matrix().unwrap().decode_row(row, out).unwrap(),
        }
    }
    out
}

#[test]
fn the_card_holds_the_values_that_the_core_reads() {
    for (name, bytes) in files() {
        with(name, &bytes, |gguf, model| {
            let (loading, seen) =
                opened(gguf, model, &choices(model, model.context()), &offer(), script(model));
            let mut loading = loading.expect("a card with room");
            loading.take(0, &bytes).expect("the whole file");
            let weights: Vec<_> =
                seen.borrow().buffers.iter().map(|held| held.bytes.clone()).collect();
            let fills = loading.plan().fills();
            assert_eq!(fills.landings.len(), gguf.tensors().count(), "{name}: every tensor");
            for landing in &fills.landings {
                if landing.format.kind() == GgufTensorType::F32 {
                    let spot = landing.planes[0];
                    let on_card = &weights[spot.buffer][spot.start as usize..];
                    let tensor = gguf.tensor(&landing.tensor).unwrap();
                    let stored = tensor.payload(GgufTensorType::F32).unwrap();
                    assert_eq!(&on_card[..stored.len()], stored, "{}", landing.tensor);
                    continue;
                }
                let blocks = in_the_core(gguf, landing);
                for (at, block) in blocks.chunks_exact(128).enumerate() {
                    let on_card = block_on_card(landing, &weights, at);
                    assert_eq!(on_card, block, "{name}: block {at} of {}", landing.tensor);
                }
            }
        });
    }
}

#[test]
fn the_card_holds_the_rows_that_the_engine_computes() {
    let mut rows = 0;
    for (name, bytes) in files() {
        with(name, &bytes, |gguf, model| {
            let (loading, seen) =
                opened(gguf, model, &choices(model, model.context()), &offer(), script(model));
            let loading = loading.expect("a card with room");
            for made in &loading.plan().fills().made {
                let values = model.made(made.values);
                let wanted: Vec<_> = values.iter().map(|value| value.to_bits()).collect();
                let held = strict_card::words(&seen.borrow().buffers[made.buffer].bytes);
                assert_eq!(held[..wanted.len()], wanted, "{name}: {} values", made.values);
                rows += 1;
            }
        });
    }
    assert!(rows > 0, "a model whose engine computes a row");
}

#[test]
fn a_hole_in_the_file_is_refused_for_good() {
    let bytes = file("a");
    with("a", &bytes, |gguf, model| {
        let choices = choices(model, model.context());
        let (start, _) = first_table(gguf);
        let fresh =
            || opened(gguf, model, &choices, &offer(), script(model)).0.expect("a card with room");
        let end = bytes.len() as u64;
        // Nothing came, then all but the last byte of the last tensor.
        let needed = gguf.tensors().map(|tensor| tensor.file_offset()).min().unwrap();
        let refused = fresh().finish().err();
        assert_eq!(refused, Some(Trouble::Cut { needed, given: 0 }));
        let ends = gguf.tensors().map(|one| one.file_offset() as usize + one.byte_len());
        let last = ends.max().unwrap();
        let mut loading = fresh();
        loading.take(0, &bytes[..last - 1]).expect("a part of the file");
        let given = last as u64 - 1;
        assert_eq!(loading.finish().err(), Some(Trouble::Cut { needed: given, given }));
        // A byte is missing between two chunks: what comes after does not repair it.
        let (start, hole) =
            (start + 5, Trouble::Cut { needed: start as u64 + 5, given: start as u64 + 6 });
        let mut loading = fresh();
        loading.take(0, &bytes[..start]).expect("a part of the file");
        assert_eq!(loading.take(start as u64 + 1, &bytes[start + 1..]), Err(hole.clone()));
        assert_eq!(loading.take(0, &bytes), Err(hole.clone()));
        assert_eq!(loading.finish().err(), Some(hole));
        // What comes twice is passed over, and the end of the file may be anywhere after it.
        let mut loading = fresh();
        loading.take(0, &bytes[..start]).expect("a part of the file");
        loading.take(0, &bytes).expect("the whole file");
        loading.take(end, &[]).expect("nothing more");
        loading.finish().expect("a model on its card");
    });
}

/// A file that holds one tensor otherwise.
struct Other<'s> {
    file: &'s dyn Source,
    name: &'s str,
    stored: Option<Stored>,
}

impl Source for Other<'_> {
    fn stored(&self, name: &str) -> Option<Stored> {
        if name == self.name {
            self.stored
        } else {
            self.file.stored(name)
        }
    }
}

#[test]
fn a_tensor_that_is_not_as_the_plan_reads_it_is_refused_before_the_card_opens() {
    for (file, bytes) in files() {
        with(file, &bytes, |gguf, model| {
            let choices = choices(model, model.context());
            for tensor in gguf.tensors() {
                let name = tensor.name();
                let stored = gguf.stored(name).expect("a tensor of the file");
                let kind = match stored.kind {
                    GgufTensorType::F32 => GgufTensorType::Q1,
                    _ => GgufTensorType::F32,
                };
                let others = [
                    None,
                    Some(Stored { bytes: stored.bytes / 2, ..stored }),
                    Some(Stored { bytes: stored.bytes * 2, ..stored }),
                    Some(Stored { kind, ..stored }),
                ];
                for stored in others {
                    // A card without any room is not what is wrong, and is not asked.
                    let script = strict_card::Script { room: Some(0), ..script(model) };
                    let adapter = strict_card::StrictAdapter::new(offer(), script);
                    let seen = adapter.seen.clone();
                    let other = Other { file: gguf, name, stored };
                    let refused = open(model, &choices, &other, adapter).err();
                    let wanted = Some(Trouble::Tensor(name.to_owned()));
                    assert_eq!(refused, wanted, "{file}: {stored:?}");
                    assert!(seen.borrow().waits.is_empty(), "{file}: {name}, the card is open");
                }
            }
        });
    }
}
