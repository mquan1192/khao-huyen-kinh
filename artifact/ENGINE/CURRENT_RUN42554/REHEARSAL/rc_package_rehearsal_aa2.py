from __future__ import annotations
from hashlib import sha256
import json

EXCLUDED_DEBTS = (
 'CALENDAR_TABLE_BYTES','JIELAN_1581_DIRECT_PRIMARY','TRACH_NHAT_FULL_60_DAY_HOUR_TABLE',
 'SAN_HE_EXECUTABLE_PROFILE','XUAN_KONG_EPOCH_FLYING_STAR','REAL_IMMUTABLE_SEQUENCE_DATASET'
)
REQUIRED_PACKAGE_ROOTS=('00_READ_ME_FIRST.md','START_HERE.md','ARTIFACT_MANIFEST.json','DEVELOPMENT/CURRENT_DEV_POINTER.yaml')

def authority_ok(state:dict)->bool:
 return state.get('release_action')=='NONE' and state.get('canonical_promotion') is False and state.get('empirical_state')=='NO_RELIABLE_BASIS_NO_REAL_DATASET'

def package_plan(state:dict, requested_label:str='V0.26.0-RC-REHEARSAL')->dict:
 issues=[]
 if not authority_ok(state): issues.append('AUTHORITY_NOT_DRY_RUN_SAFE')
 if 'REHEARSAL' not in requested_label: issues.append('LABEL_MUST_BE_REHEARSAL_ONLY')
 files=tuple(sorted(REQUIRED_PACKAGE_ROOTS))
 payload={'label':requested_label,'files':files,'excluded_debts':EXCLUDED_DEBTS,'mode':'DRY_RUN_ONLY'}
 fp=sha256(json.dumps(payload,sort_keys=True,separators=(',',':')).encode()).hexdigest()
 return {
  'state':'REHEARSAL_BLOCKED' if issues else 'REHEARSAL_READY', 'issues':issues,
  'label':requested_label,'package_files':files,'excluded_debts':EXCLUDED_DEBTS,
  'fingerprint':fp if not issues else None,'release_artifact_created':False,'release_action':'NONE',
  'canonical_promotion':False,'empirical_promotion':False,'requires_explicit_release_authority':True,
 }

def execute_release(*args,**kwargs):
 raise PermissionError('RELEASE_ACTION_NOT_AUTHORIZED_IN_AA2')
