//! D08: the tokenizer of the pinned Bonsai 1.7B file, against the tokens
//! that the reference runtime gives with the same file.
//!
//! fixtures/bonsai-1.7b/token_ids.tsv holds the tokens that the program
//! `llama-tokenize` of llama.cpp gives for 122 texts, each read both ways,
//! and fixtures/bonsai-1.7b/reference_outputs.tsv the tokens of the 20
//! prompts and of the 8 continuations of the reference run, written by
//! another program. The test is ignored by default, as G01, M08, R05, V04
//! and B07 are. Fetch the file with scripts/fetch_pinned_model.sh, then run:
//!
//! ```sh
//! TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
//!   cargo test --release -p tacosgpu-core --test model_tokenizer -- --ignored
//! ```
#[path = "support/token_calls.rs"]
mod calls;
#[path = "support/vocabulary_record.rs"]
#[allow(dead_code)]
mod support;

use calls::{bytes_of_token, bytes_of_tokens, differing, not_found_again, tokens_of, FILL};
use support::{lines, recorded, Recorded};
use tacosgpu_core::{Gguf, GgufLimits, Markers, TokenKind, Tokenizer, TokenizerRows};

const TOKEN_IDS: &str = include_str!("../../../fixtures/bonsai-1.7b/token_ids.tsv");
const OUTPUTS: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_outputs.tsv");
const VARIABLE: &str = "TACOSGPU_BONSAI_GGUF";
/// Room for the 32 pairs and the 310 tensors of the pinned file.
const INDEX: usize = 512;
/// What the model adds to 8 prompts, as the text that docs/REFERENCE.md gives.
const ADDED: [(&str, &str); 8] = [
    ("capital", " Paris"),
    ("french", " six, sept, huit, ne"),
    ("even-numbers", " 12, 14,"),
    ("code", " a + b"),
    ("one-token", ":"),
    ("chat", "The capital of Italy is"),
    ("chat-in-french", "La capitale de la France est"),
    ("chat-with-system", "Blue"),
];

/// Tokens separated by spaces.
fn numbers(list: &str) -> Vec<u32> {
    list.split(' ').map(|number| number.parse().unwrap()).collect()
}

#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_d08_pinned_tokenizer() {
    // Étant donné le GGUF Bonsai 1.7B figé, de la taille que le relevé des tokens annonce
    let path = std::env::var(VARIABLE)
        .unwrap_or_else(|_| panic!("set {VARIABLE} to the pinned Bonsai-1.7B-Q1_0.gguf"));
    let file = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let model = &lines(TOKEN_IDS)[0];
    assert_eq!(model[..3], ["model", "Bonsai-1.7B-Q1_0.gguf", &file.len().to_string()[..]]);
    let mut places = vec![0_usize; INDEX];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places);
    let gguf = gguf.expect("the pinned file is accepted");

    // Quand je lis son vocabulaire avec deux rangées des longueurs qu'il demande
    let rows = Tokenizer::rows(&gguf).expect("the keys of the pinned vocabulary");
    let (mut index, mut building) = (vec![FILL; rows.index], vec![FILL; rows.building]);
    let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building);
    let tokenizer = tokenizer.expect("the pinned vocabulary");

    // Alors il demande 1 130 118 nombres à garder, soit 4 520 472 octets, et 524 288 de plus, soit 2 097 152 octets, le temps de la lecture
    assert_eq!(rows, TokenizerRows { index: 1_130_118, building: 524_288 });
    assert_eq!([rows.index, rows.building].map(|numbers| numbers * 4), [4_520_472, 2_097_152]);

    // Et il a 151 669 tokens, dont 20 marqueurs de contrôle et 6 marqueurs définis par l'utilisateur, 151 387 fusions, et le token de fin 151 645
    let counts = (tokenizer.token_count(), tokenizer.merge_count(), tokenizer.marker_count());
    assert_eq!((counts, tokenizer.end_token()), ((151_669, 151_387, 26), 151_645));
    let kinds: Vec<_> = (0..151_669).map(|token| tokenizer.kind(token).expect("a token")).collect();
    let count = |kind| kinds.iter().filter(|&&found| found == kind).count();
    let (control, user) = (count(TokenKind::Control), count(TokenKind::UserDefined));
    assert_eq!((count(TokenKind::Ordinary), control, user), (151_643, 20, 6));
    assert_eq!(tokenizer.kind(151_645), Some(TokenKind::Control));
    assert_eq!(tokenizer.kind(151_669), None);

    // Et chacun des 122 textes du relevé, lu des deux façons, donne les tokens que le programme de référence a donnés
    let texts = recorded(TOKEN_IDS);
    assert_eq!(texts.len(), 2 * 122);
    assert_eq!(differing(&tokenizer, &texts), Vec::<String>::new());

    // Et sans aucun marqueur lu, les 111 textes qui n'écrivent aucun marqueur défini par l'utilisateur donnent les tokens que le programme de référence donne sans lire les marqueurs de contrôle
    let user_defined =
        (0..151_669).filter(|&token| kinds[token as usize] == TokenKind::UserDefined);
    let written: Vec<Vec<u8>> =
        user_defined.map(|token| bytes_of_token(&tokenizer, token)).collect();
    let writes_one = |text: &str| {
        let holds =
            |marker: &Vec<u8>| text.as_bytes().windows(marker.len()).any(|bytes| bytes == marker);
        written.iter().any(holds)
    };
    let plain = texts.iter().filter(|text| text.markers == Markers::ControlAsText);
    let (with, without): (Vec<_>, Vec<_>) = plain.partition(|text| writes_one(&text.text));
    assert_eq!((without.len(), with.len()), (111, 11));
    let as_text = |text: &Recorded| tokens_of(&tokenizer, &text.text, Markers::AsText);
    let other = |text: &&&Recorded| as_text(text) != text.tokens;
    assert_eq!(without.iter().filter(other).map(|text| text.name).collect::<Vec<_>>(), [""; 0]);

    // Et les 11 autres ne donnent alors aucun marqueur, et les octets de leurs tokens redonnent le texte
    for text in with {
        let tokens = as_text(text);
        let marker = |&token: &u32| kinds[token as usize] != TokenKind::Ordinary;
        assert_eq!(
            tokens.iter().copied().filter(marker).collect::<Vec<_>>(),
            [0; 0],
            "{}",
            text.name
        );
        assert_eq!(bytes_of_tokens(&tokenizer, &tokens), text.text.as_bytes(), "{}", text.name);
    }

    // Et « Hello » donne le token 9707, quand « Hel » et « lo » donnent les tokens 32713 et 385, et une espace, U+FEFF puis « ! » les tokens 75780 et 0
    let read = |text| tokens_of(&tokenizer, text, Markers::AsText);
    assert_eq!([read("Hello"), read("Hel"), read("lo")], [[9707], [32_713], [385]]);
    assert_eq!(read(" \u{FEFF}!"), [75_780, 0]);

    // Et chacun des 20 prompts, lu à sa façon, donne les tokens que la passe de référence a relevés avec un autre programme
    let outputs = lines(OUTPUTS);
    let prompts: Vec<_> = outputs.iter().filter(|line| line[0] == "tokens").collect();
    assert_eq!(prompts.len(), 20);
    for line in prompts {
        let ["tokens", name, mode, count, tokens] = line[..] else { panic!("{line:?}") };
        let read = |text: &&support::Recorded| {
            text.name == name && (text.markers == Markers::AsTokens) == (mode == "special")
        };
        let prompt = texts.iter().find(read).unwrap_or_else(|| panic!("no text {name} {mode}"));
        let found = tokens_of(&tokenizer, &prompt.text, prompt.markers);
        assert_eq!((found.len(), found), (count.parse().unwrap(), numbers(tokens)), "{name}");
    }

    // Et les octets des tokens de chaque texte, mis bout à bout, redonnent le texte
    assert_eq!(not_found_again(&tokenizer, &texts), Vec::<&str>::new());

    // Et les tokens des huit suites de la passe de référence redonnent les textes que sa page affiche
    let added: Vec<_> = outputs.iter().filter(|line| line[0] == "added").collect();
    let found = |line: &&Vec<&str>| {
        let bytes = bytes_of_tokens(&tokenizer, &numbers(line[4]));
        (line[1].to_string(), String::from_utf8(bytes).expect("a text"))
    };
    let expected = ADDED.map(|(name, text)| (name.to_string(), text.to_string()));
    assert_eq!(added.iter().map(found).collect::<Vec<_>>(), expected);

    // Et la dernière suite s'arrête sur le token de fin du vocabulaire
    assert_eq!(added[7][2], format!("end token {}", tokenizer.end_token()));
}
