from __future__ import annotations
from pathlib import Path
import hashlib,json,importlib.util,sys
ROOT=Path(__file__).resolve().parents[2]
PROFILE='LR_R_R1_SEQUENCE_BENCHMARK_LAB_V1'

def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
NEST=_load('r1_nested_integrity',ROOT/'CURRENT_RUN34154/SEQUENCE/nested_integrity_r1.py')
BUDGET=_load('r1_budget_benchmark',ROOT/'CURRENT_RUN34154/SEQUENCE/budget_matched_benchmark_r1.py')
LEDGER=_load('r1_ledger_m3',ROOT/'CURRENT_RUN30254/SEQUENCE/prospective_ledger_m3.py')
QUAL=_load('r1_qual_m3',ROOT/'CURRENT_RUN30254/SEQUENCE/qualification_v4_m3.py')

def freeze_dataset(payload:dict)->dict:
 payload=payload or {}; rows=payload.get('rows')
 missing=[k for k in ('dataset_id','provenance') if not payload.get(k)]
 if rows in (None,[]):missing.append('rows')
 if missing:return {'state':'BLOCKED_MISSING_DATASET_INPUT','missing':missing,'profile':PROFILE}
 real=bool(payload.get('real_dataset',False)); immutable=bool(payload.get('immutable',False))
 if real and not immutable:return {'state':'BLOCKED_REAL_DATASET_NOT_IMMUTABLE','profile':PROFILE}
 body={'dataset_id':payload['dataset_id'],'provenance':payload['provenance'],'rows':rows,'real_dataset':real,'immutable':immutable}
 h=hashlib.sha256(json.dumps(body,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()).hexdigest()
 return {'state':'DATASET_FROZEN','profile':PROFILE,'dataset_hash':h,'dataset_id':payload['dataset_id'],'rows_count':len(rows),'real_dataset':real,'immutable':immutable,'empirical_eligible':real and immutable}

def nested_validation(dataset:dict,models,**kwargs)->dict:
 if dataset.get('state')!='DATASET_FROZEN':return {'state':'BLOCKED_DATASET_NOT_FROZEN','profile':PROFILE}
 return NEST.audit(dataset['rows_count'],models,**kwargs)

def budget_benchmark(dataset:dict,**kwargs)->dict:
 if dataset.get('state')!='DATASET_FROZEN':return {'state':'BLOCKED_DATASET_NOT_FROZEN','profile':PROFILE}
 return BUDGET.evaluate(**kwargs)

def prospective_freeze(dataset:dict,cutoff,created_at,model_id,candidates)->dict:
 if dataset.get('state')!='DATASET_FROZEN':return {'state':'BLOCKED_DATASET_NOT_FROZEN','profile':PROFILE}
 return LEDGER.freeze_record(dataset['dataset_hash'],cutoff,created_at,model_id,candidates)

def prospective_score(dataset:dict,record,outcome,outcome_time)->dict:
 if dataset.get('state')!='DATASET_FROZEN':return {'state':'BLOCKED_DATASET_NOT_FROZEN','profile':PROFILE}
 return LEDGER.score_record(record,outcome,outcome_time,dataset['dataset_hash'])

def qualify(dataset:dict,validation:dict)->dict:
 if dataset.get('state')!='DATASET_FROZEN':return {'state':'BLOCKED_DATASET_NOT_FROZEN','profile':PROFILE}
 real_immutable=bool(dataset.get('real_dataset') and dataset.get('immutable'))
 q=QUAL.qualify(validation.get('outer_folds',0),validation.get('relative_skill',0),validation.get('corrected_significant',False),validation.get('stability',0),validation.get('prospective_scored',0),real_immutable)
 return {'state':q['state'],'profile':PROFILE,'qualification':q,'real_immutable_dataset':real_immutable,'synthetic_rehearsal_only':not real_immutable,'probability_claim':False,'empirical_state':'DATASET_PRESENT_VALIDATION_GATED' if real_immutable else 'NO_RELIABLE_BASIS_NO_REAL_DATASET'}
