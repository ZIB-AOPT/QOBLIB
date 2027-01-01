"""Verify the published endpoints and traces, not the unpublished device streams.

Python 3.11+, standard library. Run without -O. Also used in the paper supplement.
"""
from collections import Counter
import csv
import hashlib
import json
import math
from pathlib import Path
import re
import statistics as stats

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PAPER = (HERE / 'stall.jsonl').is_file()
DATA = HERE / ('stall.jsonl' if PAPER else 'trials.jsonl')
BASE = HERE if PAPER else ROOT.parents[1]
SEEDS = [4402428, 8343735, 2480994, 7778028, 9841337]


def problem(name):
    lines = [s.strip() for s in (BASE / 'instances' / (name + '.vrp')).read_text().splitlines()]
    a, b, c = (lines.index(t) for t in ('NODE_COORD_SECTION', 'DEMAND_SECTION', 'DEPOT_SECTION'))
    xy = [tuple(map(int, s.split()[1:])) for s in lines[a + 1:b] if s]
    dem = [int(s.split()[-1]) for s in lines[b + 1:c] if s]
    cap = int(next(s for s in lines if s.startswith('CAPACITY')).split(':')[1])
    assert len(xy) == len(dem) == 21 and dem[0] == 0 and sum(dem) == 4 * cap
    return [[int(math.dist(p, q) + .5) for q in xy] for p in xy], dem, cap


def decode(menu, bits):
    routes = [None] * 4
    for pair in menu:
        a = pair['assign']
        cycles, swaps = pair['branches'][bits % (2**a)]
        assert len(swaps) + a == pair['width'] and len(pair['branches']) == 2**a
        for k, (vehicle, cycle) in enumerate(zip(pair['ids'], cycles, strict=True)):
            seq = cycle.copy()
            for j, (side, u, v) in enumerate(swaps, a):
                if side == k and (bits >> j) & 1:
                    seq[u], seq[v] = seq[v], seq[u]
            i = seq.index(0)
            routes[vehicle] = seq[i+1:] + seq[:i]
        bits >>= pair['width']
    assert bits == 0
    return routes


def price(route, d):
    return sum(d[u][v] for u, v in zip([0]+route, route+[0]))


def improve(route, d):
    # Independently price complete routes instead of using edge differences.
    while True:
        candidates = [route[:i]+route[i:j][::-1]+route[j:]
                      for i in range(len(route)) for j in range(i+2, len(route)+1)]
        best = min([route]+candidates, key=lambda v: (price(v, d), v))
        if price(best, d) >= price(route, d):
            return route
        route = best


def outcome(x):
    if x['best'] != x['ref']['cost']:
        return 'miss'
    if x['source']['refined']:
        return 'refined'
    return 'later' if x['interventions'] else 'before'


def check_one(x, instance):
    d, dem, cap = instance
    n, hist, inc, times = (x[k] for k in ('round', 'history', 'raw_history', 'times'))
    target = x['ref']['cost']
    assert x['seed'] == SEEDS[x['trial']-1] and 1 <= n <= 100
    assert len(hist) == len(times) == n+1 and len(inc) == n == len(x['sample_digests']) == len(x['qpu_ns'])
    assert all(re.fullmatch('[0-9a-f]{64}', s) for s in x['sample_digests'])
    assert math.isclose(sum(x['qpu_ns']) / 1e9, x['qpu'], abs_tol=1e-7)
    assert times[0] > 0 and times[-1] == x['wall'] and all(a < b for a, b in zip(times, times[1:]))
    assert (x['cpu'] is None) == (x['trial'] == 5 and x['name'].endswith('-15'))
    assert hist[-1] == x['best'] >= target and (hist[-1] == target or n == 100)
    flat, triggers, reductions = 0, [], 0
    for t, raw in enumerate(inc, 1):
        assert hist[t-1] > target and hist[t-1] >= raw >= hist[t]
        flat = 0 if raw < hist[t-1] else flat + 1
        if flat == 5:
            triggers.append(t)
            reductions += raw > hist[t]
            flat = 0
        else:
            assert hist[t] == raw
    assert triggers == x['interventions']
    src = x['source']
    assert 0 <= src['parent'] < 64 and 0 <= src['shot'] < 1000
    assert src['round'] == hist.index(x['best']) > 0 and times[src['round']] == x['tts']
    assert src['refined'] == (src['round'] in triggers) == (src['raw_cost'] > hist[-1])
    routes = decode(x['menu'], src['word'])
    assert sorted(sum(routes, [])) == list(range(1, 21))
    assert all(sum(dem[i] for i in r) == cap for r in routes)
    assert sum(price(r, d) for r in routes) == src['raw_cost']
    final = [improve(r, d) for r in routes] if src['refined'] else routes
    assert final == x['routes'] and sum(price(r, d) for r in final) == hist[-1]
    sol = ''.join(f"Route #{i}: {' '.join(map(str, r))}\n" for i, r in enumerate(final, 1))
    sol += f'Cost {hist[-1]}\n'
    assert hashlib.sha256(sol.encode()).hexdigest() == x['solution_sha256']
    return reductions


def check_files(name, runs):
    folder = ROOT / name
    best = min(runs, key=lambda r: (r['best'], r['trial']))
    with (folder / (name+'_summary.csv')).open(encoding='utf-8-sig') as f:
        row, = csv.DictReader(f)
    assert row['Problem'] == name and row['Paradigm'] == 'Quantum Hardware'
    assert row['Optimality Bound'] == 'N/A' and int(row['Best Objective Value']) == best['best']
    assert row['# Runs'] == row['# Feasible Runs'] == '5' and float(row['Success Threshold']) == 0
    assert int(row['# Successful Runs']) == sum(x['best'] == best['best'] for x in runs)
    assert int(row['# Binary Variables']) == int(row['# Decision Variables']) == max(x['model']['width'] for x in runs)
    assert int(row['# Non-Zero Coefficients']) == max(x['model']['nonzero'] for x in runs)
    assert json.loads(row['Coefficients Range']) == [min(x['model']['min'] for x in runs), max(x['model']['max'] for x in runs)]
    for label, field in [('CPU Runtime','cpu'), ('QPU Runtime','qpu'), ('Total Runtime','wall'), ('Time to Solution','tts')]:
        vals = [x[field] for x in runs]
        if None in vals:
            assert row[label] == 'N/A'
        else:
            assert math.isclose(float(row[label]), stats.mean(vals), abs_tol=1e-8)
    series = json.loads((folder / (name+'_objective_time_series.json')).read_text())
    for x, trace in zip(runs, series, strict=True):
        assert trace == [dict(Time=t, Incumbent=c) for j, (t, c) in enumerate(zip(x['times'], x['history']))
                         if j in (0, x['round']) or c < x['history'][j-1]]
    sol = (folder / (name+'_solution.sol')).read_bytes()
    assert hashlib.sha256(sol).hexdigest() == best['solution_sha256']


def audit():
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    rows = [json.loads(s) for s in DATA.read_text().splitlines()]
    names = [f'XSH-n20-k4-{i:02}' for i in range(1, 56)]
    assert [(x['name'], x['trial']) for x in rows] == [(n, t) for n in names for t in range(1, 6)]
    if PAPER:
        refs = json.loads((BASE / 'targets.json').read_text())
    else:
        refs = {}
        for s in (BASE / 'solutions/README.md').read_text().splitlines():
            if s.startswith('| XSH-'):
                n, value, status, *_ = [a.strip() for a in s.strip('|').split('|')]
                refs[n] = int(value)
    reductions = 0
    wins = []
    for n in names:
        runs = [x for x in rows if x['name'] == n]
        ins = problem(n)
        assert min(x['best'] for x in runs) == refs[n]
        for x in runs:
            assert x['ref'] == {'cost': refs[n], 'status': 'best known' if n.endswith('21') else 'optimal'}
            reductions += check_one(x, ins)
        if not PAPER:
            check_files(n, runs)
        wins.append(min(runs, key=lambda x: (x['best'], x['trial'])))
    print('Outcomes:', Counter(map(outcome, rows)), 'Earliest winners:', Counter(map(outcome, wins)))
    rounds = sum(x['round'] for x in rows)
    print('Rounds:', rounds, 'Shots:', rounds*64000, 'Triggers:', sum(len(x['interventions']) for x in rows), 'Direct decreases:', reductions)
    print('All endpoints checked:', len(rows), 'Instances:', len(wins))
    return rows


if __name__ == '__main__':
    audit()
