def qizheng(mode):
 if mode=='RELATIVE_ZIQI_PROFILE':return {'status':'RELEASE_PATH_ALLOWED','state':'ENABLED_PARTIAL_PROFILE_SPECIFIC_RELATIVE_ONLY'}
 if mode in {'ABSOLUTE_ZIQI_CHART','ABSOLUTE_EPOCH_MAPPING'}:return {'status':'UNSUPPORTED_PATH_BLOCKED','reason':'ABSOLUTE_EPOCH_PROFILE_BLOCKED'}
 return {'status':'UNKNOWN_MODE_BLOCKED'}
def xjbf(mode,profile=None):
 if mode=='RULE_BODY_INVENTORY' and profile:return {'status':'RELEASE_PATH_ALLOWED','inventory':'129/129','universal_operator_claim':False}
 if mode=='UNIVERSAL_129_OPERATOR_ENGINE':return {'status':'OVERCLAIM_BLOCKED'}
 if not profile:return {'status':'PROFILE_REQUIRED'}
 return {'status':'UNKNOWN_MODE_BLOCKED'}
