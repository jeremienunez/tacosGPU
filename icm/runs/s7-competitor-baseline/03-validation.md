# The other engines in the bench · validation · 2026-12-31

Revision `b69c134`. Desk computer: Linux x86-64 (kernel 7.0.0-48), RTX 5070 Ti Laptop,
Rust 1.100.1, Node 24. Phone: a OnePlus 15 (Adreno 840), plugged in and unlocked.

## Checks of the repository

| Command | Result |
| :--- | :--- |
| `python3 research/hybrid/bench/tests.py` | 32 scenarios pass here, 3 are proved by other suites, none is planned |
| `bash research/hybrid/check.sh` | pass |
| `python3 scripts/check_literals.py` | no number outside a named constant |
| `python3 scripts/tests/test_workflow_models.py` | pass: no workflow that starts by itself runs a model |
| every `run` step of `ci.yml`, job by job, with the environment of the workflow | 90 pass; the 4 that install a tool are skipped |

## Short trials

A trial is one pass of 16 tokens read and 8 produced. It proves that an engine produces
the count asked on the backend asked, and nothing more: its rates are not results and are
not in the repository.

35 series, each `prepared` on the backend asked: 12 of the other engines on the desk
computer, 15 on the phone, 8 of our engine and of the witness on the two devices.

| Engine on the phone | Backend | Series | What the output proves |
| :--- | :--- | ---: | :--- |
| llama.cpp | CPU | 3 | no layer offloaded to a GPU |
| llama.cpp | Vulkan | 3 | the Adreno device, and every layer on it |
| LiteRT-LM | GPU (OpenCL) | 2 | an OpenCL device, and the whole decoding graph delegated to it |
| LiteRT-LM | CPU | 1 | the XNNPACK delegate |
| MNN | OpenCL | 2 | the backend column of its own table, with no fallback message |
| MNN | CPU | 2 | the same column |
| ExecuTorch | CPU | 2 | its thread pool |

On the phone the bench installed every file, 21 GB, hashed each again there, ran the
trials, then removed everything: the folder and the tunnels were empty at the end. Android
announced thermal status 0 at each pass.

The trial of the threads kept one number of threads per series. Our engine keeps four:
the 1.7B refuses more.

## The campaign

It started on both devices on 2026-12-31 and the owner stopped it the same day, before
its end: the context of our engine was written in its code, and he wants the GPU engines
measured under a larger load. When it stopped, 36 of the 54 series of the desk computer
had ended and 8 could not be measured; 9 of the first 37 series of the phone had ended.
The 8: MLX on CUDA and LiteRT-LM at one point, whose causes are not examined, and our web
module on WebGPU at the long point, which its fixed context of 512 tokens refuses.

No record of that campaign is in the repository, and none of its figures is a result.
The bench removed its files from the phone after the stop.

## After the correction of 2026-12-31

The [correction](02-implementation.md#correction-after-the-review-of-pull-request-72) at `ad68fdf`,
merged into `feature/tg-013-web-context` as `4e94aa3`.

| Command | Result |
| :--- | :--- |
| `python3 research/hybrid/bench/tests.py` | 33 scenarios pass here, 3 are proved by other suites, none is planned |
| the six `scripts/check_*.py` | pass |
| the LiteRT-LM launcher under ThreadSanitizer, with a stand-in library | the race shows on the former source and not on the corrected one |
| the launcher built for the desk computer and for Android | pass; the Android one has not run |
| the hosted checks of [pull request 78](https://github.com/jeremienunez/tacosGPU/pull/78) | 16 pass, ARM64 included; the publication is skipped |

The short trials of the desk computer were made again, in 1 min 57 s: the 14 series that the
campaign file gives to it, each `prepared`, each on the backend asked, 8 tokens each.

| Engine on the desk computer | Backend | Series |
| :--- | :--- | ---: |
| llama.cpp | CUDA | 3 |
| llama.cpp | CPU | 3 |
| LiteRT-LM | GPU | 2 |
| LiteRT-LM | CPU | 1 |
| MLX | CUDA | 1 |
| our command line | CPU | 1 |
| our web module, built at `0e5a12f` | WebGPU, WASM | 2 |
| the laboratory witness | WebGPU | 1 |

Since this correction a trial names the files that it tried. The 21 others of the first 35, and
the 18 choices of threads, name none and no longer count. Of these 21 trials, 19 are on the phone;
two, MNN and ExecuTorch on the desk computer, are not in the campaign file.

A first run was stopped by hand. The record of provenance had been named through a symbolic link:
the shell reads the `..` of its paths from the folder of the link, the server of llama.cpp never
started, and the bench tried again without giving the cause. Name the record by its real path.

## Second slice · the points of load and the rules of a campaign

On 2027-01-01, on `feature/tg-013-campaign-rules` at `4f6bd5a`. Nothing in this section is a measure.

| Command | Result |
| :--- | :--- |
| `python3 research/hybrid/bench/tests.py` | 38 scenarios pass here, 3 are proved by other suites, none is planned |
| each command of `research/hybrid/check.sh`, one by one | pass |
| the six `scripts/check_*.py` | pass |
| `python3 scripts/tests/test_generation.py` | 11 tests pass; the new one failed before its code |
| `cargo test --locked --offline -p tacosgpu-bench`, Rust 1.100.1 and 1.81.0 | pass; 4 tests need the pinned model and are ignored |
| `cargo clippy --locked --offline -p tacosgpu-bench --all-targets -- -D warnings` | pass |
| `cargo fmt --check` | pass |
| the real `campaign.json`, listed without a launch | 84 series on the desk computer, 112 on the phone; no point of load on a processor |

The Rust commands ran on a second x86-64 machine, from the files of `2619e74`. No Rust file changed
since.

41 deliberate faults were planted one by one in a copy of the bench. Its scenarios see 40. The last
one removes a cleaning that the next step makes again: nothing that a reader could see changes.

The proof of the format of the cache was read in 19 outputs of llama.cpp kept from the short trials,
on both devices: all say F16.

llama.cpp was made to refuse a context on purpose, on the processor, with the 1.7B and with the 2B:
both caches were too large for the memory, and both refusals end on the same words. The bench reads
them, keeps them as the reason, and does not launch that server again.

## After the inspection of pull request 83

The [correction](02-implementation.md#correction-after-the-inspection-of-pull-request-83) at `db26b34`.
Nothing in this section is a measure.

The second slice is in `main` as `bd36ea4` since 2027-01-01, by
[#83](https://github.com/jeremienunez/tacosGPU/pull/83), with this correction, which
[#85](https://github.com/jeremienunez/tacosGPU/pull/85) had merged into it. The
[hosted checks](https://github.com/jeremienunez/tacosGPU/actions/runs/53155884458) passed
there. The gate of this record stays failed: no campaign has run to its end.

| Command | Result |
| :--- | :--- |
| the 38 scenarios of the bench, in four parts | pass; 3 more are proved by other suites |
| each command of `research/hybrid/check.sh`, one by one | pass |
| the six `scripts/check_*.py` | pass |
| `cargo test --locked --offline -p tacosgpu-bench`, Rust 1.100.1 and 1.81.0 | pass; 4 tests need the pinned model and are ignored |
| `cargo clippy --locked --offline -p tacosgpu-bench --all-targets -- -D warnings` | pass |
| `cargo fmt --check` | pass |

The scenarios and the Rust commands ran on the second x86-64 machine, from the committed files.

72 deliberate faults were planted one by one in a copy of the bench, among them the 16 of the
inspection that no scenario saw before. The scenarios see 71. The last one removes the cleaning that
the next step makes again. The second reading of the inspection found two more that passed: what a side
ran without its settings, or without its sizes. E49 now sees both; the 72 others were not planted again.

## Not run

- The corrected bench on the phone: its removal, after one `engines.install` that lists what is
  there; its short trials; the corrected launcher of LiteRT-LM.
- The choice of the number of threads, on both devices.
- A campaign to its end, on either device. There is no table and no figure.
- Since the second slice: the 14 short trials of the desk computer, whose key has changed; the short
  trial of the 27B; the witness in a browser, which now writes the format of its cache.
- The public text of the real campaign: the trials used the `counted` vocabulary.

## Limits

One phone, one desk computer, one pass per trial. The engines, their models and the record
of provenance are outside the repository: a reader cannot replay a trial from it alone.
