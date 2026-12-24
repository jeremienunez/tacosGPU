pass

Scope review, 2026-12-24: the slice is the next action named by the delivery
record of the previous run and the last open box of TG-003 in the
[TODO](../../../TODO.md). Its inputs are in the repository. Its baseline was
measured before any change: the ten tests of the study, the 96 lines of its
benchmark, a fingerprint of every output value of the Rust program, and one
run of the probe on the pinned file. That last run gives, digit for digit,
everything the study published in `research/edge/data/probe128.json`: the
fingerprints of the model and of the inputs, the three lines of layer
statistics, the four last choices and the seven rows of quality figures.

The acceptance needs no new scenario. Each claim has a mechanical proof made
before and after on the same machine, and the two workflows of the study add
a run on their own runners.

Decisions taken here, open to the owner's correction:

- `lab.rs` and `model_probe.py` keep their names and places. Nothing that
  names them changes: scripts, published texts, earlier records.
- `lab.rs` declares its three files with `path` attributes. It is compiled
  alone and as a module of `replay.rs`, and without the attribute the two
  uses would look for the files in two different folders.
- The new Python file is `model_probe_math.py`, beside the script, as the
  scripts of `scripts/` are named.
- The functions of `model_probe.py` that read its three settings stay in it.
  Moving them would need the settings to be passed another way: a change of
  code, not a move.
- The Rust files of the study are not formatted and stay outside the `lint`
  job.
- The exception of `check_layout.py` is removed once no file needs it.

No code or runtime success is implied by this gate.
