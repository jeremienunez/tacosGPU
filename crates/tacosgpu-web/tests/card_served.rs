//! What a module does for its page on a graphics card: a small model written in memory, and a card
//! that holds every byte that it is given, refuses what the rules of WebGPU refuse, and writes
//! tokens that the test can count.
#[path = "support/small.rs"]
mod small;
#[path = "../../tacosgpu-gpu/tests/support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use std::io::Read;

use small::heard::Heard;
use small::paper::{published, Paper};
use small_files::hybrid::file;
use small_files::strict_card::{Script, Seen, StrictAdapter};
use tacosgpu_core::GgufValue;
use tacosgpu_gpu::{CardFault, LanguageFeature, Offer};
use tacosgpu_web::answer::Book;
use tacosgpu_web::card::Graphics;
use tacosgpu_web::file::{HYBRID, PIECE};
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::{Asked, Served};
use tacosgpu_web::{Failure, Stop};

/// The small hybrid: its blocks of both kinds, and the figures that its file declares.
const MODEL: &str = "a";
/// What the page of this test gives: no value has a default.
const GIVEN: &str =
    "activation=int8\nactivation-group=32\nkv-format=f32\nkv-home=card\nplacement=card\n\
                     steps=4\nlanes=16\n";

fn script() -> Script {
    Script { vocabulary: declared("vocabulary") as u32, ..Script::default() }
}

fn declared(name: &str) -> usize {
    file::small::number(MODEL, name)
}

/// The key of the chat template in a file.
const TEMPLATE: &str = "tokenizer.chat_template";

/// Its file, whose first tokens stand for the bytes of a text. It may carry a chat template.
fn written(template: Option<&str>) -> Vec<u8> {
    let mut directory = file::directory(MODEL);
    let tokens = small::vocabulary(declared("vocabulary"));
    let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
    directory.set(file::TOKENS, file::record::directory::texts(&tokens));
    if let Some(template) = template {
        directory.set(TEMPLATE, file::record::directory::text(template));
    }
    file::written(MODEL, &directory)
}

/// A module on a card that follows `script`, what that card sees, and the bytes of its file.
fn module(script: Script) -> (Graphics<StrictAdapter>, Seen, Vec<u8>) {
    module_speaking(&[], script)
}

/// The same, on a card whose shader language has these.
fn module_speaking(
    language: &[LanguageFeature],
    script: Script,
) -> (Graphics<StrictAdapter>, Seen, Vec<u8>) {
    serving(language, script, written(None))
}

/// The same for the file of these bytes.
fn serving(
    language: &[LanguageFeature],
    script: Script,
    bytes: Vec<u8>,
) -> (Graphics<StrictAdapter>, Seen, Vec<u8>) {
    let offer = Offer::new(|limit| Some(limit.guaranteed()), &[]).with_language(language);
    let adapter = StrictAdapter::new(offer, script);
    let seen = adapter.seen.clone();
    (Graphics::new(adapter, vec![published(&bytes)].leak()), seen, bytes)
}

/// The tokens that the card gives after `prompt`, each from the whole text before it.
fn chain(prompt: &[u8], count: usize) -> Vec<u32> {
    let mut text: Vec<u32> = prompt.iter().map(|&byte| byte.into()).collect();
    for _ in 0..count {
        text.push(script().chosen(&text));
    }
    text.split_off(prompt.len())
}

const fn text(bytes: &[u8], quota: u64) -> Asked<'_> {
    Asked { input: Input::Text, bytes, quota: Some(quota) }
}

#[test]
fn the_card_answers_one_request_after_the_other() {
    let (mut module, seen, bytes) = module(script());
    module.choose(GIVEN.as_bytes()).unwrap();
    assert_eq!((module.declared_context(), module.request_bytes()), (None, 0));
    module.load(&Paper::by(PIECE, &bytes)).unwrap();
    assert_eq!(module.declared_context(), Some(declared("context") as u64));
    assert!(module.takes(bytes.len() as u64) && !module.takes(bytes.len() as u64 + 1));
    // The row of its requests came with its context, and the page takes it once.
    let row = module.row();
    assert!(row.is_empty() && row.capacity() >= module.request_bytes());
    assert_eq!(module.row().capacity(), 0);
    for prompt in [&b"a"[..], b"a longer text", b"b"] {
        let heard = Heard::all();
        assert_eq!(module.answer(&text(prompt, 9), &heard), Ok(Stop::Limit));
        assert_eq!(heard.ids.take(), chain(prompt, 9));
        // Its account says what the card holds, and what this request asked of it. None of these
        // texts needs the places of the whole context.
        let account = module.account().unwrap().ended(&text(prompt, 9), &Ok(Stop::Limit));
        let (held, whole) = held_by(&account);
        assert_eq!((held, held < whole), (seen.borrow().held(), true), "{account}");
        let asked = format!(r#""tokens":{},"chosen":9,"#, prompt.len() + 8);
        let batch = format!(r#""whole":{whole},"batch":1,"batchHeldBy":null,"#);
        assert!(account.contains(&format!("{batch}{asked}")), "{account}");
    }
    // The card is asked nothing by a request that the context cannot hold: its account does not
    // give what the one before asked. Found by the inspection of the executor.
    let long = vec![b'a'; declared("context") + 1];
    let end = module.answer(&text(&long, 9), &Heard::all());
    assert_eq!(end.as_ref().unwrap_err().code, Failure::InvalidPrompt);
    let account = module.account().unwrap().ended(&text(&long, 9), &end);
    let nothing = r#""tokens":0,"chosen":0,"calls":0,"batches":0,"submissions":0,"readBack":0}"#;
    assert!(account.contains(nothing), "{account}");
    // A page that wants no more ends its request, and the next one has its usual answer. The card
    // had chosen four tokens at once: those that follow the second are not given.
    let few = Heard::until(2);
    let refused = module.answer(&text(b"a", 20), &few).unwrap_err();
    assert_eq!((refused.code, few.ids.take()), (Failure::Cancelled, chain(b"a", 2)));
    let heard = Heard::all();
    assert_eq!(module.answer(&text(b"a", 9), &heard), Ok(Stop::Limit));
    assert_eq!(heard.ids.take(), chain(b"a", 9));
    drop(module);
    assert!(seen.borrow().closed);
}

/// Whether a module says that its model may think, before its file and after. The file carries
/// this chat template.
fn thinks(template: Option<&str>) -> (bool, bool) {
    let (mut module, _, bytes) = serving(&[], script(), written(template));
    module.choose(GIVEN.as_bytes()).unwrap();
    let before = module.thinks();
    module.load(&Paper::by(PIECE, &bytes)).unwrap();
    (before, module.thinks())
}

#[test]
fn a_model_without_a_known_template_is_not_said_to_think() {
    assert_eq!(thinks(None), (false, false));
    assert_eq!(thinks(Some("{{ '<think>' }}")), (false, false));
}

/// The first bytes of a published file, which hold its directory.
const FIRST_READ: u64 = 1 << 24;

/// The page offers the thinking on this word alone. The text of a published template is not in
/// the repository: the small file carries the one that the published file holds.
#[ignore = "needs the published hybrid files: TACOSGPU_HYBRID_MODELS"]
#[test]
fn a_model_with_a_published_template_is_said_to_think() {
    let models = std::env::var("TACOSGPU_HYBRID_MODELS").expect("the directory");
    for published in HYBRID {
        let path = std::path::Path::new(&models).join(published.name);
        let mut bytes = Vec::new();
        std::fs::File::open(path).unwrap().take(FIRST_READ).read_to_end(&mut bytes).unwrap();
        let book = Book::keep(bytes).unwrap();
        let Some(GgufValue::String(template)) = book.gguf.metadata(TEMPLATE) else {
            panic!("{}: no template", published.name);
        };
        assert_eq!(thinks(Some(template)), (false, true), "{}", published.name);
    }
}

/// The bytes of the card in an account: those that it holds, and those of the whole context.
fn held_by(account: &str) -> (u64, u64) {
    let count = |name: &str| {
        let (_, after) = account.split_once(&format!(r#""{name}":"#)).expect("a count");
        after.split(',').next().unwrap().parse().expect("a whole number")
    };
    (count("bytes"), count("whole"))
}

/// A card that other programs fill. The text keeps what it had, and the model stays open.
#[test]
fn a_card_that_is_full_ends_the_text_and_keeps_the_model() {
    let (long, all) = (vec![b'a'; declared("context") - 1], usize::MAX as u64);
    let opened = |room: Option<u64>| {
        let (mut module, seen, bytes) = module(Script { room, ..script() });
        module.choose(GIVEN.as_bytes()).unwrap();
        module.load(&Paper::by(PIECE, &bytes)).unwrap();
        (module, seen)
    };
    // What the card holds for a text that fills the context, and for one of a few tokens.
    let (mut module, seen) = opened(None);
    let whole = Heard::all();
    assert_eq!(module.answer(&text(b"ab", all), &whole), Ok(Stop::Context));
    let account = module.account().unwrap().ended(&text(b"ab", all), &Ok(Stop::Context));
    let (held, most) = held_by(&account);
    assert_eq!((held, seen.borrow().held()), (most, most), "{account}");
    let whole = whole.ids.take();

    // Half way from the first place to the last one: the prompt fits, and not the whole text.
    let least = opened(None).1.borrow().held();
    let (mut module, seen) = opened(Some((least + most) / 2));
    for _ in 0..2 {
        let heard = Heard::all();
        let end = module.answer(&text(b"ab", all), &heard);
        assert_eq!(end, Ok(Stop::Memory));
        let given = heard.ids.take();
        assert!(given.len() > 1 && given.len() < whole.len(), "{} tokens", given.len());
        assert!(whole.starts_with(&given));
        let account = module.account().unwrap().ended(&text(b"ab", all), &end);
        assert!(account.ends_with(r#""stop":"memory"}"#), "{account}");
        assert_eq!(held_by(&account), (seen.borrow().held(), most), "{account}");
        // A prompt that has no room there is refused, and says which setting to lower.
        let refused = module.answer(&text(&long, 1), &Heard::all()).unwrap_err();
        assert_eq!((refused.code, refused.setting), (Failure::InsufficientMemory, Some("context")));
        // The next request has its usual answer.
        let heard = Heard::all();
        assert_eq!(module.answer(&text(b"a", 2), &heard), Ok(Stop::Limit));
        assert_eq!(heard.ids.take(), chain(b"a", 2));
    }
}

#[test]
fn nothing_is_asked_of_the_card_before_the_settings_hold() {
    let without = |name: &str| {
        let kept = GIVEN.lines().filter(|line| !line.starts_with(name));
        kept.map(|line| format!("{line}\n")).collect::<String>()
    };
    for (written, code, setting) in [
        (without("activation"), Failure::InvalidSetting, "activation"),
        (without("kv-format"), Failure::InvalidSetting, "kv-format"),
        (without("steps"), Failure::InvalidSetting, "steps"),
        (format!("{GIVEN}context=33\n"), Failure::InvalidContext, "context"),
        (
            format!("{GIVEN}gpu-budget-bytes=4096\n"),
            Failure::InsufficientMemory,
            "gpu-budget-bytes",
        ),
    ] {
        let (mut module, seen, bytes) = module(script());
        module.choose(written.as_bytes()).unwrap();
        let refused = module.load(&Paper::by(PIECE, &bytes)).unwrap_err();
        assert_eq!((refused.code, refused.setting), (code, Some(setting)), "{refused}");
        assert!(seen.borrow().waits.is_empty(), "{setting}: {:?}", seen.borrow().waits);
        assert_eq!(module.request_bytes(), 0);
    }
}

#[test]
fn a_file_that_is_not_the_published_one_leaves_nothing_on_the_card() {
    let (_, _, bytes) = module(script());
    let last = bytes.len() - 1;
    let mut changed = bytes.clone();
    changed[last] ^= 1;
    for (paper, code, opened) in [
        (Paper::by(PIECE, &changed), Failure::InvalidModel, true),
        // The small file comes in one piece: that it is cut is known before any card is opened.
        (Paper::by(PIECE, &bytes).cut(last), Failure::ModelCut, false),
    ] {
        let (mut module, seen, _) = module(script());
        module.choose(GIVEN.as_bytes()).unwrap();
        assert_eq!(module.load(&paper).unwrap_err().code, code);
        let seen = seen.borrow();
        assert_eq!((seen.closed, !seen.waits.is_empty()), (opened, opened), "{code:?}");
        assert!(seen.buffers.is_empty() && seen.submissions.is_empty(), "{code:?}");
    }
}

#[test]
fn a_card_that_fails_while_the_file_comes_says_why() {
    let refused = || CardFault::Refused("a shader".into());
    for (waited, fault, code) in [
        ("open", CardFault::Lost, Failure::DeviceLost),
        ("open", refused(), Failure::GpuError),
        ("compile", CardFault::Lost, Failure::DeviceLost),
        ("compile", refused(), Failure::GpuError),
        ("take", CardFault::Lost, Failure::DeviceLost),
        ("take", CardFault::Memory(0), Failure::InsufficientMemory),
        ("settle", CardFault::Lost, Failure::DeviceLost),
        ("settle", refused(), Failure::GpuError),
    ] {
        // Where a whole load waits for this.
        let (mut whole, seen, bytes) = module(script());
        whole.choose(GIVEN.as_bytes()).unwrap();
        whole.load(&Paper::by(PIECE, &bytes)).unwrap();
        let rank = seen.borrow().waits.iter().position(|&wait| wait == waited).expect(waited);

        let (mut module, seen, _) = module(Script { fails: Some((rank, fault)), ..script() });
        module.choose(GIVEN.as_bytes()).unwrap();
        let refused = module.load(&Paper::by(PIECE, &bytes)).unwrap_err();
        assert_eq!(refused.code, code, "{waited}: {refused}");
        assert!(waited == "open" || seen.borrow().closed, "{waited}: the card was kept");
        // It serves nothing, and takes no other file.
        assert_eq!((module.declared_context(), module.request_bytes()), (None, 0));
        assert!(module.load(&Paper::by(PIECE, &bytes)).is_err());
    }
}

/// `w135` on the page: the shaders of this card have not the product that a batch needs. The
/// batch is refused by its name before the card is asked for anything, and one token at a time is
/// served, with the line or without it.
#[test]
fn a_page_whose_card_cannot_compute_a_batch_is_refused_before_the_card_is_asked() {
    let (mut refusing, seen, bytes) = module(script());
    refusing.choose(format!("{GIVEN}batch=8\n").as_bytes()).unwrap();
    let refused = refusing.load(&Paper::by(PIECE, &bytes)).unwrap_err();
    let about = (refused.code, refused.setting);
    assert_eq!(about, (Failure::InvalidSetting, Some("batch")), "{refused}");
    let seen = seen.borrow();
    assert!(seen.waits.is_empty() && seen.buffers.is_empty(), "{:?}", seen.waits);
    for line in ["batch=1\n", ""] {
        let (mut module, _, bytes) = module(script());
        module.choose(format!("{GIVEN}{line}").as_bytes()).unwrap();
        module.load(&Paper::by(PIECE, &bytes)).unwrap();
        let heard = Heard::all();
        assert_eq!(module.answer(&text(b"a", 2), &heard), Ok(Stop::Limit), "{line}");
        assert_eq!(heard.ids.take(), chain(b"a", 2), "{line}");
    }
}

/// `w136` on the account: no submission holds more tokens than `steps`, and the account says the
/// batch that held, and why it is not the one that was asked. The settings keep what was asked.
/// Known tokens are read in batches when the held batch is more than one token, and never else.
#[test]
fn the_account_says_the_batch_that_held_and_the_setting_that_brought_it_there() {
    let steps = 4;
    assert!(GIVEN.contains(&format!("steps={steps}\n")));
    for (asked, held, by) in [
        (Some(8), steps, r#""steps""#),
        (Some(4), 4, "null"),
        (Some(1), 1, "null"),
        (None, 1, "null"),
    ] {
        let line = asked.map_or_else(String::new, |batch| format!("batch={batch}\n"));
        let product = [LanguageFeature::PackedDotProduct];
        let (mut module, _, bytes) = module_speaking(&product, script());
        module.choose(format!("{GIVEN}{line}").as_bytes()).unwrap();
        module.load(&Paper::by(PIECE, &bytes)).unwrap();
        let end = module.answer(&text(b"a longer text", 9), &Heard::all());
        assert_eq!(end, Ok(Stop::Limit));
        let account = module.account().unwrap().ended(&text(b"a longer text", 9), &end);
        let card = format!(r#""batch":{held},"batchHeldBy":{by},"#);
        assert!(account.contains(&card), "{card}: {account}");
        let no_batch = account.contains(r#""batches":0,"#);
        assert_eq!(no_batch, held == 1, "{account}");
        let value = asked.map_or_else(|| "null".into(), |batch| format!(r#""{batch}""#));
        let origin = if asked.is_some() { "given" } else { "absent" };
        let setting = format!(r#"{{"name":"batch","origin":"{origin}","value":{value}}}"#);
        assert!(account.contains(&setting), "{setting}: {account}");
    }
}
