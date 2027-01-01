//! What a module does for its page on a graphics card: a small model written in memory, and a card
//! that holds every byte that it is given, refuses what the rules of WebGPU refuse, and writes
//! tokens that the test can count.
#[path = "support/small.rs"]
mod small;
#[path = "../../tacosgpu-gpu/tests/support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use small::heard::Heard;
use small::paper::{published, Paper};
use small_files::hybrid::file;
use small_files::strict_card::{Script, Seen, StrictAdapter};
use tacosgpu_gpu::{CardFault, Offer};
use tacosgpu_web::card::Graphics;
use tacosgpu_web::file::PIECE;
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

/// Its file, whose first tokens stand for the bytes of a text.
fn written() -> Vec<u8> {
    let mut directory = file::directory(MODEL);
    let tokens = small::vocabulary(declared("vocabulary"));
    let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
    directory.set(file::TOKENS, file::record::directory::texts(&tokens));
    file::written(MODEL, &directory)
}

/// A module on a card that follows `script`, what that card sees, and the bytes of its file.
fn module(script: Script) -> (Graphics<StrictAdapter>, Seen, Vec<u8>) {
    let bytes = written();
    let adapter = StrictAdapter::new(Offer::new(|limit| Some(limit.guaranteed()), &[]), script);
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
        // Its account says what the card holds, and what this request asked of it.
        let account = module.account().unwrap().ended(&text(prompt, 9), &Ok(Stop::Limit));
        let held: usize = seen.borrow().buffers.iter().map(|buffer| buffer.bytes.len()).sum();
        let card = format!(r#""card":{{"bytes":{held},"tokens":{},"chosen":9,"#, prompt.len() + 8);
        assert!(account.contains(&card), "{account}");
    }
    // The card is asked nothing by a request that the context cannot hold: its account does not
    // give what the one before asked. Found by the inspection of the executor.
    let long = vec![b'a'; declared("context") + 1];
    let end = module.answer(&text(&long, 9), &Heard::all());
    assert_eq!(end.as_ref().unwrap_err().code, Failure::InvalidPrompt);
    let account = module.account().unwrap().ended(&text(&long, 9), &end);
    let nothing = r#""tokens":0,"chosen":0,"calls":0,"submissions":0,"readBack":0}"#;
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
