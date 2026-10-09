"""Run8154: aligned-fold incremental-value ablation."""
def evaluate(base_scores,variant_scores):
 if set(base_scores)!=set(variant_scores):raise ValueError('folds must align')
 diffs={k:variant_scores[k]-base_scores[k] for k in sorted(base_scores)}
 mean=sum(diffs.values())/len(diffs) if diffs else 0.0
 wins=sum(v>0 for v in diffs.values())
 return {'fold_deltas':diffs,'mean_delta':mean,'wins':wins,'folds':len(diffs),'incremental_positive':mean>0 and wins>len(diffs)/2}
def dependency_warning(methods,dependency_map):
 seen={};warn=[]
 for m in methods:
  for d in dependency_map.get(m,()):seen.setdefault(d,[]).append(m)
 for d,ms in seen.items():
  if len(ms)>1:warn.append((d,tuple(sorted(ms))))
 return tuple(sorted(warn))
