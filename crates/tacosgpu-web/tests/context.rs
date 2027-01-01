//! The context of the web module on the pinned file: given when the module is
//! created, bounded by the length that the file declares, refused when the
//! memory granted does not hold its rows. It alone bounds a generation.
#[path = "support/paper.rs"]
mod paper;

use paper::Paper;
use tacosgpu_core::{setting, Gguf, GgufLimits, Standing, Tokenizer};
use tacosgpu_web::file::PIECE;
use tacosgpu_web::prompt::{Input, HEADER};
use tacosgpu_web::{check_request, Bonsai, Failure, Rows, Stop};

const NEEDS: &str = "path to the pinned file";
/// The public chat-with-system case of fixtures/bonsai-1.7b: one token, then the end.
const ASKED: [(u8, &[u8]); 2] =
    [(0, b"You answer in one word."), (1, b"What colour is the sky on a clear day?")];
const ANSWER: (u32, &str) = (10331, "Blue");
/// A quota of this test, larger than the recorded answer: the module has none of its own.
const QUOTA: usize = 128;
/// The public one-token case of the same record.
const CONTINUED: (&str, u32, &str) = ("Hello", 25, ":");

fn file() -> Vec<u8> {
    std::fs::read(std::env::var_os("TACOSGPU_BONSAI_GGUF").expect(NEEDS)).unwrap()
}

fn pinned() -> Bonsai {
    Bonsai::open(&Paper::by(PIECE, &file())).unwrap()
}

/// Bytes of the longest token of the pinned vocabulary, read in the file.
fn longest_token() -> usize {
    let file = file();
    let limits = GgufLimits::default();
    let mut places = vec![0; Gguf::places(&file, &limits).unwrap()];
    let gguf = Gguf::parse(&file, &limits, &mut places).unwrap();
    let sizes = Tokenizer::rows(&gguf).unwrap();
    let (mut index, mut building) = (vec![0; sizes.index], vec![0; sizes.building]);
    Tokenizer::read(&gguf, &mut index, &mut building).unwrap().longest_token()
}

/// The contexts that the table of the settings offers, in its order.
fn offered() -> Vec<usize> {
    setting("context").unwrap().offered.iter().map(|&count| count as usize).collect()
}

fn records(given: &[(u8, &[u8])]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (role, text) in given {
        bytes.push(*role);
        bytes.extend((text.len() as u32).to_le_bytes());
        bytes.extend(*text);
    }
    bytes
}

/// Ask the conversation with a quota: the stop, the tokens and the text given.
fn answer(
    model: &Bonsai,
    rows: &mut Rows,
    quota: usize,
) -> (Result<Stop, Failure>, Vec<u32>, String) {
    let (mut ids, mut text) = (Vec::new(), String::new());
    let stop = model.run(rows, &records(&ASKED), Input::Chat, quota, |id, piece| {
        ids.extend(id);
        text.push_str(piece);
    });
    (stop, ids, text)
}

#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_w94_web_context_chosen() {
    let model = pinned();
    let given = (Ok(Stop::Eos), vec![ANSWER.0], ANSWER.1.to_string());
    let unseen = |_: Option<u32>, _: &str| panic!("no fragment expected");
    // The table of the settings writes no value for either setting: it says who answers when
    // nobody gives one. A zero is a value, and is refused.
    for (name, standing) in [("context", Standing::File), ("max-new-tokens", Standing::Context)] {
        assert_eq!(setting(name).unwrap().standing, standing, "{name}");
    }
    assert_eq!(model.rows(0, None).err(), Some(Failure::InvalidContext));
    let contexts = offered();
    let (first, larger) = (contexts[0], contexts[1]);
    assert!(first < larger);

    // With the first context that the table offers, the module gives the recorded answer.
    let mut rows = model.rows(first, None).unwrap();
    assert_eq!(rows.context(), first);
    let none = model.run(&mut rows, &records(&ASKED), Input::Chat, 0, unseen);
    assert_eq!(none, Err(Failure::InvalidPrompt));
    assert_eq!(answer(&model, &mut rows, QUOTA), given);
    // The same rows serve the next request: nothing of the one before is read.
    let mut ids = Vec::new();
    let stop =
        model.generate(&mut rows, CONTINUED.0, 1, |id, piece| ids.push((id, piece.to_string())));
    let (id, text) = (CONTINUED.1, CONTINUED.2.to_string());
    assert_eq!((stop, ids), (Ok(Stop::Limit), vec![(Some(id), text), (None, String::new())]));
    // A quota past the room that the prompt leaves changes nothing to the answer.
    assert_eq!(answer(&model, &mut rows, usize::MAX), given);
    // A prompt longer than this context is refused before any token, and the larger one admits
    // it: web/tests/context-browser.mjs reads one there, this test would take minutes.
    let long = " ".repeat(longest_token()).repeat(first + 1);
    assert_eq!(model.generate(&mut rows, &long, 1, unseen), Err(Failure::InvalidPrompt));
    assert_eq!(check_request(long.len(), first + 1, 1, larger), Ok(()));
    // What one request may send follows the context and the file: for each token, the
    // longest one of the vocabulary and the header of a record. No count of bytes is written.
    let each = longest_token() + HEADER;
    assert_eq!(rows.request_bytes(), first * each);

    // The larger context gives the same answer.
    let mut rows = model.rows(larger, None).unwrap();
    assert_eq!(rows.context(), larger);
    assert_eq!(answer(&model, &mut rows, usize::MAX), given);
    // Its requests grow with it. One byte more than its tokens could ever write is refused.
    assert_eq!(rows.request_bytes(), larger * each);
    let over = " ".repeat(larger * each + 1);
    assert_eq!(model.generate(&mut rows, &over, 1, unseen), Err(Failure::InvalidPrompt));
}

#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_w95_web_memory_refusal() {
    let model = pinned();
    let declared = model.declared_context().unwrap();
    let within = |context: &usize| *context <= declared;
    let mut contexts: Vec<usize> = offered().into_iter().filter(within).collect();
    contexts.push(declared);
    assert!(contexts.len() > 1);

    // The file bounds the setting: past its length the refusal is not one of memory.
    for outside in [0, declared + 1, usize::MAX] {
        assert_eq!(model.rows(outside, None).err(), Some(Failure::InvalidContext), "{outside}");
        assert_eq!(model.context_bytes(outside), Err(Failure::InvalidContext), "{outside}");
    }
    // Within the file, the rows are counted first: one byte short refuses them,
    // and nothing is taken. A count that the machine cannot write is refused too.
    let mut smallest = None;
    for &context in &contexts {
        match model.context_bytes(context) {
            Ok(bytes) => {
                let short = model.rows(context, Some(bytes - 1));
                assert_eq!(short.err(), Some(Failure::InsufficientMemory), "{context}");
                smallest.get_or_insert((context, bytes));
            }
            Err(reason) => assert_eq!(reason, Failure::InsufficientMemory, "{context}"),
        }
    }
    // Granted exactly, the context asked is the one taken: never a smaller one.
    let (context, bytes) = smallest.unwrap();
    assert_eq!(model.rows(context, Some(bytes)).unwrap().context(), context);
    let more = contexts.iter().map(|&context| model.context_bytes(context)).collect::<Vec<_>>();
    assert!(more.windows(2).all(|pair| match (pair[0], pair[1]) {
        (Ok(less), Ok(more)) => less <= more,
        (_, Err(reason)) => reason == Failure::InsufficientMemory,
        (Err(_), Ok(_)) => false,
    }));
}
