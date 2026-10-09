from dataclasses import dataclass
@dataclass(frozen=True)
class FoldResult: train_end:int; test_index:int; score:float

def walk_forward(values, *, min_train, predictor):
    if min_train<1 or len(values)<=min_train: raise ValueError('insufficient data')
    out=[]
    for i in range(min_train,len(values)):
        pred=predictor(tuple(values[:i])); truth=values[i]
        out.append(FoldResult(i,i,1.0 if pred==truth else 0.0))
    return tuple(out)

def append_trial(ledger:list, trial:dict):
    required={'trial_id','dataset_fingerprint','frozen_spec','result'}
    if not required<=trial.keys(): raise ValueError('incomplete trial')
    if any(x['trial_id']==trial['trial_id'] for x in ledger): raise ValueError('duplicate trial_id')
    ledger.append(dict(trial)); return ledger
