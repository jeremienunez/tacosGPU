//! Scenario D11 of features/tokenizer.feature: the campaign of pieces, the
//! cut of the engine against the cut of the reference runtime on 133,481
//! texts.
//!
//! The two files of the campaign are too large for the repository:
//! scripts/reference_campaign.py writes them again, always the same, with
//! the program `reference_pieces` built with llama.cpp at the pinned
//! revision. The test is ignored by default. Write the files in an empty
//! folder as docs/TOKENIZER.md says, then run, for each table:
//!
//! ```sh
//! TACOSGPU_PIECE_CAMPAIGN=/path/folder \
//!   cargo test --release -p tacosgpu-core --test pieces_campaign -- --ignored
//! TACOSGPU_PIECE_CAMPAIGN=/path/folder \
//!   cargo test --release -p tacosgpu-core --features tiny-character-table \
//!   --test pieces_campaign -- --ignored
//! ```
#[path = "support/piece_record.rs"]
#[allow(dead_code)]
mod record;

use record::ends_of;

const VARIABLE: &str = "TACOSGPU_PIECE_CAMPAIGN";

/// The little-endian 32-bit numbers of a file.
fn numbers(file: &[u8]) -> Vec<usize> {
    assert_eq!(file.len() % 4, 0);
    file.chunks_exact(4).map(|four| u32::from_le_bytes(four.try_into().unwrap()) as usize).collect()
}

#[ignore = "needs the two files of the campaign of pieces: see docs/TOKENIZER.md"]
#[test]
fn bdd_d11_pieces_campaign() {
    // Étant donné les 133 481 textes de la campagne et les fins de morceaux que le runtime de référence leur donne
    let folder = std::env::var(VARIABLE)
        .unwrap_or_else(|_| panic!("set {VARIABLE} to the folder of the campaign of pieces"));
    let read = |name: &str| {
        let path = std::path::Path::new(&folder).join(name);
        std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    };
    let (cases, reference) = (read("cases.bin"), numbers(&read("ends.bin")));
    let mut texts = Vec::new();
    let mut at = 0;
    while at < cases.len() {
        let length = numbers(&cases[at..at + 4])[0];
        texts.push(std::str::from_utf8(&cases[at + 4..at + 4 + length]).expect("whole characters"));
        at += 4 + length;
    }
    assert_eq!(texts.len(), 133_481);

    // Quand je demande les morceaux de chaque texte
    // Alors les 3 583 260 fins sont celles du runtime de référence, sans un seul écart
    let (mut place, mut ends, mut differing) = (0, 0, Vec::new());
    for (number, text) in texts.iter().enumerate() {
        let count = reference[place];
        let expected = &reference[place + 1..place + 1 + count];
        place += 1 + count;
        ends += count;
        // Et les morceaux de chaque texte sont des tranches du texte qui, mises bout à bout, le redonnent
        // `ends_of` holds each piece against the text at the place where the piece before it ended.
        let found = ends_of(text);
        if found != expected && differing.len() < 8 {
            let shown: String = text.chars().take(40).collect();
            differing.push(format!(
                "text {number} {shown:?}: {:?}, not {:?}",
                &found[..8.min(found.len())],
                &expected[..8.min(count)]
            ));
        }
    }
    assert_eq!(differing, Vec::<String>::new());
    assert_eq!((place, ends), (reference.len(), 3_583_260));
}
