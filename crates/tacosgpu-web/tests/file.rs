//! The model file while it arrives: read piece by piece, its SHA-256 counted on the way, and no
//! model before the whole of it was checked. The files are the small models of the engine, and the
//! card is the one of tests/support/strict_card.rs in the GPU crate.
#[path = "support/paper.rs"]
mod paper;
#[path = "../../tacosgpu-gpu/tests/support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use paper::{published, Paper};
use small_files::strict_card::{Seen, StrictCard};
use small_files::{choices, file, offer, opened, script, with, DENSE, HYBRIDS};
use tacosgpu_core::sha256;
use tacosgpu_gpu::OnCard;
use tacosgpu_web::card::import;
use tacosgpu_web::file::{Admitted, Arrival, Digest, PIECE};
use tacosgpu_web::{Bonsai, Failure, Refusal};

/// The block of a SHA-256: pieces are cut before, at and after its ends.
const BLOCK: usize = 64;

/// The small models, each with its whole file.
fn files() -> impl Iterator<Item = (&'static str, Vec<u8>)> {
    HYBRIDS.into_iter().chain([DENSE]).map(|name| (name, file(name)))
}

/// Read `paper` towards a strict card that holds nothing yet, as the file `bytes` of a model.
fn imported(
    name: &str,
    bytes: &[u8],
    paper: &Paper,
    list: &[Admitted],
) -> (Result<OnCard<StrictCard>, Refusal>, Seen) {
    with(name, bytes, |gguf, model| {
        let choices = choices(model, model.context());
        let (loading, seen) = opened(gguf, model, &choices, &offer(), script(model));
        let arrival = Arrival::new(paper, list).expect("a file of this length");
        (import(arrival, &[], loading.expect("a card with room")), seen)
    })
}

/// The SHA-256 that is counted while `paper` is read to its end.
fn counted(paper: &Paper, list: &[Admitted]) -> [u8; Digest::BYTES] {
    let mut arrival = Arrival::new(paper, list).expect("a file of this length");
    let mut row = vec![0; PIECE];
    while arrival.left() > 0 {
        arrival.read(&mut row).expect("the next bytes");
    }
    arrival.digest()
}

#[test]
fn bdd_w46_digest_first() {
    for (name, bytes) in files() {
        let list = [published(&bytes)];
        let piece = bytes.len().div_ceil(5);
        // Étant donné un fichier dont un octet diffère dans le premier, le dernier ou un morceau du
        // milieu
        for place in [0, piece - 1, 2 * piece, 3 * piece - 1, 4 * piece, bytes.len() - 1] {
            let mut other = bytes.clone();
            other[place] ^= 1;
            let paper = Paper::by(piece, &other);
            // Alors l'empreinte calculée au fil de l'eau est celle du fichier entier
            assert_eq!(counted(&paper, &list), sha256(&other), "{name}: {place}");
            // Et le modèle n'est jamais annoncé prêt et aucun token ne sort : sur la carte, qui a
            // pourtant reçu les poids, puis sur le processeur
            let (refused, seen) = imported(name, &bytes, &paper, &list);
            assert_eq!(refused.err().map(|one| one.code), Some(Failure::InvalidModel), "{name}");
            let seen = seen.borrow();
            assert!(seen.submissions.is_empty() && seen.closed, "{name}: {place}");
            let held = Bonsai::admitted(&paper, &list);
            assert_eq!(held.err(), Some(Failure::InvalidModel), "{name}: {place}");
        }
        // The published file is taken, by the same pieces.
        let paper = Paper::by(piece, &bytes);
        let (ready, seen) = imported(name, &bytes, &paper, &list);
        ready.expect("a model on its card");
        assert!(!seen.borrow().submissions.is_empty(), "{name}: one token for nothing");
        assert!(Bonsai::admitted(&paper, &list).is_ok(), "{name}");
    }
}

#[test]
fn a_digest_does_not_depend_on_the_cuts() {
    let bytes: Vec<u8> = (0..5 * BLOCK + 9).map(|at| (at * 31 % 251) as u8).collect();
    // Every length around the ends of the blocks, where the padding takes one block or two.
    for length in 0..bytes.len() {
        let (bytes, whole) = (&bytes[..length], sha256(&bytes[..length]));
        for by in [1, 7, BLOCK - 1, BLOCK, BLOCK + 1, 3 * BLOCK, length.max(1)] {
            let mut digest = Digest::new();
            for (at, piece) in bytes.chunks(by).enumerate() {
                assert_eq!(digest.so_far(), sha256(&bytes[..at * by]), "{length} by {by}");
                digest.take(piece);
                digest.take(&[]);
            }
            assert_eq!(digest.so_far(), whole, "{length} by {by}");
        }
    }
}

#[test]
fn a_file_of_another_length_is_not_read() {
    let bytes = file(DENSE);
    let list = [published(&bytes), published(&bytes[1..])];
    for length in [0, 1, bytes.len() - 2] {
        let paper = Paper::by(PIECE, &bytes[..length]);
        assert_eq!(Arrival::new(&paper, &list).err(), Some(Failure::InvalidModel), "{length}");
        assert_eq!(Bonsai::open(&paper).err(), Some(Failure::InvalidModel), "{length}");
        assert!(paper.asked.borrow().is_empty(), "{length}");
    }
    // Two published files may share a list: the length chooses, and the digest proves.
    for bytes in [&bytes[..], &bytes[1..]] {
        assert!(Bonsai::admitted(&Paper::by(PIECE, bytes), &list).is_ok());
    }
}

#[test]
fn a_file_that_is_cut_while_it_is_read_is_refused_with_this_reason() {
    for (name, bytes) in files() {
        let (list, piece) = ([published(&bytes)], bytes.len().div_ceil(5));
        for kept in [0, 1, piece, 2 * piece + 1, bytes.len() - 1] {
            let paper = Paper::by(piece, &bytes).cut(kept);
            assert_eq!(Bonsai::admitted(&paper, &list).err(), Some(Failure::ModelCut), "{kept}");
            let paper = Paper::by(piece, &bytes).cut(kept);
            let (refused, seen) = imported(name, &bytes, &paper, &list);
            assert_eq!(refused.err().map(|one| one.code), Some(Failure::ModelCut), "{kept}");
            assert!(seen.borrow().submissions.is_empty() && seen.borrow().closed, "{kept}");
            // What came is not asked for again, and nothing is read after the cut.
            let asked = paper.asked.borrow();
            let starts: Vec<u64> = asked.iter().map(|&(start, _)| start).collect();
            let mut expected: Vec<u64> = (0..kept).step_by(piece).map(|at| at as u64).collect();
            expected.push(kept as u64);
            assert_eq!(starts, expected, "{name}: {kept}");
        }
    }
}
