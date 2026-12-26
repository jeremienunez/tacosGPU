//! Scenario D09 of features/tokenizer.feature: the pieces of a stretch of
//! ordinary text, held against where the reference runtime cuts it.
//!
//! fixtures/tokenizer/piece_ends.tsv states where the program
//! `reference_pieces`, built with llama.cpp at the pinned revision, cuts 52
//! texts: none of its lines was written by the engine. The test runs with
//! the table of the classes of characters that the crate was built with:
//! the usual CI runs it with the standard one and with the tiny one.
#[path = "support/piece_record.rs"]
mod record;

use record::{cuts, ends_of};
use tacosgpu_core::text_pieces;

/// The twelve examples that the study of 2026-12-26 writes with their ends:
/// the names that the record gives them, and the ends.
const STUDY: [(&str, &[usize]); 12] = [
    ("empty", &[]),
    ("bom-space", &[5]),
    ("nel-space", &[1, 3, 4]),
    ("thai", &[15, 21]),
    ("hindi", &[3, 9, 15]),
    ("nfc-break", &[6]),
    ("nfd-break", &[1, 7]),
    ("roman", &[1, 4, 5]),
    ("long-s", &[1, 4, 7, 9, 12]),
    ("new-digit", &[1, 6]),
    ("ws2", &[1, 6, 7, 9]),
    ("implicit-control", &[5, 7, 9, 13, 15, 19]),
];

#[test]
fn bdd_d09_pieces_of_a_text() {
    // Étant donné les 52 textes du relevé des morceaux, que le runtime de référence a découpés
    let cuts = cuts();
    assert_eq!(cuts.len(), 52);

    // Quand je demande les morceaux de chaque texte
    let found: Vec<Vec<usize>> = cuts.iter().map(|cut| ends_of(&cut.text)).collect();

    // Alors chaque morceau finit où le relevé le dit
    let shown = |(cut, found): (&record::Cut, &Vec<usize>)| {
        Some(format!("{}: {found:?}, not {:?}", cut.name, cut.ends)).filter(|_| *found != cut.ends)
    };
    let differing: Vec<String> = cuts.iter().zip(&found).filter_map(shown).collect();
    assert_eq!(differing, Vec::<String>::new());

    // Et chaque morceau est une tranche du texte lui-même, d'au moins un caractère : rien n'est copié
    // `ends_of` holds each piece against the text at the place where the piece before it ended.
    let pieces: usize = found.iter().map(Vec::len).sum();
    assert_eq!(pieces, cuts.iter().map(|cut| text_pieces(&cut.text).count()).sum::<usize>());
    assert_eq!(pieces, 205);

    // Et les morceaux mis bout à bout redonnent le texte, octet pour octet
    for cut in &cuts {
        let joined: Vec<u8> = text_pieces(&cut.text).flat_map(str::bytes).collect();
        assert_eq!(joined, cut.text.as_bytes(), "{}", cut.name);
    }

    // Et un texte vide ne donne aucun morceau, et la suite des morceaux, une fois finie, ne donne plus rien
    assert_eq!(text_pieces("").next(), None);
    let mut pieces = text_pieces("a b");
    assert_eq!(
        [pieces.next(), pieces.next(), pieces.next(), pieces.next()],
        [Some("a"), Some(" b"), None, None]
    );

    // Et les douze exemples de l'étude ont dans le relevé les fins que l'étude écrit
    for (name, ends) in STUDY {
        let cut = cuts.iter().find(|cut| cut.name == name).unwrap_or_else(|| panic!("no {name}"));
        assert_eq!(cut.ends, ends, "{name}");
    }

    // Et 65 536 fois le caractère 漢 font un seul morceau de 196 608 octets
    let long = "漢".repeat(65_536);
    assert_eq!(ends_of(&long), [196_608]);

    // Et 65 536 espaces puis une lettre font deux morceaux : 65 535 espaces, puis la dernière avec la lettre
    let spaces = " ".repeat(65_536) + "A";
    assert_eq!(ends_of(&spaces), [65_535, 65_537]);

    // Et un saut de page n'est pas une fin de ligne : entre « a » et « b », il reste avec « b »
    assert_eq!(text_pieces("a\u{c}b").collect::<Vec<_>>(), ["a", "\u{c}b"]);

    // Et « Hel » puis « lo », découpés l'un après l'autre, donnent deux morceaux, et « Hello » un seul
    let parts: Vec<&str> = ["Hel", "lo"].into_iter().flat_map(text_pieces).collect();
    assert_eq!(parts, ["Hel", "lo"]);
    assert_eq!(text_pieces("Hello").collect::<Vec<_>>(), ["Hello"]);
}
