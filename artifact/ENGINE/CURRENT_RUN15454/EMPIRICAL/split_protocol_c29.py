def rolling_origin(n,min_train,horizon,step=1,gap=0):
 out=[];end=min_train
 while end+gap+horizon<=n:
  tr=tuple(range(end));te=tuple(range(end+gap,end+gap+horizon));out.append((tr,te));end+=step
 return out
def no_future_leak(splits): return all((not tr or not te or max(tr)<min(te)) and set(tr).isdisjoint(te) for tr,te in splits)
def claim_gate(*,holdout_locked,walk_forward_done,prospective_done): return 'PREDICTIVE_CLAIM_ELIGIBLE_FOR_REVIEW' if all([holdout_locked,walk_forward_done,prospective_done]) else 'NOT_ELIGIBLE'
