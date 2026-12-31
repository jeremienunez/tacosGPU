# The page and the bound of a request, checked

Run on 2026-12-31 on the desk computer, Linux x86-64, Rust 1.100.1, Node 24.15.0, Chrome
159.0.8154.112, on `correction/tg-013-web-context/pr-73-03` at `db543e1`, whose code is the one
of `0e5a12f`.

| Command | Result |
| :--- | :--- |
| `scripts/build_web.sh`, `node web/tests/module.mjs` | 28 tests pass, the 4 of `request.mjs` among them |
| `web/tests/limits.sh`, `tsc --strict --noEmit --target es2022 --module nodenext web/tests/api.mts` | pass |
| the site, the standalone page | 46 and 8 tests pass |
| `cargo test --locked --offline -p tacosgpu-web`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | pass, without the pinned file |
| `check_bdd.py`, `check_layout.py`, `check_icm.py`, `check_oracle.py`, `check_literals.py`, `check_conjectures.py` | pass |

W99, under Node: at a bound of 68,096 bytes, a text of 1,048,576 bytes and a conversation as
long are refused with nothing sent and nothing encoded. For characters of two, three and four
bytes, no buffer of the page passes the bound. A request of the exact size passes.

On the pinned file, in Chrome:

| What ran | Result |
| :--- | :--- |
| `node web/tests/context-browser.mjs artifacts/web` | pass in 5 min 58 s. W100: in a module of 1,024 tokens, a text of 16,777,216 bytes is refused with `InvalidPrompt`; the next request, 65,664 bytes and 513 tokens, gives the tokens of the command line |
| `node web/tests/browser.mjs artifacts/web`, `node web/tests/without-jspi-browser.mjs artifacts/web` | pass |
| `HEADED=1 REQUIRE_HARDWARE=1 node web/gpu/tests/generation.mjs artifacts/web` | pass on the NVIDIA card |

`research/prefill/tests/switch.mjs` did not run: it reads a control build that this checkout
does not hold. The peak memory of the page was not measured in Chrome: the Node tests hold the
size of its buffers. No phone, no Firefox, no Safari.
