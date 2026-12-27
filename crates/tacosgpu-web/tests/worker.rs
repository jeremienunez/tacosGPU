use tacosgpu_web::{check_request, Bonsai, Failure, Stop};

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
