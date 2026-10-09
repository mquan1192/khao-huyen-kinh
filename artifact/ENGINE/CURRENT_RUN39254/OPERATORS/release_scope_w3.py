SUPPORTED={
 'primary_access_classification_gate','primary_witness_matrix','debt_closure_admissibility_gate','cross_source_conflict_gate',
 'trach_nhat_bounded_subset','san_he_bounded_classifier','xuan_kong_temporal_semantics','consultation_claim_firewall','dataset_onboarding_gate'
}
EXCLUDED={
 'trach_nhat_full_60_day_table','calendar_historical_conversion','jielan_direct_1581_profile','san_he_full_site_advisory','xuan_kong_full_grid','sequence_empirical'
}
CRITICAL_BLOCKERS={'INTEGRITY_FAIL','PRIVACY_FAIL','CLAIM_FIREWALL_FAIL','NONDETERMINISTIC_REPLAY','UNSUPPORTED_OPERATOR_ENABLED','COLD_BOOT_FAIL'}
def scope_check(requested):
    r=set(requested)
    unsupported=sorted(r & EXCLUDED)
    unknown=sorted(r - SUPPORTED - EXCLUDED)
    return {'allowed':not unsupported and not unknown,'unsupported':unsupported,'unknown':unknown}
def release_blockers(signals):
    return sorted(set(signals)&CRITICAL_BLOCKERS)
def debt_state(): return {'resolved_debt_count':0,'unresolved_debt_count':6,'release_scope_requires_zero_debt':False}
def release_scope(): return {'supported':sorted(SUPPORTED),'excluded':sorted(EXCLUDED),'bounded':True,'full_predictive_claims':False}
