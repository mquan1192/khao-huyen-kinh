def split(n,train_end,val_end):
 if not (0<train_end<val_end<n):return {'status':'BLOCKED_INVALID_CHRONOLOGY'}
 return {'status':'SPLIT','train':(0,train_end),'validation':(train_end,val_end),'holdout':(val_end,n)}
def leakage(features,target_time): return [x for x,t in features if t>target_time]
def walkforward_ready(dataset_frozen,chronology_ok): return bool(dataset_frozen and chronology_ok)
