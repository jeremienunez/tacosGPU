# The command on a graphics card

The same `tacosgpu` command, built a second way, computes on a graphics card without a browser.
The [plan](WEBGPU.md#the-plan-of-a-whole-model), the shaders and
[what follows the plan](WEBGPU.md#a-plan-followed-on-a-card) are those of a page. Only the
[driver of the card](../crates/tacosgpu-native/src/card/mod.rs) is new: it goes through `wgpu`, on
Vulkan.

## Build and run

The program is [a crate of its own](../crates/tacosgpu-native/Cargo.toml), outside the workspace, with
its own lock. It is the only one that takes crates from elsewhere, and a
[check](../scripts/check_dependencies.py) refuses them anywhere else. So the usual build stays offline,
at its own minimum Rust version. This one asks for Rust 1.90 and for the network, the first time.

```bash
cargo build --release --locked --manifest-path crates/tacosgpu-native/Cargo.toml
printf 'What is 2 + 2?' | crates/tacosgpu-native/target/release/tacosgpu \
  --model /path/to/Ternary-Bonsai-2-4B-PTQ1_0.gguf --backend gpu --activation int8
```

Without `--backend gpu` it computes on the processor, as the [usual command](CLI.md) does.

## What differs with `--backend gpu`

Every option of the [command line](CLI.md#command-contract) keeps its meaning, but for these:

| Option | On a card |
| :--- | :--- |
| `--kv-format` | a ternary file takes `f32`, `h4` or `h2`, the last two [as pages](WEBGPU.md#keys-and-values-in-pages); the 1.7B takes `f32` alone. Another word is refused by the name of the option |
| `--activation` | the 1.7B takes `float`, the only rule of its path on the processor, or `int8`. A ternary file takes `int8` alone. The default configuration says `float`, which is refused by the name of the option: no rule is changed in silence |
| `--threads` | refused: no processor computes |
| `--memory-budget-bytes` | bounds what the card would hold with the whole context |
| `--memory-plan` | gives `opening_bytes`, `required_bytes` and `kv_bytes_per_token`, rounded up where a page has no whole count for a token. It looks for the card, whose limits cut the plan, and opens nothing |
| `--trace-settings` | adds `card holds <bytes> of <whole>` once the text ended: what the card held then, and what the whole context would take |

The card holds the weights and the [keys and values](WEBGPU.md#the-keys-and-values-that-follow-a-text)
that the text has reached. A long `--context` costs what is written in it. The file stays in the
memory of the machine while it is proven and laid on the card, then it is let go.

Two counts of the plan are not options yet: the tokens of a submission and the lanes of a sum stand in
[card.settings](../crates/tacosgpu-cli/card.settings).
The command reads a prompt one token at a time: it gives no [batch](WEBGPU.md#a-prompt-read-by-batches).

## What is refused

The processor never stands in for the card. Each refusal gives its reason on stderr, after the name of
the option to change.

| Case | Exit | First line of stderr |
| :--- | :--- | :--- |
| no card, or none that Vulkan gives | 1 | `tacosgpu: --backend: no graphics card was found on this machine` |
| the card is lost, when the file is laid or during a text | 1 | the tokens already given, then `tacosgpu: --backend: the card is lost` |
| the card has no room to open the model, or for the prompt | 1 | `tacosgpu: --context: there is no room for the …` |
| a limit of the card is too low for the plan | 1 | the option, what it needs and what the card offers |
| the card is full once the text started | 0 | the tokens, `--context: there is no room for the …`, then `stop Memory` |

No threshold of ours bounds the memory: the card alone refuses.

## Proofs

```bash
cd crates/tacosgpu-native
cargo test --release --locked --test judge            # every proof, on every kind of card
cargo test --release --locked --test judge -- program # those whose name has this word
```

The [judge](../crates/tacosgpu-native/tests/judge.rs) runs the
[proofs of a card](WEBGPU.md#the-proofs-on-a-card) that a page runs, then the whole command beside the
one of the processor. It takes the graphics card, then a card that Vulkan makes in software. A kind of
card that the machine has not is said to be `ignored`, never passed.

Two more run by hand, with a published file:

- [real_files.rs](../crates/tacosgpu-native/tests/real_files.rs): the prompt of 2,593 tokens of the
  1.7B, held to the [record of llama.cpp](REFERENCE.md);
- [native_requests.py](../scripts/native_requests.py): recorded requests, held to the tokens of another
  engine. A gap is told apart by its margin, by the rules that the page has.

A hosted machine has no graphics card. It [compiles this crate](../scripts/check_native.sh), its tests
included, and runs none.
