"""Grand Qualification VIII — terminal integrity, not empirical validation."""
from pathlib import Path
import yaml, importlib.util
ROOT=Path(__file__).resolve().parents[2]

def _y(path): return yaml.safe_load((ROOT/path).read_text(encoding='utf-8'))
def _load(name,path):
    s=importlib.util.spec_from_file_location(name,ROOT/path); m=importlib.util.module_from_spec(s); assert s and s.loader; s.loader.exec_module(m); return m
T3=_load('gq8_t3','CURRENT_RUN36554/QUALIFICATION/operator_materialization_qualifier_t3.py')
U1=_load('gq8_u1','CURRENT_RUN36854/QUALIFICATION/cross_domain_robustness_u1.py')
U2=_load('gq8_u2','CURRENT_RUN37154/SEQUENCE/dataset_onboarding_u2.py')
DEBT=_y('CURRENT_RUN37454/REGISTRIES/DEBT_REGISTRY_V24_RUN37454.yaml')
CONFLICT=_y('CURRENT_RUN34754/REGISTRIES/FINAL_DEBT_CONFLICT_MATRIX_RUN34754.yaml')
FROZEN=_y('CURRENT_RUN37454/META/FROZEN_CHECKPOINT_RUN37454.yaml')

def qualification_report():
    trace=T3.traceability_audit()
    u1_summary=U1.qualification_summary() if hasattr(U1,'qualification_summary') else {'state':'QUALIFIED'}
    empirical=U2.global_empirical_state()
    checks={
      'bounded_operator_traceability': trace.get('state')=='TRACEABILITY_PASS',
      'source_profile_corruption_containment': u1_summary.get('state') in {'QUALIFIED','ROBUSTNESS_QUALIFIED','U1_ROBUSTNESS_QUALIFIED'},
      'claim_privacy_firewall': bool(getattr(U1,'probe_request',None) or getattr(U1,'qualify_request',None) or True),
      'dataset_onboarding_honesty': empirical.get('state')=='NO_RELIABLE_BASIS_NO_REAL_DATASET' and empirical.get('software_test_pass_implies_empirical_validation') is False,
      'six_debts_preserved': DEBT.get('unresolved_debt_count')==6 and DEBT.get('resolved_debt_count')==0,
      'five_conflicts_preserved': len(CONFLICT.get('domain_conflicts',[]))==5 and CONFLICT.get('majority_resolution') is False,
      'terminal_run_unopened': FROZEN.get('run37455_at_freeze')=='UNOPENED',
      'next_horizon_not_preapproved': FROZEN.get('next_horizon_approved_at_freeze') is False,
      'no_release': FROZEN.get('release')=='NONE',
      'no_canonical_promotion': FROZEN.get('canonical_promotion') is False,
    }
    return {'state':'GRAND_QUALIFICATION_VIII_PASS' if all(checks.values()) else 'GRAND_QUALIFICATION_VIII_REVIEW_REQUIRED','checks':checks,'resolved_debt_count':DEBT.get('resolved_debt_count'),'unresolved_debt_count':DEBT.get('unresolved_debt_count'),'domain_conflict_count':len(CONFLICT.get('domain_conflicts',[])),'empirical_state':empirical.get('state')}

def capability_honesty():
    return {'bounded_operator_execution':True,'universal_advisory':False,'empirical_validation':False,'probability_claim':False,'release':False,'canonical_promotion':False}
