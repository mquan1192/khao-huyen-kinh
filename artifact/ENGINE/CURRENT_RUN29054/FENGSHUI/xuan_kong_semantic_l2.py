# Semantic envelope only, from 地理辨惑/地理辨正-style transmitted descriptions.
# No year->period routing without an explicit epoch/profile.
PERIOD={1:'UPPER',2:'UPPER',3:'UPPER',4:'MIDDLE',5:'MIDDLE',6:'MIDDLE',7:'LOWER',8:'LOWER',9:'LOWER'}
TRIGRAM={1:'坎',2:'坤',3:'震',4:'巽',5:'中',6:'乾',7:'兌',8:'艮',9:'離'}

def period_semantic(n):
    if n not in PERIOD: raise ValueError('period must be 1..9')
    return {'state':'SEMANTIC_ONLY','profile':'XUAN_KONG_SAN_YUAN_SEMANTIC_L2','period':n,'yuan':PERIOD[n],'gua':TRIGRAM[n],'epoch_routing':'BLOCKED_BY_EPOCH_PROFILE','flying_star_grid':'NOT_IMPLEMENTED'}

def route_year(year,epoch_profile=None):
    if epoch_profile is None:return {'state':'BLOCKED_BY_EPOCH_PROFILE','year':year,'profile':'XUAN_KONG_SAN_YUAN_SEMANTIC_L2'}
    return {'state':'BLOCKED_PROFILE_NOT_MATERIALIZED','year':year,'requested_epoch_profile':epoch_profile}
