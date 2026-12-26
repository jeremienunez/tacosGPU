//! Reads the record of where the reference runtime cuts fixed texts into
//! pieces, and gives the ends of the pieces that the engine cuts.
use tacosgpu_core::text_pieces;

pub const PIECE_ENDS: &str = include_str!("../../../../fixtures/tokenizer/piece_ends.tsv");

/// A text of the record and the place after each of its pieces, in bytes.
pub struct Cut {
    pub name: &'static str,
    pub text: String,
    pub ends: Vec<usize>,
}

/// The texts of the record, in its order. The count that the record states
/// is the count of its texts, and a field written `-` holds nothing.
pub fn cuts() -> Vec<Cut> {
    let kept = PIECE_ENDS.lines().filter(|line| !line.starts_with('#'));
    let lines: Vec<Vec<&str>> = kept.map(|line| line.split('\t').collect()).collect();
    let read = |line: &Vec<&'static str>| {
        let ["pieces", name, written, count, ends] = line[..] else { panic!("{line:?}") };
        let held = |field: &'static str| Some(field).filter(|&field| field != "-");
        let hex = held(written).unwrap_or_default();
        assert!(hex.len() % 2 == 0 && hex.is_ascii(), "{name}: {hex}");
        let byte = |at: usize| u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16).unwrap();
        let text =
            String::from_utf8((0..hex.len() / 2).map(byte).collect()).expect("whole characters");
        let ends: Vec<usize> = held(ends)
            .map(|ends| ends.split(' ').map(|end| end.parse().unwrap()).collect())
            .unwrap_or_default();
        assert_eq!(count.parse(), Ok(ends.len()), "{name}");
        Cut { name, text, ends }
    };
    let cuts: Vec<Cut> = lines[1..].iter().map(read).collect();
    assert_eq!(lines[0], ["count", "texts", &cuts.len().to_string()[..]]);
    cuts
}

/// The place after each piece that the engine cuts in a text. Each piece
/// must hold a character and be the text itself where the piece before it
/// ended: nothing copied, nothing left out, nothing twice.
pub fn ends_of(text: &str) -> Vec<usize> {
    let mut end = 0;
    let ends = text_pieces(text).map(|piece| {
        assert!(!piece.is_empty(), "an empty piece at byte {end}");
        assert!(
            core::ptr::eq(piece.as_ptr(), text[end..].as_ptr()),
            "a piece is not the text at byte {end}"
        );
        end += piece.len();
        end
    });
    let ends: Vec<usize> = ends.collect();
    assert_eq!(end, text.len(), "the pieces stop before the end of the text");
    ends
}
