//! The conversation of the hybrid files in the web module, on an executor that computes nothing:
//! the tokens that it receives are known, and so is what the page hears.
//!
//! No expected prompt comes from the engine: fixtures/text/README.md says how llama.cpp gave
//! them. support/talk.rs says which file these tests read.
#[path = "support/known.rs"]
mod known;
#[path = "support/small.rs"]
mod small;
#[path = "../../tacosgpu-gpu/tests/support/small_files.rs"]
#[allow(dead_code)]
mod small_files;
#[path = "../../tacosgpu-core/tests/support/conversation_record.rs"]
#[allow(dead_code, unused_imports, clippy::duplicate_mod)]
mod support;
#[path = "support/talk.rs"]
mod talk;
#[path = "../../tacosgpu-core/tests/support/thinking_record.rs"]
#[allow(dead_code)]
mod thinking_record;

use std::io::Read;

use known::Known;
use small::heard::Heard;
use small_files::hybrid::file;
use tacosgpu_core::{ChatTemplate, Conversation, Markers, Message, Role, StopTokens};
use tacosgpu_web::answer::Book;
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::Asked;
use tacosgpu_web::{Failure, Stop};
use talk::{book, desk, records, written, CONTEXT, THINK_END};
use thinking_record::{tokens_of, Made, Record, LAYOUTS, PUBLISHED, SMALL, WAYS};

/// Ask the module for every conversation of a record, and hold what the executor receives and what
/// the page hears. `thought` and `plain` are what a model writes with a thinking and without: the
/// tokens, the text of the thinking and the one of the answer. Gives how many conversations were
/// written and how many refused.
fn held(
    record: &Record,
    (name, book): (&str, &'static Book),
    thought: (&[u32], &str, &str),
    plain: (&[u32], &str, &str),
) -> (usize, usize) {
    let template = book.template.unwrap();
    let stops = StopTokens::read(&book.gguf).unwrap();
    let (mut desk, vocabulary) = (desk(book), book.model().vocabulary());
    let (mut written, mut refused) = (0, 0);
    for (way, think) in WAYS {
        let (reply, thinking, answer) = if think == Some(false) { plain } else { thought };
        for (talk, &end) in record.talks.iter().zip(stops.as_slice().iter().cycle()) {
            let messages = talk.messages();
            let (said, bytes) = (Conversation { messages: &messages, think }, records(&messages));
            let asked = Asked { input: Input::Chat(think), bytes: &bytes, quota: None };
            let choices = [reply, &[end][..], &[reply[0]; 8]].concat();
            let mut known = Known::new(CONTEXT.into(), vocabulary, &choices, &[3]);
            let heard = Heard::all();
            let ended = desk.answer(&mut known, &asked, &heard);
            let place = format!("{name} {} {way}", talk.name);
            match tokens_of(template, &book.tokenizer, &said) {
                Ok(tokens) => {
                    // The tokens of llama.cpp, and the end that the file gives to a text.
                    assert_eq!(record.made(name, talk.name, way), Made::Tokens(tokens.clone()));
                    assert_eq!(known.started.len(), 1, "{place}");
                    assert_eq!(known.started[0].0, tokens, "{place}");
                    assert_eq!((ended, &heard.ids.take()[..]), (Ok(Stop::Eos), reply), "{place}");
                    // The thinking came apart from the answer, and no marker in either.
                    let given = (heard.thinking.take(), heard.text.take());
                    assert_eq!(given, (thinking.to_owned(), answer.to_owned()), "{place}");
                    written += 1;
                }
                Err(reason) => {
                    let refusal = ended.unwrap_err();
                    assert_eq!(refusal.code, Failure::InvalidPrompt, "{place}");
                    assert_eq!((refusal.setting, refusal.says), (None, reason.to_string()));
                    assert_eq!((known.started.len(), heard.pieces.take().len()), (0, 0));
                    refused += 1;
                }
            }
        }
    }
    (written, refused)
}

#[test]
fn the_module_writes_the_recorded_conversations() {
    let record = Record::read(SMALL);
    // `Hello.` and a line end, the end of the thinking, two line ends and `thé`.
    let thought = [281, 267, THINK_END, 265, 125, 113, 285];
    let plain = [281, 41, 284];
    for (name, template) in LAYOUTS {
        let book = book(written(&[]), template);
        assert!(book.thinks());
        let (thought, plain) = ((&thought[..], "Hello.\n", "thé"), (&plain[..], "", "Hello user"));
        assert_eq!(held(&record, (name, book), thought, plain), (3 * 55, 3 * 5), "{name}");
    }
}

/// The first bytes of a published file, which hold its directory.
const FIRST_READ: u64 = 1 << 24;

/// The module recognises the template of each published file by itself, and writes the recorded
/// conversations. Nothing is computed: the weights are not read.
#[ignore = "needs the published hybrid files: TACOSGPU_HYBRID_MODELS"]
#[test]
fn the_published_files_open_their_conversation() {
    let models = std::env::var("TACOSGPU_HYBRID_MODELS").expect("the directory");
    let record = Record::read(PUBLISHED);
    for file in record.of("model") {
        let path = std::path::Path::new(&models).join(file[0]);
        let mut bytes = Vec::new();
        std::fs::File::open(path).unwrap().take(FIRST_READ).read_to_end(&mut bytes).unwrap();
        let book = Book::keep(bytes).unwrap();
        assert!(book.thinks(), "{}", file[0]);
        // `Hello`, the end of the thinking, two line ends, `Hello`.
        let id = |text: &str| {
            let (mut working, mut ids) = (vec![0; 512], [0; 4]);
            let tokens = book.tokenizer.encode(text, Markers::AsTokens, &mut working, &mut ids);
            assert_eq!(tokens, Ok(1), "{text:?}");
            ids[0]
        };
        let hello = id("Hello");
        let thought = [hello, id("</think>"), id("\n\n"), hello];
        let (thought, plain) = ((&thought[..], "Hello", "Hello"), (&[hello][..], "", "Hello"));
        let (written, refused) = held(&record, (file[2], book), thought, plain);
        println!("held\t{}\t{written} written, {refused} refused", file[0]);
        assert_eq!((written, refused), (3 * 55, 3 * 5), "{}", file[0]);
    }
}

#[test]
fn a_thinking_that_the_quota_cuts_is_no_answer() {
    for (name, template) in LAYOUTS {
        let (book, messages) = (book(written(&[]), template), [Message::new(Role::User, "Hello")]);
        let (mut desk, bytes) = (desk(book), records(&messages));
        for (think, thinking, answer) in
            [(None, "Hello.", ""), (Some(true), "Hello.", ""), (Some(false), "", "Hello.")]
        {
            let asked = Asked { input: Input::Chat(think), bytes: &bytes, quota: Some(2) };
            let choices = [281, 55, THINK_END, 281];
            let mut known = Known::new(CONTEXT.into(), book.model().vocabulary(), &choices, &[2]);
            let heard = Heard::all();
            assert_eq!(desk.answer(&mut known, &asked, &heard), Ok(Stop::Limit), "{name}");
            let given = (heard.thinking.take(), heard.text.take());
            assert_eq!(given, (thinking.to_owned(), answer.to_owned()), "{name} {think:?}");
        }
    }
}

/// The bytes of a request are bounded by what the context can write, and a thinking that the
/// template leaves out is not in the context: however long, it refuses nothing.
#[test]
fn a_past_thinking_that_is_left_out_has_no_bound() {
    for (name, template) in LAYOUTS {
        let book = book(written(&[]), template);
        let mut desk = desk(book);
        let long = "a".repeat(desk.request_bytes() + 1);
        let ask = Message::new(Role::User, "Hello");
        let talks = |thinking| [ask, Message::answer(thinking, "Hello user"), ask];
        let mut answer = |messages: &[Message<'_>]| {
            let bytes = records(messages);
            let asked = Asked { input: Input::Chat(None), bytes: &bytes, quota: Some(1) };
            let mut known = Known::new(CONTEXT.into(), book.model().vocabulary(), &[281], &[1]);
            let ended = desk.answer(&mut known, &asked, &Heard::all());
            (ended.map_err(|refusal| refusal.setting), known.started)
        };
        let (long, short) = (answer(&talks(&long)), answer(&talks("")));
        assert_eq!(short.0, Ok(Stop::Limit), "{name}");
        // The template of the 27B keeps it: its tokens are counted, and pass the context.
        let kept = name == "bonsai-2.5";
        assert_eq!(long, if kept { (Err(Some("context")), Vec::new()) } else { short }, "{name}");
        // A text that is no thinking has the bound that it had.
        let text = "a".repeat(desk.request_bytes() + 1);
        let bytes = records(&[Message::new(Role::User, &text)]);
        let asked = Asked { input: Input::Chat(None), bytes: &bytes, quota: Some(1) };
        let mut known = Known::new(CONTEXT.into(), book.model().vocabulary(), &[281], &[1]);
        let refused = desk.answer(&mut known, &asked, &Heard::all()).unwrap_err();
        assert!(refused.says.contains("tokens write"), "{refused}");
        assert!(known.started.is_empty());
    }
}

/// The template of the 1.7B has no thinking: asking for it is refused by the name of the setting,
/// refusing it changes nothing, and what another model thought before is left out.
#[test]
fn a_model_that_does_not_think_refuses_to_be_asked() {
    let book = book(written(&[]), ChatTemplate::PinnedBonsai);
    assert!(!book.thinks());
    let mut desk = desk(book);
    let asks = [Message::new(Role::User, "Hello")];
    let after = |thinking| [asks[0], Message::answer(thinking, "a</think>b"), asks[0]];
    let mut given = Vec::new();
    for (messages, think, setting) in [
        (&asks[..], None, Ok(())),
        (&asks, Some(false), Ok(())),
        (&asks, Some(true), Err(Some("think"))),
        (&after(""), None, Ok(())),
        (&after("a"), None, Ok(())),
    ] {
        let bytes = records(messages);
        let asked = Asked { input: Input::Chat(think), bytes: &bytes, quota: Some(3) };
        // A marker is the text that it stands for, as it was.
        let choices = [281, THINK_END, 265];
        let mut known = Known::new(CONTEXT.into(), book.model().vocabulary(), &choices, &[3]);
        let heard = Heard::all();
        let ended = desk.answer(&mut known, &asked, &heard);
        match setting {
            Ok(()) => {
                let heard = (heard.thinking.take(), heard.text.take());
                assert_eq!(heard, (String::new(), "Hello</think>\n\n".to_owned()), "{think:?}");
                given.push(known.started);
            }
            Err(setting) => {
                let refusal = ended.unwrap_err();
                assert_eq!((refusal.code, refusal.setting), (Failure::InvalidPrompt, setting));
                assert!(known.started.is_empty());
            }
        }
    }
    assert_eq!((&given[0], &given[2]), (&given[1], &given[3]));
}

/// The number by which the page says what it chose of the thinking.
#[test]
fn the_choice_of_the_page_is_read() {
    let read = [0, 1, 2].map(Input::chat);
    assert_eq!(read, [None, Some(true), Some(false)].map(Input::Chat));
}
