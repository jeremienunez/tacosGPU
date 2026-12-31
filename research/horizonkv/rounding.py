"""What each rounding of the tiers study loses, on synthetic values. No model.

Five families of vectors of 128 values, and the relative error of each way to store them:
RMS of the difference over RMS of the values. A table to read before the probe: it says
which structure a rounding needs in order to pay. The probe tiers.py says which structure
the keys and the values of our model have.

    python3 research/horizonkv/rounding.py > research/horizonkv/rounding.csv

NumPy only, fixed seed: the same lines at every run. The last line is the least error any
code of that many bits can reach on normal values, 2 to the power of minus the bits.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tiers_math import Codec, relative_error, rounded  # noqa: E402

HEADS, POSITIONS, WIDTH, FIRST, SEED = 8, 512, 128, 64, 20261231
STRONG_CHANNELS, STRONG_GAIN, SPIKE_GAIN, TAIL_FREEDOM, MEAN_OVER_SPREAD = 4, 8.0, 12.0, 3, 5.0

CODECS = {
    "q8_g16": Codec("grouped", 8, 16),
    "q8_g128": Codec("grouped", 8, 128),
    "paged8_16": Codec("paged", 8, 16),
    "q6_g32": Codec("grouped", 6, 32),
    "paged6_16": Codec("paged", 6, 16),
    "q4_g32": Codec("grouped", 4, 32),
    "turned4_g32": Codec("turned", 4, 32),
    "lloyd4": Codec("lloyd", 4, 128),
    "centred_lloyd4": Codec("lloyd", 4, 128, centred=True),
    "lloyd3": Codec("lloyd", 3, 128),
}
SHANNON = {"q8": 8, "paged8": 8, "q6": 6, "paged6": 6, "q4": 4, "turned4": 4, "lloyd4": 4,
           "centred": 4, "lloyd3": 3}


def families(rng):
    shape = (1, HEADS, POSITIONS, WIDTH)
    gauss = rng.standard_normal(shape, dtype='f')
    channels = gauss.copy()
    channels[..., rng.choice(WIDTH, STRONG_CHANNELS, replace=False)] *= STRONG_GAIN
    spike = gauss.reshape(-1, WIDTH).copy()
    spike[np.arange(len(spike)), rng.integers(0, WIDTH, len(spike))] *= SPIKE_GAIN
    tails = rng.standard_t(TAIL_FREEDOM, shape).astype('f')
    direction = rng.standard_normal(WIDTH, dtype='f')
    shifted = gauss + direction * np.float32(MEAN_OVER_SPREAD * np.sqrt(WIDTH) / np.linalg.norm(direction))
    return {"normal": gauss, "four strong channels": channels,
            "one spike per vector": spike.reshape(shape), "heavy tails": tails,
            "mean five times the spread": shifted}


def main():
    print("family," + ",".join(CODECS))
    for name, x in families(np.random.default_rng(SEED)).items():
        later = (..., slice(FIRST, None), slice(None))
        errors = [relative_error(x[later], rounded(x, codec, FIRST)[later]) for codec in CODECS.values()]
        print(name + "," + ",".join(f"{error:.4f}" for error in errors))
    print("least error on normal values," + ",".join(
        f"{2.0 ** -SHANNON[name.split('_')[0]]:.4f}" for name in CODECS))


if __name__ == '__main__':
    main()
