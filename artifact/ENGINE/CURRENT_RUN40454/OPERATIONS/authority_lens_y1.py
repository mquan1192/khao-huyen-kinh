from pathlib import Path
import json,yaml,importlib.util
ROOT=Path(__file__).resolve().parents[2]

def _y(rel): return yaml.safe_load((ROOT/rel).read_text(encoding='utf-8'))
def _j(rel): return json.loads((ROOT/rel).read_text(encoding='utf-8'))
def _load_public_api():
    p=ROOT/'RELEASE_RUNTIME/public_api.py'; s=importlib.util.spec_from_file_location('y1_public_api',p); m=importlib.util.module_from_spec(s); s.loader.exec_module(m); return m

def authority_state():
    frozen=_y('CURRENT_RUN40454/META/FROZEN_CHECKPOINT_RUN40454.yaml'); reg=_y('CURRENT_RUN40454/REGISTRIES/AUTHORITY_COHERENCE_RUN40454.yaml'); rr=_y('CURRENT_RUN40154/REGISTRIES/RELEASE_READINESS_RUN40154.yaml')
    return {
      'active_line':frozen['active_line'],'through_run':frozen['run'],'next_run':40455,
      'release_action':frozen['release_action'],'canonical_promotion':frozen['canonical_promotion'],
      'user_release_approved':reg['user_release_approved'],'release_gate':rr['rc_eligibility'],
      'effective_state':'RC_DECISION_QUALIFIED_NOT_RELEASED' if rr['rc_eligibility']=='QUALIFIED_FOR_EXPLICIT_RC_DECISION' and frozen['release_action']=='NONE' else 'BLOCKED',
      'empirical_state':frozen['empirical_state'],'historical_v1_authority':'ARCHIVE_AUDIT_ONLY',
    }

def public_capability_envelope():
    api=_load_public_api(); caps=api.capabilities(); out={}
    for name,c in caps.items():
      if name=='empirical':
        out[name]={'enabled':False,'status':c['release_state'],'predictive_claim_allowed':False}
      else:
        out[name]={'enabled':bool(c.get('enabled',False)),'status':c.get('release_state')}
    return out

def safe_route(module,profile=None):
    api=_load_public_api(); auth=authority_state(); r=api.route(module,profile)
    if auth['release_action']!='NONE': return {'status':'AUTHORITY_STATE_UNEXPECTED_BLOCKED'}
    # Runtime is available for development rehearsal; this must never be represented as a released route.
    if r.get('status')=='RELEASE_ROUTE_READY':
        return {**r,'status':'DEV_ROUTE_READY','release_action':'NONE','released':False}
    return {**r,'release_action':'NONE','released':False}

def coherence_report():
    a=authority_state(); caps=public_capability_envelope(); frozen=_y('CURRENT_RUN40454/META/FROZEN_CHECKPOINT_RUN40454.yaml'); reg=_y('CURRENT_RUN40454/REGISTRIES/AUTHORITY_COHERENCE_RUN40454.yaml')
    checks={
      'line_v026':a['active_line']=='V0.26.x-DEV',
      'pointer_40454':a['through_run']==40454 and a['next_run']==40455,
      'horizon_authorized':frozen['horizon']=='RUN40155_42854' and reg['horizon_approved'] is True,
      'release_none':a['release_action']=='NONE' and a['user_release_approved'] is False,
      'no_canonical':a['canonical_promotion'] is False,
      'rc_not_release':a['effective_state']=='RC_DECISION_QUALIFIED_NOT_RELEASED',
      'archive_not_authority':a['historical_v1_authority']=='ARCHIVE_AUDIT_ONLY',
      'empirical_blocked':a['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET' and caps['empirical']['predictive_claim_allowed'] is False,
      'historical_calendar_disabled':caps['historical_vietnam_calendar']['enabled'] is False,
      'run40455_unopened':frozen['run40455_at_freeze']=='UNOPENED',
    }
    return {'checks':checks,'pass':all(checks.values()),'failed':sorted(k for k,v in checks.items() if not v)}

