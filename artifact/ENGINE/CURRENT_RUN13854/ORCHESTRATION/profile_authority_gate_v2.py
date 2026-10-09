import yaml
from pathlib import Path
D=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'C24_PROFILE_AUTHORITY_ISOLATION_V2.yaml').read_text(encoding='utf-8'))
def evaluate(case_id, supplied=None, conflict=False, jurisdiction_match=True, witness_match=True):
    supplied=supplied or {}; case=next((x for x in D['conflict_cases'] if x['id']==case_id),None)
    if case is None:return {'status':'UNKNOWN_CASE'}
    missing=[k for k in case['required'] if not supplied.get(k)]
    if missing:return {'status':'BLOCKED_UNNAMED_PROFILE','missing':missing}
    if not jurisdiction_match:return {'status':'BLOCKED_JURISDICTION_CONFLICT'}
    if not witness_match:return {'status':'BLOCKED_WITNESS_CONFLICT'}
    if conflict:return {'status':'BLOCKED_PROFILE_CONFLICT'}
    return {'status':'PROFILE_AUTHORITY_ISOLATED'}
