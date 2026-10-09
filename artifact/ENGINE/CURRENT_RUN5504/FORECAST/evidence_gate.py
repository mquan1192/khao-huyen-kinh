def evidence_gate(model_scores,baseline_scores,min_margin=0.0,min_win_fraction=.6):
 if len(model_scores)!=len(baseline_scores) or not model_scores:return {'status':'NO_RELIABLE_BASIS','reason':'INSUFFICIENT_OR_UNPAIRED'}
 diffs=[m-b for m,b in zip(model_scores,baseline_scores)]; wins=sum(d>min_margin for d in diffs)/len(diffs);mean=sum(diffs)/len(diffs)
 if wins>=min_win_fraction and mean>min_margin:return {'status':'EVIDENCE_SUPPORTED_EXPERIMENTALLY','mean_margin':mean,'win_fraction':wins}
 return {'status':'NO_RELIABLE_BASIS','mean_margin':mean,'win_fraction':wins}
