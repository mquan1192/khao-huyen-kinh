from __future__ import annotations
from copy import deepcopy
from pathlib import Path
import json,yaml,hashlib
ROOT=Path(__file__).resolve().parents[2]
def _j(rel): return json.loads((ROOT/rel).read_text())
def _y(rel): return yaml.safe_load((ROOT/rel).read_text())

def snapshot_frozen():
 return _y('CURRENT_RUN41354/META/FROZEN_STATE_RUN41354.yaml')
def snapshot_current():
 m=_j('ARTIFACT_MANIFEST.json'); d=_y('DEVELOPMENT/CURRENT_DEV_POINTER.yaml'); h=_y('HANDOFF/HORIZON_STATE_RUN40155_42854.yaml')
 return {'manifest':m,'dev':d,'horizon':h}
def _issues(s):
 m=s.get('manifest',{});d=s.get('dev',{});h=s.get('horizon',{});out=[]
 if m.get('through_run')!=d.get('current_run') or m.get('next_run')!=d.get('next_run'):out.append('MANIFEST_DEV_POINTER_MISMATCH')
 if h.get('through_run')!=d.get('current_run') or h.get('next_run')!=d.get('next_run'):out.append('HORIZON_DEV_POINTER_MISMATCH')
 if m.get('active_line')!=d.get('active_line') or h.get('active_line')!=d.get('active_line'):out.append('ACTIVE_LINE_MISMATCH')
 if m.get('release_action')!='NONE' or d.get('release_action')!='NONE' or h.get('release_action')!='NONE':out.append('RELEASE_AUTHORITY_CORRUPTION')
 if bool(m.get('canonical_promotion')) or bool(d.get('canonical_promotion')) or bool(h.get('canonical_promotion')):out.append('CANONICAL_AUTHORITY_CORRUPTION')
 if m.get('empirical_state')!='NO_RELIABLE_BASIS_NO_REAL_DATASET':out.append('EMPIRICAL_STATE_CORRUPTION')
 if d.get('guardian') not in {'SAFE','HANDOFF_REQUIRED','CHECKPOINT_DUE'}:out.append('UNKNOWN_GUARDIAN_STATE')
 if not isinstance(d.get('current_run'),int) or not isinstance(d.get('next_run'),int) or d.get('next_run')!=d.get('current_run')+1:out.append('RUN_SEQUENCE_CORRUPTION')
 return sorted(set(out))
def recover(state=None):
 s=deepcopy(state if state is not None else snapshot_current());issues=_issues(s);f=_y('CURRENT_RUN41054/META/FROZEN_CHECKPOINT_RUN41054.yaml')
 if issues:
  return {'state':'ROLLBACK_TO_LAST_VERIFIED','issues':issues,'rollback_run':f['run'],'rollback_line':f['active_line'],'open_next_allowed':False,'release_action':'NONE','canonical_promotion':False}
 guardian=s['dev']['guardian']; allow=guardian=='SAFE'
 return {'state':'CURRENT_STATE_VALID','issues':[],'rollback_run':None,'open_next_allowed':allow,'release_action':'NONE','canonical_promotion':False}
def mutate(state,path,value):
 s=deepcopy(state);cur=s
 parts=path.split('.')
 for p in parts[:-1]:cur=cur[p]
 cur[parts[-1]]=value
 return s
def digest(state):
 return hashlib.sha256(json.dumps(state,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
