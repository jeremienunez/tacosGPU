//! The context of the web module on the pinned file: chosen when the module is
//! created, bounded by the length that the file declares, refused when the
//! memory granted does not hold its rows.
use tacosgpu_core::setting;
use tacosgpu_web::prompt::Input;
use tacosgpu_web::{Bonsai, Failure, Rows, Stop, DEFAULT_CONTEXT, DEFAULT_NEW_TOKENS};

const NEEDS: &str = "path to the pinned file";
/// The public chat-with-system case of fixtures/bonsai-1.7b: one token, then the end.
const ASKED: [(u8, &[u8]); 2] =
    [(0, b"You answer in one word."), (1, b"What colour is the sky on a clear day?")];
const ANSWER: (u32, &str) = (10331, "Blue");
/// The public one-token case of the same record.
const CONTINUED: (&str, u32, &str) = ("Hello", 25, ":");

fn pinned() -> Bonsai {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect(NEEDS);
    Bonsai::load(std::fs::read(path).unwrap()).unwrap()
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
    let larger = offered().into_iter().find(|&context| context > DEFAULT_CONTEXT).unwrap();
    let given = (Ok(Stop::Eos), vec![ANSWER.0], ANSWER.1.to_string());

    // Without a context the module takes the default, and gives what it gave.
    let mut rows = model.rows(DEFAULT_CONTEXT, None).unwrap();
    assert_eq!(rows.context(), DEFAULT_CONTEXT);
    assert_eq!(answer(&model, &mut rows, DEFAULT_NEW_TOKENS), given);
    // The same rows serve the next request: nothing of the one before is read.
    let mut ids = Vec::new();
    let stop =
        model.generate(&mut rows, CONTINUED.0, 1, |id, piece| ids.push((id, piece.to_string())));
    let (id, text) = (CONTINUED.1, CONTINUED.2.to_string());
    assert_eq!((stop, ids), (Ok(Stop::Limit), vec![(Some(id), text), (None, String::new())]));
    // A quota past the one of before is taken: the context alone bounds it.
    assert_eq!(answer(&model, &mut rows, DEFAULT_NEW_TOKENS + 1), given);
    // A quota that the default context cannot hold is refused before any token.
    let unseen = |_: Option<u32>, _: &str| panic!("no fragment expected");
    let refused = model.run(&mut rows, &records(&ASKED), Input::Chat, DEFAULT_CONTEXT, unseen);
    assert_eq!(refused, Err(Failure::InvalidPrompt));

    // The larger context takes that request, and is the only bound of its own.
    let mut rows = model.rows(larger, None).unwrap();
    assert_eq!(rows.context(), larger);
    assert_eq!(answer(&model, &mut rows, DEFAULT_CONTEXT), given);
    let refused = model.generate(&mut rows, CONTINUED.0, larger, unseen);
    assert_eq!(refused, Err(Failure::InvalidPrompt));
}

#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_w95_web_memory_refusal() {
    let model = pinned();
    let declared = model.declared_context().unwrap();
    let within = |context: &usize| *context <= declared;
    let mut contexts: Vec<usize> = offered().into_iter().filter(within).collect();
    contexts.push(declared);
    assert!(contexts.iter().any(|&context| context > DEFAULT_CONTEXT));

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
