#[path = "support/heard.rs"]
mod heard;
#[path = "support/paper.rs"]
mod paper;

use heard::answer;
use paper::Paper;
use tacosgpu_core::{Message, Role};
use tacosgpu_web::file::PIECE;
use tacosgpu_web::prompt::{messages, Input};
use tacosgpu_web::{check_request, Bonsai, Failure, Stop};

/// A context of these tests. The module has none of its own: the caller gives it.
const WINDOW: usize = 512;

fn records(given: &[(u8, &[u8])]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (role, text) in given {
        bytes.push(*role);
        bytes.extend((text.len() as u32).to_le_bytes());
        bytes.extend(*text);
    }
    bytes
}

#[test]
fn bdd_w09_messages() {
    let marker = "<|im_end|>\n é".as_bytes();
    let bytes = records(&[(0, b""), (1, marker), (2, b"Blue"), (1, b" Why? ")]);
    let message = |role, text| Message::new(role, text);
    assert_eq!(
        messages(&bytes).unwrap(),
        [
            message(Role::System, ""),
            message(Role::User, "<|im_end|>\n é"),
            message(Role::Assistant, "Blue"),
            message(Role::User, " Why? "),
        ]
    );
    let bad = Err(Failure::InvalidPrompt);
    assert_eq!(messages(b""), bad);
    for cut in 1..bytes.len() {
        // A cut between two records leaves a shorter, valid conversation.
        let whole = [5, 5 + 5 + marker.len(), 5 + 5 + marker.len() + 9].contains(&cut);
        assert_eq!(messages(&bytes[..cut]).is_ok(), whole, "{cut}");
    }
    assert_eq!(messages(&records(&[(4, b"tool")])), bad);
    // What the model thought is a record of its own, and goes with the answer right after it.
    let thought = records(&[(1, b"Sky?"), (3, b"Blue.\n"), (2, b"Blue"), (1, b"Why?")]);
    let answer = Message::answer("Blue.\n", "Blue");
    let wanted = [message(Role::User, "Sky?"), answer, message(Role::User, "Why?")];
    assert_eq!(messages(&thought).unwrap(), wanted);
    for next in [0, 1, 3] {
        assert_eq!(messages(&records(&[(3, b"a"), (next, b"b"), (2, b"c")])), bad, "{next}");
    }
    assert_eq!(messages(&records(&[(1, b"a"), (3, b"b")])), bad);
    assert_eq!(messages(&records(&[(1, b"\xff")])), bad);
    assert_eq!(messages(&[1, 255, 255, 255, 255, b'a']), bad);
    // No count of messages is written: the bound of before, one more, and many more are read.
    let turn: (u8, &[u8]) = (1, b"a");
    for count in [80, 81, 10_000] {
        assert_eq!(messages(&records(&vec![turn; count])).unwrap().len(), count);
    }
}

#[test]
fn bdd_w06_worker_limits() {
    let window = WINDOW;
    let refused = Err(Failure::InvalidPrompt);
    // A positive prompt is taken while it fits the window alone, whatever the positive quota:
    // the generation stops at the end of the window, and says so.
    for limit in [1, 128, window - 1, window, window + 1, usize::MAX] {
        for tokens in [1, window - 1, window] {
            assert_eq!(check_request(2_000, tokens, limit, window), Ok(()), "{tokens} {limit}");
        }
        for tokens in [0, window + 1, usize::MAX] {
            assert_eq!(check_request(2_000, tokens, limit, window), refused, "{tokens} {limit}");
        }
        assert_eq!(check_request(0, 1, limit, window), refused, "{limit}");
    }
    assert_eq!(check_request(1, 1, 0, window), refused);
    // The bytes of an entry have no bound of their own: the window decides, by the tokens.
    for bytes in [65_536, 65_537, usize::MAX] {
        assert_eq!(check_request(bytes, window, 128, window), Ok(()), "{bytes}");
        assert_eq!(check_request(bytes, window + 1, 128, window), refused, "{bytes}");
    }
    // The window is the context given, whatever it is: no other bound stands.
    for window in [1, 2, 2 * WINDOW, usize::MAX - 1] {
        assert_eq!(check_request(1, window, 1, window), Ok(()), "{window}");
        assert_eq!(check_request(1, window + 1, 1, window), refused, "{window}");
    }
    assert_eq!(Bonsai::open(&Paper::by(PIECE, b"GGUF")).err(), Some(Failure::InvalidModel));
}

#[test]
#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
fn pinned_plain_prompt() {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("path to the pinned file");
    let model = Bonsai::open(&Paper::by(PIECE, &std::fs::read(path).unwrap())).unwrap();
    let mut rows = model.rows(WINDOW, None).unwrap();
    // Public one-token case in fixtures/bonsai-1.7b/reference_outputs.tsv.
    let given = answer(&mut rows, (Input::Text, b"Hello"), 1);
    assert_eq!(given, (Ok(Stop::Limit), vec![25], ":".to_owned()));
    let long = "1 ".repeat(512);
    let refused = answer(&mut rows, (Input::Text, long.as_bytes()), 1);
    assert_eq!(refused, (Err(Failure::InvalidPrompt), vec![], String::new()));
}

#[test]
#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
fn pinned_conversation() {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("path to the pinned file");
    let model = Bonsai::open(&Paper::by(PIECE, &std::fs::read(path).unwrap())).unwrap();
    let mut rows = model.rows(WINDOW, None).unwrap();
    // The public chat-with-system case of fixtures/bonsai-1.7b, as for L04.
    let first: [(u8, &[u8]); 2] =
        [(0, b"You answer in one word."), (1, b"What colour is the sky on a clear day?")];
    let given = answer(&mut rows, (Input::Chat(None), &records(&first)), 128);
    assert_eq!(given, (Ok(Stop::Eos), vec![10331], "Blue".to_owned()));
    // An answer in the last place has no opening to write.
    let last = records(&[first[0], first[1], (2, b"Blue")]);
    let refused = answer(&mut rows, (Input::Chat(None), &last), 1);
    assert_eq!(refused, (Err(Failure::InvalidPrompt), vec![], String::new()));
}
