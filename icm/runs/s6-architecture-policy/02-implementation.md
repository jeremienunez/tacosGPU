# Fixed architecture policy · implementation

At `520bf50` the [builder](../../../research/prefill/build.mjs) adds
`SHARE_KV=architecture`. The [family predicate](../../../research/prefill/architecture.mjs)
runs during graph setup. It requires `isFallbackAdapter === false`
and an exact pair of WebGPU identifiers. Intel `xe-lpg` and Qualcomm
`adreno-8xx` reuse the [optional pipeline](../../../research/prefill/adaptive.mjs)
for every scored step. Matching does not consult the model name,
an exact GPU SKU, user text, a cache of prior runs or timing probes.
An Adreno family label is broader than an Adreno 840v2 result.

The original pipeline always exists. If optional creation rejects or
its validation scope reports an error, the worker continues on the
original GPU kernel. Required graph failures propagate. Scored steps
record `attentionMode` (`architecture`, `original` or `unavailable`),
`extraPipelineMs` and `sharedSteps`. The counter describes scheduled
predictions, which may exceed delivered tokens on early EOS. Prefill
and F32 remain unchanged. The separate four-lane projection profile
is never inferred by this rule.

Build after `scripts/build_web.sh`. Local model-free checks used the
prior web artifacts and Node 24.15.0.

```sh
SHARE_KV=architecture node research/prefill/build.mjs artifacts/architecture
PREFILL_PROFILE=four SHARE_KV=architecture node research/prefill/build.mjs artifacts/phone-architecture
node --test research/prefill/tests/architecture.mjs
```

[Graph tests](../../../research/prefill/tests/architecture.mjs) cover
the 28 first passes at lengths 1 through 511 on simulated Intel and
Qualcomm devices, both projection profiles, repeated requests,
skipped compilation, failure paths and incompatible settings.
The [CI workflow](../../../.github/workflows/ci.yml) runs them.
A baseline build first rejected the new flag. After implementation,
`diff -qr` between worker directories generated before and after the
change was empty for `0`, `1`, `auto` and `calibrate`.

At `17d4227` the [optional report](../../../web/standalone/attention.mjs)
and [browser assertions](../../../web/tests/standalone-browser.mjs)
recognize the new mode. A [note regression test](../../../web/tests/measurements.mjs)
initially exposed an incorrect fallback message. It now covers the
paired count and generic original-path note. Both optional pages
built successfully using `ADAPTIVE_DEMO=1 node web/standalone/build.mjs`
with the input worker directory and output HTML path as arguments.
No physical adapter execution is claimed at this stage.
