"""LR-U/U2 dataset onboarding readiness without empirical promotion."""
from __future__ import annotations
from pathlib import Path
import hashlib, importlib.util, json
ROOT=Path(__file__).resolve().parents[2]

def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);assert s and s.loader;s.loader.exec_module(m);return m
R1=_load('u2_r1',ROOT/'CURRENT_RUN34154/SEQUENCE/benchmark_lab_r1.py')
REQUIRED_META=('dataset_id','provenance','schema_version','source_vintage','collection_method','outcome_definition')

def inspect_candidate(payload:dict)->dict:
 p=dict(payload or {})
 missing=[k for k in REQUIRED_META if p.get(k) in (None,'')]
 if p.get('rows') in (None,[]): missing.append('rows')
 if missing:
  return {'state':'BLOCKED_MISSING_ONBOARDING_METADATA','missing':missing,'empirical_promotion':False}
 if p.get('real_dataset') is True and p.get('immutable') is not True:
  return {'state':'BLOCKED_REAL_DATASET_NOT_IMMUTABLE','empirical_promotion':False}
 frozen=R1.freeze_dataset({'dataset_id':p['dataset_id'],'provenance':p['provenance'],'rows':p['rows'],'real_dataset':bool(p.get('real_dataset',False)),'immutable':bool(p.get('immutable',False))})
 if frozen.get('state')!='DATASET_FROZEN': return {**frozen,'empirical_promotion':False}
 real_immutable=bool(frozen.get('real_dataset') and frozen.get('immutable'))
 safe_meta={k:p[k] for k in REQUIRED_META}
 replay_body={'meta':safe_meta,'dataset_hash':frozen['dataset_hash'],'rows_count':frozen['rows_count'],'real_dataset':frozen['real_dataset'],'immutable':frozen['immutable']}
 replay_hash=hashlib.sha256(json.dumps(replay_body,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()).hexdigest()
 return {
  'state':'REAL_DATASET_ONBOARDING_READY_VALIDATION_PENDING' if real_immutable else 'SYNTHETIC_REHEARSAL_READY',
  'dataset_hash':frozen['dataset_hash'],'rows_count':frozen['rows_count'],'real_dataset':frozen['real_dataset'],'immutable':frozen['immutable'],
  'onboarding_metadata':safe_meta,'replay_fingerprint_sha256':replay_hash,
  'empirical_eligible_for_validation':real_immutable,
  'empirical_validated':False,'predictive_claim':False,'probability_claim':False,'empirical_promotion':False,
 }

def validation_readiness(candidate:dict, models:list[str])->dict:
 if candidate.get('state')!='REAL_DATASET_ONBOARDING_READY_VALIDATION_PENDING':
  return {'state':'BLOCKED_NOT_REAL_IMMUTABLE_ONBOARDING_CANDIDATE','empirical_validated':False}
 if not models: return {'state':'BLOCKED_NO_MODELS','empirical_validated':False}
 n=int(candidate.get('rows_count',0))
 nested=R1.NEST.audit(n,models)
 return {'state':'VALIDATION_PIPELINE_READY' if nested.get('state')=='NESTED_INTEGRITY_PASS' else 'VALIDATION_PIPELINE_REVIEW_REQUIRED','nested':nested,'empirical_validated':False,'prospective_validation_required':True,'budget_matched_null_required':True}

def global_empirical_state()->dict:
 return {'state':'NO_RELIABLE_BASIS_NO_REAL_DATASET','real_dataset_attached_to_canonical_artifact':False,'candidate_readiness_changes_global_state':False,'software_test_pass_implies_empirical_validation':False,'synthetic_rehearsal_implies_empirical_validation':False}
