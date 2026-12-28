use tacosgpu_gpu::tile_rows;

#[test]
fn bdd_w07_row_tiles() {
    // Q11 uses 18 bytes rounded to 20, x takes 512, y and readback each take 4.
    assert_eq!(tile_rows(5, 128, 512, 540, 5), 1);
    assert_eq!(tile_rows(5, 128, 512, 539, 5), 0);
    assert_eq!(tile_rows(5, 128, 512, 538, 5), 0);
    assert_eq!(tile_rows(5, 128, 511, 540, 5), 0);
    assert_eq!(tile_rows(5, 128, 512, 564, 5), 2);
    // Compare the constant-time plan against exhaustive search over small shapes.
    for rows in [1, 3, 5, 33, 68] {
        for cols in [128, 256, 384, 2048] {
            for binding in [511, 512, 535, 539, 540, 1024, 4096, 8192, 8193, u32::MAX] {
                for budget in [0, 540, 541, 563, 564, 589, 590, 8193, 32001, u32::MAX] {
                    for groups in [0, 1, 3, 4, u32::MAX] {
                        let fits = |n: &u32| {
                            let weights = (18 * (cols / 128) * n).next_multiple_of(4);
                            let x = cols * 4;
                            *n <= groups
                                && x.max(weights).max(n * 4) <= binding
                                && x + weights + n * 8 <= budget
                        };
                        let expected = (1..=rows).rev().find(fits).unwrap_or(0);
                        assert_eq!(tile_rows(rows, cols, binding, budget, groups), expected);
                    }
                }
            }
        }
    }
    for (rows, cols) in [(0, 128), (1, 0), (1, 127), (1, 129), (1, u32::MAX - 127)] {
        assert_eq!(tile_rows(rows, cols, u32::MAX, u32::MAX, u32::MAX), 0);
    }
    // A very tall table may be larger than any one buffer.
    assert_eq!(tile_rows(u32::MAX, 2048, 8192, u32::MAX, 65535), 28);
    assert_eq!(tile_rows(151669, 2048, 1 << 27, 1 << 28, 65535), 65535);
}
