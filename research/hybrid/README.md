# Hybrid mobile lab · PTQ1_0

This opt-in experiment supplies a TacosGPU Rust/WASM importer to a
separate, pinned BitGPU WebGPU runtime. **BitGPU runs the hybrid
network.** The standard TacosGPU CLI and browser worker still accept
their pinned 1.7B Q1_0 model only. The lab installs no default backend.

## License and scope

The TacosGPU importer and evaluation code use the [MIT License](../../LICENSE).
The offline lab page also embeds the adapted BitGPU core and tokenized
evaluation data. It includes a separate BitGPU MIT notice, the
[OpenAssistant license](notices/OpenAssistant.txt) and ARC attribution.
See [third-party terms](../../docs/LICENSING.md#optional-hybrid-lab)
before sharing custom builds. Model weights are provided separately.

## Validation status

The desktop check used Chrome 159 on the RTX 5070 Ti Laptop. The
importer produced the same 56 responses per model as the stock BitGPU
loader across the three pinned models. The reported counts include
warm-up and benchmark repeats. The input IDs were prepared offline.
This checks the importer's effect on BitGPU outputs. It does not
establish independent hybrid execution in the Rust core.

The standalone page also passed offline loading, budget refusal, output
and cancellation checks at a narrow desktop viewport.

On a physical OnePlus 15, the same combined path returned the desktop
IDs on every call: 39.10 tok/s for 4B and 17.66 tok/s for 9B, medians
of five timed calls on 30 December 2026. Read the [phone record](ONEPLUS.md)
before quoting them: an earlier day at 4% battery decoded about 20%
slower. See the [mobile backlog](../../TODO.md#mobile-scaling-experiments)
and [scope](../../icm/runs/s7-hybrid-mobile/01-scope.md).

## Files

- [Pinned GGUF files](models.json) and [memory admission](admission.mjs).
  Match the three tested Qwen3.5 profiles, check PTQ1_0 region sizes,
  array limits and a caller-supplied available-memory estimate.
- [Block converter](ptq.rs), [streaming adapter](loader.mjs) and
  [external binding](adapter.mjs). Only the PTQ1_0 load route changes.
  The adapter refuses a different module digest. The imported module
  and all weights stay outside Git.
- [Runtime measurement](runner.mjs), [test worker](worker.mjs),
  [local token decoding](decode.mjs) and [strict scoring](score.mjs).
- [Offline builder](mobile-build.mjs), [mobile page](mobile.html),
  [controls](mobile.mjs) and [bounded file reader](mobile-worker.mjs).
  The page verifies each 4 MiB slice before use. It accepts workload IDs
  prepared with each model's template and tokenizer. Free text input
  and a complete on-device tokenizer are outside this first lab.
- [Native tests](tests.rs), [Node tests](tests.mjs), [test command](check.sh)
  and [external comparison](verify.mjs).
- [Phone record](ONEPLUS.md), its [prompt-free rows](oneplus.csv) and
  the [median replay](replay.py). The phone harness and raw sensor
  logs stay outside Git.
- [Witness engine](engine): the lab's own WebGPU prototype, nine modules
  and [its desktop launcher](engine/pc.cjs), kept byte for byte as they
  came ([hashes of origin](engine/origin.sha256)). Beside them, the
  [scenarios](engine/engine.feature), [settings](engine/settings.json),
  [comparison rules](engine/compare.py), [import scan](engine/product.py),
  [control tool](engine/control.py), [replay after other requests](engine/isolated.mjs),
  the [base of hashes](engine/base.json) and the [record of gaps](engine/EXACTITUDE.md).
- [Record of the executor](engine/EXECUTOR.md): where the WebGPU path of the engine, not the
  witness, parts from the CUDA runtime on the same requests.
- [Room of the keys and values](engine/KV-ROOM.md): how those of the executor follow a text.

## Run the model-free checks

```sh
rustup target add wasm32-unknown-unknown
research/hybrid/check.sh
```

The check uses rustc, rustfmt, Node and Python 3. The production workspace
gains no dependencies. The optional bridge uses the
[pinned BitGPU sources](https://github.com/stfurkan/bitgpu/tree/fb2d6c00a9a6800a1d92722b87af03007c59ab10)
and a prebuilt local ES module. The local comparison package includes
the steps, frozen corpus selection, reference checks and timing exports.
Use only the matching filenames and revisions from the manifest.

## Replay the witness engine

The witness is a reference to compare with. No product file imports it,
and it is not an engine of the product. It runs in Chrome on a desktop
GPU, from the root, with the launcher as it came. OUT is a fresh output
directory, never the lab's own; E holds `ptq.wasm` and, for each model
key, the lab's `requests.json` and `web-graded.json`; L holds `models/`.

```sh
rustc --edition 2021 --target wasm32-unknown-unknown -O --crate-type cdylib \
  -C panic=abort -C strip=symbols research/hybrid/ptq.rs -o "$E/ptq.wasm"
mkdir -p "$OUT/4"
Q="$OUT/4" PROBE=research/hybrid/engine H=research/hybrid \
  node research/hybrid/engine/pc.cjs 4 $(python3 research/hybrid/engine/control.py order "$E" 4)
node research/hybrid/engine/isolated.mjs 4 "$OUT/4/isolated.json"
python3 research/hybrid/engine/control.py card "$OUT"
python3 research/hybrid/engine/control.py check "$OUT" "$E"
```

The same three lines replay the 9B under `$OUT/9`; the check wants both.
`control.py check` compares a replay with the [base of hashes](engine/base.json)
and names a changed browser, card or driver before any gap. `control.py gaps`
records the first gap of each row against the CUDA runtime and against
BitGPU, with the two best candidates of the CUDA runtime at that place;
`control.py base` writes the base again after a replay that was read. The
requests, the tokens and the raw records stay outside Git. Read the
[record of gaps](engine/EXACTITUDE.md) before leaning on the witness.

## Compare a local file

Run from the root with ENGINE pointing to the verified ES module and
REFERENCE pointing to its source checkout. Set MODELS to the GGUF
directory and DATA to a fresh local output directory.

```sh
mkdir -p "$DATA"
rustc --edition 2021 --target wasm32-unknown-unknown -O --crate-type cdylib \
  -C panic=abort -C strip=symbols research/hybrid/ptq.rs -o "$DATA/ptq.wasm"
node research/hybrid/verify.mjs "$DATA/ptq.wasm" "$ENGINE" \
  "$REFERENCE/models/ternary-bonsai-2-4b-ptq1_0-gguf/manifest.json" \
  "$MODELS/Ternary-Bonsai-2-4B-PTQ1_0.gguf"
```

The verifier reads every distinct PTQ1_0 region in the selected file.
It checks both sign planes and the FP16 factors byte for byte against
the independent reference unpacker. File digests are a separate check.
Tied embedding weights are counted once. No timing is inferred from
a successful import.
