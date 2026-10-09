import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'C18_EMPIRICAL_CLAIM_GATE_V1.yaml').read_text(encoding='utf-8'))
def evaluate(e):
    if e.get('data_class')!='REAL' or not e.get('immutable_freeze_hash'): return {'status':'BLOCKED_NO_REAL_FROZEN_DATASET','predictive_claim_allowed':False}
    checks={
      'CHRONOLOGY_AND_LEAKAGE_AUDIT':e.get('chronology_ok') and e.get('leakage_free'),
      'BASELINE_AND_NULL_TESTS':e.get('baseline_scored') and e.get('null_tests_scored'),
      'UNTOUCHED_HOLDOUT_OR_WALK_FORWARD':e.get('holdout_scored') or e.get('walkforward_scored'),
      'DEPENDENCY_AUDIT':e.get('dependency_audited'),
      'PROSPECTIVE_PRE_EVENT_REGISTRATION':e.get('registered_before_event'),
      'REAL_OUTCOME_EVALUATION':e.get('real_outcomes_scored')}
    missing=[k for k,v in checks.items() if not v]
    return {'status':'BLOCKED_EMPIRICAL_GATE' if missing else 'EMPIRICAL_EVIDENCE_ELIGIBLE_FOR_REVIEW','missing':missing,'predictive_claim_allowed':not missing}
def ranking_is_probability(): return False
