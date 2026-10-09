MENG=set('寅申巳亥');ZHONG=set('子午卯酉');JI=set('辰戌丑未')
def season_class(branch):
    if branch in MENG:return 'MENG'
    if branch in ZHONG:return 'ZHONG'
    if branch in JI:return 'JI'
    raise ValueError('branch')
def choose_deepest(candidates):
    if not candidates:return {'status':'BLOCKED_NO_CANDIDATE'}
    md=max(c['depth'] for c in candidates); tied=[c for c in candidates if c['depth']==md]
    return {'status':'UNIQUE_DEEPEST','candidate':tied[0]} if len(tied)==1 else {'status':'TIE_REQUIRES_PROFILE_RESOLUTION','candidates':tied}
def later_meng_zhong_ji_tie(candidates):
    for cls in ('MENG','ZHONG','JI'):
        subset=[c for c in candidates if season_class(c['lower_branch'])==cls]
        if len(subset)==1:return {'status':'RESOLVED_LATER_PROFILE','candidate':subset[0],'class':cls}
        if len(subset)>1:return {'status':'UNRESOLVED_WITHIN_CLASS','candidates':subset,'class':cls}
    return {'status':'BLOCKED_NO_CANDIDATE'}
def jingyou_gate(precomputed_depths):
    return {'status':'JINGYOU_WITNESS_TIE_LAYER_ONLY__DEPTH_COUNT_NOT_RETROJECTED','input':precomputed_depths}
