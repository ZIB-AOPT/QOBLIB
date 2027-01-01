"""Open SANAD V1.7 black-box benchmark interface and independent LABS verification."""
import argparse,csv,json,math,os,re,sys
from urllib.parse import urlsplit
from urllib.request import Request,build_opener,HTTPRedirectHandler,ProxyHandler
SIZES=(2,4,5,7,9,11,13,14,15,16,17,18,19,21,27,29)
FIELDS=("n","seed","energy","bits","phase_queries","shots","query_cap","shot_cap","max_free_qubits","solve_seconds","time_to_best_seconds","preprocess_seconds","total_seconds","cpu_seconds")
def labs_energy(bits):
    if not re.fullmatch(r"[01]+",bits):raise ValueError("invalid binary sequence")
    s=[1 if x=="0" else -1 for x in bits]
    return sum(sum(a*b for a,b in zip(s,s[k:]))**2 for k in range(1,len(s)))
class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self,*args,**kwargs):return None
def request_run(endpoint,token,n,seed,budget=4096,shots=200):
    u=urlsplit(endpoint)
    if u.scheme not in ("http","https") or not u.hostname or u.username or u.password or u.query or u.fragment or u.path not in ("","/"):raise ValueError("invalid base endpoint")
    if u.scheme!="https" and u.hostname not in ("127.0.0.1","localhost","::1"):raise ValueError("non-loopback endpoints require HTTPS")
    if not token:raise ValueError("SANAD_CORE_TOKEN required")
    req=Request(endpoint.rstrip("/")+"/v1/solve",data=json.dumps(dict(n=n,seed=seed,budget=budget,shots=shots)).encode(),headers={"Authorization":"Bearer "+token,"Content-Type":"application/json"},method="POST")
    opener=build_opener(ProxyHandler({}),NoRedirect())
    with opener.open(req,timeout=120) as f:
        raw=f.read(65537)
        if len(raw)>65536:raise ValueError("oversized response")
        result=json.loads(raw)
    if set(result)!=set(FIELDS)|{"version"} or result["version"]!="SANAD Quantum V1.7":raise ValueError("unexpected solver response")
    if result["n"]!=n or result["seed"]!=seed or result["query_cap"]!=budget or result["shot_cap"]!=shots:raise ValueError("request/response mismatch")
    if len(result["bits"])!=n or labs_energy(result["bits"])!=result["energy"]:raise ValueError("independent energy verification failed")
    if not 0<=result["phase_queries"]<=budget or not 1<=result["shots"]<=shots:raise ValueError("resource limit exceeded")
    for field in ("solve_seconds","time_to_best_seconds","preprocess_seconds","total_seconds","cpu_seconds"):
        if not math.isfinite(result[field]) or result[field]<0:raise ValueError("invalid timing")
    return {k:result[k] for k in FIELDS}
def main():
    p=argparse.ArgumentParser();p.add_argument("--endpoint",default="http://127.0.0.1:8765");p.add_argument("--sizes",default=",".join(map(str,SIZES)));p.add_argument("--seed",type=int,default=32001);p.add_argument("--runs",type=int,default=25);p.add_argument("--budget",type=int,default=4096);p.add_argument("--shots",type=int,default=200);p.add_argument("--out",default="blackbox_runs.csv");args=p.parse_args()
    token=os.environ.get("SANAD_CORE_TOKEN","")
    with open(args.out,"w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=FIELDS);w.writeheader()
        for n in map(int,args.sizes.split(",")):
            if n not in SIZES:raise ValueError("unsupported size")
            for seed in range(args.seed,args.seed+args.runs):
                w.writerow(request_run(args.endpoint,token,n,seed,args.budget,args.shots));f.flush()
            print(f"n={n}: {args.runs} runs verified",flush=True)
if __name__=="__main__":main()
