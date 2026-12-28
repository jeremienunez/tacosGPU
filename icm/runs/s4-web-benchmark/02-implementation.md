# Single-request measurements

- [Measurements](../../../web/standalone/measurements.mjs) derive rates from
  page timestamps. Exports use a fixed list of fields, including hashes,
  actual fallback and activation type. The build obtains the model hash
  from the pinned manifest and hashes the embedded worker. It accepts a
  full optional Git SHA and needs no Git executable.
- [Page](../../../web/standalone/page.mjs) records at most 128 arrival
  times. It groups DOM writes by animation frame and flushes the final
  response even if the frame has yet to run. [Report](../../../web/standalone/report.mjs)
  plots cumulative rates at batch boundaries and on the last delivery.
  Downloads use temporary local Blob URLs. Retries clear the previous
  callbacks, an invalid request or abort cannot export a partial response.
- [Clock and export tests](../../../web/tests/measurements.mjs) cover
  early EOS, one token, tied timestamps, grouped callbacks, partial
  batches, full context, missing peaks and the export boundary. They
  join the existing npm test job. The [file URL test](../../../web/tests/standalone-browser.mjs)
  checks real downloads, offline use, replay, width, abort and restart.
- Run the [ICM baseline](../../03_validation/CONTEXT.md), then the
  [standalone builds](../../../docs/WEB.md#build-the-offline-page) and
  browser tests. No changes to the hosted API, inference or Rust scenarios.
