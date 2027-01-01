//! Scenarios D01, D03, D04, D05, D06 and D07 of features/tokenizer.feature:
//! the vocabulary of a file read once, the classes of the characters, a text
//! cut into tokens and a token back to its bytes.
//!
//! The file of the small vocabulary is built in memory from
//! fixtures/tokenizer/small_vocabulary.tsv, a record written by hand.
//! fixtures/tokenizer/small_tokens.tsv states what the program
//! `llama-tokenize` of the reference runtime gives for 111 texts with that
//! file, and fixtures/tokenizer/character_classes.tsv the classes that its
//! source holds. The refused vocabularies of D02 are in
//! tests/tokenizer_refusals.rs.
#[path = "support/token_calls.rs"]
mod calls;
#[path = "support/vocabulary_record.rs"]
#[allow(dead_code)]
mod support;

use calls::{bytes_of_token, differing, not_found_again, tokens_of, FILL};
use support::{bytes_of, fingerprint, lines, recorded, Recorded, Vocabulary};
use support::{CONTROL, ORDINARY, SMALL_TOKENS, VOCABULARY};
use tacosgpu_core::{
    character_class, CharacterClass, Gguf, GgufLimits, Markers, TokenKind, Tokenizer,
    TokenizerRefusal, TokenizerRows,
};

const CLASSES: &str = include_str!("../../../fixtures/tokenizer/character_classes.tsv");
/// The rows that the small vocabulary asks for: 331 starts of tokens, three
/// numbers for each of 72 merges and 256 places for their pairs; then 1,024
/// places to find a token by its text.
const ROWS: TokenizerRows = TokenizerRows { index: 331 + 3 * 72 + 256, building: 1024 };
/// The numbers that a piece takes in the working row for each of its bytes.
const PER_BYTE: usize = 7;

/// The small vocabulary, read from the bytes of its file with rows of the
/// lengths that it asks for and `extra` numbers more, all holding `fill`
/// before the call.
fn small_with<T>(
    extra: usize,
    fill: u32,
    check: impl FnOnce(&Tokenizer<'_, '_>, &mut [u32]) -> T,
) -> T {
    let file = Vocabulary::small().bytes();
    let mut places = [0_usize; 16];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places).expect("the directory");
    assert_eq!(Tokenizer::rows(&gguf), Ok(ROWS));
    let mut index = vec![fill; ROWS.index + extra];
    let mut building = vec![fill; ROWS.building + extra];
    let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building);
    let found = check(&tokenizer.expect("the small vocabulary"), &mut building);
    assert!(index[ROWS.index..].iter().chain(&building[ROWS.building..]).all(|&kept| kept == fill));
    found
}

fn small<T>(check: impl FnOnce(&Tokenizer<'_, '_>) -> T) -> T {
    small_with(0, FILL, |tokenizer, _| check(tokenizer))
}

/// The texts of the small record, with or without a marker written in them.
fn small_texts(with_marker: bool) -> Vec<Recorded> {
    let tokens = Vocabulary::small().tokens;
    let markers: Vec<String> =
        tokens.into_iter().filter(|&(kind, _)| kind != ORDINARY).map(|(_, text)| text).collect();
    assert_eq!(markers.len(), 5);
    let holds =
        |recorded: &Recorded| markers.iter().any(|marker| recorded.text.contains(&marker[..]));
    recorded(SMALL_TOKENS).into_iter().filter(|recorded| holds(recorded) == with_marker).collect()
}

/// A text of a record, as it is read with every marker as a token.
fn named<'a>(texts: &'a [Recorded], name: &str) -> &'a Recorded {
    let found = texts.iter().find(|text| text.name == name && text.markers == Markers::AsTokens);
    found.unwrap_or_else(|| panic!("no text {name}"))
}

#[test]
fn bdd_d01_small_vocabulary_read() {
    // Étant donné le fichier du petit vocabulaire, de la longueur et de l'empreinte que son relevé annonce
    let vocabulary = Vocabulary::small();
    let file = vocabulary.bytes();
    let stated = &lines(SMALL_TOKENS)[0];
    assert_eq!(stated[..2], ["vocabulary", "small_vocabulary.tsv"]);
    assert_eq!(stated[2..], [format!("bytes={}", file.len()), fingerprint(&file)]);

    // Quand je lis son vocabulaire avec deux rangées des longueurs qu'il demande : 803 nombres à garder et 1 024 le temps de la lecture
    assert_eq!(ROWS, TokenizerRows { index: 803, building: 1024 });
    small(|tokenizer| {
        // Alors il a 331 tokens, 72 fusions, 5 marqueurs et le token de fin 259
        let counts = (tokenizer.token_count(), tokenizer.merge_count(), tokenizer.marker_count());
        assert_eq!((counts, tokenizer.end_token()), ((331, 72, 5), 259));

        // Et chaque token a le type que le relevé du vocabulaire lui donne, et les marqueurs sont les tokens 259, 270, 281, 292 et 303
        let kind = |kind: i32| match kind {
            ORDINARY => TokenKind::Ordinary,
            CONTROL => TokenKind::Control,
            _ => TokenKind::UserDefined,
        };
        let stated: Vec<_> = vocabulary.tokens.iter().map(|&(written, _)| kind(written)).collect();
        let kinds: Vec<_> = (0..331).map(|token| tokenizer.kind(token).expect("a token")).collect();
        assert_eq!(kinds, stated);
        let markers: Vec<_> =
            (0..331).zip(kinds).filter(|(_, kind)| *kind != TokenKind::Ordinary).collect();
        let (control, user) = (TokenKind::Control, TokenKind::UserDefined);
        let expected = [(259, control), (270, control), (281, user), (292, control), (303, user)];
        assert_eq!(markers, expected);

        // Et un numéro hors du vocabulaire n'a aucun type
        assert_eq!([tokenizer.kind(331), tokenizer.kind(u32::MAX)], [None, None]);
    });

    // Et des rangées plus longues sont acceptées, leur fin reste intacte, et ce que les rangées contenaient avant la lecture ne change rien
    // Et la rangée de la lecture peut être réécrite une fois le vocabulaire lu : la phrase du relevé donne encore ses tokens
    let texts = recorded(SMALL_TOKENS);
    let sentence = named(&texts, "sentence");
    for fill in [0, 1, FILL, u32::MAX] {
        let found = small_with(9, fill, |tokenizer, building| {
            building[..ROWS.building].fill(!fill);
            tokens_of(tokenizer, &sentence.text, Markers::AsTokens)
        });
        assert_eq!(found, sentence.tokens, "rows of {fill:#x}");
    }
}

#[test]
fn bdd_d03_character_classes() {
    // Étant donné le relevé des classes de caractères, lu dans le code source du runtime de référence
    let mut expected = vec![CharacterClass::Other; 0x11_0000];
    let mut counted = [(0, 0); 3];
    let mut stated = Vec::new();
    let number = |field: &str| u32::from_str_radix(field, 16).unwrap();
    for line in lines(CLASSES) {
        let (class, runs) = match line[..] {
            ["letter", ..] => (CharacterClass::Letter, &mut counted[0]),
            ["number", ..] => (CharacterClass::Number, &mut counted[1]),
            ["space", ..] => (CharacterClass::WhiteSpace, &mut counted[2]),
            ["count", class, runs, points] => {
                stated.push(format!("{class} {runs} {points}"));
                continue;
            }
            ["source", ..] => continue,
            _ => panic!("{line:?}"),
        };
        let [_, first, last] = line[..] else { panic!("{line:?}") };
        for point in number(first)..=number(last) {
            // Et aucune plage n'en recouvre une autre
            assert_eq!(expected[point as usize], CharacterClass::Other, "{point:04X}: two runs");
            expected[point as usize] = class;
        }
        *runs = (runs.0 + 1, runs.1 + number(last) - number(first) + 1);
    }

    // Quand je demande la classe de chacun des 1 112 064 caractères
    let characters: Vec<char> = (0..=0x10_FFFF).filter_map(char::from_u32).collect();
    assert_eq!(characters.len(), 1_112_064);

    // Alors elle est celle du relevé : lettre, nombre ou espace dans une plage, autre hors de toute plage
    let wrong = |character: &&char| character_class(**character) != expected[**character as usize];
    let shown = |character: &char| format!("{:04X}", *character as u32);
    assert_eq!(
        characters.iter().filter(wrong).map(shown).collect::<Vec<_>>(),
        Vec::<String>::new()
    );

    // Et le relevé compte 660 plages et 136 726 lettres, 137 plages et 1 831 nombres, 10 plages et 25 espaces, comme il l'annonce
    assert_eq!(counted, [(660, 136_726), (137, 1_831), (10, 25)]);
    let written =
        |name: &str, (runs, points): (u32, u32)| format!("{name} runs={runs} points={points}");
    let names = ["letter", "number", "space"];
    assert_eq!(stated, [0, 1, 2].map(|class| written(names[class], counted[class])));

    // Et aucune plage ne touche les 2 048 points de code qui ne sont pas des caractères
    assert!(expected[0xD800..0xE000].iter().all(|&class| class == CharacterClass::Other));
    assert_eq!(0x11_0000 - characters.len(), 0xE000 - 0xD800);

    // Et la table du moteur fait 8 328 octets, et la petite table, qu'une option de construction met à sa place, 4 473 octets
    let standard = include_bytes!("../src/tokenizer/character_table.bin");
    let tiny = include_bytes!("../src/tokenizer/character_table_tiny.bin");
    assert_eq!([standard.len(), tiny.len()], [8_328, 4_473]);
}

#[test]
fn bdd_d04_text_without_marker() {
    // Étant donné les 96 textes du petit relevé qui ne contiennent aucun marqueur
    let texts = small_texts(false);
    assert_eq!(texts.len(), 3 * 96);

    // Quand je les découpe des trois façons : tous les marqueurs lus comme des tokens, les marqueurs de contrôle lus comme du texte, aucun marqueur lu
    // Alors chaque texte donne, des trois façons, les tokens que le programme de référence a donnés
    small(|tokenizer| assert_eq!(differing(tokenizer, &texts), Vec::<String>::new()));

    // Et les trois façons donnent les mêmes tokens
    assert!(texts
        .chunks(3)
        .all(|ways| ways[0].tokens == ways[1].tokens && ways[1].tokens == ways[2].tokens));
}

#[test]
fn bdd_d05_text_with_markers() {
    // Étant donné les 15 textes du petit relevé qui contiennent un marqueur
    let texts = small_texts(true);
    assert_eq!(texts.len(), 3 * 15);

    // Quand je les découpe des trois façons
    // Alors chaque texte donne, de chaque façon, les tokens que le programme de référence a donnés de cette façon
    small(|tokenizer| assert_eq!(differing(tokenizer, &texts), Vec::<String>::new()));

    // Et 7 de ces textes donnent d'autres tokens quand les marqueurs de contrôle sont lus comme du texte
    // Et 11 en donnent encore d'autres quand aucun marqueur n'est lu, et les 15 en donnent alors d'autres qu'avec tous les marqueurs lus
    let other = |first: usize, second: usize| {
        texts.chunks(3).filter(|ways| ways[first].tokens != ways[second].tokens).count()
    };
    assert_eq!([other(0, 1), other(1, 2), other(0, 2)], [7, 11, 15]);

    // Et sans aucun marqueur lu, aucun token d'un de ces textes n'est un marqueur
    small(|tokenizer| {
        let read = texts.iter().filter(|text| text.markers == Markers::AsText);
        let ordinary = |token: &u32| tokenizer.kind(*token) == Some(TokenKind::Ordinary);
        assert!(read.flat_map(|text| &text.tokens).all(ordinary));
    });
}

#[test]
fn bdd_d06_token_back_to_bytes() {
    // Étant donné le petit vocabulaire
    let stated: Vec<Vec<u8>> = lines(VOCABULARY)
        .into_iter()
        .filter(|line| line[0] == "token")
        .map(
            |line| {
                if line[2] == "normal" {
                    bytes_of(line[3])
                } else {
                    line[3].as_bytes().to_vec()
                }
            },
        )
        .collect();
    assert_eq!(stated.len(), 331);
    small(|tokenizer| {
        for (token, bytes) in (0..).zip(&stated) {
            // Quand je demande les octets de chacun de ses 331 tokens
            // Alors un token ordinaire donne les octets que le relevé du vocabulaire écrit pour lui, un marqueur son texte
            assert_eq!(&bytes_of_token(tokenizer, token), bytes, "token {token}");

            // Et une rangée plus courte d'un octet est refusée avec le compte, sauf la rangée vide, qui demande le compte seul
            let mut short = vec![0xA5; bytes.len() - 1];
            let refused = Err(TokenizerRefusal::BytesTooShort { bytes: bytes.len() });
            let expected = if short.is_empty() { Ok(1) } else { refused };
            assert_eq!(tokenizer.token_bytes(token, &mut short), expected, "token {token}");

            // Et une rangée plus longue est acceptée, et sa fin reste intacte
            let mut long = vec![0xA5; bytes.len() + 3];
            assert_eq!(tokenizer.token_bytes(token, &mut long), Ok(bytes.len()), "token {token}");
            assert_eq!(long, [&bytes[..], &[0xA5; 3]].concat(), "token {token}");
        }

        // The longest of them is what a row that holds any token must have.
        assert_eq!(Some(tokenizer.longest_token()), stated.iter().map(Vec::len).max());

        // Et un numéro hors du vocabulaire est refusé, et rien n'est écrit
        for token in [331, 332, u32::MAX] {
            let mut bytes = [0xA5; 4];
            let refused = Err(TokenizerRefusal::UnknownToken { token });
            assert_eq!(tokenizer.token_bytes(token, &mut bytes), refused);
            assert_eq!(tokenizer.token_bytes(token, &mut []), refused);
            assert_eq!(bytes, [0xA5; 4]);
        }

        // Et les octets des tokens de chacun des 111 textes du relevé, lu des trois façons, mis bout à bout, redonnent le texte
        let texts = recorded(SMALL_TOKENS);
        assert_eq!((texts.len(), not_found_again(tokenizer, &texts)), (3 * 111, Vec::new()));
    });
}

#[test]
fn bdd_d07_rows_at_work() {
    // Étant donné le petit vocabulaire et deux textes du relevé : un morceau de 4 096 octets, et une phrase de 47 octets dont les plus longs morceaux font 5 octets
    let texts = recorded(SMALL_TOKENS);
    let (long, sentence) = (named(&texts, "long-piece"), named(&texts, "sentence"));
    assert_eq!((long.text.len(), sentence.text.len()), (4096, 47));
    small(|tokenizer| {
        // Quand je les découpe avec des rangées de plusieurs longueurs
        let encode = |text: &str, working: &mut [u32], tokens: &mut [u32]| {
            tokenizer.encode(text, Markers::AsTokens, working, tokens)
        };

        // Alors le morceau de 4 096 octets demande 28 672 nombres de travail : un de moins est refusé avec cette longueur, et avec eux il donne les tokens du relevé
        let needed = 28_672;
        let mut tokens = vec![FILL; long.tokens.len()];
        let refused = Err(TokenizerRefusal::WorkingTooShort { numbers: needed });
        assert_eq!(encode(&long.text, &mut vec![FILL; needed - 1], &mut tokens), refused);
        assert_eq!(encode(&long.text, &mut [], &mut []), refused);
        assert_eq!(encode(&long.text, &mut vec![FILL; needed], &mut tokens), Ok(long.tokens.len()));
        assert_eq!(tokens, long.tokens);

        // Et une rangée de travail plus longue est acceptée, et sa fin reste intacte
        let mut working = vec![FILL; needed + 5];
        tokens.fill(FILL);
        assert_eq!(encode(&long.text, &mut working, &mut tokens), Ok(long.tokens.len()));
        assert_eq!((tokens == long.tokens, &working[needed..]), (true, &[FILL; 5][..]));

        // Et la phrase passe avec 35 nombres de travail, sept par octet de son plus long morceau ; avec un de moins elle est refusée avec 35, et avec moins de 28 elle est refusée avec 28, la longueur du premier morceau qui ne tient pas
        let mut tokens = vec![FILL; sentence.tokens.len()];
        let count = Ok(sentence.tokens.len());
        assert_eq!(encode(&sentence.text, &mut [FILL; 35], &mut tokens), count);
        assert_eq!(tokens, sentence.tokens);
        let refused = Err(TokenizerRefusal::WorkingTooShort { numbers: 35 });
        assert_eq!(encode(&sentence.text, &mut [FILL; 34], &mut tokens), refused);
        assert_eq!(encode(&sentence.text, &mut [FILL; 28], &mut tokens), refused);
        let refused = Err(TokenizerRefusal::WorkingTooShort { numbers: 28 });
        assert_eq!(encode(&sentence.text, &mut [FILL; 27], &mut tokens), refused);
        assert_eq!(encode(&sentence.text, &mut [FILL; 21], &mut tokens), refused);

        // Et sans rangée de tokens, le compte des tokens est donné seul ; une rangée plus courte d'un token est refusée avec le compte ; une rangée plus longue garde sa fin intacte
        let mut working = [FILL; 35];
        assert_eq!(encode(&sentence.text, &mut working, &mut []), count);
        let refused = Err(TokenizerRefusal::TokensTooShort { tokens: sentence.tokens.len() });
        let mut short = vec![FILL; sentence.tokens.len() - 1];
        assert_eq!(encode(&sentence.text, &mut working, &mut short), refused);
        assert_eq!(encode(&sentence.text, &mut working, &mut [FILL]), refused);
        let mut longer = vec![FILL; sentence.tokens.len() + 2];
        assert_eq!(encode(&sentence.text, &mut working, &mut longer), count);
        assert_eq!(longer, [&sentence.tokens[..], &[FILL; 2]].concat());

        // Et un texte vide ne donne aucun token et ne demande aucune rangée
        assert_eq!(encode("", &mut [], &mut []), Ok(0));
        let mut untouched = [FILL];
        assert_eq!((encode("", &mut [], &mut untouched), untouched), (Ok(0), [FILL]));
    });

    // Et la longueur de travail pour un nombre d'octets est sept fois ce nombre, et aucune quand le compte déborde
    let limit = usize::MAX / PER_BYTE;
    assert_eq!(Tokenizer::working_len(4096), Some(28_672));
    assert_eq!(Tokenizer::working_len(limit), Some(limit * PER_BYTE));
    assert_eq!(Tokenizer::working_len(limit + 1), None);
}
