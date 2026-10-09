from __future__ import annotations
from pathlib import Path
import importlib.util,sys
ROOT=Path(__file__).resolve().parents[2]
PROFILE='LR_R_R1_BUDGET_MATCHED_NULL_V1'

def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
NULL=_load('r1_null_m2',ROOT/'CURRENT_RUN29954/SEQUENCE/budget_null_m2.py')

def evaluate(universe,k,actual,model_candidates,*,repeats=100,seed=0)->dict:
 model_candidates=list(model_candidates or [])
 if not model_candidates:return {'state':'BLOCKED_NO_MODEL_CANDIDATES','profile':PROFILE}
 if repeats<1:return {'state':'BLOCKED_INVALID_REPEATS','profile':PROFILE}
 try:
  model_best=max(len(set(c)&set(actual)) for c in model_candidates)
  null_best=NULL.null_best_distribution(universe,k,actual,n_candidates=len(model_candidates),repeats=repeats,seed=seed)
 except (ValueError,TypeError) as e:
  return {'state':'BLOCKED_INVALID_BENCHMARK_INPUT','profile':PROFILE,'error_type':type(e).__name__}
 gate=NULL.budget_matched_gate(model_best,null_best)
 return {'state':'BUDGET_MATCHED_BENCHMARK_READY','profile':PROFILE,'candidate_budget_model':len(model_candidates),'candidate_budget_null':len(model_candidates),'repeats':repeats,'seed':seed,'model_best_hits':model_best,'null_mean_best_hits':gate['null_mean_best_hits'],'null_tail_fraction':gate['empirical_p_like'],'beats_null_mean':gate['beats_null_mean'],'statistical_p_value_claim':False,'predictive_claim':False,'budget_matched':True}
