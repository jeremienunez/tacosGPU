//! What a module tells its page with each result: the settings that held, who gave each one,
//! where each block is computed, and why the text stopped.
#[path = "support/known.rs"]
mod known;
#[path = "support/small.rs"]
mod small;

use known::Known;
use small::heard::Heard;
use small::paper::{published, Paper};
use small::Small;
use tacosgpu_gpu::Tally;
use tacosgpu_web::account::{Account, OfCard};
use tacosgpu_web::answer::{Book, Desk};
use tacosgpu_web::file::PIECE;
use tacosgpu_web::processor::Processor;
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::{Asked, Served};
use tacosgpu_web::settings::{Backend, Settings};
use tacosgpu_web::Stop;

/// Words that no account may hold: the prompt, and the name of the file.
const PROMPT: &str = "secret words";
const FILE: &str = "small.gguf";
/// What the page gives to a card, for a file of two blocks.
const GIVEN: &str = "context=24\nactivation=int8\nactivation-group=32\nsteps=4\nlanes=16\n\
    kv-format=f16\nkv-home=card\nplacement=card,processor\nseparate=on\n";
const SETTLED: &str = r#"{"settings":[
{"name":"context","origin":"given","value":"24"},
{"name":"ignore-end-of-text","origin":"absent","value":"off"},
{"name":"activation","origin":"given","value":"int8"},
{"name":"activation-group","origin":"given","value":"32"},
{"name":"kv-format","origin":"given","value":"f16"},
{"name":"steps","origin":"given","value":"4"},
{"name":"batch","origin":"absent","value":null},
{"name":"kv-home","origin":"given","value":"card"},
{"name":"placement","origin":"given","value":"card,processor"},
{"name":"gpu-budget-bytes","origin":"absent","value":null},
{"name":"lanes","origin":"given","value":"16"},
{"name":"separate","origin":"given","value":"on"},
{"name":"timed","origin":"absent","value":"off"},
QUOTA],"blocks":["card","processor"],END}"#;

/// The account of a card, with this quota and this end.
fn told(origin: &str, quota: u64, end: &str) -> String {
    let quota = format!(r#"{{"name":"max-new-tokens","origin":"{origin}","value":"{quota}"}}"#);
    SETTLED.replace('\n', "").replace("QUOTA", &quota).replace("END", end)
}

#[test]
fn bdd_w54_result_trace() {
    let book = Book::keep(Small::new().bytes()).unwrap();
    let settled = Settings::read(GIVEN.as_bytes(), Backend::Card).unwrap();
    let settled = settled.settle(FILE, book.limits()).unwrap();
    let homes = settled.choices(book.model().blocks()).unwrap().homes;
    let account = Account::of(Backend::Card, &settled, &homes);
    let mut desk = Desk::open(book, &settled).unwrap();
    let mut known = Known::new(24, 600, &[97; 24], &[2]);
    let over = PROMPT.repeat(3);
    let context = "the prompt has 36 tokens, and the context holds 24";
    let refused = |code: &str, setting: &str, says: &str| {
        format!(r#""code":"{code}","setting":{setting},"says":"{says}""#)
    };
    // Étant donné une génération terminée, arrêtée ou refusée
    for (text, quota, most, expected) in [
        (PROMPT, Some(3), usize::MAX, told("given", 3, r#""stop":"limit""#)),
        (PROMPT, None, usize::MAX, told("context", 24, r#""stop":"context""#)),
        (PROMPT, None, 2, {
            told("context", 24, &refused("Cancelled", "null", "the request is refused: Cancelled"))
        }),
        (&over, Some(3), usize::MAX, {
            told("given", 3, &refused("InvalidPrompt", "\"context\"", context))
        }),
    ] {
        let (heard, bytes) = (Heard::until(most), text.as_bytes());
        let asked = Asked { input: Input::Text, bytes, quota };
        let end = desk.answer(&mut known, &asked, &heard);
        // Quand le worker rend son compte
        let written = account.ended(&asked, &end);
        // Alors il donne les réglages résolus, leur origine, l'emplacement des blocs et la raison
        // de l'arrêt
        assert_eq!(written, expected);
        // Et il ne donne ni le prompt ni un chemin de fichier
        assert!(!written.contains("secret") && !written.contains(FILE), "{written}");
    }

    // The processor says it too: its file answers for the context, and it computes every block.
    let bytes = Small::new().declaring(48).bytes();
    let mut module = Processor::admitting(vec![published(&bytes)].leak());
    assert!(module.account().is_none(), "there is no model yet");
    module.choose(b"kv-format=f32").unwrap();
    module.load(&Paper::by(PIECE, &bytes)).unwrap();
    let asked = Asked { input: Input::Text, bytes: PROMPT.as_bytes(), quota: Some(1) };
    let end = module.answer(&asked, &Heard::all());
    let blocks = vec![r#""processor""#; book.model().blocks()].join(",");
    let expected = [
        r#"{"settings":[{"name":"context","origin":"file","value":"48"},"#,
        r#"{"name":"kv-format","origin":"given","value":"f32"},"#,
        r#"{"name":"max-new-tokens","origin":"given","value":"1"}],"blocks":["#,
        &blocks,
        r#"],"stop":"limit"}"#,
    ];
    assert_eq!(module.account().unwrap().ended(&asked, &end), expected.concat());
}

/// `w136` on the account: the card of a request says, after its bytes, the batch that held and
/// the setting that brought it under the one asked, or `null`.
#[test]
fn the_account_of_a_card_says_the_batch_that_held_after_its_bytes() {
    let book = Book::keep(Small::new().bytes()).unwrap();
    let lines = format!("{GIVEN}batch=8\n");
    let settled = Settings::read(lines.as_bytes(), Backend::Card).unwrap();
    let settled = settled.settle(FILE, book.limits()).unwrap();
    let homes = settled.choices(book.model().blocks()).unwrap().homes;
    let mut account = Account::of(Backend::Card, &settled, &homes);
    let asked = Asked { input: Input::Text, bytes: PROMPT.as_bytes(), quota: Some(3) };
    let tally = Tally { tokens: 9, chosen: 8, calls: 7, batches: 6, submissions: 5, read_back: 4 };
    for (batch, batch_held_by, written) in [(4, Some("steps"), r#""steps""#), (1, None, "null")] {
        account.asked(OfCard { bytes: 3, whole: 2, batch, batch_held_by, tally });
        let card = [
            r#""card":{"bytes":3,"whole":2,"#,
            &format!(r#""batch":{batch},"batchHeldBy":{written},"#),
            r#""tokens":9,"chosen":8,"calls":7,"batches":6,"submissions":5,"readBack":4},"#,
            r#""stop":"limit""#,
        ];
        let expected = told("given", 3, &card.concat()).replace(
            r#"{"name":"batch","origin":"absent","value":null}"#,
            r#"{"name":"batch","origin":"given","value":"8"}"#,
        );
        assert_eq!(account.ended(&asked, &Ok(Stop::Limit)), expected);
    }
}
