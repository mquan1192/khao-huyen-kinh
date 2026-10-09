from itertools import combinations

def method_subsets(methods, *, include_empty=False):
    ms=tuple(dict.fromkeys(methods)); out=[]
    if include_empty: out.append(())
    for r in range(1,len(ms)+1): out.extend(combinations(ms,r))
    return tuple(out)

def validate_fold_alignment(results_by_model):
    ids=None
    for model,rows in results_by_model.items():
        cur=tuple(r['fold_id'] for r in rows)
        if ids is None: ids=cur
        elif cur!=ids: raise ValueError('fold alignment mismatch')
    return ids or ()

def ablation_matrix(results_by_model, baseline_model):
    folds=validate_fold_alignment(results_by_model)
    if baseline_model not in results_by_model: raise ValueError('baseline missing')
    base=results_by_model[baseline_model]; out={}
    for model,rows in results_by_model.items():
        diffs=tuple(float(r['score'])-float(b['score']) for r,b in zip(rows,base))
        out[model]={'folds':len(folds),'mean_increment':sum(diffs)/len(diffs) if diffs else None,'diffs':diffs}
    return out

def dependency_independence_claim(method_dependencies):
    seen={}; conflicts=[]
    for method,deps in method_dependencies.items():
        key=tuple(sorted(deps))
        if key in seen: conflicts.append((seen[key],method,key))
        else: seen[key]=method
    return {'independence_supported':not conflicts,'dependency_conflicts':tuple(conflicts)}
