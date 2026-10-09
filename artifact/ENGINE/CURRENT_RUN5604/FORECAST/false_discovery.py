from __future__ import annotations

def benjamini_hochberg(pvalues, alpha=.05):
    if not 0<alpha<1: raise ValueError('alpha')
    vals=[float(p) for p in pvalues]
    if any(p<0 or p>1 for p in vals): raise ValueError('pvalue')
    m=len(vals)
    order=sorted(range(m),key=lambda i:vals[i])
    k=-1
    for rank,i in enumerate(order,1):
        if vals[i] <= alpha*rank/m: k=rank
    cutoff=(alpha*k/m if k>0 else None)
    rejected=[False]*m
    if k>0:
        threshold=vals[order[k-1]]
        rejected=[p<=threshold for p in vals]
    return {'m':m,'alpha':alpha,'rejected':tuple(rejected),'n_rejected':sum(rejected),'cutoff':cutoff,'status':'MULTIPLE_TESTING_CONTROL'}

def selection_bias_warning(n_hypotheses, holdout_reused=False):
    warnings=[]
    if n_hypotheses>1: warnings.append('MULTIPLE_COMPARISONS')
    if holdout_reused: warnings.append('HOLDOUT_REUSE_INVALIDATES_CLEAN_CONFIRMATION')
    return tuple(warnings)
