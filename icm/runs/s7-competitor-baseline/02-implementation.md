# The other engines in the bench · implementation

25 commits on `main` at `2397380`, from `03f7ce4` to `eee60f7`. The
[guide of the bench](../../../research/hybrid/bench/README.md) describes every rule, command
and [file](../../../research/hybrid/bench/README.md#files); this page says what entered and why.

## What changed

- **Modules of the other engines**, under `research/hybrid/bench/engines/`: llama.cpp through
  its server, LiteRT-LM through a small launcher linked to its published library, MNN,
  ExecuTorch and MLX through their own bench tools. What each cannot hold is in
  [the guide](../../../research/hybrid/bench/README.md#the-other-engines) and on its lines.
- **Provenance.** A series starts only when its engine and its model are in the record of
  provenance, with a version, a source and the SHA-256 of every file, and when each file
  on disk has that hash. On the phone each file is hashed again after the copy.
- **The backend is proved, not declared.** A short trial reads the output of the engine:
  a series is `prepared` on a GPU only when the output shows the computation there. For
  LiteRT-LM on the phone the proof is the whole decoding graph delegated to OpenCL; an
  OpenCL device that opens proves nothing.
- **The phone.** Native programs run under a guard that stops them when the bench stops.
  `engines.install` sends the proved files, checks them there and removes them. A series
  starts under the thresholds of a pass.
- **Gaps, threads, setups.** Each line carries the gaps between its series and its point.
  The number of threads of a series is the one a trial keeps. A setup is judged against
  the figure that its publisher gives, when one exists.
- **Our engine and the witness.** `tacosgpu` through its command line, on the desk
  computer and on the phone; its web module in the browser, on WebGPU and on WASM; the
  laboratory witness on the 4B through the page. Their lines follow the rules of the others.
- **Workflows.** Every workflow that runs a model starts by hand, and
  `scripts/tests/test_workflow_models.py` holds it for each workflow file.

## Tests

One test per scenario, in `research/hybrid/bench/tests.py` and `engines/tests/`. E29 and
E30 were registered in `03f7ce4`, before the first module; E31 to E33 in `4f55fc5`; E43
with its correction in `eee60f7`. Five corrections came from real outputs, each with a
test seen failing first: the proof of the GPU of LiteRT-LM, a completed series replayed
once at a restart, the tokens that llama.cpp's server holds back, the threshold at which a
phone series starts, and a pass launched after a long wait. Three outputs of the phone serve as samples of test, cut to the lines
that are read, with no path and no identifier.

## Deviations and limits

- The engines, their models and the record of provenance are outside the repository, by
  the owner's rule. A reader of the repository cannot replay a trial without preparing them.
- The other engines receive the `counted` vocabulary, where only the length of the text
  matters. The public text of the real campaign is not chosen.
- The tolerance of the control of a setup, 0.5, is a choice of the agent. One published
  figure only is comparable: LiteRT-LM on the GPU of the phone.
- The first token of our command line counts the load of the model. The engines in the
  browser keep the model from one pass to the next. On WebGPU the tokens arrive by groups.
- The web module of our engine fixes its context at 512 tokens and produces 128 at most:
  a point that asks for more is refused there.

## Correction after the review of pull request 72

On `correction/tg-013-competitor-baseline/pr-72` from `495a934`. The review of 2026-12-31 found
three faults that could spoil a campaign or a phone, and two smaller ones; a comment on the pull
request found one more. `f7fd2b6` reproduces them, each seen failing; the corrections follow.

- `6e136c0`, E44: the installer lists in the record of provenance each path that it puts on the
  phone, with its mark. `--remove` deletes the listed files that the phone still shows as the
  bench left them, one by one, then the folders left empty. Before, it deleted a whole folder and
  the marks of longer names. An engine without a list is refused and nothing is deleted.
- `c7d67ab`, E19: the versions and the SHA-256 of the files of the engine and of the model are
  part of a series. The short trials and the choices of threads name the files that they tried.
- `034efce`, E30: each pass keeps the backend that it proves. The scalar module counts as the
  processor, a declared fallback is refused, and a pass without proof reads `unconfirmed`. The
  backend asked has a column of its own.
- `5aba5d3`, E32: a thread trial launched again ranks the numbers already timed under the same
  configuration.
- `1140e52`, E33: the table that a launch writes carries the control, and is the rebuilt one byte
  for byte.
- `3d05a41`: the end of a LiteRT-LM answer passes between two threads through an atomic.

Kept as limits: a page that reports a software WebGPU adapter reads `unconfirmed`, and is not
refused; LiteRT-LM on the graphics card of the desk computer proves its backend by one line of
its log; the marks left by the runs of another campaign file stay on the phone.

## Commands

```sh
python3 research/hybrid/bench/tests.py
python3 scripts/check_literals.py
bash research/hybrid/check.sh
python3 scripts/tests/test_workflow_models.py
```
