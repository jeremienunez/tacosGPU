# Tree of conjectures

## What this folder is

This folder holds a tree of conjectures about the engine. Each conjecture is a sentence that recorded measurements could contradict. Programs try to refute each leaf on the data the repository already holds. Trials measure what the record could not decide, each with a rule written before the measurement. A passage search links each conjecture to the pages that speak of it. Results are in [RESULTS.fr.md](RESULTS.fr.md) (French, written) and [ARBRE.fr.md](ARBRE.fr.md) (French, computed).

## Run it

Every command runs from the repository root, with Python 3. The verdicts and the check use the standard library only; the passage search needs numpy, and `embed.py` also needs requests.

```
python3 research/conjectures/falsify.py
```
Writes verdicts.csv and ARBRE.fr.md.

```
python3 research/conjectures/falsify.py --check
```
Fails when either file is out of date.

```
python3 scripts/check_conjectures.py
```
The check of the repository, run by the hosted checks and by the validation stage. It fails, with one line that names the leaf, the file or the scenario, when a file that the tree reads changed and the verdicts were not computed again, when the root is refuted, when the sentence of a parent was not read again after a child that weighs nothing was contradicted, when a leaf names a scenario that `features/` does not hold, when [the matrix](../../docs/BDD.md) gives as passed a scenario while a leaf that weighs on it does not stand, or when the rule of a trial changed after it was recorded. A contested or untested leaf fails nothing. Its behavior is stated by [ten scenarios](../../features/conjectures.feature).

```
for test in research/conjectures/tests/test_*.py; do python3 "$test"; done
```
Runs the tests.

```
python3 research/conjectures/trials/crossover.py
```
On an idle machine: compiles the program of the edge study with seven other shapes, runs it three times and writes crossover.csv next to the program.

```
python3 research/conjectures/trials/floors.py
```
On an idle machine: runs the three Magnitude commands and writes floors.csv next to the program.

After a trial run, run falsify.py again. falsify.py reads no model and measures nothing. The trials compile Rust with rustc and need no model.

```
python3 research/conjectures/embed.py --dry-run
```
Counts what a run would send and sends nothing.

```
VOYAGE_API_KEY=... python3 research/conjectures/embed.py
```
Computes the missing vectors and keeps them under `artifacts/conjectures/vectors/`, outside Git. The key is read from the environment and written nowhere.

```
python3 research/conjectures/neighbours.py
```
Writes links.csv, coverage.csv and tensions.csv.

Only embed.py calls the network.

## How a conjecture is written

| key | what the code does with it |
| --- | --- |
| id | names the node; tree.py refuses two nodes with the same id. |
| parent | id of the parent; null for the root; the parent must exist and must not be a leaf. |
| kind | all, any or leaf; a leaf is tested on the record. |
| statement | the sentence of the conjecture; required on every node. |
| forbids | what the leaf says the record could show against it; required for a leaf. |
| threshold | the bound of the test and where it comes from: a requirement of the product page, a rule written before the measurement, or a value set after seeing the data, which the text then says. |
| check | name of the test in checks.REGISTRY that falsify.py runs; a leaf must have check or next_test. |
| next_test | names a test to run; falsify.py runs only check, so a leaf with only next_test is untested. |
| evidence | on a leaf: the nature of its proof, which sets how often the record must contradict it. See the next section. |
| needs | on a leaf with a check: what the test must read before it may stand, as blocks of labels and values such as `{"device": ["nvidia"], "session": ["1", "2", "3"]}`; every combination of a block must be read, and `"1..9"` is a range. The values come from the statement and from the record, never from a round number. |
| lesson | for a conjecture that was refuted or set aside: what is no longer believed and what takes its place; shown under the node in ARBRE.fr.md. |
| bears | default true; false means shown and tested but weighing nothing on the parent; a parent needs at least one bearing child. |
| revised_by | id of the conjecture that took its place; tree.py checks that it exists. |
| reviewed | on a parent: the reading of its sentence after a child was contradicted without weighing on it. `against` names those children, `why` says what the reading concluded, `before` keeps the former sentence when it was corrected, `sha256` is the digest that review.py prints. |
| scenario | optional, on a leaf: the scenarios whose measured target it decides, as whole tags such as `bdd_w03`. A leaf `W3` and a scenario `W03` look alike, so the short name is refused. |
| rule | on a trial leaf: the name of the trial and the SHA-256 of its section of trials/criteria.md, which `python3 research/conjectures/gate.py <trial>` prints. |

## How a verdict is reached

A test decides no status. It returns its readings, each with its labels and whether it holds what the conjecture forbids, and [evidence.py](evidence.py) gives the verdict.

| status | what it means |
| --- | --- |
| refuted | the record holds what the conjecture forbids, as often as its evidence asks. |
| contested | the record holds it, and its evidence is too weak to refute. |
| standing | the data cover everything in `needs`, could have refuted it and did not. |
| untested | nothing recorded contradicts it, and something in `needs` is missing. The reading names what is missing. |

| evidence | what refutes | what only contests |
| --- | --- | --- |
| `exact`: a digest, a count, equal tokens | one contradiction | |
| `independent`: a measure repeated in separate observations | two observations | one, however many repeats it holds |
| `repeats`: every reading comes from one session | nothing | any contradiction |
| `unpaired`: two sides measured apart | nothing | any contradiction |
| `rule`: a trial with a rule written before the measure | what the rule says, in `refutes` | less than that |

An observation is a pair (device, session). A session is what the record counts as one: a launch of the browser, a campaign on the phone, a request, a text. Under `independent`, `by` counts by other labels and `within` asks for the two observations inside one group, such as one device.

`support` says what carries the verdict: `one observation`, `replicated` (several), or `independent devices`. It is counted on the readings that contradict the leaf when there are some, and on all of them otherwise. It changes no status.

An error shared by both sides of a comparison would hide in an equality between them, so a test compares each side to an outside reference: the native tokens, the token of the probe, the number of rounds.

A parent takes its status from its children with bears true. For all, tree.carry takes the first status in refuted, contested, untested, standing. For any, it takes the first in standing, untested, contested, refuted. A child with bears false is shown and tested but weighs nothing on its parent.

When a child that weighs nothing is refuted or contested, its parent cannot stand until its own sentence is read again: tree.settle holds it at contested, and the check fails. The digest covers the parent's sentence, the reviewed children's sentences and verdicts, and the reported observation, counts and support of each reviewed leaf. A fifth gap on the 4B therefore calls for a new reading of X3 even if X3a stays refuted. Run `python3 research/conjectures/review.py X3` to see the figures before deciding whether the wording still holds. A corrected sentence asks the same of the parent above.

### Before a comparison

- X1 counts a run only with a 64-digit hexadecimal output digest. A blank leaves a hole in the coverage. A malformed digest stops the check.
- The paired series of `research/prefill/decode.csv` and `research/prefill/oneplus.csv` require measured rounds 5 through 9 exactly once on each side. Missing rounds exclude that series. For W3, its campaign cannot supply a median. A duplicate, unexpected round or nonpositive rate stops the check. A new measurement protocol must specify its own rounds.
- M4 compares each protection with the unprotected KV baseline on the same texts. X3b also accepts a complete record with zero CUDA gaps.

## Add a conjecture

1. Write the node in tree.json and say what it forbids.
2. Write its test in the file of its branch under checks/, with the @check decorator. Read data only through records.py, return `found(readings, text, *files)` and name every file that the test reads.
3. Declare its `evidence` and its `needs`. Each reading of the check must fill a cell of `needs`, so that none disappears unseen; a test holds this.
4. Add its entry in [tests/mutated_records.py](tests/mutated_records.py): a changed copy of the data that must turn it red, or must heal it when the record already contradicts it.
5. If it decides a scenario that states a measured target, name the scenario in `scenario` and cite the leaf in the row of the matrix.
6. Run falsify.py.

When a conjecture is refuted: set it aside with its lesson, then run `python3 research/conjectures/review.py <parent>`. It prints the sentence of the parent, those of the children to read it against, and the digest. Correct the sentence, or say in `why` that it still holds, and run it again after a correction: the digest follows the new sentence. Nothing is deleted.

tree.py rejects a leaf with no forbids or no evidence, a leaf with neither check nor next_test, and a check without needs. falsify.py fails if a leaf names a test nobody wrote, if a test is named by no node, or if a test is used twice.

## Add a trial

1. Write the rule in trials/criteria.md before any run: what is measured, what contradicts the conjecture, what discards a session.
2. Write the program under trials/.
3. Write its test in checks/trials.py. It answers untested as long as the samples are absent.
4. Record the rule in the leaf, before any run: `python3 research/conjectures/gate.py <trial>` prints its digest. When the rule sets its own count, the evidence of the leaf is of kind `rule`, with that count in `refutes`.

Never change the rule after a run. A rule that turns out badly chosen is replaced by a new trial under a new name, and the page keeps both. A refuted conjecture is set aside (`bears: false`) with its lesson, and `revised_by` names the conjecture that takes its place, which starts untested.

## Files

| file | role |
| --- | --- |
| [tree.json](tree.json) | the conjecture nodes read by tree.py. |
| [tree.py](tree.py) | reads the tree, checks its shape and carries verdicts to the root. |
| [evidence.py](evidence.py) | gives the verdict of a leaf from its readings, its kind of evidence and what it needs. |
| [review.py](review.py) | says which parents must be read again, and prints the digest of a reading. |
| [records.py](records.py) | reads rows, documents, digests and medians from the repository. |
| [render.py](render.py) | writes verdicts.csv and ARBRE.fr.md for falsify.py. |
| [falsify.py](falsify.py) | tries to refute each conjecture on recorded data and writes the two files. |
| [verdicts.csv](verdicts.csv) | one row per node in tree order, with status, kind of evidence, readings, readings against, support, observed, threshold, check and files. |
| [ARBRE.fr.md](ARBRE.fr.md) | computed tree with verdicts; each leaf shows what it forbids and what was read. |
| [RESULTS.fr.md](RESULTS.fr.md) | French page of results, as of 31 December 2026: it is written by hand and does not follow later verdicts. |
| [gate.py](gate.py) | every reason for which the check of the repository fails; prints the digest of a trial rule. |
| [check_conjectures.py](../../scripts/check_conjectures.py) | the entry of the check, with [its tests](../../scripts/tests/test_conjectures.py). |
| [checks/__init__.py](checks/__init__.py) | test registry and the @check decorator; imports the branch files. |
| [checks/exactness.py](checks/exactness.py) | tests that tokens match the references. |
| [checks/witness.py](checks/witness.py) | tests the WebGPU witness of the 4B and the 9B, read in the tables of its page. |
| [checks/executor.py](checks/executor.py) | tests the WebGPU executor of the engine on the 4B and the 9B, read in the tables of its page. |
| [checks/paired.py](checks/paired.py) | the paired series against BitGPU that the browser tests share. |
| [checks/browser_speed.py](checks/browser_speed.py) | tests WebGPU against BitGPU. |
| [checks/browser_levers.py](checks/browser_levers.py) | tests KV sharing, calibration and fused passes. |
| [checks/native.py](checks/native.py) | tests processor kernels: the edge study and the floors of the desk computer. |
| [checks/phone.py](checks/phone.py) | tests native kernels measured on the phone, read in the tables of their validation records. |
| [checks/memory.py](checks/memory.py) | tests KV cache, byte counts and the places that follow a text. |
| [checks/hybrid.py](checks/hybrid.py) | tests 4B, 9B and 27B on the phone and the desktop. |
| [checks/method.py](checks/method.py) | tests what every comparison takes for granted. |
| [checks/trials.py](checks/trials.py) | tests the two desk-computer trials; answers untested while samples are absent. |
| [trials/criteria.md](trials/criteria.md) | decision rules of the trials, written before each run. |
| [trials/crossover.py](trials/crossover.py) | runs the crossover trial on the desk computer and records its samples. |
| [trials/crossover.csv](trials/crossover.csv) | samples of the crossover trial. |
| [trials/floors.py](trials/floors.py) | runs the three Magnitude commands and keeps their outputs in one table. |
| [trials/floors.csv](trials/floors.csv) | samples of the floors trial. |
| [trials/floors-discarded.csv](trials/floors-discarded.csv) | a first session of that trial, discarded by its rule because other commands ran during it; kept so that the discard can be checked. |
| [cutting.py](cutting.py) | cuts Markdown pages into passages for the passage search. |
| [corpus.py](corpus.py) | lists Markdown pages and reads their passages. |
| [batching.py](batching.py) | splits texts into parts and batches for embedding requests. |
| [embed.py](embed.py) | embeds passages and conjectures with Voyage contextual embeddings and caches the vectors. |
| [neighbours.py](neighbours.py) | builds tables from passage and conjecture vectors. |
| [links.csv](links.csv) | closest passages for each leaf, written by neighbours.py. |
| [coverage.csv](coverage.csv) | the passages that report measurements (a unit and two decimal numbers) and lie farthest from every leaf: what the tree may not cover. |
| [tensions.csv](tensions.csv) | close measured passages of two different pages that share a figure and each hold figures the other lacks: one measurement restated twice, to compare by eye. |
| [tests/](tests/) | test files run by the test command. [test_mutations.py](tests/test_mutations.py) runs every check on contradicting, emptied and partial data. |

## Limits

The suite of mutations leaves out one leaf, M8: the record holds synthetic values only, and none of them can contradict a claim about the model. A review records that a person or an agent read the sentence again; no program can tell whether the reading was right. Verdicts are only as good as the recorded data and as the thresholds. A threshold marked "posé ici, après les données" was set after seeing the data. The trials ran on one desk computer and say nothing about ARM, the phone or a browser. The vectors come from an outside service and stay out of Git, so links.csv, coverage.csv and tensions.csv can be rebuilt only with the same vectors. Passages are stripped of links, e-mail addresses, home paths and the words of a private list (`artifacts/conjectures/private-words.txt`, outside Git) before they are sent. The three tables only say where to look: no verdict reads them.
