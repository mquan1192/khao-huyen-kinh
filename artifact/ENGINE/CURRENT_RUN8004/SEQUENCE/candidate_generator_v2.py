"""Run8004: candidate ranking with equal-budget baseline hooks and diversity filter."""
from itertools import combinations
def universe(max_num,k):return tuple(combinations(range(1,max_num+1),k))
def score_candidate(c,weights):return sum(weights.get(x,0.0) for x in c)
def rank(cands,weights,top_k):return tuple(sorted(cands,key=lambda c:(-score_candidate(c,weights),c))[:top_k])
def diversify(cands,max_overlap):
 out=[]
 for c in cands:
  if all(len(set(c)&set(x))<=max_overlap for x in out):out.append(c)
 return tuple(out)
def generate(max_num,k,weights,top_k,diversity_overlap=None):
 c=universe(max_num,k);r=rank(c,weights,len(c))
 if diversity_overlap is not None:r=diversify(r,diversity_overlap)
 return {'candidate_space_size':len(c),'top':tuple(r[:top_k]),'ranking_score_is_probability':False,'baseline_budget':top_k}
