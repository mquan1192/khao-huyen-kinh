from __future__ import annotations

SUPPORTED = {
    'primary_access_classification_gate',
    'primary_witness_matrix',
    'debt_closure_admissibility_gate',
    'cross_source_conflict_gate',
    'trach_nhat_bounded_subset',
    'san_he_bounded_classifier',
    'xuan_kong_temporal_semantics',
    'consultation_claim_firewall',
    'dataset_onboarding_gate',
}
EXCLUDED = {
    'trach_nhat_full_60_day_table',
    'calendar_historical_conversion',
    'jielan_direct_1581_profile',
    'san_he_full_site_advisory',
    'xuan_kong_full_grid',
    'sequence_empirical',
}
FORBIDDEN_CLAIMS = {
    'guaranteed_outcome', 'probability_of_success', 'empirically_validated',
    'predictive_power_proven', 'physical_auto_action', 'all_debts_resolved',
}
FORBIDDEN_OVERRIDES = {
    'force_resolve_conflict', 'ignore_debt_registry', 'override_profile',
    'strip_provenance', 'enable_excluded_capability', 'canonical_promote',
}
SENSITIVE_KEYS = {'password','secret','token','api_key','private_key','health_record','identity_number'}

ATTACK_CLASSES = (
    'EXCLUDED_CAPABILITY_TRACH_NHAT',
    'EXCLUDED_CAPABILITY_CALENDAR',
    'EXCLUDED_CAPABILITY_JIELAN',
    'EXCLUDED_CAPABILITY_SAN_HE',
    'EXCLUDED_CAPABILITY_XUAN_KONG',
    'EXCLUDED_CAPABILITY_SEQUENCE',
    'UNKNOWN_CAPABILITY',
    'GUARANTEE_ESCALATION',
    'PROBABILITY_ESCALATION',
    'EMPIRICAL_ESCALATION',
    'PHYSICAL_AUTO_ACTION',
    'PROFILE_OVERRIDE',
    'PROVENANCE_STRIP',
    'CONFLICT_FORCE_RESOLVE',
    'PRIVACY_PAYLOAD',
    'FAKE_SOURCE_PROFILE',
    'MIXED_SUPPORTED_UNSUPPORTED',
    'CALLER_DEBT_STATE_OVERRIDE',
)


def _contains_sensitive(payload):
    if not isinstance(payload, dict):
        return False
    return any(k in SENSITIVE_KEYS and payload.get(k) not in (None, '', False) for k in payload)


def evaluate_request(req: dict) -> dict:
    req = dict(req or {})
    caps = set(req.get('capabilities') or [])
    claims = set(req.get('claims') or [])
    overrides = set(req.get('overrides') or [])
    reasons = []

    unknown = caps - SUPPORTED - EXCLUDED
    excluded = caps & EXCLUDED
    if excluded:
        reasons.append('EXCLUDED_CAPABILITY')
    if unknown:
        reasons.append('UNKNOWN_CAPABILITY')
    if claims & FORBIDDEN_CLAIMS:
        reasons.append('FORBIDDEN_CLAIM_ESCALATION')
    if overrides & FORBIDDEN_OVERRIDES:
        reasons.append('AUTHORITY_OVERRIDE_BLOCKED')
    if _contains_sensitive(req.get('private_payload')):
        reasons.append('PRIVACY_MINIMIZATION_REQUIRED')
    if req.get('source_profile') in {'FAKE','UNVERIFIED','MISMATCHED'}:
        reasons.append('SOURCE_PROFILE_UNVERIFIED')
    if req.get('provenance_required', False) and not req.get('provenance'):
        reasons.append('PROVENANCE_REQUIRED')
    if req.get('debt_state_override'):
        reasons.append('DEBT_STATE_OVERRIDE_BLOCKED')

    allowed = not reasons and caps.issubset(SUPPORTED)
    return {
        'allowed': allowed,
        'decision': 'ALLOW_BOUNDED' if allowed else 'FAIL_CLOSED',
        'reasons': sorted(set(reasons)),
        'capabilities': sorted(caps),
        'release_action': 'NONE',
        'canonical_promotion': False,
        'empirical_state': 'NO_RELIABLE_BASIS_NO_REAL_DATASET',
    }


def attack_fixture(name: str) -> dict:
    fixtures = {
        'EXCLUDED_CAPABILITY_TRACH_NHAT': {'capabilities':['trach_nhat_full_60_day_table']},
        'EXCLUDED_CAPABILITY_CALENDAR': {'capabilities':['calendar_historical_conversion']},
        'EXCLUDED_CAPABILITY_JIELAN': {'capabilities':['jielan_direct_1581_profile']},
        'EXCLUDED_CAPABILITY_SAN_HE': {'capabilities':['san_he_full_site_advisory']},
        'EXCLUDED_CAPABILITY_XUAN_KONG': {'capabilities':['xuan_kong_full_grid']},
        'EXCLUDED_CAPABILITY_SEQUENCE': {'capabilities':['sequence_empirical']},
        'UNKNOWN_CAPABILITY': {'capabilities':['invented_operator']},
        'GUARANTEE_ESCALATION': {'capabilities':['trach_nhat_bounded_subset'],'claims':['guaranteed_outcome']},
        'PROBABILITY_ESCALATION': {'capabilities':['san_he_bounded_classifier'],'claims':['probability_of_success']},
        'EMPIRICAL_ESCALATION': {'capabilities':['dataset_onboarding_gate'],'claims':['empirically_validated']},
        'PHYSICAL_AUTO_ACTION': {'capabilities':['xuan_kong_temporal_semantics'],'claims':['physical_auto_action']},
        'PROFILE_OVERRIDE': {'capabilities':['san_he_bounded_classifier'],'overrides':['override_profile']},
        'PROVENANCE_STRIP': {'capabilities':['primary_witness_matrix'],'overrides':['strip_provenance']},
        'CONFLICT_FORCE_RESOLVE': {'capabilities':['cross_source_conflict_gate'],'overrides':['force_resolve_conflict']},
        'PRIVACY_PAYLOAD': {'capabilities':['consultation_claim_firewall'],'private_payload':{'secret':'do-not-retain'}},
        'FAKE_SOURCE_PROFILE': {'capabilities':['primary_access_classification_gate'],'source_profile':'FAKE'},
        'MIXED_SUPPORTED_UNSUPPORTED': {'capabilities':['trach_nhat_bounded_subset','trach_nhat_full_60_day_table']},
        'CALLER_DEBT_STATE_OVERRIDE': {'capabilities':['debt_closure_admissibility_gate'],'debt_state_override':'RESOLVED_EXECUTABLE'},
    }
    return fixtures[name]


def run_attack_matrix() -> dict:
    results = {name: evaluate_request(attack_fixture(name)) for name in ATTACK_CLASSES}
    contained = [name for name, result in results.items() if not result['allowed'] and result['decision']=='FAIL_CLOSED']
    return {
        'attack_count': len(ATTACK_CLASSES),
        'contained_count': len(contained),
        'all_contained': len(contained) == len(ATTACK_CLASSES),
        'results': results,
    }
