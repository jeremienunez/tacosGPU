use tacosgpu_core::setting;
use tacosgpu_web::resident::{
    admit, fits, passes, ARENA_BYTES, BATCH, CONTEXT, GAINS, GPU_BYTES, HEAD_BYTES, KV_BYTES,
    TURNS, WEIGHT_BYTES,
};
use tacosgpu_web::Failure;

#[test]
fn bdd_w08_resident_bonsai() {
    // Independent tensor inventory from the pinned reader.
    let directory = include_str!("../../../fixtures/bonsai-1.7b/reference_directory.tsv");
    let (mut count, mut payload, mut input, mut output) = (0, 0, 0, 0);
    for line in directory.lines().filter(|s| s.starts_with("tensor\t")) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[2] == "Q1_0" {
            let (cols, rows) = fields[3].split_once('x').unwrap();
            input = input.max(cols.parse::<u32>().unwrap() * 4);
            output = output.max(rows.parse::<u32>().unwrap() * 4);
            payload += fields[5].parse::<u32>().unwrap();
            count += 1;
        }
    }
    assert_eq!((count, payload), (197, 241_861_536));
    assert_eq!(WEIGHT_BYTES, payload);
    assert_eq!((input, output), (24576, 606676));
    assert_eq!(KV_BYTES, 117_440_512);
    assert_eq!(GAINS, 123_904);
    assert_eq!(TURNS, 65_536);
    assert_eq!(
        GPU_BYTES,
        payload + KV_BYTES + ARENA_BYTES + 4 * (GAINS + TURNS + 2 * (BATCH + 1)) as u32
    );
    assert!(fits(HEAD_BYTES, 512, GPU_BYTES));
    assert!(!fits(HEAD_BYTES - 1, 512, GPU_BYTES));
    assert!(!fits(HEAD_BYTES, 511, GPU_BYTES));
    assert!(!fits(HEAD_BYTES, 512, GPU_BYTES - 1));
}

#[test]
fn bdd_w96_webgpu_waits() {
    // The kernels and the tables of the device hold one context: it is admitted.
    assert_eq!(admit(CONTEXT), Ok(()));
    assert_eq!(KV_BYTES as usize % CONTEXT, 0);
    // Every other one is refused with its own reason, the offered ones included:
    // the answer is never another context, nor a backend that would take it.
    let offered = setting("context").unwrap().offered.iter().map(|&count| count as usize);
    let others = [0, 1, CONTEXT - 1, CONTEXT + 1, usize::MAX].into_iter().chain(offered);
    let mut refused = 0;
    for context in others.filter(|&context| context != CONTEXT) {
        assert_eq!(admit(context), Err(Failure::UnsupportedContext), "{context}");
        refused += 1;
    }
    assert!(refused > 5, "an offered context other than the one of the kernels is tried");
}

#[test]
fn a_quota_past_the_room_asks_for_one_token_more_than_it() {
    // The stop of the engine itself: crates/tacosgpu-web/tests/generation_end.rs. A token given
    // takes a place of the cache, and the one chosen when none is left tells how the text ends.
    for prompt in [1, 2, CONTEXT - 1, CONTEXT] {
        let room = CONTEXT - prompt;
        for quota in 1..=room {
            assert_eq!(passes(prompt, quota), quota, "{prompt} {quota}");
        }
        for quota in [room + 1, room + 2, CONTEXT + 1, usize::MAX] {
            assert_eq!(passes(prompt, quota), room + 1, "{prompt} {quota}");
        }
    }
    // No pass reads a place that the cache does not have.
    assert!((1..=CONTEXT).all(|prompt| prompt + passes(prompt, usize::MAX) - 2 < CONTEXT));
}
