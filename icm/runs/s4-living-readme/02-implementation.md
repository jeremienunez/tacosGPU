# Facts, markers and a check

- [facts.py](../../../scripts/readme/facts.py) reads 57 facts from 19 files. A source
  that no longer matches stops the check and names its file.
- Comments in the README name the facts, not the lines, so a paragraph or a table can
  move. GitHub does not show them. The page rendered before and after differs only by
  the FAQ sentence on the models, a line break and the words of one image.
- [readme_facts.py](../../../scripts/readme_facts.py) checks by default and writes with
  `--write`. CI runs the check. It also runs the tests of the banners, which only
  started before when a file of the page changed.
- An image is never described otherwise than it is drawn. Its figures change by hand,
  first the drawing, then the words.
- A generated image, like the progress bar, was not needed: these figures only change
  in a pull request, where the author can run one command.

See [how the README follows the repository](../../../docs/README_FACTS.md).
