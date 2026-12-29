# Page online checks · 2026-12-30

[Run 52634009792](https://github.com/jeremienunez/tacosGPU/actions/runs/52634009792)
of the workflow passed at `f0bacd4`, from the pull request, on Linux x86-64.
[Home page](https://github.com/jeremienunez/tacosGPU/actions/runs/52634009717)
passed on the same commit in Chrome with the real model.

| W30 | Result |
| --- | --- |
| Folder | 24 Node tests passed. No GGUF, under 2 MiB, model address at huggingface.co |
| Handed over | `github-pages.zip`, 300,959 bytes. The build job took 16 seconds |
| From a pull request | The deploy job was skipped |
| Pages off | GitHub answered so, the run stayed green and named the setting |
| Altered workflow | Refused five times: without the branch, without the setting, with more rights, with another folder, without the tests |

That run warned about Node 20 in the first version of the Pages actions. They
are now at v5, the Node 24 releases.

## Limits

- The deploy job has never run. Its first run needs `main` and Pages turned on.
- Nobody has opened the page at its public address. The licences have no file
  extension there, so a browser may download them instead of showing them.
