# TG-010 · Put the page online with GitHub Pages

The owner merged the new page into `main` and asked for the workflow, with one
rule: we host nothing. Reviewed at `b219b07`, for US-08.
[W30](../../../features/site.feature) comes first, with its tests.

- A push to `main` that changes the page builds it, runs the Node tests and
  sends `artifacts/site` to GitHub Pages. Chrome still checks it in
  [Home page](../../../.github/workflows/site.yml).
- The folder holds no weights. The device downloads the model from Hugging Face.
- Only `main` deploys, and only the last job may write.
- Turning Pages on stays with the owner. Until then the workflow stays green,
  sends nothing and names the setting.

No change to the page or to the engine.
