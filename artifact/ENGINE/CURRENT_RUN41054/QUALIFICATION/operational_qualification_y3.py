from pathlib import Path
import importlib.util,json,yaml
ROOT=Path(__file__).resolve().parents[2]
def _load(name,path):
 s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
Y1=_load('y3_y1',ROOT/'CURRENT_RUN40454/OPERATIONS/authority_lens_y1.py')
Y2=_load('y3_y2',ROOT/'CURRENT_RUN40754/ORCHESTRATION/consultation_trace_y2.py')
def _y(rel): return yaml.safe_load((ROOT/rel).read_text())
def _j(rel): return json.loads((ROOT/rel).read_text())
def qualify():
 y1=Y1.coherence_report(); t=Y2.trace([{'operator':'TRACH_NHAT_VERIFIED_SUBSET','day':'甲子','hour':'子','question':'secret'}],'AUDIT')
 frozen=_y('CURRENT_RUN41054/META/FROZEN_CHECKPOINT_RUN41054.yaml'); cap=Y1.public_capability_envelope()
 checks={
  'y1_historical_pass':y1['pass'],
  'y2_trace_ready':t['state']=='Y2_TRACE_READY',
  'privacy_redacted':t['safe_request'][0]['question']=='[REDACTED]' and t['raw_sensitive_persisted'] is False,
  'deterministic_trace':t['trace_sha256']==Y2.trace([{'operator':'TRACH_NHAT_VERIFIED_SUBSET','day':'甲子','hour':'子','question':'secret'}],'AUDIT')['trace_sha256'],
  'no_probability':t['probability'] is None,
  'no_guarantee':t['guaranteed_outcome'] is False,
  'no_physical_action':t['physical_action_dispatch'] is False,
  'release_none':frozen['release_action']=='NONE',
  'no_canonical':frozen['canonical_promotion'] is False,
  'empirical_blocked':frozen['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET',
  'calendar_disabled':cap['historical_vietnam_calendar']['enabled'] is False,
  'empirical_disabled':cap['empirical']['enabled'] is False,
  'current_line_v026':frozen['active_line']=='V0.26.x-DEV',
  'pointer_41054':frozen['run']==41054 and frozen['run41055_at_freeze']=='UNOPENED',
  'run41055_unopened':frozen['run41055_at_freeze']=='UNOPENED',
 }
 return {'checks':checks,'pass':all(checks.values()),'failed':sorted(k for k,v in checks.items() if not v),'qualification':'LR_Y_OPERATIONAL_QUALIFIED' if all(checks.values()) else 'BLOCKED','release_action':'NONE'}
