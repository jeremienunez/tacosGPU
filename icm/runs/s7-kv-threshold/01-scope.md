# TG-015 · The acceptable threshold of a KV cache

On `feature/tg-015-kv-threshold` from `6ac0dc3`. The owner, on 1 January 2027: test the
conjectures on the KV cache and set an acceptable threshold. The sixteen-bit cache of the
engine waits for the verdict.

## What is asked

[NFR-02](../../../docs/PO.md) gives two thresholds "inspired by BitGPU, to recalibrate per
model", and asks for tasks and lengths that nobody measured. This slice:

1. measures what the product already accepts: another processor, the 16-bit cache, the
   8-bit activations;
2. sets the threshold of a shorter cache from that, before any shorter cache runs;
3. judges eleven caches with it on the 1.7B and on the 2B, 4B and 9B, on texts of 8,192
   tokens and on 320 numbers to find again;
4. tries the retained one on 32,768 tokens.

The rule is [criteria.md](../../../research/kv-threshold/criteria.md). It is committed
before the measures, and it does not move after them.

## Conjectures

The leaves K1 to K8 of the [tree](../../../research/conjectures/tree.json) enter with this
scope, each with what it forbids and the sealed rule of its
[trial](../../../research/conjectures/trials/criteria.md). M1, M3 and M8 are read on the new
texts. M7 is judged by its own program, under a control that our machines can meet.

## Inputs

- The four pinned model files, which are not in Git, and the tokenizer of the reference runtime.
- The [edge study](../../../research/edge/criteria.md) and the
  [tiers probe](../../../research/horizonkv/criteria.md): their roundings and their records.
- The [hybrid page](../../../docs/HYBRID.md) and the records of the two small models.

## Expected

| Check | Expected |
| --- | --- |
| The pass on the card against the 64-bit records of the small hybrid models | Same choices, scores within the bound of 32 bits |
| The pass on the card against the record of the edge study, on its four texts | Mean losses within 5 % |
| The rule on tables made by hand | The verdict of each case, and a change made on purpose is seen |
| Eleven caches, four files | A verdict for each, and the counts behind it |

## Correction before the first run

Pull request [#82](https://github.com/jeremienunez/tacosGPU/pull/82) was inspected before any
condition ran on the texts of the study. On `correction/tg-015-kv-threshold/pr-82` from `17d7a85`:

| Found | Expected after the correction |
| --- | --- |
| The programs of the card do not compile: two names that the compiler of CUDA does not know | Every kernel compiles, and its checks run on the card |
| The page and the judge ask two different things of a cache when the 8-bit activations are under 98.5 % | One rule: their lower bound |
| The bounds are said to be wrong once in twenty. With ten texts it was up to once in five | Bounds further out, and a check that measures how often they are wrong |
| The second stage also judges the first 8,192 positions, and never gives a verdict | Each long text by itself, from 8,192 on, in its own table |
| A lost number refuses any cache when the reference finds fewer than 100 | As many as the activations lose are allowed |
| The control and the reading by pairs of texts have no program | `control.py` and `pairs.py` |
| The control would discard the recorded program itself, two times in five | A tolerance for each loss, set by how far that program moves from one machine to another |
| `kv4_g32` is said to be the 4-bit cache of llama.cpp | The page says what differs |

The corrected page was read a second time, from `7c1a643`, still before the first run:

| Found | Expected after the correction |
| --- | --- |
| A cache cheaper than the 8-bit activations is refused for its loss, where the product accepts the activations | The exception of rule 1 for the loss too, in each band and in both stages |
| With an exception, a cache could be proposed to everyone because the activations are worse | The verdict "unseen" asks 98.5 % and 0.002 themselves |
| A loss that is no number passes the control and the reading by pairs | It speaks against the condition |
| A band without a block is passed over | An error that names the band |
| Two forms of one cost, and no word on which of their losses decides | The highest of the eight bounds |
| The commands of the second stage do not run as they are written | They do |

The thresholds kept their values. The loss got the exception that the agreement had, and the
verdict "unseen" has none. What changed is listed in the
[rule](../../../research/kv-threshold/criteria.md#changed-before-the-first-run).

## Out of scope

- No line of the engine, of its settings or of the page changes here.
- No speed: a pass reads a whole text at once, which the engine does not do.
- No phone, no Intel card, no allocation of the engine: M9, M10 and M11 stay untested.
- Caches of 1 to 3 bits and calibrated keys: another session works on them, and this rule
  will judge them.

## Limits of the means

NumPy and CuPy, in an environment outside the repository. The hosted checks run neither:
like the edge study, this one is run by hand. The machine is shared: the passes go text by
text, under three minutes, after the other agents.
