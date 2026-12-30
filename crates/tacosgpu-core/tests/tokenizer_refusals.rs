//! Scenario D02 of features/tokenizer.feature: the files that give no
//! tokenizer, each with the reason and the place at fault, and next to each
//! refusal the nearest file that is accepted.
//!
//! Each file is the small vocabulary of
//! fixtures/tokenizer/small_vocabulary.tsv with one change. Its 9 pairs are
//! at the places 0 to 8, its 331 tokens are numbered from 0 and its 72
//! merges ranked from 0: what a test adds comes after them.
#[path = "support/crowded_index.rs"]
mod crowded;
#[path = "support/vocabulary_record.rs"]
#[allow(dead_code)]
mod support;

use crowded::{crowd_pairs, crowd_texts};
use support::directory::{integers, text, texts, u32_value, value};
use support::{stored, Vocabulary, CONTROL, MERGES, ORDINARY, TOKENS, TYPES, USER_DEFINED};
use tacosgpu_core::{
    Gguf, GgufLimits, Markers, MergeFault, TokenKind, Tokenizer, TokenizerRefusal as Refusal,
    TokenizerRows,
};

const MODEL: &str = "tokenizer.ggml.model";
const PRE: &str = "tokenizer.ggml.pre";
const END: &str = "tokenizer.ggml.eos_token_id";
const ADD_FIRST: &str = "tokenizer.ggml.add_bos_token";
/// What a row holds before a call: no call may count on it.
const FILL: u32 = 0xA5A5_A5A5;
/// The rows that the small vocabulary asks for.
const ROWS: TokenizerRows = TokenizerRows { index: 331 + 3 * 72 + 256, building: 1024 };
type Change<'c> = &'c dyn Fn(&mut Vocabulary);

/// What the file of a vocabulary gives: the lengths of the rows that it asks
/// for, then what reading it gives with rows of these lengths, or of the
/// lengths of the small vocabulary when the file gives none.
fn outcome<T>(
    vocabulary: &Vocabulary,
    check: impl FnOnce(&Tokenizer<'_, '_>) -> T,
) -> (Result<TokenizerRows, Refusal>, Result<T, Refusal>) {
    let file = vocabulary.bytes();
    let mut places = [0_usize; 16];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places).expect("the directory");
    let asked = Tokenizer::rows(&gguf);
    let rows = asked.unwrap_or(ROWS);
    let (mut index, mut building) = (vec![FILL; rows.index], vec![FILL; rows.building]);
    let read = Tokenizer::read(&gguf, &mut index, &mut building);
    (asked, read.map(|tokenizer| check(&tokenizer)))
}

fn changed(change: Change<'_>) -> Vocabulary {
    let mut vocabulary = Vocabulary::small();
    change(&mut vocabulary);
    vocabulary
}

/// The keys of the changed file are refused: it gives no lengths of rows and
/// no tokenizer, for the same reason.
#[track_caller]
fn refuses_keys(expected: Refusal, change: Change<'_>) {
    assert_eq!(outcome(&changed(change), |_| ()), (Err(expected), Err(expected)));
}

/// The keys of the changed file are accepted and it gives the lengths of
/// its rows: no text of a list is read for them. Its lists are refused.
#[track_caller]
fn refuses_lists(expected: Refusal, change: Change<'_>) {
    let (asked, read) = outcome(&changed(change), |_| ());
    assert_eq!((asked.is_ok(), read), (true, Err(expected)));
}

/// The changed file gives a tokenizer, and `check` looks at it.
#[track_caller]
fn accepts<T>(change: Change<'_>, check: impl FnOnce(&Tokenizer<'_, '_>) -> T) -> T {
    let (asked, read) = outcome(&changed(change), check);
    assert!(asked.is_ok(), "{asked:?}");
    read.unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

/// A list of `count` elements of a type, with their stored bytes.
fn list(element: u32, count: u64, stored: &[u8]) -> Vec<u8> {
    value(9, &[&element.to_le_bytes()[..], &count.to_le_bytes(), stored].concat())
}

/// The number of the ordinary token that stands for these bytes.
fn token_of(vocabulary: &Vocabulary, bytes: &[u8]) -> usize {
    let written = stored(bytes);
    vocabulary.tokens.iter().position(|(_, text)| *text == written).expect("a token")
}

/// A marker that neither ends as another marker begins nor begins as one
/// ends: `{`, three digits, `}`.
fn marker(number: usize) -> String {
    format!("{{{number:03}}}")
}

fn keys_refused() {
    // Alors chacune des sept clés lues, absente, d'un autre type ou d'une autre valeur, est refusée sous son nom, pour les longueurs comme pour la lecture
    for key in [MODEL, PRE, TOKENS, TYPES, MERGES, END, ADD_FIRST] {
        refuses_keys(Refusal::MissingKey(key), &|vocabulary| vocabulary.remove(key));
    }
    let ones = [1_u32; 331].map(u32::to_le_bytes).concat();
    let other_types = [
        (MODEL, u32_value(1)),
        (MODEL, texts(&["gpt2"])),
        (PRE, u32_value(1)),
        (PRE, texts(&["qwen2"])),
        (TOKENS, text("a")),
        (TOKENS, integers(&[1; 331])),
        (TYPES, text("1")),
        (TYPES, texts(&["1"; 331])),
        (TYPES, list(4, 331, &ones)),
        (MERGES, text("a b")),
        (MERGES, integers(&[1; 72])),
        (END, value(5, &259_i32.to_le_bytes())),
        (END, value(10, &259_u64.to_le_bytes())),
        (END, text("259")),
        (ADD_FIRST, u32_value(0)),
        (ADD_FIRST, value(0, &[0])),
        (ADD_FIRST, text("false")),
    ];
    let other_values = [
        (MODEL, text("llama")),
        (MODEL, text("bert")),
        (MODEL, text("GPT2")),
        (MODEL, text("gpt2 ")),
        (MODEL, text("")),
        (PRE, text("default")),
        (PRE, text("llama-bpe")),
        (PRE, text("qwen36")),
        (PRE, text("Qwen2")),
        (TYPES, integers(&[1; 330])),
        (TYPES, integers(&[1; 332])),
        (END, u32_value(331)),
        (END, u32_value(u32::MAX)),
        (ADD_FIRST, value(7, &[1])),
    ];
    for (key, stored) in other_types.into_iter().chain(other_values) {
        refuses_keys(Refusal::InvalidKey(key), &|vocabulary| vocabulary.set(key, stored.clone()));
    }
    // Et le token de fin peut être le premier token ou le dernier, pas le numéro d'après
    for end in [0, 330] {
        let found =
            accepts(&|vocabulary| vocabulary.set(END, u32_value(end)), |read| read.end_token());
        assert_eq!(found, end);
    }
    // Et une clé de la famille `tokenizer.` qui n'est pas lue est refusée avec sa place parmi les paires, la première d'entre elles s'il y en a deux
    let unread = [
        "tokenizer.ggml.add_space_prefix",
        "tokenizer.ggml.add_eos_token",
        "tokenizer.ggml.bos_token_id",
        "tokenizer.ggml.unknown_token_id",
        "tokenizer.ggml.scores",
        "tokenizer.ggml.remove_extra_whitespaces",
        "tokenizer.ggml.precompiled_charsmap",
        "tokenizer.huggingface.json",
        "tokenizer.ggml.model2",
        "tokenizer.x",
        "tokenizer.",
    ];
    for key in unread {
        let pair = |key: &str| (key.to_string(), Some(value(7, &[0])));
        refuses_keys(Refusal::UnknownKey { pair: 9 }, &|vocabulary| {
            vocabulary.pairs.push(pair(key))
        });
        refuses_keys(Refusal::UnknownKey { pair: 0 }, &|vocabulary| {
            vocabulary.pairs.insert(0, pair(key))
        });
        refuses_keys(Refusal::UnknownKey { pair: 4 }, &|vocabulary| {
            vocabulary.pairs.insert(4, pair(key));
            vocabulary.pairs.push(pair("tokenizer.ggml.another"));
        });
    }
    // Et le gabarit de conversation, le token de remplissage écrit comme un texte et des clés hors de la famille passent
    let through = [
        "tokenizer.chat_template",
        "tokenizer.ggml.padding_token_id",
        "tokenizer",
        "tokenizers.x",
        "Tokenizer.x",
        "general.tokenizer.ggml.scores",
    ];
    for key in through {
        let count =
            accepts(&|vocabulary| vocabulary.set(key, text("{{x}}")), |read| read.token_count());
        assert_eq!(count, 331, "{key}");
    }
}

fn tokens_refused() {
    // Et pour un défaut dans une liste, les longueurs sont encore données et la lecture refuse
    // Et un token d'un type non lu, un texte vide, un token ordinaire écrit avec un caractère qui ne vaut aucun octet et deux tokens du même texte sont refusés avec le numéro du token
    let last = 331;
    // The types next to those that are read, and types that share the low
    // byte of one that is read: a type is a whole number of 32 bits.
    let high = [(1 << 8) + 1, (1 << 8) + 3, (1 << 16) + 4, (1 << 24) + 1, i32::MIN + 3];
    for kind in [0, 2, 5, 6, 7, -1, i32::MIN, i32::MAX, 1 << 8, 1 << 24].into_iter().chain(high) {
        refuses_lists(Refusal::TokenType { token: last }, &|vocabulary| {
            vocabulary.token(kind, "zz");
        });
        refuses_lists(Refusal::TokenType { token: 40 }, &|vocabulary| {
            vocabulary.tokens[40].0 = kind
        });
    }
    for kind in [ORDINARY, CONTROL, USER_DEFINED] {
        refuses_lists(Refusal::EmptyToken { token: last }, &|vocabulary| {
            vocabulary.token(kind, "");
        });
    }
    // The characters next to those of the alphabet, a character of three
    // bytes and one of four, and a wrong character at the end of a text.
    let no_bytes = ["\0", " ", "\u{7f}", "\u{a0}", "\u{ad}", "\u{144}", "€", "😀", "a b", "abc€"];
    for written in no_bytes {
        refuses_lists(Refusal::TokenNotBytes { token: last }, &|vocabulary| {
            vocabulary.token(ORDINARY, written);
        });
        // Et les mêmes caractères sont acceptés dans le texte d'un marqueur
        let kind = accepts(
            &|vocabulary| {
                vocabulary.token(USER_DEFINED, written);
            },
            |read| read.kind(331),
        );
        assert_eq!(kind, Some(TokenKind::UserDefined), "{written:?}");
    }
    // The same text twice: ordinary tokens, markers, or one of each.
    let twice: [(i32, &str); 6] = [
        (ORDINARY, "abc"),
        (ORDINARY, "a"),
        (ORDINARY, "<think>"),
        (USER_DEFINED, "<think>"),
        (CONTROL, "<think>"),
        (CONTROL, "abc"),
    ];
    for (kind, written) in twice {
        refuses_lists(Refusal::TokenTwice { token: last }, &|vocabulary| {
            vocabulary.token(kind, written);
        });
    }
    // Et un octet dont le token vaut plusieurs octets, ou est un marqueur, est refusé avec cet octet
    for byte in [0x00, b'q', 0xFF] {
        refuses_lists(Refusal::ByteWithoutToken { byte }, &|vocabulary| {
            let token = token_of(vocabulary, &[byte]);
            vocabulary.tokens[token].1 = stored(&[byte, byte, byte]);
        });
        refuses_lists(Refusal::ByteWithoutToken { byte }, &|vocabulary| {
            let token = token_of(vocabulary, &[byte]);
            vocabulary.tokens[token].0 = USER_DEFINED;
        });
    }
}

fn markers_refused() {
    // Et 256 marqueurs sont acceptés et le 257e refusé ; un marqueur de 256 octets est accepté et un de 257 refusé
    // The small vocabulary has 5 markers: 251 more are 256.
    let add = |vocabulary: &mut Vocabulary, count: usize| {
        for number in 0..count {
            vocabulary.token(if number % 2 == 0 { CONTROL } else { USER_DEFINED }, &marker(number));
        }
    };
    assert_eq!(accepts(&|vocabulary| add(vocabulary, 251), |read| read.marker_count()), 256);
    refuses_lists(Refusal::TooManyMarkers { token: 331 + 251 }, &|vocabulary| add(vocabulary, 252));
    // A marker of 256 bytes, in characters of one byte or of two, and one
    // of 257.
    let longest = [format!("{{{}}}", "m".repeat(254)), "é".repeat(128)];
    for written in &longest {
        let found = accepts(
            &|vocabulary| {
                vocabulary.token(CONTROL, written);
            },
            |read| {
                let mut bytes = [0; 256];
                (read.token_bytes(331, &mut bytes), bytes)
            },
        );
        assert_eq!((found.0, &found.1[..]), (Ok(256), written.as_bytes()));
        refuses_lists(Refusal::MarkerTooLong { token: 331 }, &|vocabulary| {
            vocabulary.token(CONTROL, &format!("{written}e"));
        });
    }
    // Et un marqueur qui finit comme un autre commence est refusé avec les deux numéros ; un marqueur qui en contient un autre en entier, ou qui en est le début, est accepté
    // By one byte or by several, the new marker on either side, and after
    // 250 markers that are fine.
    let overlaps = [
        (">>", 259, 331),
        ("a<", 331, 259),
        ("end|>x", 259, 331),
        ("x<think>", 331, 292),
        ("]]", 303, 331),
    ];
    for (written, first, second) in overlaps {
        refuses_lists(Refusal::MarkersOverlap { first, second }, &|vocabulary| {
            vocabulary.token(USER_DEFINED, written);
        });
    }
    refuses_lists(Refusal::MarkersOverlap { first: 259, second: 331 + 250 }, &|vocabulary| {
        add(vocabulary, 250);
        vocabulary.token(CONTROL, ">>");
    });
    for written in ["y<|pad|>", "<|pad|>z", "(<|pad|>)", "<|pad", "<|"] {
        let count = accepts(
            &|vocabulary| {
                vocabulary.token(USER_DEFINED, written);
            },
            |read| read.marker_count(),
        );
        assert_eq!(count, 6, "{written}");
    }
}

fn merges_refused() {
    // Et une fusion qui n'est pas deux textes séparés par une espace, dont un texte ou la réunion n'est pas un token ordinaire, ou dont la paire est déjà listée, est refusée avec son rang et sa faute
    let refused = |fault| Refusal::Merge { merge: 72, fault };
    // Not two texts with one space between them.
    for written in ["ab", "a  b", "a b c", " b", "a ", " ", ""] {
        refuses_lists(refused(MergeFault::Form), &|vocabulary| {
            vocabulary.merges.push(written.into())
        });
    }
    refuses_lists(Refusal::Merge { merge: 10, fault: MergeFault::Form }, &|vocabulary| {
        vocabulary.merges[10] = "ab".into();
    });
    // A text that is no token, or a marker; then the same for the joining.
    for no_token in ["q7", "<think>", "<|end|>"] {
        refuses_lists(refused(MergeFault::Left), &|vocabulary| {
            vocabulary.merges.push(format!("{no_token} a"));
        });
        refuses_lists(refused(MergeFault::Right), &|vocabulary| {
            vocabulary.merges.push(format!("a {no_token}"));
        });
    }
    refuses_lists(refused(MergeFault::Joining), &|vocabulary| vocabulary.merge(b"q", b"r"));
    for kind in [CONTROL, USER_DEFINED] {
        refuses_lists(refused(MergeFault::Joining), &|vocabulary| {
            vocabulary.token(kind, "qr");
            vocabulary.merge(b"q", b"r");
        });
    }
    // Et la même fusion, avec sa réunion comme token ordinaire, est acceptée et s'applique
    let found = accepts(
        &|vocabulary| {
            vocabulary.ordinary(b"qr");
            vocabulary.merge(b"q", b"r");
        },
        |read| {
            let mut tokens = [FILL; 2];
            (
                read.merge_count(),
                read.encode("qr", Markers::ControlAsText, &mut [FILL; 14], &mut tokens),
                tokens,
            )
        },
    );
    assert_eq!(found, (73, Ok(1), [331, FILL]));
    // The pair of the merge of rank 1, and the pair of the last merge.
    for (left, right) in [(&b"x"[..], &b"y"[..]), (b"a", b"\xe1")] {
        refuses_lists(refused(MergeFault::Twice), &|vocabulary| vocabulary.merge(left, right));
    }
}

fn crowded_refused() {
    // Et un index où 255 places de suite sont prises donne encore un tokenizer, où le token ou la fusion de la dernière place sert ; un index où 256 le sont n'en donne aucun
    // First where a token goes by its text.
    let found = accepts(
        &|vocabulary| {
            crowd_texts(vocabulary, 255);
        },
        |read| {
            let mut bytes = [0; 4];
            let last = read.token_count() as u32 - 1;
            (read.kind(last), read.token_bytes(last, &mut bytes), bytes)
        },
    );
    let last = crowd_texts(&mut Vocabulary::small(), 255);
    assert_eq!(found, (Some(TokenKind::Ordinary), Ok(4), [last[0], last[1], last[2], last[3]]));
    refuses_lists(Refusal::CrowdedIndex, &|vocabulary| {
        crowd_texts(vocabulary, 256);
    });
    // The same where a merge goes by its two tokens. The merge that finds
    // the last place applies: its two letters give one token, the last.
    let pair = crowd_pairs(&mut Vocabulary::small(), 255);
    let written = String::from_utf8(pair.to_vec()).unwrap();
    let found = accepts(
        &|vocabulary| {
            crowd_pairs(vocabulary, 255);
        },
        |read| {
            let (mut tokens, mut bytes) = ([FILL; 2], [0; 2]);
            let count = read.encode(&written, Markers::ControlAsText, &mut [FILL; 14], &mut tokens);
            (count, read.token_bytes(tokens[0], &mut bytes), bytes, tokens[1])
        },
    );
    assert_eq!(found, (Ok(1), Ok(2), pair, FILL));
    refuses_lists(Refusal::CrowdedIndex, &|vocabulary| {
        crowd_pairs(vocabulary, 256);
    });
}

fn rows_refused() {
    // Et une rangée plus courte d'un nombre que la longueur demandée, ou vide, est refusée avec cette longueur
    let file = Vocabulary::small().bytes();
    let mut places = [0_usize; 16];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places).expect("the directory");
    let read = |index: usize, building: usize| {
        let (mut index, mut building) = (vec![FILL; index], vec![FILL; building]);
        Tokenizer::read(&gguf, &mut index, &mut building).map(|tokenizer| tokenizer.token_count())
    };
    assert_eq!(read(ROWS.index, ROWS.building), Ok(331));
    for index in [ROWS.index - 1, 331, 0] {
        assert_eq!(read(index, ROWS.building), Err(Refusal::IndexTooShort { numbers: ROWS.index }));
    }
    for building in [ROWS.building - 1, 512, 0] {
        let refused = Err(Refusal::BuildingTooShort { numbers: ROWS.building });
        assert_eq!(read(ROWS.index, building), refused);
    }
}

#[test]
fn bdd_d02_vocabulary_refused() {
    // Étant donné le petit vocabulaire, changé en un seul endroit
    // Quand je demande les longueurs de ses rangées, puis que je lis son vocabulaire
    keys_refused();
    tokens_refused();
    markers_refused();
    merges_refused();
    crowded_refused();
    rows_refused();
}
