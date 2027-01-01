"""The ten conditions of `--long`, unchanged, on the two texts that `--holdout` keeps aside.

    python3 research/edge/first_positions.py MODEL.gguf

Leaf M4 of the tree of conjectures asks whether keeping the first positions of the cache in
16 bits helps, on two pairs of texts. `--long` reads the first pair only.
"""
import sys
from pathlib import Path

import model_probe as probe

if __name__ == "__main__":
    probe.LENGTH, probe.MODES, probe.CORPUS = 512, probe.LONG_MODES, probe.HELD_OUT
    probe.main(Path(sys.argv[1]))
