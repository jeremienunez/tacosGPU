# What the executor of the engine gives, and where it parts from the CUDA runtime

Read on 1 January 2027 in Chrome 159.0.8154.112 on an NVIDIA GeForce RTX 5070 Ti
Laptop GPU. The executor is the WebGPU path of the engine, not the lab's witness,
which has [its own record](EXACTITUDE.md). It read the pinned PTQ1_0 files of the 4B
and of the 9B with a context of 512 tokens, activations rounded to 8 bits by groups of
32, and keys and values in 32-bit floats.

Each model played 56 rows, which are 49 distinct requests: the first request eight
times, as rows 0 to 7, then each other once. So row 11 is request 4, and row 38 is
request 31. An answer has at most 128 new tokens.

The measured code is commit `742d578` for the 9B and `ec77884` for the 4B. Between the
two, only tests change: the kernels and the executor are the same.

Nothing here is a speed. The requests, the answers and the raw records stay outside Git.

## What holds

| Check | 4B | 9B |
| --- | --- | --- |
| Rows equal to the CUDA runtime | 52 of 56 | 56 of 56 |

## Each first gap

A comparison stops at the first place where two answers differ. A token is given by its
number in the vocabulary of the model. The two candidates are the two best tokens of the
CUDA runtime at that place, and the margin is the gap between their log-probabilities. It
was asked by replaying the recorded answer up to that place. A gap is a near tie when both
choices are those two candidates and the margin is under `near_tie`, 0.05 in
[the settings](settings.json), written before this measure. Any other gap is to explain.

### 4B

| Row | Input tokens | First gap at | First candidate | Second candidate | Margin | CUDA took | The executor took |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 11 | 105 | 28 | 242020 | 24111 | 0.0850 | 242020 | 24111 |
| 12 | 38 | 49 | 9376 | 13 | 0.0226 | 9376 | 13 |
| 15 | 73 | 44 | 7044 | 4924 | 0.0055 | 4924 | 7044 |
| 38 | 61 | 0 | 16 | 18 | 0.0656 | 16 | 18 |

Rows 12 and 15 are near ties. Rows 11 and 38 are to explain.

- On row 11, a replay step by step, where the CUDA runtime writes its answer again token
  after token, gives a margin of 0.0721 at the same place. Both are over 0.05.
- On row 15, the token that the CUDA runtime recorded is the second candidate of the
  replay, and the executor took the first.

### 9B

No gap: the 56 rows are equal.

## The exact processor at the two gaps to explain

The processor path of the engine was given the same request and the recorded answer up to
the gap, under each of its two [activation rules](../../../docs/HYBRID.md#activation-rules).
Its margin is the one that it gives to the two candidates above.

### Processor path

| Row | Place | Rule | It took | Its margin |
| ---: | ---: | --- | ---: | ---: |
| 11 | 28 | int8 | 242020 | 0.0547 |
| 11 | 28 | float | 242020 | 0.0281 |
| 38 | 0 | int8 | 16 | 0.0299 |
| 38 | 0 | float | 16 | 0.0358 |

It takes the token of the CUDA runtime four times out of four.

## How to read it

**The 9B passes.** **The 4B fails**, by the rule that judged the witness: two gaps are over
0.05. The int8 rule alone does not make them, since the processor under that rule keeps the
token of the CUDA runtime at both places.

**How far the processor itself moves a margin** was measured after these gaps were seen. Over
the first 64 places of the answer of the 4B on row 11, the processor under int8 moves the
margins of the CUDA runtime by 0.036 in the middle and by 0.122 at most. These figures
describe one answer. They are no threshold, and no verdict reads them.

## What this does not show

- Why the executor parts on rows 11 and 38. No cause was isolated, and its own scores at
  these two places were not read. On row 38, the processor under int8 was run twice more with
  each product changed by its last bit at most: its margin of 0.0299 became 0.0141, then
  −0.0263, where it takes the token of the executor. Row 11 was not tried.
- The same rows played again, or in another browser, on another card or with another driver.
  The run recorded the browser and the maker of the card, not the driver.
- The commit of the processor path that gave the second opinion: it was not recorded.
- A long context. These rows end before 512 tokens.
- Any answer's quality. An equal row repeats the tokens of the reference, right or wrong.
