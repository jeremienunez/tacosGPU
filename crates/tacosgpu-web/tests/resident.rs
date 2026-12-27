use tacosgpu_web::resident::{
    fits, ARENA_BYTES, BATCH, GAINS, GPU_BYTES, HEAD_BYTES, KV_BYTES, TURNS, WEIGHT_BYTES,
};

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
