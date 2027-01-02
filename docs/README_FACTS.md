# How the README follows the repository

Each figure of the [README](../README.md) has one source in the repository. When the
source changes, the pull request that changes it updates the README too, with one
command. CI refuses the pull request until then. Nothing commits to main, and no
service or model writes a word of it.

```sh
python3 scripts/readme_facts.py          # check, as CI does
python3 scripts/readme_facts.py --write  # write the figures of the sources
```

## What updates how

| In the README | Source | How it follows |
| --- | --- | --- |
| Progress bar, estimated time | [TODO](../TODO.md) and its history | Published on each push to main and every hour, see [the progress bar](ROADMAP_STATUS.md) |
| Core correctness badge | CI on main | Live, drawn by GitHub |
| Figures between markers | [facts.py](../scripts/readme/facts.py) names the file of each | `--write`, CI refuses a difference |
| Minimum Rust, its badge, headings and the links to them | [Cargo.toml](../Cargo.toml) | `--write`, without a marker |
| Models that run on the page, and those that wait | [models.mjs](../web/site/models.mjs) | `--write`, CI refuses a difference |
| Models that run today, with their files and contexts | [admitted.rs](../crates/tacosgpu-cli/src/admitted.rs) and the [records](../fixtures/hybrid/README.md) | `--write`. CI refuses a missing model, or one promised online without an engine |
| Points of each stage in the Roadmap | [TODO](../TODO.md) | `--write`, CI refuses a difference |
| Figures without a marker | Any fact of the same value | CI refuses a figure that no source gives |
| Figures drawn in an image, and its alternative text | The same facts | CI asks for a new drawing. `--write` leaves the text alone |
| Links to files and headings | The files | CI refuses a missing one |
| Sentences, state of each stage, linked CI runs, other sites | None | By hand |

## Mark a figure

Name the facts in the order in which their figures appear. The text around them
is free, and a marker can move with its paragraph or table.

```md
Your first message downloads the model, <!--facts file-->236.8 MiB<!--/facts-->, from
```

- Around a table or a picture, put each marker alone on its line, with an empty
  line between it and a table. GitHub ends a paragraph at a marker that opens a line.
- Commands, addresses and code are not read. A small whole number is followed
  only inside a marker.
- To add a figure, add its source to [facts.py](../scripts/readme/facts.py). Prefer
  data or code over a page. If a source is worded otherwise, the check names the file.

[RD01 to RD10](../features/readme.feature) describe this behavior. Their
[tests](../scripts/tests/test_readme.py) change copies of the real sources.
The figures of the race and of the drawn table are also read by the
[checks of the banners](../web/tests/readme-banners.mjs).
