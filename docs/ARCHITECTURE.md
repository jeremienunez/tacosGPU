# From text to text

The [CLI](../crates/tacosgpu-cli/) owns the model file, input and working buffers.
The dependency-free [Rust core](../crates/tacosgpu-core/) runs with `no_std`.

1. The [loader](WEIGHTS.md) reads the GGUF directory and borrows the
   compressed Q1_0 weights directly from the file buffer.
2. The [tokenizer](TOKENIZER.md) encodes plain text or a [chat template](TEXT.md).
   Marker strings inside a user message stay ordinary text.
3. The [session](SESSION.md) advances each token through all 28 blocks
   and saves its keys and values in a fixed-capacity cache.
4. The [greedy loop](GENERATION.md) selects the highest score. The CLI
   flushes complete characters as they arrive. Generation stops on the end
   token, the output limit or a full context.

## Dimensions, and the core alone

These are the dimensions of the dense Qwen3 Bonsai 1.7B Q1_0 file. The
[hybrid files](HYBRID.md) have a graph of their own. The 1.7B
[configuration](CONFIGURATION.md) specifies 2,048 hidden units,
16 query heads, 8 KV heads and 151,669 vocabulary entries. The
model's 32,768-token training context is the CLI's limit, read in the file.

This standalone kernel example uses the core's [synthetic binary format](FORMAT.md).
The GGUF code uses a separate [Q1Matrix](../crates/tacosgpu-core/src/q1.rs) view.

```rust
use tacosgpu_core::{Format, PackedMatrix};

fn main() -> Result<(), tacosgpu_core::Error> {
    let bytes = [0x15, 0x0a];
    let matrix = PackedMatrix::new(Format::Binary, 2, 5, &bytes, &[0.5, 2.0])?;
    let mut output = [0.0; 2];
    matrix.gemv_f32(&[1., 2., -3., 4., 0.5], &mut output)?;
    assert_eq!(output, [-3.75, 15.0]);
    Ok(())
}
```

The core does not allocate the GEMV output or scratch buffer.
