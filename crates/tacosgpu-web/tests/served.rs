//! What a module does for its page, on the processor and on a small model written in memory: the
//! settings first, each by its name, then the file, then the requests.
#[path = "support/small.rs"]
mod small;

use small::heard::Heard;
use small::paper::{published, Paper};
use small::Small;
use tacosgpu_web::file::PIECE;
use tacosgpu_web::processor::Processor;
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::{Asked, Served};
use tacosgpu_web::{account, Failure, Refusal, Stop};

/// What the small file declares, and a smaller context.
const DECLARED: u32 = 48;
const CONTEXT: u64 = 24;
/// The one format of the keys and values that the processor keeps.
const EXACT: &str = "kv-format=f32\n";

/// A module that takes the small file alone, and that file.
fn module() -> (Processor, Paper) {
    let bytes = Small::new().declaring(DECLARED).bytes();
    (Processor::admitting(vec![published(&bytes)].leak()), Paper::by(PIECE, &bytes))
}

/// A text of one token.
const fn asked(quota: Option<u64>) -> Asked<'static> {
    Asked { input: Input::Text, bytes: b"a", quota }
}

#[test]
fn a_setting_is_refused_by_its_name_before_the_file_is_read() {
    let (mut module, paper) = module();
    for (written, setting) in [
        ("context=12\ncontext=12\n", Some("context")),
        ("context=\n", Some("context")),
        ("context=-1\n", Some("context")),
        ("context=1e3\n", Some("context")),
        ("context=18446744073709551616\n", Some("context")),
        ("kv-format=F32\n", Some("kv-format")),
        // Those that the processor does not read, and those of a request.
        ("activation=int8\n", Some("activation")),
        ("threads=2\n", Some("threads")),
        ("max-new-tokens=8\n", Some("max-new-tokens")),
        ("lanes=16\n", None),
        ("window=512\n", None),
        ("context 512\n", None),
    ] {
        let refused = module.choose(written.as_bytes()).unwrap_err();
        assert_eq!(
            (refused.code, refused.setting),
            (Failure::InvalidSetting, setting),
            "{written}"
        );
        assert!(!refused.says.contains("--") && !refused.says.contains("512"), "{refused}");
    }
    assert!(module.choose(b"context=\xff\n").is_err());
    assert!(paper.asked.borrow().is_empty(), "the file was read");
}

#[test]
fn the_page_gives_the_context_or_the_file_does() {
    for (written, context) in [("context=24\n", CONTEXT), ("", u64::from(DECLARED))] {
        let (mut module, paper) = module();
        assert_eq!((module.declared_context(), module.request_bytes()), (None, 0));
        module.choose(format!("{EXACT}{written}").as_bytes()).unwrap();
        module.load(&paper).unwrap();
        assert_eq!(module.declared_context(), Some(u64::from(DECLARED)));
        // Its file names no template: nothing says that it thinks.
        assert!(!module.thinks());
        assert!(module.request_bytes() as u64 >= context);
        // The whole context is there, and no more: the text goes to its end.
        let heard = Heard::all();
        assert_eq!(module.answer(&asked(None), &heard), Ok(Stop::Context));
        assert_eq!(heard.ids.borrow().len() as u64, context - 1);
        assert_eq!((heard.prompts.take(), heard.ends.get()), (vec![1], 1));
        // One model for a module.
        assert_eq!(module.load(&paper).unwrap_err().code, Failure::InvalidModel);
    }
}

#[test]
fn a_context_past_the_file_is_refused_by_its_name_and_none_is_taken_instead() {
    for context in [0, u64::from(DECLARED) + 1, u64::MAX] {
        let (mut module, paper) = module();
        module.choose(format!("{EXACT}context={context}").as_bytes()).unwrap();
        let refused = module.load(&paper).unwrap_err();
        assert_eq!((refused.code, refused.setting), (Failure::InvalidContext, Some("context")));
        assert_eq!(refused.says, "expected context 1..=48");
        let none = module.answer(&asked(None), &Heard::all()).unwrap_err();
        assert_eq!((none.code, module.request_bytes()), (Failure::InvalidModel, 0), "{context}");
    }
}

#[test]
fn bdd_w143_processor_kv_format() {
    // Étant donné un fichier que le processeur du module sert
    // Quand je l'ouvre sans format du KV, puis en 16 bits
    for (written, says) in
        [("", "missing kv-format"), ("kv-format=f16\n", "kv-format: the processor takes f32")]
    {
        let (mut module, paper) = module();
        module.choose(written.as_bytes()).unwrap();
        let refused = module.load(&paper).unwrap_err();
        // Alors chaque ouverture est refusée par le nom du réglage
        let why = (refused.code, refused.setting, refused.says.as_str());
        assert_eq!(why, (Failure::InvalidSetting, Some("kv-format"), says));
        // et le KV n'est gardé dans aucun autre format à la place
        let none = module.answer(&asked(None), &Heard::all()).unwrap_err();
        assert_eq!((none.code, module.request_bytes()), (Failure::InvalidModel, 0));
    }
    // Et le même fichier ouvert en 32 bits répond
    let (mut module, paper) = module();
    module.choose(EXACT.as_bytes()).unwrap();
    module.load(&paper).unwrap();
    assert_eq!(module.answer(&asked(Some(2)), &Heard::all()), Ok(Stop::Limit));
}

#[test]
fn a_page_that_wants_no_more_ends_the_answer_and_not_the_module() {
    let (mut module, paper) = module();
    module.choose(EXACT.as_bytes()).unwrap();
    module.load(&paper).unwrap();
    for most in [0, 3] {
        let heard = Heard::until(most);
        let refused = module.answer(&asked(None), &heard).unwrap_err();
        assert_eq!((refused.code, heard.ids.borrow().len()), (Failure::Cancelled, most));
        // The text was not ended: nothing says that it is whole.
        assert_eq!(heard.ends.get(), 0);
    }
    assert_eq!(module.answer(&asked(Some(2)), &Heard::all()), Ok(Stop::Limit));
}

#[test]
fn a_refusal_is_written_for_the_page() {
    let refusal = |setting, says: &str| {
        let code = Failure::InvalidSetting;
        account::refused(&Refusal { code, setting, says: says.to_owned() })
    };
    assert_eq!(
        refusal(Some("context"), "expected 1..=48"),
        r#"{"code":"InvalidSetting","setting":"context","says":"expected 1..=48"}"#
    );
    assert_eq!(
        refusal(None, "a \"word\" \\ é\n"),
        r#"{"code":"InvalidSetting","setting":null,"says":"a \"word\" \\ é\u000a"}"#
    );
}
