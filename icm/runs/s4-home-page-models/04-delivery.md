# Models, figures and whole answers, delivery · 2027-01-01

Merged into `main` as `53e5d4c` on 2027-01-01, by
[#81](https://github.com/jeremienunez/tacosGPU/pull/81) from `feature/tg-010-site-models`. The
[hosted checks](https://github.com/jeremienunez/tacosGPU/actions/runs/53154811863) passed there,
and so did the workflow that puts the page online.

The hosted checks of `e6beed3`, the last commit before this record, had passed: the lint, the
plan of the graphics card, the tests on x86-64 and on ARM64, the oldest Rust, the WebAssembly
checks and tests, the build of the site and the check of the commits. Publishing and putting
online were skipped, as they are on a pull request.

What the branch changes for a visitor: the five files with what runs each one today, figures
read from the files, and answers that run to the end of the context. The
[limits](03-validation.md#limits) stand, except that the branch is now on GitHub. The new
triggers, for a record that changes alone, have not been seen at work: this pull request also
changes the page.

## For the owner

- A long answer that ends by itself stays beside the next question, which then has little room.
  Keeping it or dropping it is a choice of the page.
- The memory that the page lets the graphics card use, 384 MiB, is a setting of the page.

## Next

The chat takes the context of the open file, once the kernels hold it: the
[places that change](02-implementation.md#when-the-chat-takes-the-context-of-the-open-file) are
listed.
