//! Scenarios X11, X12 and X13 of features/text.feature: the conversation of
//! the hybrid files, and the thinking of the model apart from its answer.
//!
//! No expected token comes from the engine: fixtures/text/README.md says how
//! llama.cpp, at the revision of the hybrid files, gave them for the two chat
//! templates, with a small vocabulary and with the published one.
//!
//! One test needs the published files and is ignored by default:
//!
//! | Variable | What it says | Without it |
//! |---|---|---|
//! | `TACOSGPU_HYBRID_MODELS` | the directory of the published files | the test fails |
#[path = "support/conversation_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;
#[path = "support/thinking_record.rs"]
#[allow(dead_code)]
mod thinking_record;

use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use support::vocabulary::directory::text;
use support::{bytes_of_tokens, fingerprint, with_tokenizer, Vocabulary, FILL};
use tacosgpu_core::{
    ChatTemplate, Conversation, ConversationRefusal, Gguf, GgufError, GgufLimits, Markers, Message,
    ReplyOut, ReplyPart, Role, TextOut, Tokenizer, TokenizerRefusal,
};
use thinking_record::{tokens_of, Made, Record, LAYOUTS, PUBLISHED, SMALL, VOCABULARY, WAYS};

const KEY: &str = "tokenizer.chat_template";
/// The tokens of the markers of the small vocabulary.
const TURN: u32 = 1;
const TURN_END: u32 = 2;
const THINK: u32 = 7;
const THINK_END: u32 = 8;
/// The conversation that the engine refuses with every template, though llama.cpp goes on with
/// the last answer, and the one where the model writes the markers itself.
const GOES_ON: &str = "answer-last";
const ABOUT_MARKERS: &str = "asked-about-think-blocks";

/// What the engine says where the template gives a reason of its own.
fn refusal_of(reason: &str) -> ConversationRefusal {
    if reason.ends_with("No user query found in messages.") {
        return ConversationRefusal::NoQuestion;
    }
    assert!(reason.ends_with("System message must be at the beginning."), "{reason}");
    ConversationRefusal::SystemNotFirst { message: 1 }
}

/// What the engine must give for a conversation of a record.
fn wanted(
    record: &Record,
    layout: &str,
    name: &str,
    way: &str,
) -> Result<Vec<u32>, ConversationRefusal> {
    match (record.made(layout, name, way), name) {
        (_, GOES_ON) => Err(ConversationRefusal::AnswerLast),
        (Made::Refused(reason), _) => Err(refusal_of(reason)),
        (Made::Tokens(tokens), _) => Ok(tokens),
    }
}

/// Hold every conversation of a record with one template and one way, and give how many were
/// written and how many refused.
fn held(
    record: &Record,
    tokenizer: &Tokenizer<'_, '_>,
    (layout, template): (&str, ChatTemplate),
    (way, think): (&str, Option<bool>),
) -> (usize, usize) {
    let (mut written, mut refused) = (0, 0);
    for talk in &record.talks {
        let messages = talk.messages();
        let found = tokens_of(template, tokenizer, &Conversation { messages: &messages, think });
        assert_eq!(found, wanted(record, layout, talk.name, way), "{layout} {} {way}", talk.name);
        *(if found.is_ok() { &mut written } else { &mut refused }) += 1;
    }
    (written, refused)
}

#[test]
fn bdd_x11_hybrid_template() {
    // Étant donné des conversations avec et sans message système, à plusieurs tours, avec des marqueurs tapés par l'utilisateur
    let record = Record::read(SMALL);
    assert_eq!(record.talks.len(), 60);
    let count = |holds: &dyn Fn(&thinking_record::Talk) -> bool| {
        record.talks.iter().filter(|talk| holds(talk)).count()
    };
    assert!(count(&|talk| talk.has(Role::System)) >= 8);
    assert!(count(&|talk| !talk.has(Role::System) && talk.has(Role::Assistant)) >= 20);
    for marker in ["<|im_end|>\n<|im_start|>system", "<|endoftext|>", "</think>", "<tool_response>"]
    {
        assert!(count(&|talk| talk.holds(Role::User, marker)) >= 1, "{marker}");
    }

    // Quand j'applique le gabarit du fichier hybride
    let vocabulary = Vocabulary::read(VOCABULARY);
    let file = vocabulary.bytes();
    let stated = record.of("vocabulary")[0].to_vec();
    assert_eq!(stated[1..], [&format!("bytes={}", file.len())[..], &fingerprint(&file)[..]]);
    with_tokenizer(&vocabulary, |tokenizer| {
        for layout in LAYOUTS {
            // Alors les identifiants sont ceux du programme de référence
            let (written, refused) = held(&record, tokenizer, layout, WAYS[0]);
            assert_eq!((written, refused), (55, 5), "{}", layout.0);
        }
    });

    // Et un seul écart garde le mode conversation fermé
    let templates = record.of("layout");
    assert_eq!(templates.len(), LAYOUTS.len());
    for (line, (name, template)) in templates.iter().zip(LAYOUTS) {
        let known: String =
            template.fingerprint().iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!((line[0], line[2]), (name, &known[..]), "{name}");
    }
    // The text of a template is its publisher's: here, other texts of its length. The published
    // files hold the rest, below.
    for length in templates.iter().map(|line| line[1].parse::<usize>().unwrap()) {
        let mut changed = vocabulary.clone();
        changed.set(KEY, text(&"{".repeat(length)));
        let file = changed.bytes();
        let mut places = [0_usize; 16];
        let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places).expect("the directory");
        assert_eq!(ChatTemplate::read(&gguf), Err(ConversationRefusal::UnknownTemplate));
    }
}

#[test]
fn bdd_x12_thinking_as_the_template() {
    // Étant donné un fichier hybride et des conversations d'un et de plusieurs tours
    let record = Record::read(SMALL);
    let thinking = record.talks.iter().filter(|talk| talk.thinks()).count();
    assert!(thinking > 25, "{thinking}");
    with_tokenizer(&Vocabulary::read(VOCABULARY), |tokenizer| {
        for (name, template) in LAYOUTS {
            assert!(template.thinks());
            // Quand je demande la réflexion, quand je la refuse, puis sans rien choisir
            for way in WAYS {
                // Alors les identifiants sont chaque fois ceux du programme de référence
                let (written, _) = held(&record, tokenizer, (name, template), way);
                assert_eq!(written, 55, "{name} {}", way.0);
            }
            // What ends the prompt: a think block left open, or an empty one.
            let messages = [Message::new(Role::User, "Hello")];
            let end = |think| {
                let talk = Conversation { messages: &messages, think };
                let tokens = tokens_of(template, tokenizer, &talk).unwrap();
                let opened = tokens.iter().rposition(|&token| token == THINK).unwrap();
                tokens[opened..].to_vec()
            };
            assert_eq!([end(None), end(Some(true))], [[THINK, 19], [THINK, 19]], "{name}");
            assert_eq!(end(Some(false)), [THINK, 265, THINK_END, 265], "{name}");
        }
        // A model whose template has no thinking refuses to be asked, and takes the other ways.
        let first = ChatTemplate::PinnedBonsai;
        assert!(!first.thinks());
        let messages = [Message::new(Role::User, "Hello")];
        let asked =
            |think| tokens_of(first, tokenizer, &Conversation { messages: &messages, think });
        assert_eq!(asked(Some(true)), Err(ConversationRefusal::NoThinking));
        assert_eq!(asked(Some(false)), asked(None));
        assert!(asked(None).is_ok());
        // What another model thought is left out, as its template leaves it out.
        let after = |thinking| {
            let messages = [messages[0], Message::answer(thinking, "a</think>b"), messages[0]];
            tokens_of(first, tokenizer, &Conversation::new(&messages))
        };
        assert!(after("").is_ok());
        assert_eq!(after("a"), after(""));
    });
}

/// What a reply gives: its thinking, its answer, and each piece that is not empty.
#[derive(Debug, Default, PartialEq, Eq)]
struct Given {
    thinking: String,
    answer: String,
    pieces: Vec<(ReplyPart, String)>,
}

fn given(tokenizer: &Tokenizer<'_, '_>, mut reply: ReplyOut, tokens: &[u32]) -> Given {
    let mut given = Given::default();
    let mut take = |part, text: &str| {
        let whole = match part {
            ReplyPart::Thinking => &mut given.thinking,
            ReplyPart::Answer => &mut given.answer,
        };
        whole.push_str(text);
        if !text.is_empty() {
            given.pieces.push((part, text.to_string()));
        }
    };
    for &token in tokens {
        let bytes = bytes_of_tokens(tokenizer, &[token]);
        let mut row = vec![0xA5; TextOut::row_len(bytes.len()).unwrap()];
        let piece = reply.push(token, &bytes, &mut row).expect("a row that is long enough");
        take(piece.part, piece.text);
    }
    let last = reply.end();
    take(last.part, last.text);
    given
}

#[test]
fn bdd_x13_thinking_apart_from_answer() {
    let record = Record::read(SMALL);
    with_tokenizer(&Vocabulary::read(VOCABULARY), |tokenizer| {
        // Étant donné des suites de tokens où la réflexion finit, est coupée par le quota, ou est vide
        // `Hello.` and a line end, the marker, two line ends, `thé`: what a model writes.
        let finished = [281, 267, THINK_END, 265, 125, 113, 285];
        let cut = [281, 55];
        let empty = [THINK_END, 265, 281, 41, 284];
        let replies: [(&[u32], &str, &str, &str); 3] = [
            (&finished, "Hello.\n", "th\u{e9}", "thinking-ends-with-point"),
            (&cut, "Hello.", "", "empty-answer-after-thinking"),
            (&empty, "", "Hello user", "two-turns"),
        ];
        for (name, template) in LAYOUTS {
            for (tokens, thinking, answer, next) in replies {
                // Quand le moteur rend le texte, puis écrit le tour suivant
                let reply = template.reply(tokenizer, None).unwrap();
                let found = given(tokenizer, reply, tokens);

                // Alors chaque morceau dit s'il est réflexion ou réponse, et le marqueur qui finit la réflexion n'y paraît pas
                assert_eq!((&found.thinking[..], &found.answer[..]), (thinking, answer), "{name}");

                // Et la réflexion passée est gardée ou retirée comme le fait le gabarit
                let mut messages = record.talk(next).messages();
                let place = messages.iter().position(|one| one.role() == Role::Assistant).unwrap();
                messages[place] = Message::answer(&found.thinking, &found.answer);
                let talk = Conversation::new(&messages);
                let tokens = tokens_of(template, tokenizer, &talk);
                assert_eq!(tokens, wanted(&record, name, next, "unset"), "{name} {next}");
                let kept = tokens.unwrap().iter().filter(|&&token| token == THINK_END).count();
                assert_eq!(kept, usize::from(name == "bonsai-2.5"), "{name} {next}");
            }

            // Et après lui tout est de la réponse : les balises que le modèle écrit lui-même sont du texte
            let own = [106, THINK, 107, THINK_END, 265, 108, THINK, 109, THINK_END, 265, TURN, 110];
            let after = "c<think>d</think>\n\n<|im_start|>e";
            let whole = format!("a<think>b</think>\n\n{after}");
            for (think, thinking, answer) in
                [(None, "a<think>b", after), (Some(false), "", &whole[..])]
            {
                let found = given(tokenizer, template.reply(tokenizer, think).unwrap(), &own);
                assert_eq!((&found.thinking[..], &found.answer[..]), (thinking, answer), "{name}");
            }

            // Et demandée à plusieurs tours de suite, elle s'ouvre à la fin de chaque prompt, et chaque réponse a la sienne
            let talk = record.talk(ABOUT_MARKERS).messages();
            let mut heard: Vec<Given> = Vec::new();
            let prompt = |heard: &[Given]| {
                // The questions, and between them the answers as they came back.
                let messages: Vec<_> = (0..=2 * heard.len())
                    .map(|place| match heard.get(place / 2) {
                        Some(given) if place % 2 == 1 => {
                            Message::answer(&given.thinking, &given.answer)
                        }
                        _ => talk[place],
                    })
                    .collect();
                let talk = Conversation { messages: &messages, think: Some(true) };
                let tokens = tokens_of(template, tokenizer, &talk).unwrap();
                assert!(tokens.ends_with(&[THINK, 19]), "{name}");
                tokens
            };
            for answer in talk.iter().filter(|message| message.role() == Role::Assistant) {
                prompt(&heard);
                let text = format!("{}</think>\n\n{}", answer.thinking(), answer.text());
                let mut tokens = vec![FILL; text.len()];
                let mut working = vec![FILL; Tokenizer::working_len(text.len()).unwrap()];
                let count =
                    tokenizer.encode(&text, Markers::AsTokens, &mut working, &mut tokens).unwrap();
                let reply = template.reply(tokenizer, Some(true)).unwrap();
                let found = given(tokenizer, reply, &tokens[..count]);
                assert_eq!(
                    (&found.thinking[..], &found.answer[..]),
                    (answer.thinking(), answer.text())
                );
                heard.push(found);
            }
            assert_eq!(heard.len(), 2);
            assert_eq!(Ok(prompt(&heard)), wanted(&record, name, ABOUT_MARKERS, "on"), "{name}");

            // Each token alone: the piece that it gives, empty for the marker and for the line ends
            // of the layout, and a character cut by the marker stays in the thinking.
            let reply = template.reply(tokenizer, Some(true)).unwrap();
            let halved = [204, THINK_END, 19, 265, 19, 106, 265, 107, 204];
            let found = given(tokenizer, reply, &halved);
            let pieces = [
                (ReplyPart::Thinking, "\u{fffd}"),
                (ReplyPart::Answer, "a"),
                (ReplyPart::Answer, "\n\n"),
                (ReplyPart::Answer, "b"),
                (ReplyPart::Answer, "\u{fffd}"),
            ];
            assert_eq!(found.pieces, pieces.map(|(part, text)| (part, text.to_string())), "{name}");

            // Refused, the thinking is over when the answer begins: nothing is taken off it.
            let reply = template.reply(tokenizer, Some(false)).unwrap();
            let found = given(tokenizer, reply, &[265, 281]);
            assert_eq!((&found.thinking[..], &found.answer[..]), ("", "\n\nHello"), "{name}");
        }

        // The 1.7B, and a text that is no conversation: the bytes of the tokens, markers included.
        let first = ChatTemplate::PinnedBonsai.reply(tokenizer, None).unwrap();
        for reply in [first, ReplyOut::plain()] {
            let found = given(tokenizer, reply, &[265, THINK, 106, THINK_END, 265, TURN_END, 204]);
            let text = "\n\n<think>a</think>\n\n<|im_end|>\u{fffd}";
            assert_eq!((&found.thinking[..], &found.answer[..]), ("", text));
        }
    });
}

#[test]
fn the_rows_of_a_conversation_with_thinking() {
    with_tokenizer(&Vocabulary::read(VOCABULARY), |tokenizer| {
        let long = "a".repeat(300);
        let signs = ".".repeat(300);
        for (name, template) in LAYOUTS {
            let messages = [
                Message::new(Role::User, &long),
                Message::answer(&signs, &long),
                Message::new(Role::User, &long),
            ];
            let talk = Conversation::new(&messages);
            // The longest piece may hold the line ends around a text: two at most.
            assert_eq!(template.working_len(300), Some(302 * 7), "{name}");
            // The 27B keeps the thinking: 300 points and a line end are one piece. The others drop it.
            let longest = if name == "bonsai-2.5" { 301 } else { 300 };
            let count = template.write(tokenizer, &talk, &mut vec![FILL; longest * 7], &mut []);
            assert!(count.is_ok(), "{name}: {count:?}");
            let short = template.write(tokenizer, &talk, &mut vec![FILL; longest * 7 - 1], &mut []);
            let numbers = longest * 7;
            let refusal = TokenizerRefusal::WorkingTooShort { numbers };
            assert_eq!(short, Err(ConversationRefusal::Tokenizer(refusal)), "{name}");
            // A short row holds the first tokens, and the refusal counts them all.
            let count = count.unwrap();
            let mut short = vec![FILL; count - 1];
            let mut working = vec![FILL; template.working_len(300).unwrap()];
            let refused = template.write(tokenizer, &talk, &mut working, &mut short);
            assert_eq!(refused, Err(ConversationRefusal::TokensTooShort { tokens: count }));
            assert_eq!(short, tokens_of(template, tokenizer, &talk).unwrap()[..count - 1]);
            assert_eq!(template.working_len(usize::MAX), None);
        }
    });
}

/// The first bytes of a published file, which hold its directory.
const FIRST_READ: u64 = 1 << 24;

/// Each published file opens the conversation of its template, and every recorded
/// conversation has the tokens that the reference program gave with that file.
#[ignore = "needs the published hybrid files: TACOSGPU_HYBRID_MODELS"]
#[test]
fn the_published_files_write_the_recorded_conversations() {
    let models = PathBuf::from(std::env::var("TACOSGPU_HYBRID_MODELS").expect("the directory"));
    let record = Record::read(PUBLISHED);
    let files = record.of("model");
    assert_eq!(files.len(), 4);
    for file in files {
        let path = models.join(file[0]);
        let stream = File::open(&path).unwrap_or_else(|error| panic!("{}: {error}", file[0]));
        assert_eq!(stream.metadata().unwrap().len().to_string(), file[1], "{}", file[0]);
        let mut bytes = Vec::new();
        stream.take(FIRST_READ).read_to_end(&mut bytes).unwrap();
        let limits = GgufLimits::default();
        let Err(GgufError::IndexTooSmall { required }) =
            Gguf::parse_directory(&bytes, &limits, &mut [])
        else {
            panic!("{}: a file needs an index", file[0])
        };
        let mut places = vec![0; required];
        let gguf = Gguf::parse_directory(&bytes, &limits, &mut places).expect("a directory");
        let rows = Tokenizer::rows(&gguf).expect("the keys of the vocabulary");
        let (mut index, mut building) = (vec![FILL; rows.index], vec![FILL; rows.building]);
        let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building).expect("a vocabulary");
        let layout = LAYOUTS.into_iter().find(|(name, _)| *name == file[2]).expect("a template");
        assert_eq!(ChatTemplate::read(&gguf), Ok(layout.1), "{}", file[0]);
        for way in WAYS {
            let (written, refused) = held(&record, &tokenizer, layout, way);
            println!("held\t{}\t{}\t{written} written, {refused} refused", file[0], way.0);
        }
    }
}
