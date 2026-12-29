# TG-010 · Try again after a stop, for PR #63

The [last run](../s4-home-page-acts/03-validation.md) showed that Try again
repeats a finished answer word for word. The owner chose to offer it after a
stop only. Reviewed at `c1b1746`, for US-08 and US-13.
[W29](../../../features/site.feature) is rewritten first, with its tests.

- A finished answer, cut at 128 tokens or not, offers Copy alone. The greedy
  sampler would give it back.
- A stopped answer offers Try again, and Copy when it has words. It is out of
  the context, so the question gets its whole answer.

No change to the engine. Nothing is deployed.
