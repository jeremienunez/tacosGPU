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

## Not run

- A campaign to its end, on either device. There is no table and no figure.
- The hosted runners, before the pull request.
- The public text of the real campaign: the trials used the `counted` vocabulary.

## Limits

One phone, one desk computer, one pass per trial. The engines, their models and the record
of provenance are outside the repository: a reader cannot replay a trial from it alone.
