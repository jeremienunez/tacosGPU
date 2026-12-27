use tacosgpu_web::resident::{head_rows, GPU_BYTES, INPUT_BYTES, OUTPUT_BYTES};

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
    assert_eq!((INPUT_BYTES, OUTPUT_BYTES), (input, output));
    assert_eq!(GPU_BYTES, payload + input + 2 * output);
    assert_eq!(GPU_BYTES, 243_099_464);
    let largest = 6144 * 288;
    assert_eq!(head_rows(largest, 6144, GPU_BYTES), 6144);
    assert_eq!(head_rows(largest - 1, 6144, GPU_BYTES), 0);
    assert_eq!(head_rows(largest, 6143, GPU_BYTES), 0);
    assert_eq!(head_rows(u32::MAX, u32::MAX, GPU_BYTES - 1), 0);
    assert_eq!(head_rows(u32::MAX, u32::MAX, GPU_BYTES), 151_669);
    assert_eq!(head_rows(1 << 27, 65_535, GPU_BYTES), 65_535);
    assert_eq!(head_rows(8192 * 288 - 1, 65_535, GPU_BYTES), 8191);
}
