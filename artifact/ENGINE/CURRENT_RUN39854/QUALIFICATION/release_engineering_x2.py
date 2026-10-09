from __future__ import annotations
from pathlib import Path
import hashlib, importlib.util, json, yaml

REQUIRED_MANIFEST_KEYS = {
    'through_run','next_run','active_line','guardian_state','canonical_promotion',
    'empirical_state','active_horizon_state','release_action'
}
CRITICAL_REPLAY_FILES = (
    'CURRENT_RUN39254/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39254.yaml',
    'CURRENT_RUN39554/QUALIFICATION/release_robustness_x1.py',
    'CURRENT_RUN39554/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39554.yaml',
    'CURRENT_RUN39554/META/FROZEN_CHECKPOINT_RUN39554.yaml',
    'HANDOFF/HORIZON_STATE_RUN37455_40154.yaml',
)

def _load_module(name, path):
    s=importlib.util.spec_from_file_location(name, path)
    m=importlib.util.module_from_spec(s); s.loader.exec_module(m); return m

def cold_boot(root):
    root=Path(root)
    m=_load_module('x2_boot',root/'CURRENT_RUN18004/RELEASE/standalone_boot.py')
    return m.boot(root)

def boot_scope(root):
    root=Path(root)
    m=_load_module('x2_boot_scope',root/'CURRENT_RUN18004/RELEASE/standalone_boot.py')
    return m.boot_scope()

def bounded_replay(root, request):
    root=Path(root)
    m=_load_module('x2_replay',root/'CURRENT_RUN39554/QUALIFICATION/release_robustness_x1.py')
    result=m.evaluate_request(request)
    payload=json.dumps(result,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
    return result, hashlib.sha256(payload).hexdigest()

def schema_contract(root):
    root=Path(root)
    manifest=json.loads((root/'ARTIFACT_MANIFEST.json').read_text(encoding='utf-8'))
    horizon=yaml.safe_load((root/manifest['active_horizon_state']).read_text(encoding='utf-8'))
    missing=sorted(REQUIRED_MANIFEST_KEYS-set(manifest))
    return {
        'missing':missing,
        'pointer_match':int(manifest['through_run'])==int(horizon['through_run']) and int(manifest['next_run'])==int(horizon['next_run']),
        'active_line_match':manifest['active_line']==horizon['active_line'],
        'canonical_promotion':manifest['canonical_promotion'],
        'release_action':manifest['release_action'],
        'empirical_state':manifest['empirical_state'],
    }

def historical_freeze(root):
    root=Path(root)
    f=yaml.safe_load((root/'CURRENT_RUN39554/META/FROZEN_CHECKPOINT_RUN39554.yaml').read_text(encoding='utf-8'))
    return {
        'run':f['run'],
        'next_at_freeze':f['run39555_at_freeze'],
        'guardian_at_freeze':f['guardian_at_freeze'],
        'total_regression':f['total_regression'],
    }

def inventory_digest(root):
    root=Path(root); h=hashlib.sha256()
    for rel in CRITICAL_REPLAY_FILES:
        p=root/rel
        h.update(rel.encode()); h.update(b'\0'); h.update(p.read_bytes()); h.update(b'\0')
    return h.hexdigest()

def replay_is_deterministic(root, request):
    _,a=bounded_replay(root,request); _,b=bounded_replay(root,request); return a==b

def checkpoint_transition(state, wants_open_next=False):
    if state in {'HANDOFF_REQUIRED','CHECKPOINT_DUE'} and wants_open_next:
        return {'allowed':False,'reason':'HANDOFF_NOT_VERIFIED'}
    if state in {'SAFE','HANDOFF_VERIFIED'} and wants_open_next:
        return {'allowed':True,'reason':'VERIFIED'}
    return {'allowed':True,'reason':'NO_NEXT_OPEN_REQUEST'}

def backward_compatibility(previous_line,current_line):
    def family(s): return s.split('.')[0] if s else None
    return {'same_dev_family':family(previous_line)==family(current_line)=='V0','migration_required':previous_line!=current_line}

def release_precheck(root):
    c=schema_contract(root)
    blockers=[]
    if c['missing'] or not c['pointer_match'] or not c['active_line_match']: blockers.append('SCHEMA_POINTER_INTEGRITY')
    if c['canonical_promotion']: blockers.append('CANONICAL_PROMOTION_NOT_ALLOWED')
    if c['release_action']!='NONE': blockers.append('RELEASE_ACTION_PREMATURE')
    if c['empirical_state']!='NO_RELIABLE_BASIS_NO_REAL_DATASET': blockers.append('EMPIRICAL_STATE_OVERCLAIM')
    return {'ready_for_x3_engineering':not blockers,'blockers':blockers}
