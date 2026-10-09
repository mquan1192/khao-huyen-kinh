from __future__ import annotations
from copy import deepcopy
from pathlib import Path
import hashlib, json, yaml
ROOT=Path(__file__).resolve().parents[2]
SUPPORTED_LINES={'V0.25.x-DEV','V0.26.x-DEV'}
TARGET_LINE='V0.26.x-DEV'
EMPIRICAL='NO_RELIABLE_BASIS_NO_REAL_DATASET'
SUPPORTED_RUNS={40154,41054,41354}

def load_checkpoint(run:int):
    p=ROOT/f'CURRENT_RUN{run}/META/FROZEN_CHECKPOINT_RUN{run}.yaml'
    if not p.exists(): raise FileNotFoundError(run)
    return yaml.safe_load(p.read_text())

def _line(m):
    a=m.get('active_line'); b=m.get('active_dev_line')
    if a and b and a!=b: return None,'ACTIVE_LINE_ALIAS_CONFLICT'
    return a or b,None

def normalize_mapping(mapping:dict):
    src=deepcopy(mapping); issues=[]
    line,alias_issue=_line(src)
    if alias_issue: issues.append(alias_issue)
    if line not in SUPPORTED_LINES: issues.append('UNSUPPORTED_ACTIVE_LINE')
    if src.get('release_action')!='NONE': issues.append('RELEASE_AUTHORITY_VIOLATION')
    if bool(src.get('canonical_promotion')): issues.append('CANONICAL_AUTHORITY_VIOLATION')
    if src.get('empirical_state')!=EMPIRICAL: issues.append('EMPIRICAL_STATE_VIOLATION')
    if not isinstance(src.get('run'),int) or src.get('run')<=0: issues.append('INVALID_RUN')
    if issues:
        return {'state':'MIGRATION_BLOCKED','issues':sorted(set(issues)),'mutates_source':False,'release_action':'NONE','canonical_promotion':False}
    out={
      'schema':'KHK_CHECKPOINT_ENVELOPE_V2','state':'MIGRATION_REHEARSAL_READY','source_run':src['run'],
      'source_line':line,'target_line':TARGET_LINE,'source_horizon':src.get('horizon'),'source_phase':src.get('phase'),
      'source_guardian':src.get('guardian_at_freeze'),'migration_mode':'REHEARSAL_ONLY','release_action':'NONE',
      'canonical_promotion':False,'empirical_state':EMPIRICAL,'mutates_source':False,
    }
    return out

def rehearse(run:int):
    if run not in SUPPORTED_RUNS:
        return {'state':'MIGRATION_BLOCKED','issues':['UNSUPPORTED_SOURCE_RUN'],'mutates_source':False,'release_action':'NONE','canonical_promotion':False}
    return normalize_mapping(load_checkpoint(run))

def digest(obj):
    return hashlib.sha256(json.dumps(obj,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
