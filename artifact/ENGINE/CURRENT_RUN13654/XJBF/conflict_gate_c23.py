import yaml
from pathlib import Path
D=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'XJBF_PROFILE_CONFLICTS_C23_V2.yaml').read_text(encoding='utf-8'))
def route(conflict_id,profile=None):
    hit=next((x for x in D['conflicts'] if x['id']==conflict_id),None)
    if not hit:return {'status':'NO_DECLARED_CONFLICT'}
    if hit['state']=='PROFILE_SPLIT' and not profile:return {'status':'BLOCKED_PROFILE_SELECTION'}
    if profile and profile not in hit.get('profiles',[]):return {'status':'UNKNOWN_PROFILE'}
    return {'status':'PROFILE_ISOLATED','profile':profile} if profile else {'status':'WITNESS_TEXT_PRESERVED'}
