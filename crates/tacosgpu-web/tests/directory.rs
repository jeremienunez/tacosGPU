//! The start of a model file: what it says of the whole, before any weight is read. The large
//! files are those that the project publishes, by their own tensors, without their weights.
#[path = "support/paper.rs"]
mod paper;
#[path = "../../tacosgpu-gpu/tests/support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use paper::{published, Paper};
use small_files::hybrid::file::record::{self, directory, PINNED};
use small_files::hybrid::file::{directory as small, laid, written};
use small_files::strict_card::{Seen, StrictCard};
use small_files::{choices, file, loaded, offer, opened, script, with, HYBRIDS};
use std::cell::RefCell;
use tacosgpu_core::{Gguf, GgufTensorType};
use tacosgpu_gpu::{Loading, Source, Stored};
use tacosgpu_web::card::import;
use tacosgpu_web::file::{Admitted, Arrival, Digest, File, Start, PIECE};
use tacosgpu_web::{Failure, Refusal};

/// Each payload of a file starts at a multiple of this.
const ALIGNMENT: u64 = 32;
/// The bytes that 32 bits address.
const ADDRESSED: u64 = 1 << 32;

/// A file whose weights are all zero: it holds its directory alone, whatever its length.
struct Hollow {
    directory: Vec<u8>,
    size: u64,
    /// Each reading: where it starts, and the bytes that it asks for.
    asked: RefCell<Vec<(u64, usize)>>,
}

impl File for Hollow {
    fn size(&self) -> u64 {
        self.size
    }

    fn read(&self, start: u64, row: &mut [u8]) -> usize {
        self.asked.borrow_mut().push((start, row.len()));
        let held = self.directory.get(start as usize..).unwrap_or_default();
        row.fill(0);
        let count = row.len().min(held.len());
        row[..count].copy_from_slice(&held[..count]);
        row.len()
    }
}

/// A file with this directory, and where it holds each tensor: counted here on 64 bits, with no
/// code of the engine.
fn hollow(written: &directory::Directory) -> (Hollow, Vec<(String, Stored)>) {
    let directory = written.bytes();
    let mut next = (directory.len() as u64).next_multiple_of(ALIGNMENT);
    let mut places = Vec::new();
    for tensor in &written.tensors {
        let values: u64 = tensor.dims.iter().product();
        let (bytes, kind) = match tensor.kind {
            directory::F32_ID => (4 * values, GgufTensorType::F32),
            _ => (values / 128 * 28, GgufTensorType::Ptq1),
        };
        places.push((tensor.name.clone(), Stored { start: next, bytes, kind }));
        next += bytes.next_multiple_of(ALIGNMENT);
    }
    (Hollow { directory, size: next, asked: RefCell::default() }, places)
}

/// Read the start of `file`. Every reading follows the one before it.
fn started(file: &Hollow) -> Result<Start, Failure> {
    let (size, directory) = (file.size, file.directory.len() as u64);
    let list = [Admitted { name: "large.gguf", size, directory, digest: [0; Digest::BYTES] }];
    let mut arrival = Arrival::new(file, &list).expect("a file of this length");
    let start = Start::read(&mut arrival);
    let mut next = 0;
    for &(from, bytes) in file.asked.borrow().iter() {
        assert_eq!(from, next);
        next += bytes as u64;
    }
    assert_eq!(arrival.came(), next);
    // It stops with the directory: no more than as much again was read after its end.
    assert!(next <= (2 * file.directory.len() + PIECE) as u64, "{next}");
    start
}

#[test]
fn bdd_w47_large_file() {
    let mut beyond = 0;
    // Étant donné un répertoire dont des tenseurs commencent au-delà de ce que le WASM adresse
    for (name, record) in PINNED {
        let (file, places) = hollow(&record::directory(record));
        let past = places.iter().filter(|(_, place)| place.start >= ADDRESSED).count();
        beyond += past;
        // Quand le worker calcule les morceaux à lire et leur destination
        let start = started(&file);
        if usize::try_from(file.size).is_err() {
            // Et un modèle hors de portée est refusé avant la lecture des poids, avec la raison
            assert!(past > 0, "{name}");
            let refusal = Refusal::from(start.err().expect("a file too large"));
            assert_eq!(refusal.code, Failure::ModelTooLarge, "{name}");
            assert!(refusal.says.contains("larger than what this machine addresses"));
            continue;
        }
        // Alors chaque position est exacte
        let start = start.unwrap_or_else(|failure| panic!("{name}: {failure:?}"));
        let read: Result<(), Failure> = start.directory().with(|gguf| {
            assert_eq!(gguf.tensor_len(), places.len());
            for (tensor, place) in &places {
                assert_eq!(gguf.stored(tensor), Some(*place), "{name}: {tensor}");
            }
            Ok(())
        });
        assert_eq!(read, Ok(()), "{name}");
    }
    assert!(beyond > 0, "one of the files goes past 32 bits");

    // A directory past 64 bits is out of the reach of every machine.
    let mut endless = record::directory(PINNED[0].1);
    for tensor in &mut endless.tensors[..3] {
        (tensor.kind, tensor.dims) = (directory::F32_ID, vec![1 << 61]);
    }
    let file = Hollow { directory: endless.bytes(), size: u64::MAX, asked: RefCell::default() };
    assert_eq!(started(&file).err(), Some(Failure::ModelTooLarge));
}

/// Open a small model, its tensors where `gguf` says, on a strict card that holds nothing yet.
fn empty(name: &str, gguf: &Gguf<'_, '_>) -> (Loading<StrictCard>, Seen) {
    with(name, &file(name), |_, model| {
        let (loading, seen) =
            opened(gguf, model, &choices(model, model.context()), &offer(), script(model));
        (loading.expect("a card with room"), seen)
    })
}

/// What a card holds in each of its buffers.
fn held(seen: &Seen) -> Vec<Vec<u8>> {
    let seen = seen.borrow();
    assert!(!seen.buffers.is_empty() && !seen.closed);
    seen.buffers.iter().map(|buffer| buffer.bytes.clone()).collect()
}

/// What a card holds once the whole file of a small model was given at once.
fn given_at_once(name: &str) -> Vec<Vec<u8>> {
    let bytes = file(name);
    with(name, &bytes, |gguf, model| {
        let context = choices(model, model.context());
        let (ready, seen) = loaded((gguf, &bytes), model, &context, &offer(), script(model));
        let _ready = ready.expect("a model on its card");
        held(&seen)
    })
}

#[test]
fn the_weights_that_came_with_the_directory_are_laid_too() {
    for name in HYBRIDS {
        let expected = given_at_once(name);
        // The directory ends inside the first piece, with it, or after it.
        for end in [PIECE - 4096, PIECE, PIECE + 32] {
            let mut padded = small(name);
            padded.set("general.description", directory::text(""));
            let words = "-".repeat(end - padded.bytes().len());
            padded.set("general.description", directory::text(&words));
            let bytes = written(name, &padded);
            let (paper, list) = (Paper::by(PIECE, &bytes), [published(&bytes)]);
            let mut arrival = Arrival::new(&paper, &list).expect("a file of this length");
            let start = Start::read(&mut arrival).expect("a directory");
            assert_eq!(start.bytes().len(), if end > PIECE { bytes.len() } else { PIECE });
            let read: Result<(), Refusal> = start.directory().with(|gguf| {
                assert_eq!(gguf.data_offset(), end);
                let (loading, seen) = empty(name, gguf);
                let _ready = import(arrival, start.bytes(), loading)?;
                assert!(held(&seen) == expected, "{name}: {end}");
                Ok(())
            });
            assert_eq!(read, Ok(()), "{name}: {end}");
        }
    }
}

#[test]
fn weights_past_32_bits_land_where_those_of_the_small_file_do() {
    if usize::try_from(ADDRESSED).is_err() {
        return; // Such a directory is refused here, as the scenario shows.
    }
    for name in HYBRIDS {
        let expected = given_at_once(name);
        let mut far = small(name);
        // A tensor that no block takes comes first. It is longer than 32 bits count.
        let dims = vec![ADDRESSED / 4, 2];
        far.tensors.insert(0, directory::Tensor { name: "before".into(), kind: 0, dims });
        let (far, places) = hollow(&far);
        let (bytes, near) = laid(name, &small(name));
        small_files::hybrid::opened(&far.directory, false, |gguf| {
            let (mut loading, seen) = empty(name, gguf);
            for ((tensor, place), (same, range)) in places[1..].iter().zip(near) {
                assert!(*tensor == same && place.start > ADDRESSED);
                // One piece ends and another one starts inside each tensor.
                let (first, rest) = bytes[range].split_at(place.bytes as usize / 3);
                loading.take(place.start, first).expect("its first bytes");
                loading.take(place.start + first.len() as u64, rest).expect("the rest of it");
            }
            let _ready = loading.finish().expect("a model on its card");
            assert!(held(&seen) == expected, "{name}");
        });
    }
}

#[test]
fn a_file_without_a_whole_directory_is_refused_by_its_start() {
    let bytes = file(HYBRIDS[0]);
    let refused = |bytes: &[u8]| {
        let (paper, list) = (Paper::by(PIECE, bytes), [published(bytes)]);
        Start::read(&mut Arrival::new(&paper, &list).expect("a file of this length")).err()
    };
    assert_eq!(refused(&bytes), None);
    let written = small(HYBRIDS[0]).bytes().len();
    for kept in [1, 3, 23, 24, written / 2, written - 1] {
        assert_eq!(refused(&bytes[..kept]), Some(Failure::ModelCut), "{kept}");
    }
    // The bytes of another format, as long as a large model: nothing is read after the first.
    let other = b"PK\x03\x04 another format".to_vec();
    let file = Hollow { directory: other, size: ADDRESSED, asked: RefCell::default() };
    assert_eq!(started(&file).err(), Some(Failure::InvalidModel));
    assert_eq!(*file.asked.borrow(), [(0, PIECE)]);
}
