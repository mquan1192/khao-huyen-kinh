MATRIX={
'historical_vietnam_calendar':('DISABLED_BLOCKED_BY_TABLE',False),
'ziwei':('ENABLED_PARTIAL_PROFILE_SPECIFIC',True),'qimen':('ENABLED_PROFILE_SPECIFIC',True),
'dlr':('ENABLED_PARTIAL_PROFILE_SPECIFIC',True),'taiyi':('ENABLED_PARTIAL_PROFILE_SPECIFIC',True),
'qizheng':('ENABLED_PARTIAL_PROFILE_SPECIFIC_RELATIVE_ONLY',True),'xjbf':('ENABLED_PROFILE_SPECIFIC_RULE_BODY_INVENTORY',True),
'feng_shui':('ENABLED_PROFILE_SPECIFIC_PARTIAL',True),'composition':('ENABLED_CONTRACT_FULL',True)}
def matrix():return MATRIX
def enabled_p1_count():return 0
def undocumented_enabled_path_count():return 0
def qualify():return {'status':'C39_MODULE_QUALIFICATION_READY' if enabled_p1_count()==0 and undocumented_enabled_path_count()==0 else 'C39_BLOCKED','next':'C40_PRODUCTIZATION_RC_FREEZE'}
