def holm_bonferroni(pvalues,alpha=.05):
    if not 0<alpha<1: raise ValueError('alpha')
    ps=[float(p) for p in pvalues]
    if any(p<0 or p>1 for p in ps): raise ValueError('pvalue')
    m=len(ps); order=sorted(range(m),key=lambda i:ps[i]); rej=[False]*m; stopped=False
    for rank,i in enumerate(order):
        threshold=alpha/(m-rank)
        if not stopped and ps[i]<=threshold: rej[i]=True
        else: stopped=True
    return {'rejected':tuple(rej),'n_rejected':sum(rej),'method':'HOLM_BONFERRONI'}

def selection_record(candidate_ids,selected_id,selection_data_fp,final_holdout_fp):
    if selected_id not in candidate_ids: raise ValueError('selected not candidate')
    if selection_data_fp==final_holdout_fp: return {'status':'INVALID_HOLDOUT_REUSE'}
    return {'status':'CLEAN_SELECTION_BOUNDARY','selected_id':selected_id,'n_candidates':len(tuple(candidate_ids))}
