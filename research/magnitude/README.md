# TacosGPU · what to take from Magnitude

[Findings and decisions](RESULTS.fr.md) · [Their code and documents, line by line](SOURCES.md) ·
[Measured rows](floors.csv) · [Admission arithmetic](admission.csv)

[Magnitude](https://github.com/magnitudedev/magnitude) is an inference engine for
desktops and servers, read here at commit `1691bf504ded3b44e77471c876579bf64304a24b`
of 30 December 2026. Nothing of it was built or run: its figures stay its own. This
folder keeps what was read, one measurement made with its method, and the experiments
that follow. No engine code changed, and the lab stays outside the Cargo workspace.

## Files

| File | What it holds |
|---|---|
| [RESULTS.fr.md](RESULTS.fr.md) | The findings, what to take, what to leave, the ranked experiments |
| [SOURCES.md](SOURCES.md) | Each claim about their code, with the line that carries it |
| [floors.rs](floors.rs) | The lab: our Q1_0 projections against the machine line |
| [floors/team.rs](floors/team.rs) | Threads that start each step together, and the time of each step |
| [floors/stream.rs](floors/stream.rs) | The machine line: bytes a second read from memory |
| [floors/passes.rs](floors/passes.rs) | The four projection methods and the paired rounds |
| [run.sh](run.sh) | Builds the core and the lab with `rustc`, runs the lab |
| [floors.csv](floors.csv) | The rows measured on 31 December 2026 |
| [admission.py](admission.py) | What Magnitude's admission rule allows on one-bit weights |
| [admission.csv](admission.csv) | Its output |

## Measure the floors again

From the repository root, with Rust and Linux. Arguments: megabytes of the cold
matrix, timed rounds, teams of threads. About three minutes and 2.5 GiB of memory.

```sh
taskset -c 0-7 bash research/magnitude/run.sh 288 7 1     > one.csv
taskset -c 0-7 bash research/magnitude/run.sh 288 15 4,8  > few.csv
bash research/magnitude/run.sh 288 15 24                  > all.csv
```

[floors.csv](floors.csv) is the three outputs, one after the other, with one header.
Processors 0 to 7 are the fast cores of the measured computer; give your own.

Do not run this while the [comparative bench](../hybrid/bench/README.md) holds a
device: it stamps the tokens of a phone on this computer, so a loaded processor
shifts its times. A lock file in `tacosgpu-bench/`, under the system's temporary
folder, says a bench is running.

**Columns.** `cpus` is the list of processors the run may use. `regime` is `cold`,
each thread reading its own stripe of a matrix eight times the last cache, or `hot`,
576 KiB read 64 times. `gb_per_s` counts bytes of weights read. `line_gb_per_s` is
the machine line of the same team. `fraction_of_floor` is the median, round by round,
of one over the other. `rel_rms_vs_scalar` is the difference from the reference
path: zero means the same bits.

**Methods.** `scalar` is `Q1Matrix::gemv_f32` and `panel4` is
`Q1Matrix::gemv_f32_panel4`, both from the engine. `lanes8` and `lut8-panel1024`
come from the [edge lab](../edge/lab/kernels.rs), unchanged.

**Environment of the recorded rows.** Intel Core Ultra 9 275HX, eight fast cores and
sixteen efficient ones, Linux 7.0.0, rustc 1.93.1, `-C opt-level=3 -C target-cpu=native`
and fat LTO for the lab, `performance` governor, on mains. The processor throttled for
heat 2, 499 and 151 times during the three commands. Another session was at work on
the computer. Not repeated on another day.

## Compute the admission table again

```sh
python3 research/magnitude/admission.py > research/magnitude/admission.csv
```

Standard library only, fixed seed. The script stops if the noise of a one-bit code
set is not one half, the value the formula read in their source gives.

## Next action

Build the lab for the phone's ARM64 and measure its machine line, on one, two, four
and eight threads. It gives the share of the floor that the native path reaches at
2.66 tokens a second, and says whether the NEON kernel or the bytes come first.
