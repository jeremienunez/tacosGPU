//! Scenarios X07 and X08 of features/text.feature: the parts of a text
//! joined before the cut, and the bytes of the tokens that come out given
//! back as whole characters.
//!
//! The small vocabulary is the one of fixtures/text, and the tokens of the
//! conversations are those that llama.cpp gave. For the text out, the
//! expected text is what the standard library of Rust gives for the whole
//! row of bytes: the test holds each way to cut the row against it.
#[path = "support/conversation_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;

use support::{bytes_of_tokens, named, recorded, small, tokens_of, FILL, SMALL};
use tacosgpu_core::{JoinedText, Markers, Message, Role, TextOut, TextRefusal};

/// Rows of bytes that are a text.
const GOOD: [&[u8]; 11] = [
    b"",
    b"a",
    "\u{e9}".as_bytes(),
    "\u{20ac}".as_bytes(),
    "\u{1f600}".as_bytes(),
    "th\u{e9} \u{e8} \u{1f600}".as_bytes(),
    "a\u{e9}\u{20ac}\u{1f600}".as_bytes(),
    "\u{7ff}\u{800}".as_bytes(),
    "\u{d7ff}\u{e000}".as_bytes(),
    "\u{ffff}\u{10000}".as_bytes(),
    "\u{10ffff}\u{fffd}".as_bytes(),
];
/// Rows of bytes that are not: a byte that begins nothing, a character
/// written too long, a surrogate, a code point past the last one, a
/// character cut short, and bytes of other characters in the place of an end.
const BAD: [&[u8]; 20] = [
    &[0x80],
    &[0xBF, 0x61],
    &[0xC0, 0x80],
    &[0xC1, 0xBF],
    &[0xE0, 0x80, 0x80],
    &[0xE0, 0x9F, 0xBF],
    &[0xED, 0xA0, 0x80],
    &[0xF0, 0x8F, 0xBF, 0xBF],
    &[0xF4, 0x90, 0x80, 0x80],
    &[0xF5, 0x80, 0x80, 0x80],
    &[0xFE, 0xFF],
    &[0xC3],
    &[0xE2, 0x82],
    &[0xF0, 0x9F, 0x98],
    &[0xF0, 0x9F, 0x98, 0x41],
    &[0xE2, 0x28, 0xA1],
    &[0x61, 0xF0, 0x9F, 0x98, 0x62],
    &[0xE2, 0x82, 0xE2, 0x82, 0xAC],
    &[0xF0, 0x9F, 0xF0, 0x9F, 0x98, 0x80],
    &[0x80, 0xC3, 0xC3, 0xA9, 0xF4, 0x8F, 0xBF],
];

/// What some bytes give. A call that gives some text is tried with no row,
/// then with a row one byte short, then with the row that it asks for: a
/// refusal must give the same length each time and take nothing.
fn pushed(out: &mut TextOut, bytes: &[u8]) -> String {
    let before = *out;
    let needed = match out.push(bytes, &mut []) {
        // Nothing comes out: the bytes are taken, and wait.
        Ok(text) => return text.to_string(),
        Err(TextRefusal::RowTooShort { bytes }) => bytes,
        Err(other) => panic!("{other}"),
    };
    let refused = Err(TextRefusal::RowTooShort { bytes: needed });
    assert_eq!(out.push(bytes, &mut vec![0xA5; needed - 1]), refused);
    assert_eq!(*out, before, "a refusal takes nothing");
    let mut row = vec![0xA5; needed];
    let text = out.push(bytes, &mut row).expect("a row of the length asked for").to_string();
    assert_eq!(text.len(), needed);
    text
}

/// The text that comes out when a row of bytes is cut at the places that the
/// bits of `cuts` name, then ends.
fn in_pieces(bytes: &[u8], cuts: usize) -> String {
    let mut out = TextOut::new();
    let (mut text, mut start) = (String::new(), 0);
    for place in 1..=bytes.len() {
        if place == bytes.len() || cuts >> (place - 1) & 1 == 1 {
            text += &pushed(&mut out, &bytes[start..place]);
            assert!(out.waiting().len() <= 3);
            start = place;
        }
    }
    text += out.end();
    assert_eq!((out.waiting().len(), out.end()), (0, ""));
    text
}

#[test]
fn bdd_x07_parts_joined() {
    // Étant donné le petit vocabulaire, où « Hello » est un token, et une rangée de 16 octets prêtée pour un texte
    let talks = recorded(SMALL);
    let mut row = [0xA5_u8; 16];
    small(|tokenizer| {
        let cut = |text: &str| {
            let mut tokens = [FILL; 8];
            let count = tokenizer.encode(text, Markers::AsText, &mut [FILL; 63], &mut tokens);
            tokens[..count.unwrap()].to_vec()
        };

        // Quand le texte arrive en morceaux
        let mut joined = JoinedText::new(&mut row);
        assert_eq!(joined.push(b"Hel"), Ok(()));
        assert_eq!(joined.push(b"lo"), Ok(()));

        // Alors « Hel » puis « lo », joints, donnent le token de « Hello » ; découpés à part, ils donnent quatre tokens, dont aucun n'est celui-là
        assert_eq!((joined.text(), joined.len()), (Ok("Hello"), 5));
        assert_eq!(cut(joined.text().unwrap()), [269]);
        assert_eq!([cut("Hel"), cut("lo")], [[266, 117], [117, 120]]);

        // Et la conversation dont la question a été jointe donne les tokens du relevé
        let question = [Message { role: Role::User, text: joined.text().unwrap() }];
        let recorded = named(&talks, "one-question");
        assert_eq!(tokens_of(tokenizer, &question).ok(), recorded.text);
    });

    // Et un caractère de deux octets qui arrive en deux morceaux est un caractère une fois joint ; tant que le second manque, le texte est refusé avec la place du premier
    let mut joined = JoinedText::new(&mut row);
    assert_eq!(joined.push(b"th\xC3"), Ok(()));
    assert_eq!(joined.text(), Err(TextRefusal::NotText { place: 2 }));
    assert_eq!(joined.push(b"\xA9"), Ok(()));
    assert_eq!((joined.text(), joined.len()), (Ok("th\u{e9}"), 4));

    // Et un morceau qui ne tient pas est refusé en entier, avec la longueur que la rangée devrait avoir
    assert_eq!(joined.push(b"0123456789ab"), Ok(()));
    assert_eq!((joined.len(), joined.text().map(str::len)), (16, Ok(16)));
    assert_eq!(joined.push(b"c"), Err(TextRefusal::RowTooShort { bytes: 17 }));
    assert_eq!(joined.len(), 16);
    joined.clear();
    assert_eq!(joined.push(b"0123456789"), Ok(()));
    assert_eq!(joined.push(b"abcdefg"), Err(TextRefusal::RowTooShort { bytes: 17 }));
    assert_eq!(joined.len(), 10);

    // Et après ce refus, le morceau suivant et le texte sont refusés : il manquerait un morceau
    assert_eq!(joined.push(b"h"), Err(TextRefusal::PartMissing));
    assert_eq!(joined.push(b""), Err(TextRefusal::PartMissing));
    assert_eq!(joined.text(), Err(TextRefusal::PartMissing));

    // Et une fois vidée, la rangée sert à un nouveau texte, jusqu'à son dernier octet
    joined.clear();
    assert_eq!((joined.len(), joined.is_empty(), joined.text()), (0, true, Ok("")));
    assert_eq!(joined.push(b"0123456789abcdef"), Ok(()));
    assert_eq!(joined.text(), Ok("0123456789abcdef"));

    // Et des octets qui ne sont pas du texte sont refusés avec la place du premier qui n'appartient à aucun caractère
    for (bytes, place) in
        [(&b"a\xFFb"[..], 1), (b"ab\xE2\x82", 2), (b"\x80", 0), (b"abc\xED\xA0\x80", 3)]
    {
        joined.clear();
        assert_eq!(joined.push(bytes), Ok(()));
        assert_eq!(joined.text(), Err(TextRefusal::NotText { place }), "{bytes:?}");
    }

    // Et un morceau vide ne change rien, et une rangée sans morceau donne le texte vide
    joined.clear();
    assert_eq!((joined.push(b""), joined.text(), joined.is_empty()), (Ok(()), Ok(""), true));
    assert_eq!((joined.push(b"a"), joined.push(b""), joined.text()), (Ok(()), Ok(()), Ok("a")));
    let mut none = JoinedText::new(&mut []);
    assert_eq!(none.push(b""), Ok(()));
    assert_eq!(none.text(), Ok(""));
    assert_eq!(none.push(b"a"), Err(TextRefusal::RowTooShort { bytes: 1 }));
}

#[test]
fn bdd_x08_text_out() {
    // Étant donné les tokens du petit vocabulaire pour « thé è 😀 », où deux caractères sont partagés entre deux tokens
    let talks = recorded(SMALL);
    let shared = named(&talks, "shared-characters");
    let text = "th\u{e9} \u{e8} \u{1f600}";
    assert_eq!(shared.given, [(Role::User, text.to_string())]);
    let tokens = &shared.parts[3].tokens;
    assert_eq!(tokens[..], [125, 113, 273, 41, 204, 177, 41, 278, 279]);
    let bytes: Vec<Vec<u8>> = small(|tokenizer| {
        tokens.iter().map(|&token| bytes_of_tokens(tokenizer, &[token])).collect()
    });
    assert_eq!(bytes[4..6], [[0xC3], [0xA8]]);
    assert_eq!(bytes[7..], [[0xF0, 0x9F], [0x98, 0x80]]);

    // Quand les octets de chaque token entrent, l'un après l'autre
    let mut out = TextOut::new();
    let pieces: Vec<(String, usize)> = bytes
        .iter()
        .map(|bytes| {
            let piece = pushed(&mut out, bytes);
            (piece, out.waiting().len())
        })
        .collect();

    // Alors rien ne sort avant le dernier octet d'un caractère, et le caractère sort entier
    let wanted = [("t", 0), ("h", 0), ("\u{e9}", 0), (" ", 0), ("", 1), ("\u{e8}", 0), (" ", 0)];
    let found: Vec<(&str, usize)> =
        pieces.iter().map(|(piece, waits)| (&piece[..], *waits)).collect();
    assert_eq!(found, [&wanted[..], &[("", 2), ("\u{1f600}", 0)]].concat());

    // Et les morceaux sortis, bout à bout, sont le texte, et rien n'attend à la fin
    let whole: String = pieces.iter().map(|(piece, _)| &piece[..]).collect();
    assert_eq!((&whole[..], out.waiting().len()), (text, 0));
    assert_eq!(out.end(), "");

    // Et pour chacune des 31 suites d'octets, bonnes et mauvaises, et chaque façon de la couper, soit 2 944 découpes, les morceaux sortis puis la fin sont ce que la bibliothèque standard de Rust donne pour la suite entière, et jamais plus de trois octets n'attendent
    let rows: Vec<&[u8]> = GOOD.iter().chain(&BAD).copied().collect();
    assert_eq!(rows.len(), 31);
    let mut ways = 0;
    for bytes in &rows {
        let wanted = String::from_utf8_lossy(bytes);
        assert_eq!(wanted.contains('\u{fffd}'), BAD.contains(bytes) || bytes.ends_with(&[0xBD]));
        for cuts in 0..1_usize << bytes.len().saturating_sub(1) {
            assert_eq!(in_pieces(bytes, cuts), wanted, "{bytes:02x?} cut at {cuts:b}");
            ways += 1;
        }
    }
    assert_eq!(ways, 2_944);

    // Et des octets qui ne peuvent être aucun caractère donnent U+FFFD, une fois pour chaque plus longue suite qui commence un caractère sans pouvoir le finir
    for (bytes, wanted) in [
        (&[0xF0, 0x9F, 0x98, 0x41][..], "\u{fffd}A"),
        (&[0xE0, 0x80], "\u{fffd}\u{fffd}"),
        (&[0xC0, 0xAF], "\u{fffd}\u{fffd}"),
        (&[0xED, 0xA0, 0x80], "\u{fffd}\u{fffd}\u{fffd}"),
        (&[0xF4, 0x90, 0x80, 0x80], "\u{fffd}\u{fffd}\u{fffd}\u{fffd}"),
        (&[0xE2, 0x82, 0xE2, 0x82, 0xAC], "\u{fffd}\u{20ac}"),
        (&[0x61, 0xF0, 0x9F, 0x98, 0x62], "a\u{fffd}b"),
    ] {
        assert_eq!(in_pieces(bytes, 0), wanted, "{bytes:02x?}");
    }

    // Et une suite coupée court à la fin donne U+FFFD une fois, puis plus rien n'attend
    for bytes in [&[0xC3][..], &[0xE2, 0x82], &[0xF0, 0x9F, 0x98]] {
        let mut out = TextOut::new();
        assert_eq!((pushed(&mut out, bytes), out.waiting()), (String::new(), bytes));
        assert_eq!((out.end(), out.waiting().len(), out.end()), ("\u{fffd}", 0, ""));
    }

    // Et une rangée trop courte d'un octet est refusée avec la longueur qu'elle doit avoir, rien n'est pris, et le même appel avec cette longueur donne le texte
    let mut out = TextOut::new();
    assert_eq!(out.push(&[0x61, 0xF0, 0x9F], &mut [0xA5; 1]), Ok("a"));
    let waited = out;
    let mut short = [0xA5_u8; 7];
    let refused = Err(TextRefusal::RowTooShort { bytes: 8 });
    assert_eq!(out.push(&[0x98, 0x80, 0xFF, 0x62, 0xC3], &mut short), refused);
    assert_eq!(short, [0xA5; 7]);
    assert_eq!((out, out.waiting()), (waited, &[0xF0, 0x9F][..]));
    let mut exact = [0xA5_u8; 8];
    assert_eq!(out.push(&[0x98, 0x80, 0xFF, 0x62, 0xC3], &mut exact), Ok("\u{1f600}\u{fffd}b"));
    assert_eq!(out.waiting(), [0xC3]);

    // Et une rangée plus longue garde sa fin intacte
    let mut longer = [0xA5_u8; 6];
    assert_eq!(out.push(&[0xA9, 0x21], &mut longer), Ok("\u{e9}!"));
    assert_eq!(longer, [0xC3, 0xA9, 0x21, 0xA5, 0xA5, 0xA5]);
}

/// The row that holds the text of any token of some length, whatever waits before it.
#[test]
fn row_of_the_longest_token() {
    for length in 0..6 {
        let mut row = vec![b'x'; TextOut::row_len(length).unwrap()];
        // Three bytes wait, then each byte is no character: each takes its own replacement.
        for waiting in [&[][..], &[0xC3], &[0xE2, 0x82], &[0xF0, 0x9F, 0x98]] {
            for byte in [b'a', 0x80, 0xBF, 0xC3, 0xF0, 0xFF] {
                let mut output = TextOut::new();
                assert_eq!(output.push(waiting, &mut row), Ok(""));
                assert!(output.push(&vec![byte; length], &mut row).is_ok(), "{length} {byte:x}");
            }
        }
    }
    assert!(TextOut::row_len(usize::MAX / 3 - 3).is_some());
    for length in [usize::MAX / 3 - 2, usize::MAX - 2, usize::MAX] {
        assert_eq!(TextOut::row_len(length), None, "{length}");
    }
}
