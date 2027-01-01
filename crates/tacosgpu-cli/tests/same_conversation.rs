//! Scenario W138 of features/worker.feature: the same conversation by the command line and by the
//! worker of the web module.
//!
//! The command computes a small hybrid on the processor. The worker asks an executor that is given
//! the tokens of that model and computes nothing: what is held is all that the two sides do by
//! themselves, from the messages to the tokens of the prompt, then from the tokens that the model
//! chooses to a text and its end.
#[path = "../../tacosgpu-web/tests/support/heard.rs"]
mod heard;
#[path = "../../tacosgpu-web/tests/support/known.rs"]
mod known;
#[path = "support/small.rs"]
mod small;
#[path = "../../tacosgpu-core/tests/support/conversation_record.rs"]
#[allow(dead_code, unused_imports, clippy::duplicate_mod)]
mod support;
#[path = "../../tacosgpu-web/tests/support/talk.rs"]
mod talk;
#[path = "../../tacosgpu-core/tests/support/thinking_record.rs"]
#[allow(dead_code)]
mod thinking_record;

use std::io::Read;

use heard::Heard;
use known::Known;
use small::file;
use tacosgpu_cli::{stream, with_admitted, HybridPrepared, Turns};
use tacosgpu_core::GenerationStep::{self, Eos, Limit, Token};
use tacosgpu_core::{Activation, ChatTemplate, Conversation, GgufValue, GreedyRequest, Message};
use tacosgpu_web::answer::Book;
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::Asked;
use tacosgpu_web::Stop;
use talk::{book, carrying, desk, records, written, CONTEXT, THINK_END};
use thinking_record::{Made, Record, LAYOUTS, PUBLISHED, SMALL, WAYS};

/// A conversation of three questions, where the model thought before each answer.
const TALK: &str = "asked-about-think-blocks";
/// The tokens asked after it, and a name at which the family ends a generation.
const QUOTA: usize = 24;
const AN_END: &str = "<|fim_pad|>";

/// What one side made of the conversation.
#[derive(Debug, Default, PartialEq, Eq)]
struct Wrote {
    prompt: Vec<u32>,
    tokens: Vec<u32>,
    thinking: String,
    answer: String,
    /// Whether an end of text stopped it, and not the quota.
    ended: bool,
}

/// The lines in which `--turns` reads a conversation.
fn lines(messages: &[Message<'_>]) -> String {
    let plain = |text: &str| text.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t");
    let line = |message: &Message<'_>| {
        let thought = match message.thinking() {
            "" => String::new(),
            thinking => format!("thinking\t{}\n", plain(thinking)),
        };
        format!("{thought}{}\t{}\n", message.role().word(), plain(message.text()))
    };
    messages.iter().map(line).collect()
}

/// The command line: the lines of a conversation, the prompt, the model, and the text.
fn by_command(bytes: &[u8], template: ChatTemplate, think: Option<bool>, lines: &str) -> Wrote {
    let turns = Turns::read(lines.as_bytes()).expect("a conversation");
    let (model, mut wrote) = (small::written("a-talk", bytes), Wrote::default());
    let (mut out, mut log) = (Vec::new(), Vec::new());
    let tokenizer = &book(bytes.to_vec(), template).tokenizer;
    with_admitted(&model.path, CONTEXT as usize, &model.list, |model| {
        let messages = turns.messages();
        wrote.prompt =
            model.conversation(template, &Conversation { messages: &messages, think })?;
        let weights = model.hybrid_weights()?;
        let stops = weights.stops();
        let request =
            GreedyRequest { prompt: &wrote.prompt, stops: stops.as_slice(), limit: QUOTA };
        let reply = template.reply(tokenizer, think).expect("the markers");
        let mut prepared = HybridPrepared::new(&weights, Activation::Float, CONTEXT as usize, 1)?;
        prepared.run(
            &request,
            |_| (),
            |step| {
                let decode = |token, bytes: &mut [u8]| {
                    wrote.tokens.push(token);
                    tokenizer.token_bytes(token, bytes)
                };
                stream(tokenizer.longest_token(), false, reply, &mut out, &mut log, step, decode)
            },
        )
    })
    .expect("a generation");
    let log = String::from_utf8(log).unwrap();
    let (thinking, stop) = log.trim_end_matches('\n').rsplit_once("stop ").expect("a stop");
    (wrote.answer, wrote.ended) = (String::from_utf8(out).unwrap(), stop == "Eos");
    wrote.thinking = thinking.to_owned();
    wrote
}

/// The worker: the records of a conversation, and the tokens that the model chooses.
fn by_worker(
    bytes: &[u8],
    template: ChatTemplate,
    think: Option<bool>,
    (messages, choices): (&[Message<'_>], &[u32]),
) -> Wrote {
    let (book, records) = (book(bytes.to_vec(), template), records(messages));
    let asked = Asked { input: Input::Chat(think), bytes: &records, quota: Some(QUOTA as u64) };
    let mut known = Known::new(CONTEXT.into(), book.model().vocabulary(), choices, &[3]);
    let heard = Heard::all();
    let stop = desk(book).answer(&mut known, &asked, &heard).expect("an answer");
    assert_eq!(known.started.len(), 1);
    assert!(matches!(stop, Stop::Eos | Stop::Limit), "{stop:?}");
    Wrote {
        prompt: known.started.remove(0).0,
        tokens: heard.ids.take(),
        thinking: heard.thinking.take(),
        answer: heard.text.take(),
        ended: stop == Stop::Eos,
    }
}

#[test]
fn bdd_w138_same_conversation_in_worker() {
    // Étant donné un fichier hybride et une conversation de plusieurs tours, réflexion comprise
    let record = Record::read(SMALL);
    let messages = record.talk(TALK).messages();
    assert_eq!(messages.iter().filter(|message| !message.thinking().is_empty()).count(), 2);
    let lines = lines(&messages);
    for (name, template) in LAYOUTS {
        for (way, think) in [WAYS[1], WAYS[2]] {
            let place = format!("{name} {way}");
            // What the model writes with no end: one of its tokens then gets the name of an end.
            let plain = written(&[]);
            let free = by_command(&plain, template, think, &lines);
            assert_eq!((free.tokens.len(), free.ended), (QUOTA, false), "{place}");
            let last = *free.tokens.iter().rev().find(|&&token| token > 290).expect("a number");
            let named = written(&[(last, AN_END)]);

            // Quand la ligne de commande et le worker l'écrivent
            let stopped = by_command(&named, template, think, &lines);
            for (bytes, command, ended) in [(&plain, &free, false), (&named, &stopped, true)] {
                let mut worker = by_worker(bytes, template, think, (&messages, &free.tokens));
                // The command says why it stopped on a line of its own.
                if !worker.thinking.is_empty() && !worker.thinking.ends_with('\n') {
                    worker.thinking.push('\n');
                }

                // Alors ils donnent les mêmes identifiants et s'arrêtent au même token
                assert_eq!(command, &worker, "{place}");
                assert_eq!(command.ended, ended, "{place}");
                assert_eq!(free.tokens[..command.tokens.len()], command.tokens, "{place}");
                let other = if think == Some(false) { &command.thinking } else { &command.answer };
                assert_eq!(other, "", "{place}");
                // The prompt is the one of llama.cpp, whatever the two sides share.
                let reference = record.made(name, TALK, way);
                assert_eq!(Made::Tokens(command.prompt.clone()), reference, "{place}");
            }
        }
    }
}

/// The answer goes to the output and the thinking to the log, where every other line starts one.
#[test]
fn the_thinking_is_written_apart_from_the_answer() {
    let template = LAYOUTS[0].1;
    let tokenizer = &book(written(&[]), template).tokenizer;
    let wrote = |steps: &[GenerationStep], trace| {
        let (mut out, mut log, mut steps) = (Vec::new(), Vec::new(), steps.iter());
        let reply = template.reply(tokenizer, None).unwrap();
        let (step, longest) = (|| Ok(*steps.next().unwrap()), tokenizer.longest_token());
        let decode = |token, bytes: &mut [u8]| tokenizer.token_bytes(token, bytes);
        stream(longest, trace, reply, &mut out, &mut log, step, decode).unwrap();
        [out, log].map(|bytes| String::from_utf8(bytes).unwrap())
    };
    // `Hello`, a point and a line end; the marker and two line ends; a space and `<think>`.
    let whole = [281, 267, THINK_END, 265, 41, 7].map(Token);
    let whole = [&whole[..], &[Eos]].concat();
    assert_eq!(wrote(&whole, false), [" <think>", "Hello.\nstop Eos\n"]);
    let named = "token 8\ntoken 265\ntoken 41\ntoken 7\nstop Eos\n";
    let named = format!("Hello\ntoken 281\n.\ntoken 267\n{named}");
    assert_eq!(wrote(&whole, true), [" <think>", &named]);
    // The quota may stop it inside a line.
    assert_eq!(wrote(&[Token(281), Limit], false), ["", "Hello\nstop Limit\n"]);
    assert_eq!(wrote(&[Token(281), Limit], true), ["", "Hello\ntoken 281\nstop Limit\n"]);
}

/// The first bytes of a published file, which hold its directory.
const FIRST_READ: u64 = 1 << 24;
/// The options of the command for what `by_command` asks.
const ASKED: [&str; 8] = [
    "--chat",
    "--trace-ids",
    "--context",
    "1024",
    "--max-new-tokens",
    "24",
    "--activation",
    "float",
];

/// The whole command, which recognises the template by itself and listens to `--think`. The text of
/// a published template is not in the repository: the small file carries the one that the published
/// file holds.
#[ignore = "needs the published hybrid files: TACOSGPU_HYBRID_MODELS"]
#[test]
fn the_command_recognises_a_published_template_and_listens_to_the_choice() {
    let models = std::env::var("TACOSGPU_HYBRID_MODELS").expect("the directory");
    let (small_record, published) = (Record::read(SMALL), Record::read(PUBLISHED));
    let messages = small_record.talk(TALK).messages();
    let lines = lines(&messages);
    for (name, template) in LAYOUTS {
        let file = published.of("model").into_iter().find(|file| file[2] == name).expect(name);
        let mut bytes = Vec::new();
        let path = std::path::Path::new(&models).join(file[0]);
        std::fs::File::open(path).unwrap().take(FIRST_READ).read_to_end(&mut bytes).unwrap();
        let Some(GgufValue::String(text)) =
            Book::keep(bytes).unwrap().gguf.metadata("tokenizer.chat_template")
        else {
            panic!("{}: no template", file[0]);
        };
        let model = small::written("a-template", &carrying(Some(text), &[]));
        let mut chosen = Vec::new();
        for (think, option) in
            [(None, &[][..]), (Some(true), &["--think"]), (Some(false), &["--set", "think=off"])]
        {
            let gave = |more: &[&str], input: &str| {
                small::gave(&model.path, &model.list, &[&ASKED, option, more].concat(), input)
            };
            let (found, place) = (gave(&["--turns"], &lines), format!("{name} {option:?}"));
            let wanted = by_command(&written(&[]), template, think, &lines);
            assert_eq!((found.code, &found.out), (0, &wanted.answer), "{place}: {}", found.log);
            let traced = found.log.lines().filter_map(|line| line.strip_prefix("token "));
            let traced: Vec<u32> = traced.map(|token| token.parse().unwrap()).collect();
            assert_eq!(traced, wanted.tokens, "{place}");
            // One message alone is the conversation of one line.
            assert_eq!(gave(&[], "Hello"), gave(&["--turns"], "user\tHello"), "{place}");
            chosen.push(traced);
        }
        // The model itself sees the choice: it writes other tokens.
        assert!(chosen[0] == chosen[1] && chosen[1] != chosen[2], "{name}");
    }
}
