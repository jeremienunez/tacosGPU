//! One request led to its end on an executor that computes nothing: what it gives is known, and
//! what it receives is kept. The model is the small one, written in memory, with its vocabulary.
#[path = "support/known.rs"]
mod known;
#[path = "support/small.rs"]
mod small;
#[path = "../../tacosgpu-gpu/tests/support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use known::Known;
use small::heard::Heard;
use small::Small;
use small_files::hybrid::file;
use tacosgpu_web::answer::{Book, Desk};
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::Asked;
use tacosgpu_web::settings::{Backend, Settings};
use tacosgpu_web::{Failure, Refusal, Rows, Stop};

const CONTEXT: usize = 24;
/// The tokens of the small vocabulary: the bytes, then numbers that are written in digits.
const TOKENS: u64 = 600;
/// A text of one token, and the fourth token that the small model answers to it.
const PROMPT: &str = "a";
const FOURTH: u32 = 574;

/// What a page heard of an answer: its tokens, the text of each fragment, and how many times the
/// text was ended.
type Told = (Result<Stop, Refusal>, Vec<u32>, Vec<String>, usize);

fn told(answer: impl FnOnce(&Heard) -> Result<Stop, Refusal>) -> Told {
    let heard = Heard::all();
    let stop = answer(&heard);
    (stop, heard.ids.take(), heard.pieces.take(), heard.ends.get())
}

/// Where the requests of the small file are answered, for the settings of a page.
fn desk(model: &Small, settings: &str) -> Desk {
    let book = Book::keep(model.bytes()).unwrap();
    let given = Settings::read(settings.as_bytes(), Backend::Card).unwrap();
    Desk::open(book, &given.settle("small.gguf", book.limits()).unwrap()).unwrap()
}

fn text(text: &str, quota: Option<u64>) -> Asked<'_> {
    Asked { input: Input::Text, bytes: text.as_bytes(), quota }
}

#[test]
fn bdd_w52_worker_decides() {
    // Étant donné un exécutant simulé qui rend des suites de tokens connues
    // The model chooses them on the processor, in a longer context than those of the test.
    let free = Small::new();
    let mut rows: Rows = free.admitted().unwrap().rows(CONTEXT + 2, None).unwrap();
    let (_, choices, ..) = told(|page| rows.answer(&text(PROMPT, None), page));
    assert_eq!((choices.len(), choices[3]), (CONTEXT + 1, FOURTH));
    // Quand le worker mène une génération
    // Alors le quota, la fin de texte et le contexte plein arrêtent au même token que la session CPU
    for (model, contexts) in [(free, [CONTEXT]), (Small::new().ending(FOURTH), [CONTEXT])] {
        let on_processor = model.admitted().unwrap();
        for context in contexts.into_iter().chain([3, 4, 5]) {
            let mut rows = on_processor.rows(context, None).unwrap();
            let mut desk = desk(&model, &format!("context={context}"));
            assert_eq!((desk.context(), desk.request_bytes()), (context, rows.request_bytes()));
            let room = context as u64 - 1;
            for quota in [Some(1), Some(room), Some(room + 1), Some(u64::MAX), None] {
                let witness = told(|page| rows.answer(&text(PROMPT, quota), page));
                assert!(witness.0.is_ok() && witness.3 == 1);
                for handfuls in [&[1][..], &[2], &[8], &[1, 8, 3]] {
                    let mut known = Known::new(context as u64, TOKENS, &choices, handfuls);
                    let given = told(|page| desk.answer(&mut known, &text(PROMPT, quota), page));
                    assert_eq!(given, witness, "{context} {quota:?} {handfuls:?}");
                }
            }
        }
    }

    // Et un caractère réparti sur plusieurs tokens sort entier
    let mut desk = desk(&Small::new(), "context=24");
    let spread: Vec<u32> = "é😀".bytes().map(u32::from).collect();
    for handfuls in [[1], [4]] {
        let mut known = Known::new(CONTEXT as u64, TOKENS, &spread, &handfuls);
        let mut given = |quota| told(|page| desk.answer(&mut known, &text(PROMPT, quota), page)).2;
        assert_eq!(given(Some(6)), ["", "é", "", "", "", "😀", ""]);
        // What the end leaves of one is replaced, as on the command line.
        assert_eq!(given(Some(4)), ["", "é", "", "", "\u{fffd}"]);
    }

    // Et une réponse vide, trop longue ou hors du vocabulaire arrête avec une erreur, sans texte
    // de plus
    let letters = [97, 98, 99, 100];
    let unknown = [97, 98, TOKENS as u32, 99];
    for (choices, handfuls, kept) in [
        (&letters, [2, 0], 2), // Nothing after two tokens.
        (&letters, [2, 2], 2), // Four tokens, and three were asked for.
        (&unknown, [2, 1], 2), // The third one is not in the vocabulary.
        (&unknown, [3, 1], 0), // It spoils what comes with it.
    ] {
        let mut known = Known::new(CONTEXT as u64, TOKENS, choices, &handfuls).unruly();
        let given = told(|page| desk.answer(&mut known, &text(PROMPT, Some(3)), page));
        let (stop, ids, pieces, ends) = given;
        assert_eq!(stop.map_err(|refusal| refusal.code), Err(Failure::GenerationFailed));
        assert_eq!((&ids[..], pieces.concat()), (&letters[..kept], "ab"[..kept].to_owned()));
        assert_eq!(ends, 0, "the text was ended");
    }
}

#[test]
fn bdd_w53_request_refused() {
    // Étant donné un exécutant simulé et des réglages résolus
    let mut desk = desk(&Small::new(), "context=24");
    let mut known = Known::new(CONTEXT as u64, TOKENS, &[72, 105, 33], &[2]);
    let usual: Told =
        (Ok(Stop::Limit), vec![72, 105, 33], ["H", "i", "!", ""].map(str::to_owned).to_vec(), 1);
    let (exact, longest) = ("x".repeat(CONTEXT), desk.request_bytes());
    let (over, longer) = (exact.clone() + "x", "x".repeat(longest + 1));
    let numbers = |count: usize| vec!["599"; count].join(",");
    let many = numbers(CONTEXT + 1);
    // Quand je donne un texte vide, trop long ou non UTF-8, un identifiant hors du vocabulaire ou
    // un quota nul
    let (context, ids, quota) = (Some("context"), Some("prompt-ids"), Some("max-new-tokens"));
    let place = "expected numbers below 600: the one at place";
    let mut served = Vec::new();
    for (input, bytes, most, setting, says) in [
        (Input::Text, &b""[..], 1, None, "the request is empty"),
        (Input::Text, over.as_bytes(), 1, context, "has 25 tokens, and the context holds 24"),
        (Input::Text, longer.as_bytes(), 1, context, "and 24 tokens write"),
        (Input::Text, b"caf\xe9", 1, None, "UTF-8"),
        (Input::Ids, b"1,600", 1, ids, &format!("{place} 1 is none")),
        (Input::Ids, b"4294967296", 1, ids, &format!("{place} 0 is none")),
        (Input::Ids, b"18446744073709551616", 1, ids, place),
        (Input::Ids, b"1,,2", 1, ids, &format!("{place} 1 is none")),
        (Input::Ids, b"1, 2", 1, ids, place),
        (Input::Ids, b"-1", 1, ids, place),
        (Input::Ids, b"1,2\xff", 1, None, "UTF-8"),
        (Input::Ids, many.as_bytes(), 1, context, "has 25 tokens, and the context holds 24"),
        (Input::Chat, &[1, 9, 0, 0, 0, b'a'], 1, None, "cannot be read"),
        (Input::Text, b"a", 0, quota, "one token or more"),
        (Input::Ids, b"1", 0, quota, "one token or more"),
    ] {
        // Alors la demande est refusée avec son motif et l'exécutant n'a rien reçu
        let (heard, asked) = (Heard::all(), Asked { input, bytes, quota: Some(most) });
        let refused = desk.answer(&mut known, &asked, &heard).unwrap_err();
        assert_eq!((refused.code, refused.setting), (Failure::InvalidPrompt, setting), "{says}");
        assert!(refused.says.contains(says) && !refused.says.contains("xx"), "{refused}");
        assert_eq!((heard.prompts.take(), heard.pieces.take()), (vec![], vec![]), "{says}");
        assert_eq!(known.started, served, "{says}");
        // Et la demande valide suivante donne sa sortie habituelle
        let given = told(|page| desk.answer(&mut known, &text("Say hi", Some(3)), page));
        assert_eq!(given, usual, "{says}");
        served.push(("Say hi".bytes().map(u32::from).collect::<Vec<u32>>(), 3));
    }
    // Et la demande exactement à la limite est acceptée
    let full = numbers(CONTEXT);
    for (input, bytes, token) in [(Input::Text, &exact, 120), (Input::Ids, &full, 599)] {
        let asked = Asked { input, bytes: bytes.as_bytes(), quota: None };
        let given = told(|page| desk.answer(&mut known, &asked, page));
        // No place is left after it: one more token says whether the text ended there.
        assert_eq!(given, (Ok(Stop::Context), vec![], vec![String::new()], 1));
        assert_eq!(known.started.last(), Some(&(vec![token; CONTEXT], 1)));
    }
}

#[test]
fn a_book_says_what_the_family_of_its_file_allows() {
    for name in small_files::HYBRIDS {
        // The small hybrids write every token in digits: these stand for bytes, as texts ask.
        let mut file = file::directory(name);
        let tokens = small::vocabulary(file::small::number(name, "vocabulary"));
        let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
        file.set(file::TOKENS, file::record::directory::texts(&tokens));
        let book = Book::keep(file::written(name, &file)).unwrap();
        let (model, limits) = (book.model(), book.limits());
        assert_eq!((limits.context, limits.hybrid), (model.context(), true), "{name}");
        // Its texts end where the sessions of the processor end them.
        let ends = tacosgpu_core::StopTokens::read(&book.gguf).unwrap();
        assert_eq!(book.stops().unwrap(), ends.as_slice(), "{name}");
        // The rule of its products is asked by its name, and taken: no other family has one.
        let settled = |lines: &str| {
            let given = Settings::read(lines.as_bytes(), Backend::Card).unwrap();
            given.settle("small.gguf", limits)
        };
        let refused = settled("").unwrap_err();
        assert_eq!(refused.setting, Some("activation"), "{name}: {refused}");
        let rule = settled("activation=float\nactivation-group=32\n").unwrap();
        assert!(Desk::open(book, &rule).is_ok(), "{name}");
    }
    let book = Book::keep(Small::new().ending(FOURTH).bytes()).unwrap();
    assert!(!book.limits().hybrid);
    assert_eq!(book.stops(), Ok(vec![FOURTH]));
}
