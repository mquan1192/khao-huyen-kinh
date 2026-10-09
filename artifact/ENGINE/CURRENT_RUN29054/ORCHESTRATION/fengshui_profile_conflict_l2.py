def assess(family,use_case):
    if family=='SAN_HE' and use_case=='SET_FACING_FROM_WATER':
        return {'state':'PROFILE_CONFLICT_REVIEW_REQUIRED','conflict':['SIKU_QINGNANG_INTERPRETIVE_L2','RUDIYAN_CRITIQUE_OF_SHUANGSHAN_SANHE'],'auto_execute':False}
    if family=='XUAN_KONG':
        return {'state':'SEMANTIC_ONLY','auto_execute':False,'reason':'EPOCH_AND_PROFILE_BODY_REQUIRED'}
    return {'state':'NO_KNOWN_CONFLICT_FOR_REQUEST','auto_execute':False}
