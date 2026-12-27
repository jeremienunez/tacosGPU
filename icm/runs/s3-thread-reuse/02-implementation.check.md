pass
The exported release tests passed on Rust 1.93.1 and 1.81.0. Clippy
passed on the release worker. A local x86-64 smoke trial with the pinned
code fixture at 512 slots, three new IDs, four threads and a 4 GB ceiling
returned IDs 264, 488, 293 and matching score digests. Both modes counted
2,156 block and 3 head projections. Helpers created and joined were 6,477
for scoped and 3 for pool. BDD, ICM, layout and whitespace checks passed.
No Android acceptance is inferred from this step.
