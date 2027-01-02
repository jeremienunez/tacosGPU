# Generate from Rust

The [`tacosgpu-cli` library](../crates/tacosgpu-cli/src/lib.rs) streams
generated text to any `std::io::Write` destination. Start in the
`tacosGPU` directory with `TACOSGPU_BONSAI_GGUF` set in the same shell.
Move up one directory before creating the project to keep it outside
the TacosGPU workspace.

```sh
cd ..
cargo new --edition 2021 bonsai-client
cd bonsai-client
```

Add this line under the existing `[dependencies]` in `Cargo.toml`.
Cargo reads the crate directly from the clone. Adjust the path if you renamed it.

```toml
tacosgpu-cli = { path = "../tacosGPU/crates/tacosgpu-cli" }
```

Replace `src/main.rs` with the following code.

```rust
use std::{env, io, path::Path};
use tacosgpu_cli::{with_model, Mode};

fn main() -> tacosgpu_cli::Result<()> {
    let file = env::var_os("TACOSGPU_BONSAI_GGUF").ok_or("Set TACOSGPU_BONSAI_GGUF")?;

    with_model(Path::new(&file), 34, |model| {
        let ids = model.prompt("2, 4, 6, 8, 10,".as_bytes(), Mode::Plain)?;
        model.generate(&ids, 8, false, io::stdout().lock(), io::stderr().lock())
    })
}
```

```sh
cargo run --release --offline
```

The program emits the same ` 12, 14,` continuation as the CLI.
[`with_model`](../crates/tacosgpu-cli/src/model.rs) keeps the weights and
tokenizer alive for the closure. The context holds 34 tokens and the
output limit is eight. The `false` argument disables token ID tracing.
To collect bytes instead of printing them, pass a mutable reference to
a `Vec<u8>` in place of `io::stdout().lock()`. Run repository commands
from the `tacosGPU` directory.
