# Q1_0 edge experiments

Use `bash research/edge/run.sh native` from the repository root with Rust installed.
For Chrome install the wasm32-unknown-unknown Rust target and Google Chrome,
then run `bash research/edge/run.sh chrome`. Both build outside the workspace.
The isolated kernels are experiments with known finite inputs.

Rows of the form `SAMPLE M K round error [us...]` give microseconds per
projection in this order: core scalar, eight independent sums, LUT4, LUT4
tiled at 512, LUT8 and LUT8 tiled at 128. Error is the maximum absolute
dot error divided by the sum of absolute products across sampled rows
and implementations. All times include building activation tables.
