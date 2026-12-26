pass

Delivery review, 2026-12-26, on the commit that adds this record, on top of `bedcfc9`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: six scenarios pass on three architectures and with the minimum Rust version, the
  seventh on the real file on two architectures, within a distance. Nothing is claimed
  of a whole model on a text, of the reference runtime, of speed on a device, of a
  browser or of a phone. The measure through the 28 blocks is written as one measure,
  held by no test.
- The commit changes no code, test, workflow or fixture, and `bedcfc9` before it
  changed none: the evidence is the one of `98d2b5a`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-005-block`, published, proposed as
  [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24), not merged.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.
- Two decisions are the owner's before anything else is built on them: the licence of
  this project, with a record that derives from a repository under the MIT licence, and
  the fetch of three files of that repository by a workflow.
