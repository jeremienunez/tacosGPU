# Comparative bench

One bench measures every engine under the same conditions: same prompts, same points,
same phone rule, same definition of the decode rate. Nothing is measured here yet: this
directory holds the bench itself, a scripted engine and a scripted phone to rehearse it,
the modules of the other runtimes and those of our engine as it is today.

## The rules it applies

- **Every value is a setting.** `campaign.json` holds the defaults and the bounds of each
  setting. A campaign file or `--set name=value` changes a value for one launch; the file
  of defaults is never rewritten. A wrong name, type or bound refuses the campaign before
  anything is launched, and names each key at fault.
- **Real conditions on the phone.** The bench never stops a series because the phone is
  warm or throttled: it records the temperature and the Android thermal status of each
  pass, and marks a throttled pass. It stops only on the declared stops (`thermal.stop`).
  The phone alone says when it is ready: before each pass the bench waits for the thermal
  status of `thermal.start` and `thermal.pass`, and gives up after `thermal.wait_seconds`.
  No temperature holds a series back, and a campaign cannot bring such a threshold back. A
  status that cannot be read is never taken for a cold phone: nothing starts, and a running
  series stops.
- **Load goes to the graphics processors.** The points of load (`points.<name>.load`) fall
  on the best graphics backend of each engine, and nowhere else. A processor alone never
  receives a context above `series.processor_context_at_most`, whatever asks for it. One
  point takes the whole context that the model file declares (`whole_context`): the bench
  reads it in the header of the file, and no smaller one is measured in its place.
- **A refusal has its line.** An engine that does not set its context is refused on every
  point of load, and so is a point that the engine itself refuses, in its own words
  (`engines.<name>.options.refusals`, a pattern taken from a real refusal). A refusal that
  the bench makes before it launches anything is written once, however many times the campaign
  is launched again. One that the engine makes is a try, and a new launch tries again.
- **The cache is on the line.** An entry states the formats of its KV cache by backend
  (`engines.<name>.kv`), and each format is a series of its own. `asked_kv` holds the format
  stated, `kv` the one that the output proves (`options.kv_proof`), or `unconfirmed`. On the
  line of another engine, `ours` names our session at the same point and sizes, on the same
  model and in the same format, or says that there is none. An engine that runs in a page takes
  one format for now: a page receives no argument.
- **A gain is a pair planned in advance.** `pairs.<name>` holds two sides, a point and a
  leaf of the [tree of conjectures](../../conjectures/). The bench runs both sides in each
  of `gain.sessions` rounds and changes the one that starts. The `gain` column announces a
  gap only when every round is whole, the backends and the formats of cache are proved, the
  two sides had the same sizes, the gap keeps its sign and its median reaches `gain.gap`;
  otherwise it says `inconclusive` and everything that is missing. Rounds add up only when
  each side ran the same version, files and settings in all of them: after a change of the
  engine, the new rounds are another comparison, and the old lines keep theirs. One session
  announces nothing. A rate is never held against one of another launch directory: each line
  carries its `campaign`. Each side runs in its own process or page; leaf B3 of the tree also
  asks one worker for both, which the bench does not do.
- **Stated conditions.** A pass during which the screen locks or the charge is unplugged
  is discarded, with the cause. The browser in front is asked only of an engine that runs
  in the browser (`engines.<name>.browser`): a native engine has none.
- **Memory is noted, never a refusal.** Before each series on the phone the bench closes the
  background apps, except those of `devices.<name>.keep_apps`, and writes what is free before
  and after beside what the model and its cache need. Too little free does not hold a series
  back: the phone moves other apps to its swap when an engine asks for the room, and an engine
  that does not get it says so on its line.
- **A series has a time.** Its engine may run for `series.max_seconds`. Each pass spends
  its own time, and what is left is judged again after each pass: if the passes still to
  run, each as long as the last one, do not fit, the series is reduced once
  (`series.reduced_warmups`, `series.reduced_measures`), then abandoned if the reduced
  series does not fit either. A pass that reaches the maximum is stopped there.
- **One definition of the rate.** Decode rate = tokens produced after the first, divided
  by the time since the first. An engine that only prints its own figure keeps the name of
  its own definition in the table. Token times count only when there is one for each token
  produced, each a number that is not negative. One token gives no rate, whoever counts.
- **A pass that did other work is not a measure.** Wrong number of tokens read or
  produced, a reused prompt cache, speculative tokens: the pass is invalid, with the
  reason. Unreadable output, or a context other than the one asked: the series is
  `unmeasured`, and its raw output is kept.
- **The backend is the one that each pass proves.** A series is asked on `asked_backend`;
  the `backend` column holds what the output of its passes proves, pass by pass. A pass
  without that proof is `unconfirmed`, and the backend asked is never written in its place.
  A pass that fell on another backend ends the series: `unmeasured`, with both names.
- **Nothing is embellished.** Warm-ups and the first run after an install never count.
  The median covers every measure; an outlier stays in it and is named. With fewer valid
  measures than asked there is no median.
- **Every gap is on its line.** What a series did not hold of its point is written in the
  `gaps` column, each time as `what: asked X, obtained Y`: a prompt that the tool fills
  itself, a text that could not be cut to the length, a context fixed by the model file or
  that cannot be set, other counts of tokens, a phone outside the start rule, and a prompt
  other than the one the other series of the point received. A line without a gap held
  the point. Each line also gives the state of the sensors when its first pass started
  and when its last one ended, and whether its first token is `timed` or `computed`.
- **Threads are chosen by a trial.** `engines.threads` tries each number of
  `trial.threads` on every engine that takes one, keeps the fastest and, on a tie, the
  smallest, and records each trial, a refused number too. Launched again in the same
  directory with other numbers, it ranks them with those already timed there under the same
  configuration: same files, same settings, same device. The line of a series gives its
  number and where it comes from: that `trial`, or the `entry` of the engine.
- **A setup is held against what its publisher says.** `control.published` gives, by
  engine and device, the figure a publisher gives on a close chip. When the measure at
  `control.point` is further than `control.tolerance` from it, in either direction, every
  line of that engine on that device says `doubtful setup`; without a comparable figure
  it says `unverified`. The table that a launch writes and the one rebuilt from its sessions
  with the same `--campaign` and `--set` are the same file, byte for byte.

## Commands

```sh
cd research/hybrid/bench

# What a campaign would run, and the longest it may take. Nothing is launched.
python3 run.py --campaign engines/factice.json

# Rehearse the whole campaign: scripted phone, scripted engine, simulated time.
python3 run.py --campaign engines/factice.json --rehearse --out /tmp/rehearsal

# Change values for one launch.
python3 run.py --campaign engines/factice.json --rehearse --out /tmp/rehearsal \
  --set series.measures=3 --set points.long.input=768

# On the connected phone (the default device) or on the desk computer.
python3 run.py --campaign my-campaign.json --out /path/outside/git
python3 run.py --campaign my-campaign.json --out /path/outside/git --device pc

# Rebuild the table from the sessions, with optional label corrections.
python3 table.py /path/outside/git/sessions table.csv --corrections corrections.json
```

The other engines have their own campaign file. Their binaries, their models and the
record that proves them stay outside Git:

```sh
P=/path/outside/git/provenance.json
# Send to the phone what one series needs, and take it away afterwards.
python3 -m engines.install --campaign engines/concurrents.json --set provenance.record=$P \
  --only mnn-android --model bonsai-2-4b-mnn-tokforge            # add --remove to free the space
# The short trial of every engine of a device: prepared or not, and on which backend.
# With --only ENGINE that engine alone is tried, and the verdicts of the others stay.
python3 -m engines.trial --campaign engines/concurrents.json --set provenance.record=$P \
  --device pc --out /path/outside/git/trials
# The threads of each series, by a trial of each number proposed. A longer trial than
# the default one gives a steadier rate.
python3 -m engines.threads --campaign engines/concurrents.json --set provenance.record=$P \
  --set trial.input=128 --set trial.output=64 --device pc --out /path/outside/git/threads
# The table again, with each setup judged against the published figures of the campaign, as
# the launch wrote it. A figure given to the launch with --set is given here too.
python3 table.py /path/outside/git/sessions table.csv --campaign engines/concurrents.json
```

A pair is written in the campaign file before the launch. Both sides state the same format
of cache, and the same model or one that stands for it (`models.<name>.stands_for`):

```json
"pairs": {"our-4b-against-theirs": {"device": "pc", "point": "court-128", "leaf": "B3",
  "first":  {"engine": "ours", "backend": "webgpu", "model": "the-4b", "kv": "f32"},
  "second": {"engine": "theirs", "backend": "webgpu", "model": "the-4b", "kv": "f32"}}}
```

Relaunching the same command resumes the campaign: a series that already has a complete
session is not run again. A series is recognised by the fingerprint of its settings, the
version and the SHA-256 of each file of its engine and of its model, its browser version and
the identifiers of its prompt, so a changed series is run again and the old sessions stay
readable; `model_version` and `files_sha256` tell their lines apart in the table. The first run after an
install is a state of the device, not another series: it is discarded where the campaign
asks, and the series it completed is not run again. The public text is read
again by each campaign: another text at the same path makes other series. A session
recorded before the identifiers, or the hashes of the files, were part of the fingerprint is
not recognised: its series is measured again.

One bench holds a device at a time, whatever the output directories. The lock is a file
of the temporary directory of the machine, `tacosgpu-bench/lock-<device>.json`; a lock
left by a dead bench is taken over. A rehearsal holds the scripted phone, never the
device it stands for.

## Files

| File | Role |
| --- | --- |
| `bench.feature` | The scenarios, written before the code. They name settings, never values. |
| `campaign.json` | Default values and the bounds of every setting. |
| `campaign.py` | Reads the campaign, applies `--set`, lists the series. |
| `faults.py` | Every fault of a campaign, by the names of its settings. |
| `points.py` | Which series each point falls on: the graphics processors, the processor, the formats of cache. |
| `pairs.py` | The pairs planned in advance, their rounds, and what would keep them from comparing. |
| `thermal.py` | Guards: sensors, waits, stops, what disturbs a pass, memory. |
| `run.py` | Runs the series of a launch: what is done, what is refused, attempts, resume. |
| `attempts.py` | One session: its passes, its record, the sizes and the memory of its point. |
| `figures.py` | Rates and summaries of the passes, and what is public in them. |
| `prompts.py` | Cuts one public text to the length of each point, per vocabulary. |
| `table.py` | The table without private data, rebuilt from the sessions. |
| `compared.py` | What a line may be held against: our line in the same format, and the gain of a pair. |
| `page.html`, `page.mjs` | The browser side: runs one pass per order, reports token times. |
| `engines/` | One module per engine, plus the device, the leftovers, the local server and the plan of a series: its passes, the reduced series, the time left. |
| `engines/factice.*` | The scripted engine, phone and rehearsal campaign. |
| `engines/provenance.py` | Refuses a file that is not the one of the provenance record. |
| `engines/trial.py` | The short trial: `prepared` or not, and the backend the output proves. |
| `engines/threads.py` | The trial of each number of threads, and the number kept for a series. |
| `engines/conditions.py` | The gaps between a series and its point, read from its record. |
| `engines/gguf.py` | The context and the cache that a model file declares, from its header alone. |
| `engines/kv_format.py` | The format of the cache that an output proves. |
| `engines/control.py` | A setup judged against the figure its publisher gives. |
| `engines/install.py` | Sends proved files to the phone, checks them there, takes them away. |
| `engines/installed.py` | The list of what was installed, in the provenance record: the only things ever taken away. |
| `engines/native.py` | What native engines share: files on the device, guarded process, proof. |
| `engines/llama_cpp.py` | llama.cpp through its server: token identifiers in, each token timed. |
| `engines/litert_lm.py`, `litert_lm.cpp` | LiteRT-LM through the small launcher linked to its library. |
| `engines/mnn.py`, `executorch.py`, `mlx_lm.py` | MNN, ExecuTorch and MLX through their own bench tools. |
| `engines/tacosgpu.py` | Our engine through its command line: identifiers in, each token stamped on the device. |
| `engines/browser.py` | An engine in the browser: serves the page, opens it on the device, one order per pass. |
| `engines/tabs.py` | The tabs opened in the browser of the phone, and how the bench closes them. |
| `engines/tacosgpu_web.mjs` | The adapter of our engine for the page, through its public web module. |
| `engines/bitgpu_web.mjs`, `bitgpu_worker.mjs` | The adapter of the laboratory witness: the lab runner loads, BitGPU computes. |
| `engines/concurrents.json` | The campaign of the other engines: entries, models, ranks, proofs. |
| `engines/counted.py` | A vocabulary for tools that fill the prompt themselves: one position, one token. |
| `tests.py`, `engines/tests/` | One test per scenario. |

## Sessions and statuses

Each attempt of a series is one session: a record written when it starts and again when
it ends, the raw output of each pass beside it. Sessions belong outside Git. The table
keeps fingerprints and lengths, never a prompt, an answer, a path or a device number.

| Status | Meaning |
| --- | --- |
| `complete` | Every measure asked is valid: the series has a median. |
| `incomplete` | Passes were invalid or discarded: no median. Tried again. |
| `interrupted` | A declared stop, a blind sensor or a lost link during a pass. Tried again. |
| `abandoned` | The phone was not ready in time, the series cannot fit `series.max_seconds`, or a pass reached it. Not tried again. |
| `unmeasured` | The output of the engine cannot be trusted. |
| `refused` | Not measured: the engine does not take the point or refuses it in its own words, a sensor or a browser version is unreadable, a file is missing, or the other side of its pair was refused. Written once when nothing was launched. |
| `started` | The bench was cut during this session. The series starts again in a new one. |

A series is tried up to `series.attempts` times in one launch. A refusal before any
generation is not an attempt.

## The other engines

| Entry | Device and backends | How it is driven | What it cannot hold |
| --- | --- | --- | --- |
| `llama-cpp-*` | PC: CUDA, CPU, and the 27B on CUDA alone (`llama-cpp-pc-27b`). Phone: CPU, Vulkan | `llama-server`, one per series; prompt as token identifiers, cache off, each token timed on arrival | when the server holds tokens back until their text is whole, its own count and its own rate are kept, under the name of its definition |
| `litert-lm-*` | PC: GPU (WebGPU on Vulkan), CPU. Phone: GPU (OpenCL), CPU | `litert_lm.cpp`, linked to the published library; its benchmark mode reads and produces exactly the counts asked | prompt content is the library's; rate is the library's own, first token included; on the phone's GPU the 9B file keeps one small graph of ten nodes on the processor |
| `mnn-android` | Phone: OpenCL, CPU | `llm_bench -pg read,produced` | prompt is one repeated token; no context window to set; first token computed from the read rate |
| `executorch-android*` | Phone: CPU | `llama_main`, one warm-up and one generation per process | context fixed by the model file; prompt is one repeated word |
| `mlx-lm-pc` | PC: CUDA | `mlx_lm.benchmark` | prompt is random tokens; no context window to set; first token computed |

Each limit is written on the line of the series (its `version` column), never left
unsaid. MLX Swift is not measured here: it runs on Apple hardware only.

## Our engine, as it is today

| Entry | Device and backends | How it is driven | What it cannot hold |
| --- | --- | --- | --- |
| `tacosgpu-pc`, `tacosgpu-android` | PC and phone: CPU | the `tacosgpu` command, one process per pass; prompt as token identifiers, each token stamped by the shell of the device as the command reports it | the first token counts the load of the model; the 1.7B takes one to four threads; its context goes up to the length that its file declares (2,048 tokens before this branch) |
| `tacosgpu-pc-wgpu` | PC: a graphics card through Vulkan, without a browser | the same command, [built with a graphics card](../../../docs/NATIVE_CARD.md), one process per pass; identifiers and stamps as above. What the card held at the end of a text proves that it computed | the first token counts the load of the model; the tokens arrive by groups; 1.7B, 4B and 9B, under the 8-bit rule |
| `tacosgpu-web` | PC and phone, in the browser: WebGPU, WASM | the public web module behind `tacosgpu_web.mjs`; the page keeps the model for the series and times each token | the module takes text: the prompt is one word repeated, counted by the engine; it is created with the context of the point, up to the length that its file declares, and its line carries the context it took; in 32-bit WebAssembly its F32 rows stop at 9,359 tokens, and a longer point is refused by the memory; on WebGPU a card without room for the point refuses it with the reason, when the model opens or while it takes the text, and the tokens arrive by groups |

| `bitgpu-web` | PC and phone, in the browser: WebGPU | the laboratory witness on the 4B: the lab runner of `research/hybrid/` loads the file with our importer and checks the context applied, BitGPU computes in a worker; prompt as token identifiers | a witness, not an engine of the product; the tokens arrive by groups; it is asked for the context of the point and nothing smaller, and the memory that its entry gives it decides; its cache is F32 |

The lines of our engine follow the same rules as the others. They describe the engine
before the work of this branch, and nothing here is a gain.

**Provenance.** A series starts only when its engine and its model are in the record
named by `provenance.record`, with a version, a source and the SHA-256 of every file, and
when each file on disk has that hash. On the phone, `engines.install` hashes each file
again after the copy and writes a mark beside it; a file changed since is refused with its
name. It also lists each path with its mark in the record, under `installed`. `--remove`
deletes only what that list names and what the phone still shows as the bench left it, then
the folders left empty; it says what stays. An engine or a model without a list, installed
by an earlier version or by hand, is not removed: launch `engines.install` again without
`--remove`, which checks the files that are there and lists them, sending nothing twice.
A model converted by someone who is neither its publisher nor the engine's carries
`model converted by a third party (who)` up to the table.

**Trial.** `engines.trial` runs each series once at `trial.input` + `trial.output` tokens.
An engine is `prepared` only if it produced the count asked. The backend written is the
one its output proves, by the patterns of `engines.<name>.options.proofs`; the output of
another backend is a fallback and is refused; without proof the line says
`backend unconfirmed`. A trial proves its own pass, never the measures that follow: each of
them is held to its own output. In the browser, a page that says `fallback=...` is refused
whatever backend it names, and the scalar engine is the processor, like the SIMD one. A campaign refuses a series whose trial failed. A verdict, like a
number of threads, is kept with the version and the hashes of the files that it tried: for
other files, or without them as in the records of an earlier version, it is not used, and
the trial is to be made again. A trial launched again in its directory reads its complete
sessions back instead of running them. A graphics device
that opens proves nothing by itself: on the phone, LiteRT-LM's proof also asks that the
graph of the decoding be delegated whole, and llama.cpp's that every layer be offloaded.

**On the device.** Every native program runs under a guard that ends it when the bench
stops refreshing its heartbeat, so a lost cable or a thermal stop leaves nothing
computing. Its output file, its tunnel and its heartbeat are declared and removed.

**In the browser.** Nothing is installed: the page, the adapter, the files of the engine
and the model are served from this machine, on the loopback interface, under a secret
path. On the phone they come through an adb tunnel and the page opens in a tab of the
installed browser; the tab is recorded like a tunnel, and closed by the bench through the
debugging port of the browser, by its address. On the desk the browser is launched with a
profile of its own under the guard, and removed with it. A pass that must stop closes the
tab, or ends the browser, at once.

**Building the launcher.** `litert_lm.cpp` needs the C library of a LiteRT-LM release
(`engine.h` and `liblitert-lm.so`): `g++ -std=c++17 -O2 -I<include> litert_lm.cpp -o
litert_lm -L<lib> -llitert-lm`, or the same with the NDK's `aarch64-linux-android31-clang++
-static-libstdc++` for the phone. On the desk computer add `-Wl,-rpath,'$ORIGIN'`: the
library is found beside the launcher. The binary stays outside Git and goes in the record.

## Adding an engine

Write `engines/<name>.py` with three functions, then declare it in a campaign file. No
other file of the bench changes.

- `prepare(job, session)` returns `{"version": ..., "fresh_install": ...}`, with
  `**threads.told(job)` when the engine takes a number of threads. It must be cheap when
  nothing changed, and raise `engines.Unavailable` when a file is missing.
- `run(job, session)` returns a handle with `done()`, `stop()` and `output()`.
- `parse(raw, job)` returns the tokens read and produced, the context applied, what was
  reused, the `backend` that this output proves (`native.proved_backend`; nothing makes the
  pass `unconfirmed`), and either the time of each token, one for each token produced, or the engine's
  own rate with its definition. A first token that the tool computes instead of timing
  is returned with `first_token_computed`.

An entry declares what its engine cannot hold (`options.own_prompt`, `fixed_context`,
`dynamic_context`), and its program reads its threads with `threads.chosen(job)`.

An engine that starts something on the phone declares it with `session.created.add`, so
the bench removes it, and only it, when the campaign ends. A native engine is launched
through `engines.device.guarded`, which stops it on the phone if the link is lost.

## Checks

```sh
python3 research/hybrid/bench/tests.py     # the scenarios of bench.feature
python3 scripts/check_literals.py          # no number outside a named constant
bash research/hybrid/check.sh              # the lab, the page and the bench together
```

## Not done yet

- Our engine passed its short trial on the desk computer and on the phone (a OnePlus 15,
  2026-12-31): the command line on the processor, the web module on WebGPU and on WASM in
  the browser. The laboratory witness passed it on both, on WebGPU. On the phone the bench
  closed the tabs that it had opened.
- The other engines passed their short trial on the desk computer and on the phone (a
  OnePlus 15, 2026-12-31): fifteen series there, each on the backend asked. A trial is one
  short pass, never a measure.
- The campaign started on both devices on 2026-12-31 and the owner stopped it before its
  end: the context of our engine was written in its code, and he wants the GPU engines
  measured under a larger load. None of its records is in the repository, and nothing
  here is a result. The points were set again on 2027-01-01.
- Those trials, and the numbers of threads chosen with them, were kept without the hashes of
  the files: the bench does not use them any more, and they are to be made again. The files
  already on the phone have no list: launch `engines.install` once before any `--remove`.
- The native program on a graphics card passed its short trial on the desk computer on
  2027-01-01, on the 1.7B, the 4B and the 9B. It has no entry for the phone yet.
- A trial launched while a model is not on the phone writes `not prepared` over an earlier
  `prepared` verdict of that series: keep every model installed, or try it again.
- The campaign has its points of load, its rule for the cache and its rule for a gain, and
  no series has run under them. The pairs are to be written with the entries of our engine
  on the files that it will run on the graphics card.
- Our command line does not print the format of its cache: its lines say `unconfirmed`.
- The public text of the real campaign is not chosen. The other engines use the `counted`
  vocabulary, where only the length of the text matters; a comparison on the same model
  file should give both engines the same token identifiers, with a real vocabulary.
- `models.<name>.rank` is recorded but the table does not use it yet.
