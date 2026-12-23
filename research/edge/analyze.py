"""Recompute the resource model and descriptive paired timing intervals."""
import csv
import json
from pathlib import Path
import numpy as np

DATA = Path(__file__).parent / "data"
LAYERS, H, K, D, HEADS, FF, VOCAB = 28, 2048, 1024, 128, 8, 6144, 151669
MIB = 2**20
# Q and O are H x H. K and V are K x H. Three MLP projections.
NQ = LAYERS*(2*H*H + 2*K*H + 3*H*FF) + H*VOCAB
WEIGHTS = NQ//128*18 + (LAYERS*(2*H+2*D)+H)*4
NKV = LAYERS*2*HEADS*D
FORMATS = {
    # Bytes per position in all layers, length of the FP16 prefix.
    "fp32": (NKV*4, 0), "kv16": (NKV*2, 0),
    "kv8": (NKV*34//32, 0), "kv8_first1": (NKV*34//32, 1),
    "kv8_first8": (NKV*34//32, 8),
    "k8v4": (NKV*26//32, 0), "k8v4_first8": (NKV*26//32, 8),
    "kv8_g16": (NKV*18//16, 0), "kv8_g8": (NKV*10//8, 0),
    "kv8_g4": (NKV*6//4, 0), "k16v8": (NKV*49//32, 0), "k8v16": (NKV*49//32, 0),
    "kv4": (NKV*18//32, 0), "q8_f32_scale": (NKV*36//32, 0),
}


def cache_bytes(mode, length):
    step, keep = FORMATS[mode]
    first = min(keep, length)
    return first*NKV*2 + (length-first)*step


def resource_model():
    print('Q1 elements, tensor bytes, MiB, 25% budget MiB:', NQ, WEIGHTS,
          WEIGHTS/MIB, WEIGHTS/4/MIB)
    assert WEIGHTS == 242357152 and NKV == 57344
    assert cache_bytes('kv16', 512) == 56*MIB
    assert cache_bytes('kv8_first8', 512) - cache_bytes('kv8', 512) == 430080
    with (DATA/'memory.csv').open('w') as f:
        out = csv.writer(f, lineterminator='\n')
        out.writerow(['context','mode','kv_bytes','tensor_plus_kv_bytes',
                      'remaining_at_25pct_bytes', 'ideal_1read_ms_at_10GBs',
                      'ideal_2reads_ms_at_10GBs', 'fp16_minus_mode_ms_at_10GBs_1read'])
        for n in (128, 512, 1024, 2048, 4096, 8192, 32768):
            for mode in FORMATS:
                c = cache_bytes(mode, n)
                out.writerow([n, mode, c, WEIGHTS+c, WEIGHTS//4-c,
                              (WEIGHTS+c)/1e7, (WEIGHTS+2*c)/1e7,
                              (cache_bytes('kv16', n)-c)/1e7])
    for mode, (step, keep) in FORMATS.items():
        parity = keep + (WEIGHTS-keep*2*NKV+step-1)//step
        print(mode, 'first context with KV >= weights:', parity, 'KV MiB:')
        print([cache_bytes(mode, n)/MIB for n in (512, 2048, 4096, 8192)])


def summarize(source, samples):
    # Resample rounds, never individual methods. Intervals describe only this job.
    rng = np.random.default_rng(20261223)
    by_shape = {}
    with (DATA/source).open() as f:
        table = csv.DictReader(f)
        modes = table.fieldnames[5:]
        for row in table:
            shape = row['platform'], int(row['rows']), int(row['k'])
            assert float(row['max_norm_error']) < 2e-6
            rounds = by_shape.setdefault(shape, {})
            i = int(row['round'])
            assert i not in rounds
            rounds[i] = [float(row[m]) for m in modes]
    assert len(by_shape) == 18
    for shape, rounds in by_shape.items():
        assert sorted(rounds) == list(range(samples))
        times = np.array([rounds[i] for i in range(samples)])
        assert np.isfinite(times).all() and (times > 0).all()
        ratio = times[:, :1]/times
        resampled = ratio[rng.integers(samples, size=(10000, samples))]
        lo, hi = np.quantile(np.median(resampled, axis=1), [.025, .975], axis=0)
        q1, med, q3 = np.quantile(times, [.25, .50, .75], axis=0)
        paired = np.median(ratio, axis=0)
        for i, method in enumerate(modes):
            yield [source, *shape, method, samples,
                   *[f"{a[i]:.6g}" for a in (q1, med, q3, paired, lo, hi)]]


def timings():
    with (DATA/'summary.csv').open('w') as f:
        out = csv.writer(f, lineterminator='\n')
        out.writerow(['source', 'platform', 'rows', 'k', 'method', 'rounds', 'q25_us',
                      'median_us', 'q75_us', 'median_paired_ratio', 'boot_low','boot_high'])
        for name, count in [('projections.csv',12),('panels.csv',16),('repeat.csv',16)]:
            out.writerows(summarize(name,count))


def metrics(data, length):
    result = {}
    for mode in data['quality']:
        total = len(mode['matches'])*length
        matches = sum(mode['matches'])
        kl = np.mean(mode['mean_kl'])
        assert 0 <= matches <= total and 0 <= kl <= mode['max_kl']+1e-12
        result[mode['mode']] = (matches / total, float(kl))
        print(mode['mode'], matches, '/', total,
              f"{100*matches/total:.3f}%", 'KL mean/p95/max',
              *[f'{v:.7g}' for v in (kl,mode['p95_kl'],mode['max_kl'])])
    assert result['f32'] == (1., 0.)
    return result


def meets(pair):
    return pair[0] >= .985 and pair[1] <= .002


def select(cal):
    candidates = [m for m in cal if m != 'f32' and meets(cal[m])]
    return min(candidates, key=lambda m: (cache_bytes(m, 512), cal[m][1])) if candidates else None


def quality():
    results, hashes = {}, {}
    for name in ('probe128', 'probe512', 'refine', 'holdout'):
        record = json.loads((DATA/(name+'.json')).read_text())
        length = 128 if name == 'probe128' else 512
        print(name, 'positions per sequence', length)
        hashes[name] = record['probe'][:2]
        results[name] = metrics(record, length)
        if length == 512:
            replay = record['rust_replay']
            assert replay['matrices'] == 197 and replay['elements'] == 725109
            assert max(replay['worst_rel_l2']) < 1e-4
            print('replay', replay)
    assert len({h[0] for h in hashes.values()}) == 1
    assert hashes['probe512'] == hashes['refine'] != hashes['holdout']
    selected = select(results['refine'])
    print('Selection on refine:', selected)
    print('Meets both thresholds on holdout:',
          selected is not None and meets(results['holdout'][selected]))


if __name__ == '__main__':
    resource_model()
    timings()
    quality()
