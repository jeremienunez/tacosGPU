//! Scenarios D12, D13 and D14 of features/tokenizer.feature: the vocabulary
//! of a hybrid file read, a token that it sets aside given back as text, and
//! a text cut as the reference runtime of these files cuts it.
//!
//! The file of the small hybrid vocabulary is built in memory from
//! fixtures/hybrid/small_vocabulary.tsv: the small vocabulary of the
//! tokenizer with the cut `qwen35`, a first token, five merges that tell a
//! combining mark from another character, and three tokens set aside.
//! fixtures/hybrid/small_tokens.tsv and shared_tokens.tsv state what the
//! program `llama-tokenize` of the reference runtime of the hybrid files
//! gives with that file, for 37 texts written for it and for the 111 texts
//! of the tokenizer. fixtures/hybrid/character_marks.tsv states the
//! combining marks that its source holds.
//!
//! One more test reads the vocabulary of the pinned hybrid files themselves. They
//! are no part of the repository: it runs only when it is asked for (`--ignored`).
//!
//! | Variable | What it gives | Without it |
//! |---|---|---|
//! | `TACOSGPU_HYBRID_MODELS` | the directory of the pinned files | the test fails |
//! | `TACOSGPU_HYBRID_FILES` | the files to read, by name: `2b,4b` | all four |
//! | `TACOSGPU_HYBRID_TOKEN_RECORDS` | more records of tokens, written as fixtures/hybrid/real_tokens.tsv, their paths between commas | the committed record only |
//!
//! A file that is absent is printed as ignored.
#[path = "support/token_calls.rs"]
mod calls;
#[path = "support/vocabulary_record.rs"]
#[allow(dead_code)]
mod support;

use calls::{bytes_of_token, bytes_of_tokens, differing, not_found_again, tokens_of, FILL};
use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use support::directory::{integers, text, u32_value, value};
use support::{fingerprint, lines, recorded, Recorded, Vocabulary};
use support::{CONTROL, ORDINARY, UNUSED, USER_DEFINED};
use tacosgpu_core::{
    character_class, is_combining_mark, text_pieces, text_pieces_as, CharacterClass, Gguf,
    GgufError, GgufLimits, Markers, TextCut, TextOut, TokenKind, Tokenizer, TokenizerRefusal,
    TokenizerRows,
};

const VOCABULARY: &str = include_str!("../../../fixtures/hybrid/small_vocabulary.tsv");
const TOKENS: &str = include_str!("../../../fixtures/hybrid/small_tokens.tsv");
const SHARED: &str = include_str!("../../../fixtures/hybrid/shared_tokens.tsv");
const FIRST_RECORD: &str = include_str!("../../../fixtures/tokenizer/small_tokens.tsv");
const MARKS: &str = include_str!("../../../fixtures/hybrid/character_marks.tsv");
const PRE: &str = "tokenizer.ggml.pre";
const FIRST: &str = "tokenizer.ggml.bos_token_id";
const ADD_FIRST: &str = "tokenizer.ggml.add_bos_token";
/// The place of the key of the first token among the pairs of the record.
const FIRST_PAIR: usize = 9;
/// The tokens and the merges of the small hybrid vocabulary, and its three
/// tokens set aside, which are its last ones.
const COUNTS: (usize, usize) = (339, 77);
const ASIDE: [u32; 3] = [336, 337, 338];
/// The texts of the tokenizer whose tokens the hybrid cut changes, in the
/// order of their record.
const CHANGED: [&str; 3] = ["mark-after-letter", "mark-between-letters", "contraction-long-s"];

type Read<T> = (Result<TokenizerRows, TokenizerRefusal>, Result<T, TokenizerRefusal>);

/// What a vocabulary gives: the lengths of its rows, then what `check` sees
/// of the tokenizer read with rows of these lengths.
fn read<T>(vocabulary: &Vocabulary, check: impl FnOnce(&Tokenizer<'_, '_>) -> T) -> Read<T> {
    let file = vocabulary.bytes();
    let mut places = [0_usize; 16];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places).expect("the directory");
    let asked = Tokenizer::rows(&gguf);
    let rows = asked.unwrap_or(TokenizerRows { index: 4096, building: 4096 });
    let (mut index, mut building) = (vec![FILL; rows.index], vec![FILL; rows.building]);
    let found =
        Tokenizer::read(&gguf, &mut index, &mut building).map(|tokenizer| check(&tokenizer));
    (asked, found)
}

fn hybrid<T>(check: impl FnOnce(&Tokenizer<'_, '_>) -> T) -> T {
    read(&Vocabulary::read(VOCABULARY), check).1.expect("the small hybrid vocabulary")
}

/// The refusal of the small hybrid vocabulary once `change` is made, for
/// its lengths and for its reading; no refusal if it is read.
fn refusal(
    record: &str,
    change: impl FnOnce(&mut Vocabulary),
) -> (Option<TokenizerRefusal>, Option<TokenizerRefusal>) {
    let mut vocabulary = Vocabulary::read(record);
    change(&mut vocabulary);
    let (asked, found) = read(&vocabulary, |_| ());
    (asked.err(), found.err())
}

fn kind_of(written: i32) -> TokenKind {
    match written {
        ORDINARY => TokenKind::Ordinary,
        CONTROL => TokenKind::Control,
        USER_DEFINED => TokenKind::UserDefined,
        UNUSED => TokenKind::Unused,
        other => panic!("type {other}"),
    }
}

#[test]
fn bdd_d12_hybrid_vocabulary() {
    // Étant donné un petit vocabulaire qui porte le découpage, les tokens inutilisés et le token de début des fichiers hybrides
    let vocabulary = Vocabulary::read(VOCABULARY);
    let file = vocabulary.bytes();
    let stated = &lines(TOKENS)[0];
    assert_eq!(stated[..2], ["vocabulary", "small_vocabulary.tsv"]);
    assert_eq!(stated[2..], [format!("bytes={}", file.len()), fingerprint(&file)]);
    assert_eq!(lines(SHARED)[0], *stated);
    assert_eq!((vocabulary.tokens.len(), vocabulary.merges.len()), COUNTS);

    // Quand je le lis
    hybrid(|tokenizer| {
        // Alors chaque token a le type du relevé
        let counts = (tokenizer.token_count(), tokenizer.merge_count());
        assert_eq!(
            (counts, tokenizer.end_token(), tokenizer.cut()),
            (COUNTS, 259, TextCut::Qwen35)
        );
        let stated: Vec<_> = vocabulary.tokens.iter().map(|&(kind, _)| kind_of(kind)).collect();
        let tokens = 0..COUNTS.0 as u32;
        let kinds: Vec<_> = tokens.clone().map(|token| tokenizer.kind(token).unwrap()).collect();
        assert_eq!(kinds, stated);
        let aside: Vec<u32> =
            tokens.filter(|&token| tokenizer.kind(token) == Some(TokenKind::Unused)).collect();
        assert_eq!(aside, ASIDE);
        // A token set aside is no marker: the five markers are those of the first vocabulary.
        assert_eq!(tokenizer.marker_count(), 5);
        assert_eq!([tokenizer.kind(COUNTS.0 as u32), tokenizer.kind(u32::MAX)], [None, None]);
    });
    // The first token may be any token of the vocabulary, the last one too.
    for first in [0, 259, COUNTS.0 as u32 - 1] {
        let changed = refusal(VOCABULARY, |vocabulary| vocabulary.set(FIRST, u32_value(first)));
        assert_eq!(changed, (None, None), "first token {first}");
    }

    // Et un autre découpage, un autre type de token ou une clé inconnue reste refusé
    type Refusal = TokenizerRefusal;
    let both = |refusal: Refusal| (Some(refusal), Some(refusal));
    for cut in ["qwen36", "qwen3", "QWEN35", "qwen35 ", "default", ""] {
        // With another cut, the key of the first token is not read: it is refused first.
        let found = refusal(VOCABULARY, |vocabulary| vocabulary.set(PRE, text(cut)));
        assert_eq!(found, both(Refusal::UnknownKey { pair: FIRST_PAIR }), "{cut:?}");
        let found = refusal(VOCABULARY, |vocabulary| {
            vocabulary.set(PRE, text(cut));
            vocabulary.remove(FIRST);
        });
        assert_eq!(found, both(Refusal::InvalidKey(PRE)), "{cut:?}");
    }
    let last = COUNTS.0;
    for kind in [0, 2, 6, 7, -1, i32::MAX, (1 << 8) + 5] {
        let found = refusal(VOCABULARY, |vocabulary| {
            vocabulary.token(kind, "zz");
        });
        assert_eq!(found, (None, Some(Refusal::TokenType { token: last })), "type {kind}");
        let found = refusal(VOCABULARY, |vocabulary| vocabulary.tokens[ASIDE[0] as usize].0 = kind);
        let token = ASIDE[0] as usize;
        assert_eq!(found, (None, Some(Refusal::TokenType { token })), "type {kind}");
    }
    for key in ["tokenizer.ggml.unknown_token_id", "tokenizer.ggml.add_eos_token", "tokenizer.x"] {
        let found = refusal(VOCABULARY, |vocabulary| vocabulary.set(key, u32_value(0)));
        assert_eq!(found, both(Refusal::UnknownKey { pair: FIRST_PAIR + 1 }), "{key}");
    }
    // The first token: absent, of another type, or outside the vocabulary.
    let found = refusal(VOCABULARY, |vocabulary| vocabulary.remove(FIRST));
    assert_eq!(found, both(Refusal::MissingKey(FIRST)));
    let written = [
        value(5, &270_i32.to_le_bytes()),
        value(10, &270_u64.to_le_bytes()),
        text("270"),
        integers(&[270]),
        u32_value(COUNTS.0 as u32),
        u32_value(u32::MAX),
    ];
    for stored in written {
        let found = refusal(VOCABULARY, |vocabulary| vocabulary.set(FIRST, stored.clone()));
        assert_eq!(found, both(Refusal::InvalidKey(FIRST)), "{stored:?}");
    }
    // No text gets the first token: the key that would add it must say no.
    let found = refusal(VOCABULARY, |vocabulary| vocabulary.set(ADD_FIRST, value(7, &[1])));
    assert_eq!(found, both(Refusal::InvalidKey(ADD_FIRST)));
    // A token set aside has a text, which no other token has.
    let found = refusal(VOCABULARY, |vocabulary| {
        vocabulary.token(UNUSED, "");
    });
    assert_eq!(found, (None, Some(Refusal::EmptyToken { token: last })));
    let found = refusal(VOCABULARY, |vocabulary| {
        vocabulary.token(UNUSED, "[PAD336]");
    });
    assert_eq!(found, (None, Some(Refusal::TokenTwice { token: last })));

    // Et le vocabulaire du 1.7B garde ses refus d'avant
    let first = support::VOCABULARY;
    let (asked, cut) = read(&Vocabulary::read(first), |tokenizer| tokenizer.cut());
    assert_eq!((asked.is_ok(), cut), (true, Ok(TextCut::Qwen2)));
    let found = refusal(first, |vocabulary| {
        vocabulary.token(UNUSED, "[PAD331]");
    });
    assert_eq!(found, (None, Some(Refusal::TokenType { token: 331 })));
    let found = refusal(first, |vocabulary| vocabulary.tokens[40].0 = UNUSED);
    assert_eq!(found, (None, Some(Refusal::TokenType { token: 40 })));
    let found = refusal(first, |vocabulary| vocabulary.set(FIRST, u32_value(270)));
    assert_eq!(found, both(Refusal::UnknownKey { pair: FIRST_PAIR }));
    // Its cut alone does not make it a hybrid vocabulary: the first token is asked for.
    let found = refusal(first, |vocabulary| vocabulary.set(PRE, text("qwen35")));
    assert_eq!(found, both(Refusal::MissingKey(FIRST)));
}

#[test]
fn bdd_d13_unused_token() {
    hybrid(|tokenizer| {
        // Étant donné un token que le vocabulaire déclare inutilisé
        let texts = Vocabulary::read(VOCABULARY).tokens;
        for token in ASIDE {
            assert_eq!(tokenizer.kind(token), Some(TokenKind::Unused));
            assert_eq!(texts[token as usize].1, format!("[PAD{token}]"));

            // Quand le modèle le choisit
            // Alors le texte rendu est celui du programme de référence
            // The reference runtime gives no text for it: fixtures/hybrid/README.md.
            assert_eq!(tokenizer.token_bytes(token, &mut []), Ok(0));
            let mut row = [0xA5_u8; 16];
            assert_eq!(tokenizer.token_bytes(token, &mut row), Ok(0));
            assert_eq!(row, [0xA5; 16]);
            assert_eq!(bytes_of_token(tokenizer, token), b"");
        }
        // Among other tokens it adds nothing to the text, in the middle of a character too.
        let (a, euro) = (tokens_of(tokenizer, "a", Markers::AsText), [261]);
        assert_eq!(bytes_of_token(tokenizer, euro[0]), "€".as_bytes());
        let first_bytes = tokens_of(tokenizer, "\u{e9}", Markers::AsText);
        assert_eq!(first_bytes.len(), 1, "one token for the two bytes of this letter");
        let halves = [195, 169].map(|byte: u8| {
            (0..256).find(|&token| bytes_of_token(tokenizer, token) == [byte]).expect("a byte")
        });
        let chosen = [a[0], ASIDE[0], euro[0], ASIDE[2], halves[0], ASIDE[1], halves[1], ASIDE[0]];
        let (mut out, mut text, mut row) = (TextOut::new(), String::new(), [0_u8; 64]);
        let mut counted = Vec::new();
        for token in chosen {
            let bytes = bytes_of_token(tokenizer, token);
            text.push_str(out.push(&bytes, &mut row).expect("a text"));
            // Et son identifiant reste compté et visible dans la trace
            counted.push(token);
        }
        text.push_str(out.end());
        assert_eq!(text, "a€\u{e9}");
        assert_eq!(bytes_of_tokens(tokenizer, &chosen), "a€\u{e9}".as_bytes());
        assert_eq!(counted, chosen);
        assert_eq!(counted.iter().filter(|token| ASIDE.contains(token)).count(), 4);

        // Et aucun texte tapé par l'utilisateur ne peut le produire
        for way in [Markers::AsTokens, Markers::ControlAsText, Markers::AsText] {
            for token in ASIDE {
                let typed = [
                    format!("[PAD{token}]"),
                    format!(" [PAD{token}] "),
                    format!("a[PAD{token}]<|end|>[PAD{token}]<think>"),
                    format!("[PAD{token}][PAD{token}]"),
                ];
                for typed in typed {
                    let found = tokens_of(tokenizer, &typed, way);
                    assert!(found.iter().all(|token| !ASIDE.contains(token)), "{typed:?} {way:?}");
                    let plain = bytes_of_tokens(tokenizer, &found);
                    assert_eq!(plain, typed.as_bytes(), "{typed:?} {way:?}");
                }
            }
        }
        let recorded = recorded(TOKENS);
        let typed: Vec<&Recorded> =
            recorded.iter().filter(|text| text.name.starts_with("set-aside-")).collect();
        assert_eq!(typed.len(), 2 * 3);
        assert!(typed.iter().all(|text| text.tokens.iter().all(|token| !ASIDE.contains(token))));
    });
}

/// The runs of combining marks of the record, each as its first and its
/// last code point.
fn marks() -> Vec<(u32, u32)> {
    let hex = |field: &str| u32::from_str_radix(field, 16).expect("a code point");
    let runs = lines(MARKS).into_iter().filter(|line| line[0] == "mark");
    runs.map(|line| (hex(line[1]), hex(line[2]))).collect()
}

#[test]
fn bdd_d14_same_tokens() {
    // Étant donné un jeu de textes avec accents combinés, chiffres, espaces et sauts de ligne répétés, écritures sans espace, émojis et marqueurs tapés
    let (written, shared) = (recorded(TOKENS), recorded(SHARED));
    assert_eq!((written.len(), shared.len()), (37 * 3, 111 * 3));
    let holds =
        |wanted: &dyn Fn(char) -> bool| written.iter().any(|text| text.text.contains(wanted));
    assert!(holds(&is_combining_mark) && holds(&|c: char| c.is_ascii_digit()));
    assert!(
        holds(&|c| c == '\u{1F468}') && holds(&|c| c == '\u{0e20}') && holds(&|c| c == '\u{6ca1}')
    );
    assert!(written.iter().any(|text| text.text.contains("  \n\n")));
    assert!(written.iter().any(|text| text.text.contains("<|end|>")));
    // The combining marks are those that the source of the reference runtime holds.
    let (runs, stated) = (marks(), lines(MARKS));
    let points: u32 = runs.iter().map(|(first, last)| last - first + 1).sum();
    let count = stated.iter().find(|line| line[..2] == ["count", "mark"]).expect("a count");
    assert_eq!(count[2..], [format!("runs={}", runs.len()), format!("points={points}")]);
    let mut run = runs.iter().peekable();
    for point in 0..=u32::from(char::MAX) {
        while run.peek().is_some_and(|(_, last)| *last < point) {
            run.next();
        }
        let Some(character) = char::from_u32(point) else { continue };
        let recorded = run.peek().is_some_and(|(first, _)| *first <= point);
        assert_eq!(is_combining_mark(character), recorded, "U+{point:04X}");
        if recorded {
            assert_eq!(character_class(character), CharacterClass::Other, "U+{point:04X}");
        }
    }

    hybrid(|tokenizer| {
        // Quand je les découpe avec le vocabulaire hybride
        // Alors chaque suite d'identifiants est celle de llama-tokenize
        assert_eq!(differing(tokenizer, &written), Vec::<String>::new());
        assert_eq!(differing(tokenizer, &shared), Vec::<String>::new());

        // Et la suite redonne les octets du texte
        assert_eq!(not_found_again(tokenizer, &written), Vec::<&str>::new());
        assert_eq!(not_found_again(tokenizer, &shared), Vec::<&str>::new());
    });

    // The cut of the hybrid files changes the tokens of three texts of the
    // first vocabulary, and of no other: a mark after a letter, and a long s
    // after an apostrophe, which is a contraction for the first cut only.
    let first = recorded(FIRST_RECORD);
    let changed: Vec<&str> = first
        .iter()
        .zip(&shared)
        .filter(|(before, now)| before.tokens != now.tokens && before.markers == Markers::AsText)
        .map(|(before, now)| {
            assert_eq!((before.name, &before.text), (now.name, &now.text));
            before.name
        })
        .collect();
    assert_eq!(changed, CHANGED);
    // The pieces themselves: where a mark stands, and around a long s.
    let pieces = |text: &'static str, cut| text_pieces_as(text, cut).collect::<Vec<&str>>();
    let cases: [(&str, &[&str], &[&str]); 8] = [
        ("a\u{301}b", &["a", "\u{301}b"], &["a\u{301}b"]),
        ("\u{301}\n\n", &["\u{301}\n\n"], &["\u{301}", "\n\n"]),
        ("!\u{301}!", &["!\u{301}!"], &["!\u{301}", "!"]),
        ("1\u{301}2", &["1", "\u{301}", "2"], &["1", "\u{301}", "2"]),
        ("\n\u{301}", &["\n", "\u{301}"], &["\n", "\u{301}"]),
        ("  \u{301}", &[" ", " \u{301}"], &[" ", " \u{301}"]),
        ("'\u{17f}a", &["'\u{17f}", "a"], &["'\u{17f}a"]),
        ("a'S'\u{17f}", &["a", "'S", "'\u{17f}"], &["a", "'S", "'\u{17f}"]),
    ];
    for (text, first, hybrid) in cases {
        assert_eq!(pieces(text, TextCut::Qwen2), first, "{text:?}");
        assert_eq!(text_pieces(text).collect::<Vec<_>>(), first, "{text:?}");
        assert_eq!(pieces(text, TextCut::Qwen35), hybrid, "{text:?}");
    }
}

/// The variables that the test of the real files reads.
const MODELS: &str = "TACOSGPU_HYBRID_MODELS";
const FILES: &str = "TACOSGPU_HYBRID_FILES";
const RECORDS: &str = "TACOSGPU_HYBRID_TOKEN_RECORDS";
/// What `llama-tokenize` of the reference runtime gives with the first pinned file.
const REAL: &str = include_str!("../../../fixtures/hybrid/real_tokens.tsv");
/// The records that state the pinned files, by the name that `FILES` takes.
const PINNED: [(&str, &str); 4] = [
    ("2b", include_str!("../../../fixtures/hybrid/configuration_2b.tsv")),
    ("4b", include_str!("../../../fixtures/hybrid/configuration_4b.tsv")),
    ("9b", include_str!("../../../fixtures/hybrid/configuration_9b.tsv")),
    ("27b", include_str!("../../../fixtures/hybrid/configuration_27b.tsv")),
];
/// The vocabulary that the four pinned files share: its tokens by kind (ordinary,
/// control, user-defined, set aside), its merges, its end token and its markers.
const REAL_KINDS: [usize; 4] = [248_044, 27, 6, 243];
const REAL_MERGES: usize = 247_587;
const REAL_END: u32 = 248_046;
const REAL_MARKERS: usize = 33;
/// How many bytes of a file are read first to find its directory; twice as many
/// are read as long as the directory does not end in them.
const FIRST_READ: u64 = 1 << 24;

/// The first bytes of a file, enough of them to hold its whole directory.
fn directory_of(path: &Path) -> Vec<u8> {
    let mut file = File::open(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let length = file.metadata().expect("the length of a file").len();
    let (mut bytes, mut wanted, limits) = (Vec::new(), FIRST_READ, GgufLimits::default());
    loop {
        let more = wanted.min(length) - bytes.len() as u64;
        file.by_ref().take(more).read_to_end(&mut bytes).expect("the bytes of a file");
        let held = match Gguf::parse_directory(&bytes, &limits, &mut []) {
            Err(GgufError::IndexTooSmall { required }) => {
                Gguf::parse_directory(&bytes, &limits, &mut vec![0; required]).is_ok()
            }
            _ => false,
        };
        if held {
            return bytes;
        }
        assert!((bytes.len() as u64) < length, "{}: no directory", path.display());
        wanted *= 2;
    }
}

/// The vocabulary of each pinned hybrid file is read, and every recorded text is
/// cut as the reference runtime cut it. The four files share one vocabulary, so
/// the record of the first one holds for each.
#[ignore = "needs the pinned hybrid files: TACOSGPU_HYBRID_MODELS"]
#[test]
fn real_vocabularies() {
    let models = match std::env::var(MODELS) {
        Ok(value) if !value.is_empty() => PathBuf::from(value),
        _ => panic!("{MODELS} is not set: it is the directory of the pinned hybrid files"),
    };
    let asked = std::env::var(FILES).unwrap_or_default();
    let mut records = vec![REAL];
    for path in
        std::env::var(RECORDS).unwrap_or_default().split(',').filter(|path| !path.is_empty())
    {
        let record =
            std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));
        records.push(Box::leak(record.into_boxed_str()));
    }
    let texts: Vec<Recorded> = records.iter().flat_map(|record| recorded(record)).collect();
    let (mut held, mut ignored) = (0, 0);
    for (name, configuration) in PINNED {
        if !asked.is_empty() && !asked.split(',').any(|file| file == name) {
            continue;
        }
        let stated = configuration.lines().find_map(|line| line.strip_prefix("file\t"));
        let path = models.join(stated.and_then(|line| line.split('\t').next()).expect("a file"));
        if !path.is_file() {
            ignored += 1;
            println!("ignored\t{name}\tthe file is absent");
            continue;
        }
        let bytes = directory_of(&path);
        let limits = GgufLimits::default();
        let Err(GgufError::IndexTooSmall { required }) =
            Gguf::parse_directory(&bytes, &limits, &mut [])
        else {
            panic!("{name}: a file needs an index")
        };
        let mut places = vec![0; required];
        let gguf = Gguf::parse_directory(&bytes, &limits, &mut places).expect("a directory");
        let rows = Tokenizer::rows(&gguf).unwrap_or_else(|refusal| panic!("{name}: {refusal:?}"));
        let (mut index, mut building) = (vec![FILL; rows.index], vec![FILL; rows.building]);
        let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building)
            .unwrap_or_else(|refusal| panic!("{name}: {refusal:?}"));
        let count = |kind| {
            let tokens = 0..tokenizer.token_count() as u32;
            tokens.filter(|&token| tokenizer.kind(token) == Some(kind)).count()
        };
        let kinds = [TokenKind::Ordinary, TokenKind::Control, TokenKind::UserDefined];
        let kinds = [count(kinds[0]), count(kinds[1]), count(kinds[2]), count(TokenKind::Unused)];
        assert_eq!(kinds, REAL_KINDS, "{name}");
        assert_eq!(tokenizer.token_count(), REAL_KINDS.iter().sum::<usize>(), "{name}");
        assert_eq!(
            (tokenizer.merge_count(), tokenizer.end_token(), tokenizer.cut()),
            (REAL_MERGES, REAL_END, TextCut::Qwen35),
            "{name}"
        );
        assert_eq!(tokenizer.marker_count(), REAL_MARKERS, "{name}");
        let other = differing(&tokenizer, &texts);
        let shown = &other[..other.len().min(8)];
        assert!(other.is_empty(), "{name}: {} of {} differ: {shown:#?}", other.len(), texts.len());
        assert_eq!(not_found_again(&tokenizer, &texts), [] as [&str; 0], "{name}");
        held += 1;
        println!("held\t{name}\t{} readings of {} records", texts.len(), records.len());
    }
    println!("files\theld {held}\tignored {ignored}");
    assert!(held > 0, "no pinned file was read");
}
