# TG-010 · Correct the records and layout of the home page for PR #63

The owner asked that [#63](https://github.com/jeremienunez/tacosGPU/pull/63)
follow the project's structure, scenarios and records closely. Reviewed at
`7d03fe1` against [CONTRIBUTING](../../../CONTRIBUTING.md) and the
[engineering rules](../../_shared/engineering.md), for US-08, US-10 and US-13.

- **Scenario ID.** The message records used W07, which
  [gpu.feature](../../../features/gpu.feature) already owns. Use W09.
- **Scenarios.** The page had tests but no Gherkin. Write W10 to W17 in
  [site.feature](../../../features/site.feature) and name the web tests after
  them. The registry maps `@implemented` to Rust tests only, so they stay
  `@planned` there, with their real results in the
  [table](../../../docs/BDD.md).
- **Layout.** The page kept 20 files in one folder. Group them by subject and
  list them in each entry file. No file above 200 lines.
- **Boundary.** The page repeated the engine's vector probe. Validate the
  engine's own module instead, and hold the page to the public API by test.
- **Records.** The [first run](../s4-home-page/03-validation.md) named two of
  its failures without linking them. Link each one.

No change to generation, resource bounds, texts or appearance. The registry
rule itself stays as written. Target the feature branch only.
