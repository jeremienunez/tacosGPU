"""Enumerate shape-dependent projection policies under a scratch-space budget."""
import csv
from itertools import product
import numpy as np
from analyze import DATA

SHAPES = [(2048, 2048), (1024, 2048), (6144, 2048), (2048, 6144), (151669, 2048)]
COUNT = np.array([56, 56, 56, 28, 1])  # Q and O, K and V, gate and up, down, head
TARGETS = ['arm', 'chrome', 'x86']
METHODS = ['scalar', 'lanes', 'lut4', 'lut4_k512', 'lut8', 'lut8_k128', 'panel256', 'panel1024']


def times(file):
    values = np.full((len(SHAPES),len(METHODS),len(TARGETS)), np.nan)
    with (DATA/'summary.csv').open() as f:
        for row in csv.DictReader(f):
            shape = int(row['rows']), int(row['k'])
            if row['source'] == file and shape in SHAPES:
                values[SHAPES.index(shape), METHODS.index(row['method']),
                       TARGETS.index(row['platform'])] = float(row['median_us'])
    assert np.isfinite(values).all()
    return values * COUNT[:, None, None] / 1000


def storage(k):
    # Active F32 table entries only. Input, output and harness capacity excluded.
    return np.array([0, 0, k*16, 512*16, k*128, 16384, 16384, 16384])


def choose(training, kib):
    valid = [np.flatnonzero(storage(k) <= kib*1024) for m,k in SHAPES]
    choices = np.array(list(product(*valid)))
    scores = training[np.arange(len(SHAPES)),choices,:].sum(1)
    oracle = training.min(1).sum(0)
    worst = (scores/oracle).max(1)
    index = np.argmin(worst)
    return choices[index], len(choices)


def main():
    a, b = times('panels.csv'), times('repeat.csv')
    with (DATA/'policies.csv').open('w') as f:
        output = csv.writer(f, lineterminator='\n')
        output.writerow(['budget_KiB', 'policies', 'q_o', 'k_v', 'gate_up', 'down', 'head',
                         'sample', 'platform', 'weighted_projection_ms', 'oracle_ms',
                         'overhead_pct', 'ratio_vs_scalar', 'ratio_vs_lanes'])
        for kib in (0, 8, 16, 32, 256, 768):
            decision, n = choose(a, kib)
            names = [METHODS[i] for i in decision]
            print(kib, n, names)
            for name, run in (('panels',a), ('repeat',b)):
                best = run.min(1).sum(0)
                cost = run[np.arange(len(SHAPES)),decision,:].sum(0)
                print(name, np.round(cost, 3), 'overhead %', np.round(100*(cost/best-1), 2))
                for i, platform in enumerate(TARGETS):
                    output.writerow([kib, n, *names, name, platform,
                                     *[f'{x:.6g}' for x in (cost[i], best[i],
                                       100*(cost[i]/best[i]-1), run[:,0,i].sum()/cost[i],
                                       run[:,1,i].sum()/cost[i])]])


if __name__ == '__main__':
    main()
