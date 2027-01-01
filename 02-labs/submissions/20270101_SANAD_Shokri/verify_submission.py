"""Independent standard-library audit of submitted solution files and metadata."""
import csv,re,statistics,sys,math
from pathlib import Path
from collections import defaultdict
def slow_energy(s):
    spins=[1 if char=='0' else -1 for char in s]
    return sum(sum(a*b for a,b in zip(spins,spins[k:]))**2 for k in range(1,len(s)))
def read_bits(p,n):
    s=''.join(p.read_text().split())
    if len(s)!=n or not re.fullmatch(r'[01]+',s):raise ValueError(f'invalid spin string: {p}')
    return s
def audit(root,reference):
    rows=defaultdict(list)
    for r in csv.DictReader(open(root/'evidence/submission_runs.csv')):rows[int(r['n'])].append(r)
    assert len(rows)==16;checked=0
    for n,v in sorted(rows.items()):
        inst=f'labs{n:03d}';d=root/inst
        assert len(v)==25 and {int(r['seed']) for r in v}==set(range(32001,32026))
        m=list(csv.DictReader(open(d/f'{inst}_summary.csv')));assert len(m)==1;meta=m[0]
        sol=sorted((d/'solutions').glob('*.sol'),key=lambda p:int(p.stem.rsplit('_',1)[1]))
        assert len(sol)==25 and [int(p.stem.rsplit('_',1)[1]) for p in sol]==list(range(25))
        energies=[]
        for p,r in zip(sol,v):
            s=read_bits(p,n);assert s==r['bits']
            e=slow_energy(s);assert e==int(r['energy']);energies.append(e)
            assert 0<=int(r['phase_queries'])<=int(r['query_cap'])==4096
            assert 1<=int(r['shots'])<=int(r['shot_cap'])==200
            assert 0<=float(r['cpu_seconds']) and 0<=float(r['time_to_best_seconds'])<=float(r['total_seconds'])
            checked+=1
        assert min(energies)==int(meta['Best Objective Value'])==reference[n]
        assert int(meta['# Runs'])==int(meta['# Feasible Runs'])==25
        assert sum(e==min(energies) for e in energies)==int(meta['# Successful Runs'])
        assert meta['Paradigm']=='Quantum Simulator'
        for field,k in [('Total Runtime','total_seconds'),('CPU Runtime','cpu_seconds'),('Time to Solution','time_to_best_seconds')]:
            assert math.isclose(float(meta[field]),statistics.mean(float(r[k]) for r in v),abs_tol=1e-9)
    assert checked==400
    print(f'PASS: {len(rows)} entries, {checked} actual solution files, exact integer energies and metadata')
if __name__=='__main__':
    root=Path(sys.argv[1]);ref={int(r['n']):int(r['energy']) for r in csv.DictReader(open(sys.argv[2]))}
    audit(root,ref)
