import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'C18_PRODUCTION_QUALIFICATION_V1.yaml').read_text(encoding='utf-8'))
def qualify(*,integrity,capabilities,partial_disclosed,conflicts_profiled,provenance_ready,empirical_claim=False,empirical_validated=False):
    reasons=[]
    if integrity!='PASS': reasons.append('INTEGRITY')
    if any(str(x).startswith(('BLOCKED','UNKNOWN')) for x in capabilities): reasons.append('BLOCKED_CAPABILITY')
    if any('PARTIAL' in str(x) for x in capabilities) and not partial_disclosed: reasons.append('PARTIAL_UNDISCLOSED')
    if not conflicts_profiled: reasons.append('PROFILE_ISOLATION')
    if not provenance_ready: reasons.append('PROVENANCE')
    if empirical_claim and not empirical_validated: reasons.append('EMPIRICAL_EVIDENCE')
    return {'status':'QUALIFIED_WITHIN_DECLARED_CAPABILITY' if not reasons else 'BLOCKED_PRODUCTION_QUALIFICATION','reasons':reasons}
