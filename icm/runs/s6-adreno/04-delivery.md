# Adreno experiment · local delivery

Branch `feature/tg-012-adreno-validation` starts at `6a321d6`. The
optional lab setting is in `a261019`. See [the review and build](../../../research/prefill/ADRENO.fr.md),
[measurements](../../../research/prefill/oneplus.csv) and [evidence](03-validation.md).
Three research passes covered low-bit kernels, attention and PubMed
mobile measurements. Direct measurements and transfer hypotheses are
separate. No remote publication, release gate or automatic device rule.

The standalone experimental page, interactive comparison, sensor data
and full precision exports remain local artifacts. The phone used Chrome
with the same worker on a temporary USB loopback route. No phone-wide
settings were changed.

Next compare logits and top-two margins on varied prompts, then isolate
the fusion of attention output with INT8 packing using the same two
adapters on desktop and a separate controlled mobile comparison. Test
longer thermal behavior independently of these short trials.
