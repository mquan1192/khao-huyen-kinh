MODULES={
 'ziwei':{'release_state':'ENABLED_PARTIAL_PROFILE_SPECIFIC','enabled':True,'profiles':['NAMED_NON_JIELAN_PROFILES'],'unsupported':['JIELAN_DIRECT_CLAIMS_WITHOUT_FACSIMILE','UNSPECIFIED_PROFILE'],'limitations':['leap_month_profile_split','late_Zi_profile_split','Fenggao_doc_code_split']},
 'qimen':{'release_state':'ENABLED_PROFILE_SPECIFIC','enabled':True,'profiles':['SOURCE_BACKED_REGIME_PROFILES'],'unsupported':['UNSPECIFIED_PROFILE','UNSUPPORTED_REGIME_FALLBACK'],'limitations':['regime_variants_preserved']}}
def qualify(module,profile=None,path=None):
 x=MODULES.get(module)
 if not x:return {'status':'UNKNOWN_MODULE_BLOCKED'}
 if not x['enabled']:return {'status':'MODULE_DISABLED'}
 if not profile:return {'status':'PROFILE_REQUIRED'}
 if path in x['unsupported']:return {'status':'UNSUPPORTED_PATH_BLOCKED'}
 return {'status':'RELEASE_PATH_ALLOWED','release_state':x['release_state'],'profile':profile}
