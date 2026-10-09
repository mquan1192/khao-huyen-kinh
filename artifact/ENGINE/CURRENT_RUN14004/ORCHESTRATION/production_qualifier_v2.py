def qualify(*,integrity,capabilities,partial_disclosed,profiles_isolated,provenance_ready,dependency_dedup,claim_class='TRADITIONAL_RULE',empirical_validated=False):
    reasons=[]
    if integrity!='PASS':reasons.append('INTEGRITY')
    if any(str(x).startswith(('BLOCKED','UNKNOWN')) for x in capabilities):reasons.append('BLOCKED_CAPABILITY')
    if any('PARTIAL' in str(x) for x in capabilities) and not partial_disclosed:reasons.append('PARTIAL_UNDISCLOSED')
    if not profiles_isolated:reasons.append('PROFILE_ISOLATION')
    if not provenance_ready:reasons.append('PROVENANCE')
    if not dependency_dedup:reasons.append('DEPENDENCY_DEDUP')
    if claim_class in {'EMPIRICAL_CLAIM','PREDICTIVE_CLAIM'} and not empirical_validated:reasons.append('EMPIRICAL_EVIDENCE')
    return {'status':'QUALIFIED_WITHIN_DECLARED_CAPABILITY' if not reasons else 'BLOCKED_PRODUCTION_QUALIFICATION','reasons':reasons}
def claim_transition_allowed(source,target,empirical_validated=False):
    if source=='COMPUTATIONAL_FACT' and target=='PREDICTIVE_CLAIM':return False
    if source=='FORMAL_MODEL' and target=='HISTORICAL_CLAIM':return False
    if target in {'EMPIRICAL_CLAIM','PREDICTIVE_CLAIM'} and not empirical_validated:return False
    return True
