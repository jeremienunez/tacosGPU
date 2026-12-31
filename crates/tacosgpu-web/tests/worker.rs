use tacosgpu_core::{Message, Role};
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
    let message = |role, text| Message { role, text };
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
    assert_eq!(messages(&records(&[(3, b"tool")])), bad);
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
    // A positive prompt and a positive quota are taken while their sum fits the window:
    // each of these fills it exactly, so a window one token shorter refuses it.
    assert_eq!(check_request(1, 1, 1, window), Ok(()));
    for (bytes, tokens, limit) in
        [(65_536, window - 128, 128), (2_000, window - 1, 1), (1, 1, window - 1)]
    {
        assert_eq!(check_request(bytes, tokens, limit, window), Ok(()), "{tokens} {limit}");
        assert_eq!(check_request(bytes, tokens, limit, window - 1), refused, "{tokens} {limit}");
    }
    for (bytes, tokens, limit) in [
        (0, 1, 1),
        (1, 0, 1),
        (1, 1, 0),
        (2_000, window - 127, 128),
        (2_000, window, 1),
        (1, 1, window),
        (1, usize::MAX, 1),
        (1, 1, usize::MAX),
        (1, usize::MAX, usize::MAX),
    ] {
        assert_eq!(check_request(bytes, tokens, limit, window), refused, "{tokens} {limit}");
    }
    // The bytes of an entry have no bound of their own: the window decides, by the tokens.
    for bytes in [65_536, 65_537, usize::MAX] {
        assert_eq!(check_request(bytes, window - 128, 128, window), Ok(()), "{bytes}");
        assert_eq!(check_request(bytes, window - 127, 128, window), refused, "{bytes}");
    }
    // The window is the context given, whatever it is: no other bound stands.
    for window in [1, 2, 2 * WINDOW, usize::MAX] {
        assert_eq!(check_request(1, 1, 1, window), if window == 1 { refused } else { Ok(()) });
        assert_eq!(
            check_request(1, window - 1, 1, window),
            if window == 1 { refused } else { Ok(()) }
        );
        assert_eq!(check_request(1, window, 1, window), refused);
    }
    assert!(matches!(Bonsai::load(b"GGUF".to_vec()), Err(Failure::InvalidModel)));
}

#[test]
#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
fn pinned_plain_prompt() {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("path to the pinned file");
    let file = std::fs::read(path).unwrap();
    let model = Bonsai::load(file).unwrap();
    let mut rows = model.rows(WINDOW, None).unwrap();
    let mut ids = Vec::new();
    let mut text = String::new();
    // Public one-token case in fixtures/bonsai-1.7b/reference_outputs.tsv.
    let stop = model.generate(&mut rows, "Hello", 1, |id, piece| {
        ids.push(id);
        text.push_str(piece);
    });
    assert_eq!(stop, Ok(Stop::Limit));
    assert_eq!(ids, [Some(25), None]);
    assert_eq!(text, ":");
    assert_eq!(
        model.generate(&mut rows, &"1 ".repeat(512), 1, |_, _| panic!("unexpected fragment")),
        Err(Failure::InvalidPrompt)
    );
}

#[test]
#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
fn pinned_conversation() {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("path to the pinned file");
    let model = Bonsai::load(std::fs::read(path).unwrap()).unwrap();
    let mut rows = model.rows(WINDOW, None).unwrap();
    // The public chat-with-system case of fixtures/bonsai-1.7b, as for L04.
    let first: [(u8, &[u8]); 2] =
        [(0, b"You answer in one word."), (1, b"What colour is the sky on a clear day?")];
    let mut ids = Vec::new();
    let mut text = String::new();
    let stop = model.run(&mut rows, &records(&first), Input::Chat, 128, |id, piece| {
        ids.extend(id);
        text.push_str(piece);
    });
    assert_eq!((stop, &ids[..], &text[..]), (Ok(Stop::Eos), &[10331][..], "Blue"));
    // An answer in the last place has no opening to write.
    let last = [first[0], first[1], (2, b"Blue")];
    let unseen = |_: Option<u32>, _: &str| panic!("no answer expected");
    let refused = model.run(&mut rows, &records(&last), Input::Chat, 1, unseen);
    assert_eq!(refused, Err(Failure::InvalidPrompt));
}
