# What the witness gives, and where it parts from the references

Read on 30 December 2026 in Chrome 159.0.8154.112 on an NVIDIA GeForce RTX 5070 Ti
Laptop GPU, driver 595.112.07, under Linux. The witness is the lab's WebGPU
prototype, run [as it came](origin.sha256). It read the pinned PTQ1_0 files of the
4B and of the 9B. Each model played the lab's 49 tokenized requests as 56 rows: the
first request eight times, then each other once, with at most 128 new tokens a row.

Nothing here is a speed. The requests, the tokens and the raw records stay outside
Git: [the base](base.json) keeps hashes, and this page keeps places and margins.

## What holds

| Check | 4B | 9B |
| --- | --- | --- |
| Two replays, the browser started again between them | same tokens on 56 of 56 rows | same tokens on 56 of 56 rows |
| The first request, played eight times | one answer | one answer |
| A control request alone, after a longer one, after a shorter one, after a cancelled one, then once more | same tokens each time, in both replays | same tokens each time, in both replays |
| The eight rows that the prototype gave on 29 December, before the import | found again | found again |
| Rows equal to the CUDA runtime | 51 of 56 | 55 of 56 |
| Rows equal to BitGPU, in the same browser version on the same card | 51 of 56 | 54 of 56 |

The control request has 60 input tokens, the longer one 195 and the shorter one 18.
The cancelled request was stopped 0.9 s after its start, and it did stop.

## Each first gap

A comparison stops at the first place where two answers differ. The margin is the
gap between the log-probabilities of the two best candidates of the CUDA runtime at
that place, asked outside any timing for the request followed by the shared prefix.
Asked three times, it gave the same margins. A gap is a near tie when both choices
are those two candidates and the margin is under `near_tie`, 0.05 in
[the settings](settings.json). Anything else is to explain.

The last two columns are a second opinion: the processor path of this repository's
engine (`tacosgpu --model`), given the same request up to the gap, under each of its
two [activation rules](../../../docs/HYBRID.md#activation-rules).

### 4B

| Row | Against | Input tokens | First gap at | What parts | Margin | Best candidate is the choice of | Class | Engine, `float` | Engine, `int8` |
| ---: | --- | ---: | ---: | --- | ---: | --- | --- | --- | --- |
| 11 | CUDA | 105 | 25 | two tokens | 0.0393 | the witness | near tie | as the witness | left the shared prefix earlier, at 23 |
| 13 | CUDA | 72 | 22 | two tokens | 0.0901 | the reference | **to explain** | as the reference | as the reference |
| 15 | CUDA | 73 | 61 | two tokens | 0.0630 | the reference | **to explain** | as the reference | left the shared prefix earlier, at 44 |
| 39 | CUDA | 61 | 2 | the reference ends, the witness goes on | 0.1062 | the reference | **to explain** | as the reference | as the reference |
| 42 | CUDA | 35 | 0 | two tokens | 0.0630 | the reference | **to explain** | as the reference | as the reference |
| 11 | BitGPU | 105 | 25 | two tokens | 0.0393 | the witness | near tie | as the witness | left the shared prefix earlier, at 23 |
| 12 | BitGPU | 38 | 49 | two tokens | 0.0226 | the witness | near tie | as the witness | as the witness |
| 15 | BitGPU | 73 | 44 | two tokens | 0.0055 | the reference | near tie | as the witness | as the reference |
| 39 | BitGPU | 61 | 2 | the reference ends, the witness goes on | 0.1062 | the reference | **to explain** | as the reference | as the reference |
| 42 | BitGPU | 35 | 0 | two tokens | 0.0630 | the reference | **to explain** | as the reference | as the reference |

### 9B

| Row | Against | Input tokens | First gap at | What parts | Margin | Best candidate is the choice of | Class | Engine, `float` | Engine, `int8` |
| ---: | --- | ---: | ---: | --- | ---: | --- | --- | --- | --- |
| 11 | CUDA | 105 | 2 | two tokens | 0.0143 | the witness | near tie | as the witness | as the reference |
| 8 | BitGPU | 60 | 82 | two tokens | 0.0092 | the witness | near tie | as the witness | as the reference |
| 12 | BitGPU | 38 | 19 | two tokens | 0.0493 | the witness | near tie | as the witness | as the reference |

## How to read it

**The 9B passes its control.** It has one gap against the CUDA runtime and two
against BitGPU, all near ties. At each, the witness takes the best candidate of the
CUDA runtime.

**The 4B fails its control.** Four of its five gaps against the CUDA runtime are to
explain: rows 13, 15, 39 and 42, with margins from 0.063 to 0.106. On row 42 the
first token itself differs; on row 39 the witness goes on where the reference ends.
At each of the four, the witness takes the second candidate of the CUDA runtime,
and the engine's processor path takes the first, under the `float` rule and, where
it had followed the shared prefix, under the `int8` rule too. Against BitGPU, rows
39 and 42 are to explain the same way; on row 13 BitGPU makes the witness's choice.

On the six near ties of both models, the engine's `float` rule makes the witness's
choice every time. Its `int8` rule makes the reference's choice four times and the
witness's once, and once it had left the shared prefix earlier.

So the witness is held to **its own tokens**, by hash, and it repeats them exactly.
It is not an arbiter of exactness for the 4B. A GPU path of the engine is to be
compared with the engine's own processor path first; where it then parts from the
witness on one of the four rows above, the witness is the one to doubt.

## What this does not show

- Why the witness parts on those four rows. Its kernels round activations to 8 bits
  by groups of 32, yet on the near ties it chooses as the engine's `float` rule
  does, not as its `int8` rule. No cause was isolated.
- The witness's own margin at a gap. It returns tokens and no score, so every margin
  here is the CUDA runtime's.
- Another browser, card or driver. A replay elsewhere is first a new replay of the
  witness: [the control](control.py) names the change before any gap.
- The 2B and the 27B. The lab's requests were replayed for the 4B and the 9B only.
- Any answer's quality. A row equal to a reference repeats that reference's tokens,
  right or wrong.
