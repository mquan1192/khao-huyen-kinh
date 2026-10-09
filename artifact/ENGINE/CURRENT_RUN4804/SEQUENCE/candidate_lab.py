from itertools import combinations
import random, hashlib, json

def candidate_space(minimum,maximum,k): return tuple(combinations(range(minimum,maximum+1),k))
def sample_candidates(minimum,maximum,k,budget,seed):
    allc=candidate_space(minimum,maximum,k); r=random.Random(seed); return tuple(r.sample(allc,min(budget,len(allc))))
def filter_candidates(cands,constraint): return tuple(c for c in cands if constraint(c))
def rank_candidates(cands,score): return tuple(sorted(((float(score(c)),c) for c in cands),key=lambda x:(-x[0],x[1])))
def diversify(ranked,topk,max_overlap):
    out=[]
    for s,c in ranked:
        if all(len(set(c)&set(x[1]))<=max_overlap for x in out): out.append((s,c))
        if len(out)>=topk: break
    return tuple(out)
def freeze_forecast(cands,spec):
    payload={'candidates':list(map(list,cands)),'spec':spec}; raw=json.dumps(payload,sort_keys=True,separators=(',',':')).encode(); return {**payload,'sha256':hashlib.sha256(raw).hexdigest(),'status':'FROZEN_PRE_OUTCOME'}
