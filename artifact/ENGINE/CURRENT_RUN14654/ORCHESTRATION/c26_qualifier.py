\
ALLOWED={'PROFILE_SPECIFIC_OPERATOR_READY','PROFILE_SPECIFIC_RELATIVE_OPERATOR','PARTIAL_PROFILE_SPECIFIC_WITH_COMPILER_GATE','PROFILE_SPECIFIC_STAGE_COMPOSER_PARTIAL','PARTIAL_PROFILE_SPECIFIC_VERSION_BOUND','BLOCKED_BY_TABLE'}
def valid_outcomes(outcomes):
    vals=[v for k,v in outcomes.items() if k!='xjbf_candidate_inventory']
    return all(v in ALLOWED for v in vals)
def empirical_claim_allowed(real_dataset=False): return False
