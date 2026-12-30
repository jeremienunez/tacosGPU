# Comparative bench

One bench measures every engine under the same conditions: same prompts, same points,
same phone rule, same definition of the decode rate. Nothing is measured here yet: this
directory holds the bench itself, a scripted engine and a scripted phone to rehearse it.
The engine modules of TacosGPU and of the other runtimes come next.

## The rules it applies

- **Every value is a setting.** `campaign.json` holds the defaults and the bounds of each
  setting. A campaign file or `--set name=value` changes a value for one launch; the file
  of defaults is never rewritten. A wrong name, type or bound refuses the campaign before
  anything is launched, and names each key at fault.
- **Real conditions on the phone.** The bench never stops a series because the phone is
  warm or throttled: it records the temperature and the Android thermal status of each
  pass, and marks a throttled pass. It stops only on the declared stops (`thermal.stop`).
  Before each pass it waits until the phone is ready (`thermal.start`, `thermal.pass`), and
  gives up after `thermal.wait_seconds`. A sensor that cannot be read is never taken for a
  cold phone: nothing starts, and a running series stops.
- **Stated conditions.** A pass during which the screen locks or the charge is unplugged
  is discarded, with the cause. The browser in front is asked only of an engine that runs
  in the browser (`engines.<name>.browser`): a native engine has none.
- **Memory first.** Before each series the bench closes the background apps, except those
  of `devices.<name>.keep_apps`, and refuses the series if the model still does not fit.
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
- **Nothing is embellished.** Warm-ups and the first run after an install never count.
  The median covers every measure; an outlier stays in it and is named. With fewer valid
  measures than asked there is no median.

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

Relaunching the same command resumes the campaign: a series that already has a complete
session is not run again. A series is recognised by the fingerprint of its settings, its
model, its engine version, its browser version and the identifiers of its prompt, so a
changed series is run again and the old sessions stay readable. The public text is read
again by each campaign: another text at the same path makes other series. A session
recorded before the identifiers were part of the fingerprint is not recognised: its
series is measured again.

One bench holds a device at a time, whatever the output directories. The lock is a file
of the temporary directory of the machine, `tacosgpu-bench/lock-<device>.json`; a lock
left by a dead bench is taken over. A rehearsal holds the scripted phone, never the
device it stands for.

## Files

| File | Role |
| --- | --- |
| `bench.feature` | The scenarios, written before the code. They name settings, never values. |
| `campaign.json` | Default values and the bounds of every setting. |
| `campaign.py` | Reads the campaign, applies `--set`, refuses faults, lists the series. |
| `thermal.py` | Guards: sensors, waits, stops, what disturbs a pass, memory. |
| `run.py` | Runs the series: sessions, passes, attempts, resume. |
| `prompts.py` | Cuts one public text to the length of each point, per vocabulary. |
| `table.py` | Rates, summaries, and the table without private data. |
| `page.html`, `page.mjs` | The browser side: runs one pass per order, reports token times. |
| `engines/` | One module per engine, plus the device, the leftovers, the local server and the plan of a series: its passes, the reduced series, the time left. |
| `engines/factice.*` | The scripted engine, phone and rehearsal campaign. |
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
| `refused` | Not launched: memory, an unreadable sensor or browser version, a missing file. |
| `started` | The bench was cut during this session. The series starts again in a new one. |

A series is tried up to `series.attempts` times in one launch. A refusal before any
generation is not an attempt.

## Adding an engine

Write `engines/<name>.py` with three functions, then declare it in a campaign file. No
other file of the bench changes.

- `prepare(job, session)` returns `{"version": ..., "fresh_install": ...}`. It must be
  cheap when nothing changed, and raise `engines.Unavailable` when a file is missing.
- `run(job, session)` returns a handle with `done()`, `stop()` and `output()`.
- `parse(raw, job)` returns the tokens read and produced, the context applied, what was
  reused, and either the time of each token, one for each token produced, or the engine's
  own rate with its definition.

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

- No real engine module: the adapters of TacosGPU, of the lab loader and of the other
  runtimes are the next steps.
- `engines/device.py` talks to the phone through `adb`. Its guards are tested with the
  scripted phone; the `adb` commands themselves have not run on the OnePlus yet.
- The public text of the real campaign is not chosen. The rehearsal cuts this directory's
  own `bench.feature`.
