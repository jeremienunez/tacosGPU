//! X10: a conversation through the pinned Bonsai 1.7B file, from its
//! messages to the text of its answer.
//!
//! fixtures/bonsai-1.7b/conversation_tokens.tsv holds what llama.cpp writes
//! for 33 conversations with the chat template that the file stores, and
//! fixtures/bonsai-1.7b/reference_outputs.tsv the tokens of the prompt
//! `chat-with-system` and the answer that the reference run gave to it. The
//! test is ignored by default, as G01, M08, R05, V04, B07, D08 and S08 are.
//! S12 checks the greedy loop. Run the tests in sequence so that only one
//! copy of the model is live. Fetch it with scripts/fetch_pinned_model.sh, then run:
//!
//! ```sh
//! TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
//!   cargo test --release --locked --offline -p tacosgpu-core --test model_text -- --ignored --nocapture --test-threads=1
//! ```
#[path = "support/conversation_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;

use support::vocabulary::recorded as recorded_texts;
use support::{bytes_of_tokens, lines, named, recorded, tokens_of, FILL, PINNED};
use tacosgpu_core::{
    ChatTemplate, Conversation, ConversationRefusal, Gguf, GgufLimits, KvCache, Markers,
};
use tacosgpu_core::{ModelWeights, TextOut, TokenKind, Tokenizer};

const OUTPUTS: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_outputs.tsv");
const TOKEN_IDS: &str = include_str!("../../../fixtures/bonsai-1.7b/token_ids.tsv");
const VARIABLE: &str = "TACOSGPU_BONSAI_GGUF";
/// Room for the 32 pairs and the 310 tensors of the pinned file.
const INDEX: usize = 512;
/// A cache for the 33 tokens of the conversation and the token of its answer.
const CONTEXT: usize = 34;
/// The markers that the template writes: the beginning and the end of a
/// turn, the beginning and the end of a think block.
const TURN: u32 = 151_644;
const TURN_END: u32 = 151_645;
const THINK: [u32; 2] = [151_667, 151_668];
const PINNED_TEMPLATE: ChatTemplate = ChatTemplate::PinnedBonsai;
const ALTERED: [&str; 2] = ["answer-last", "answer-closes-think"];
const USER_TYPED: [&str; 4] =
    ["typed-think", "typed-tool-call", "answer-opens-think", "tool-response-question"];

/// Tokens separated by spaces.
fn numbers(list: &str) -> Vec<u32> {
    list.split(' ').map(|number| number.parse().unwrap()).collect()
}

/// The token of the highest score, and that score with the one after it.
fn highest(scores: &[f32]) -> (u32, [f32; 2]) {
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by(|first, second| scores[*second].total_cmp(&scores[*first]));
    (order[0] as u32, [scores[order[0]], scores[order[1]]])
}

#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_x10_pinned_text_through_model() {
    // Étant donné le GGUF Bonsai 1.7B figé, de la taille que le relevé des conversations annonce
    let path = std::env::var(VARIABLE)
        .unwrap_or_else(|_| panic!("set {VARIABLE} to the pinned Bonsai-1.7B-Q1_0.gguf"));
    let file = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let model = &lines(PINNED)[0];
    assert_eq!(model[..3], ["model", "Bonsai-1.7B-Q1_0.gguf", &file.len().to_string()[..]]);
    let talks = recorded(PINNED);
    assert_eq!(talks.len(), 33);
    let mut places = vec![0_usize; INDEX];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places);
    let gguf = gguf.expect("the pinned file is accepted");

    // Quand je lis son gabarit et son vocabulaire, puis quand la conversation « chat-with-system » traverse ses 28 blocs
    let template = ChatTemplate::read(&gguf);
    let rows = Tokenizer::rows(&gguf).expect("the keys of the pinned vocabulary");
    let (mut index, mut building) = (vec![FILL; rows.index], vec![FILL; rows.building]);
    let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building);
    let tokenizer = tokenizer.expect("the pinned vocabulary");

    // Alors son gabarit est reconnu
    assert_eq!(template, Ok(ChatTemplate::PinnedBonsai));

    // Et chacune des 27 conversations du relevé que le moteur accepte et où aucun marqueur défini par l'utilisateur n'est écrit dans un message donne les tokens que llama.cpp donne morceau par morceau
    let plain = |name: &&str| !ALTERED.contains(name) && !USER_TYPED.contains(name);
    let names: Vec<&str> = talks.iter().map(|talk| talk.name).filter(plain).collect();
    assert_eq!(names.len(), 27);
    for name in names {
        let talk = named(&talks, name);
        assert_eq!(tokens_of(&tokenizer, &talk.messages()), Ok(talk.apart()), "{name}");
    }

    // Et la lecture d'un seul tenant diffère comme la page le dit : « new-line-first » y a 13 tokens contre 14 morceau par morceau, et « looks-like-a-turn » 3 débuts de tour contre 2
    let count_of = |tokens: &[u32], token| tokens.iter().filter(|&&found| found == token).count();
    let first = named(&talks, "new-line-first");
    assert_eq!((first.whole.len(), first.apart().len()), (13, 14));
    let typed = named(&talks, "looks-like-a-turn");
    assert_eq!((count_of(&typed.whole, TURN), count_of(&typed.apart(), TURN)), (3, 2));

    // Et pour les 4 où un tel marqueur est écrit, les seuls tokens de marqueurs sont ceux du gabarit, et les octets des tokens sont le texte que le gabarit a écrit
    for name in USER_TYPED {
        let talk = named(&talks, name);
        let tokens = tokens_of(&tokenizer, &talk.messages()).expect(name);
        let turns = talk.given.len();
        let written = [TURN, TURN_END, THINK[0], THINK[1]].map(|token| count_of(&tokens, token));
        assert_eq!(written, [turns + 1, turns, 1, 1], "{name}");
        let marker = |token: &&u32| tokenizer.kind(**token) != Some(TokenKind::Ordinary);
        assert_eq!(tokens.iter().filter(marker).count(), 2 * turns + 3, "{name}");
        assert_eq!(bytes_of_tokens(&tokenizer, &tokens), talk.written(), "{name}");
        assert_ne!(tokens, talk.apart(), "{name}");
    }

    // Et les deux conversations que le gabarit écrit autrement sont refusées
    let refused = |name| tokens_of(&tokenizer, &named(&talks, name).messages());
    assert_eq!(refused("answer-last"), Err(ConversationRefusal::AnswerLast));
    let thinks = ConversationRefusal::AnswerThinks { message: 1 };
    assert_eq!(refused("answer-closes-think"), Err(thinks));

    // Et « chat-with-system », donnée en deux messages, donne les 33 tokens de l'exécution de référence : 3, 6, 3, 1, 1, 10 et 9 par morceau, dans une rangée de 132 octets, avec une rangée de travail de 266 nombres, 1 064 octets, pour son plus long texte de 38 octets
    let outputs = lines(OUTPUTS);
    let of_run = |kind: &str| {
        let found = outputs.iter().find(|line| line[..2] == [kind, "chat-with-system"]);
        found.unwrap_or_else(|| panic!("no line {kind}")).clone()
    };
    let prompt = of_run("tokens");
    assert_eq!(prompt[2..4], ["special", "33"]);
    let talk = named(&talks, "chat-with-system");
    let messages = talk.messages();
    let longest = messages.iter().map(|message| message.text().len()).max();
    assert_eq!(
        (messages.len(), longest, PINNED_TEMPLATE.working_len(38)),
        (2, Some(38), Some(266))
    );
    let in_parts: Vec<usize> = talk.parts.iter().map(|part| part.tokens.len()).collect();
    assert_eq!(in_parts, [3, 6, 3, 1, 1, 10, 9]);
    let (mut working, mut tokens) = (vec![FILL; 266], vec![FILL; 33]);
    let bytes = [std::mem::size_of_val(&tokens[..]), std::mem::size_of_val(&working[..])];
    assert_eq!(bytes, [132, 1064]);
    let count =
        PINNED_TEMPLATE.write(&tokenizer, &Conversation::new(&messages), &mut working, &mut tokens);
    assert_eq!((count, &tokens), (Ok(33), &numbers(prompt[4])));

    // Et après ces 33 tokens, le score le plus haut désigne le token 10331 ; après lui, le token de fin 151645 : toute la réponse de l'exécution de référence
    assert_eq!(of_run("added")[2..], ["end token 151645", "1", "10331"]);
    let weights = ModelWeights::read(&gguf).expect("the weights of the pinned model");
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let mut row = vec![f32::NAN; configuration.cache_len(CONTEXT).unwrap()];
    let mut cache = KvCache::new(&configuration, &mut row).expect("a row of the pinned model");
    let mut state = vec![f32::NAN; shape.embedding];
    let mut working = vec![f32::NAN; configuration.block_working_len(CONTEXT).unwrap()];
    let mut scores = vec![f32::NAN; shape.vocabulary];
    for &token in &tokens {
        weights.advance(token, &mut cache, &mut state, &mut working).unwrap();
    }
    weights.write_scores(&state, &mut working, &mut scores).unwrap();
    let (answer, lead) = highest(&scores);
    println!("after the conversation: token {answer}, {} ahead of {}", lead[0], lead[1]);
    assert_eq!(answer, 10_331);
    weights.advance(answer, &mut cache, &mut state, &mut working).unwrap();
    weights.write_scores(&state, &mut working, &mut scores).unwrap();
    let (end, lead) = highest(&scores);
    println!("after its answer: token {end}, {} ahead of {}", lead[0], lead[1]);
    assert_eq!((end, tokenizer.end_token(), cache.tokens()), (TURN_END, TURN_END, 34));

    // Et les octets du token 10331 redonnent « Blue », et rien n'attend
    let mut out = TextOut::new();
    let mut text = [0_u8; 8];
    assert_eq!(out.push(&bytes_of_tokens(&tokenizer, &[answer]), &mut text), Ok("Blue"));
    assert_eq!((out.waiting().len(), out.end()), (0, ""));

    // Et deux textes du relevé du tokenizer dont des tokens partagent un caractère ressortent entiers, token par token, sans qu'un caractère soit jamais coupé : 18 des 29 tokens de « pictures » et 18 des 24 de « letters-beyond-the-first-plane » ne sont pas des caractères entiers, 3 octets au plus attendent, et un caractère s'y étale sur 3 tokens
    let texts = recorded_texts(TOKEN_IDS);
    for (name, wanted) in
        [("pictures", (29, 18, 3, 3)), ("letters-beyond-the-first-plane", (24, 18, 3, 3))]
    {
        let read = |text: &&support::vocabulary::Recorded| {
            text.name == name && text.markers == Markers::AsTokens
        };
        let recorded = texts.iter().find(read).unwrap_or_else(|| panic!("no text {name}"));
        let (mut out, mut whole) = (TextOut::new(), String::new());
        // Tokens that are no whole characters; the most bytes that wait; the
        // tokens in a row that leave one character waiting, and the most
        // tokens that one character is spread over.
        let (mut alone, mut waited, mut run, mut over) = (0, 0, 0, 0);
        for &token in &recorded.tokens {
            let bytes = bytes_of_tokens(&tokenizer, &[token]);
            alone += usize::from(std::str::from_utf8(&bytes).is_err());
            let mut row = [0_u8; 64];
            let given = out.push(&bytes, &mut row).expect("a row for one token");
            whole += given;
            waited = waited.max(out.waiting().len());
            run = match (out.waiting().is_empty(), given.is_empty()) {
                (true, _) => 0,
                (false, true) => run + 1,
                (false, false) => 1,
            };
            over = over.max(run + 1);
        }
        assert_eq!((recorded.tokens.len(), alone, waited, over), wanted, "{name}");
        assert_eq!((&whole, out.end()), (&recorded.text, ""), "{name}");
    }
}

/// S12 exercises the public loop, independently of X10's two explicit
/// score computations. The record is read only as an expectation.
#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_s12_pinned_generation() {
    use std::fmt::Write;
    use tacosgpu_core::{sha256, GenerationStep, Greedy};

    // Étant donné les poids du modèle figé et son vocabulaire, lus une fois
    let file = std::fs::read(std::env::var(VARIABLE).expect(VARIABLE)).unwrap();
    let reference = lines(OUTPUTS);
    let mut digest = String::with_capacity(64);
    for byte in sha256(&file) {
        write!(digest, "{byte:02x}").unwrap();
    }
    assert_eq!(digest, reference[0][3]);
    let mut places = [0; INDEX];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places).unwrap();
    let weights = ModelWeights::read(&gguf).unwrap();
    let config = weights.configuration();
    let rows = Tokenizer::rows(&gguf).unwrap();
    let (mut index, mut building) = (vec![FILL; rows.index], vec![FILL; rows.building]);
    let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building).unwrap();
    assert_eq!(tokenizer.end_token(), TURN_END);
    let mut state = vec![f32::NAN; config.shape().embedding];
    let mut working = vec![f32::NAN; config.block_working_len(CONTEXT).unwrap()];
    let mut scores = vec![f32::NAN; config.shape().vocabulary];
    let mut row = vec![f32::NAN; config.cache_len(CONTEXT).unwrap()];

    // Quand le moteur choisit ses tokens et les relit sans recevoir la suite attendue
    for (name, limit, stop, text) in [
        ("even-numbers", 8, GenerationStep::Limit, " 12, 14,"),
        ("chat-with-system", 128, GenerationStep::Eos, "Blue"),
    ] {
        let find = |kind: &str| reference.iter().find(|line| line[..2] == [kind, name]).unwrap();
        let prompt = if name == "chat-with-system" {
            let talks = recorded(PINNED);
            let actual = tokens_of(&tokenizer, &named(&talks, name).messages()).unwrap();
            assert_eq!(actual, numbers(find("tokens")[4]));
            actual
        } else {
            numbers(find("tokens")[4])
        };
        let mut session = Greedy::new(
            &weights,
            &prompt,
            tokenizer.end_token(),
            limit,
            &mut row,
            &mut state,
            &mut working,
        )
        .unwrap();
        let (mut ids, mut answer, mut out) = (Vec::new(), String::new(), TextOut::new());
        let reason = loop {
            let step = session.step(&mut working, &mut scores).unwrap();
            let GenerationStep::Token(token) = step else { break step };
            assert!(ids.len() < limit);
            ids.push(token);
            let bytes = bytes_of_tokens(&tokenizer, &[token]);
            answer.push_str(out.push(&bytes, &mut [0; 128]).unwrap());
        };
        answer.push_str(out.end());

        // Alors chaque token, le texte et la cause d'arrêt sont ceux du relevé
        println!("{name}: {ids:?} {answer:?} {reason:?}");
        assert_eq!(reason, stop);
        assert_eq!(session.step(&mut [], &mut []), Ok(stop));
        let added = find("added");
        assert_eq!(
            added[2],
            if reason == GenerationStep::Eos { "end token 151645" } else { "limit" }
        );
        assert_eq!(ids.len(), added[3].parse::<usize>().unwrap());
        assert_eq!(ids, numbers(added[4]));
        assert_eq!(session.cache().tokens(), prompt.len() + ids.len());
        assert_eq!(answer, text);
    }
}
