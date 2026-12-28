# Single-worker policy comparison

[The driver](../../../research/prefill/profile/impact-trial.mjs)
builds the calibrated graph. A test-only copy keeps its measured
decision and adds a threshold override. Before each request the
driver selects null, the measured value, 1 or 481. The same branch
and pipelines are used for each policy. Assert calibration reuse,
buffer size, predicted shared positions, GPU counts, native output
digest and 128 IDs. Disconnect the page after the model is loaded.

[The schedule and reducer](../../../research/prefill/profile/impact.mjs)
exclude a first round and warm-up. Two Williams blocks rotate each
variant through all positions and balance ordered neighbors within
rounds. For each policy, compare against the original in that round.
Take the median of those differences for each session. Divide measured
probe plus optional pipeline time by positive median savings and round
up. If calibration uses zero shared steps or saves no time, the
break-even estimate stays absent.

[Node tests](../../../research/prefill/tests/impact.mjs) cover the
schedule, medians, rounding, fallback and bad records. Run
`node --test research/prefill/tests/impact.mjs`. Build the web
worker, set the [Intel environment](../s5-resident-decode/03-validation.md)
and `VENDOR=intel` with the pinned model and Playwright. Set
`SESSION` to 1, 2 and 3 sequentially and run
`xvfb-run -a node research/prefill/profile/impact-trial.mjs`.
This harness leaves the production graph and the default worker intact.

[The series check](../../../research/prefill/profile/impact-series.mjs)
matches the three browser launches, adapter metadata, and the nine
worker assets including the overridden graph. It retains all launches,
even when the selected policy matches another one. Equal counts imply
the same active positions because every policy selects a suffix.
[The reporter](../../../research/prefill/profile/report-impact.mjs)
writes the aggregate, per-session and paired statistics and per-request
rows to the ignored artifacts directory. Run it with Node after all
three sessions. The CI lab suite includes the six deterministic cases.
