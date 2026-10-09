from __future__ import annotations
from pathlib import Path
import importlib.util,sys
ROOT=Path(__file__).resolve().parents[2]
PROFILE='LR_R_R1_NESTED_VALIDATION_INTEGRITY_V1'

def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
NEST=_load('r1_nested_m1',ROOT/'CURRENT_RUN29654/SEQUENCE/nested_selection_m1.py')

def audit(n:int,models,min_train:int=30,horizon:int=1,step:int=5,gap:int=0)->dict:
 try:
  outer=NEST.outer_splits(n,min_train=min_train,horizon=horizon,step=step,gap=gap)
 except ValueError as e:
  return {'state':'BLOCKED_INVALID_SPLIT_PARAMS','profile':PROFILE,'error_type':type(e).__name__}
 if not models:return {'state':'BLOCKED_NO_MODELS','profile':PROFILE}
 issues=[];inner_counts=[]
 for i,(tr,te) in enumerate(outer):
  if set(tr)&set(te):issues.append({'fold':i,'reason':'OUTER_LEAKAGE_OVERLAP'})
  if tr and te and max(tr)>=min(te):issues.append({'fold':i,'reason':'OUTER_CHRONOLOGY_FAIL'})
  inner=NEST.inner_splits(tr)
  inner_counts.append(len(inner))
  for j,(itr,ite) in enumerate(inner):
   if not set(itr).issubset(set(tr)) or not set(ite).issubset(set(tr)):issues.append({'fold':i,'inner':j,'reason':'INNER_ESCAPES_OUTER_TRAIN'})
   if set(itr)&set(ite):issues.append({'fold':i,'inner':j,'reason':'INNER_LEAKAGE_OVERLAP'})
   if itr and ite and max(itr)>=min(ite):issues.append({'fold':i,'inner':j,'reason':'INNER_CHRONOLOGY_FAIL'})
 return {'state':'NESTED_INTEGRITY_PASS' if outer and not issues else ('INSUFFICIENT_DATA' if not outer else 'NESTED_INTEGRITY_BLOCKED'),'profile':PROFILE,'outer_folds':outer,'inner_fold_counts':inner_counts,'issues':issues,'selection_scope':'INNER_ONLY','final_evaluation_scope':'OUTER_ONLY','future_leakage_allowed':False}
