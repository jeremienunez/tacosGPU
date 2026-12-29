use tacosgpu_core::{Message, Role};
use tacosgpu_web::prompt::{messages, Input, MESSAGES};
use tacosgpu_web::{check_request, Bonsai, Failure, Stop};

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
fn bdd_w07_messages() {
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
    let turn: (u8, &[u8]) = (1, b"a");
    assert_eq!(messages(&records(&vec![turn; MESSAGES])).unwrap().len(), MESSAGES);
    assert_eq!(messages(&records(&vec![turn; MESSAGES + 1])), bad);
}

#[test]
fn bdd_w06_worker_limits() {
    for (bytes, tokens, limit) in [(1, 1, 1), (65_536, 384, 128), (2_000, 511, 1)] {
        assert_eq!(check_request(bytes, tokens, limit), Ok(()));
    }
    for (bytes, tokens, limit) in [
        (0, 1, 1),
        (1, 0, 1),
        (1, 1, 0),
        (65_537, 384, 128),
        (1, 1, 129),
        (2_000, 385, 128),
        (2_000, 512, 1),
        (usize::MAX, 1, 1),
        (1, usize::MAX, 1),
        (1, 1, usize::MAX),
    ] {
        assert_eq!(check_request(bytes, tokens, limit), Err(Failure::InvalidPrompt));
    }
    assert!(matches!(Bonsai::load(b"GGUF".to_vec()), Err(Failure::InvalidModel)));
}

#[test]
#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
fn pinned_plain_prompt() {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("path to the pinned file");
    let file = std::fs::read(path).unwrap();
    let model = Bonsai::load(file).unwrap();
    let mut ids = Vec::new();
    let mut text = String::new();
    // Public one-token case in fixtures/bonsai-1.7b/reference_outputs.tsv.
    let stop = model.generate("Hello", 1, |id, piece| {
        ids.push(id);
        text.push_str(piece);
    });
    assert_eq!(stop, Ok(Stop::Limit));
    assert_eq!(ids, [Some(25), None]);
    assert_eq!(text, ":");
    assert_eq!(
        model.generate(&"1 ".repeat(512), 1, |_, _| panic!("unexpected fragment")),
        Err(Failure::InvalidPrompt)
    );
}

#[test]
#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
fn pinned_conversation() {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("path to the pinned file");
    let model = Bonsai::load(std::fs::read(path).unwrap()).unwrap();
    // The public chat-with-system case of fixtures/bonsai-1.7b, as for L04.
    let first: [(u8, &[u8]); 2] =
        [(0, b"You answer in one word."), (1, b"What colour is the sky on a clear day?")];
    let mut ids = Vec::new();
    let mut text = String::new();
    let stop = model.run(&records(&first), Input::Chat, 128, |id, piece| {
        ids.extend(id);
        text.push_str(piece);
    });
    assert_eq!((stop, &ids[..], &text[..]), (Ok(Stop::Eos), &[10331][..], "Blue"));
    // An answer in the last place has no opening to write.
    let last = [first[0], first[1], (2, b"Blue")];
    let refused = model.run(&records(&last), Input::Chat, 1, |_, _| panic!("no answer expected"));
    assert_eq!(refused, Err(Failure::InvalidPrompt));
}
