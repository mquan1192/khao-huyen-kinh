import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'C18_CONFLICT_PROFILE_ISOLATION_V1.yaml').read_text(encoding='utf-8'))
IDX={x['id']:x for x in D['items']}
def resolve_gate(conflict_id,ctx):
    x=IDX.get(conflict_id)
    if not x:return {'status':'BLOCKED_UNKNOWN_CONFLICT'}
    k=x['required_profile']
    if not ctx.get(k): return {'status':'BLOCKED_PROFILE_REQUIRED','required_profile':k,'preserved_state':x['state']}
    return {'status':'NAMED_PROFILE_SELECTED','profile':ctx[k],'preserved_state':x['state'],'canonicalized':False}
def majority_normalization_allowed(): return False
