CAPABILITIES={
 'historical_vietnam_calendar':{'state':'DISABLED_BLOCKED_BY_TABLE','enabled':False,'profiles':[],'dependencies':['page_table_bytes'],'provenance_root':'CURRENT_RUN17654/REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml','tests':['calendar_fail_closed']},
 'ziwei':{'state':'PARTIAL_PROFILE_SPECIFIC','enabled':True,'profiles':['NAMED_PROFILE_ONLY'],'dependencies':['source_profile_registry'],'provenance_root':'CURRENT_RUN17654/REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml','tests':['profile_isolation']},
 'qimen':{'state':'PROFILE_SPECIFIC','enabled':True,'profiles':['NAMED_PROFILE_ONLY'],'dependencies':['source_profile_registry'],'provenance_root':'CURRENT_RUN17654/REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml','tests':['profile_isolation']},
 'dlr':{'state':'PARTIAL_PROFILE_SPECIFIC','enabled':True,'profiles':['SOURCE_BACKED_SUBSET'],'dependencies':['predicate_registry'],'provenance_root':'CURRENT_RUN17654/REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml','tests':['unsupported_predicate_rejection']},
 'taiyi':{'state':'PARTIAL_PROFILE_SPECIFIC','enabled':True,'profiles':['SOURCE_BACKED_STAGE_COMPOSER'],'dependencies':['stage_registry'],'provenance_root':'CURRENT_RUN17654/REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml','tests':['unsupported_path_rejection']},
 'qizheng':{'state':'PARTIAL_PROFILE_SPECIFIC_RELATIVE_ONLY','enabled':True,'profiles':['RELATIVE_ZIQI'],'dependencies':['traditional_profile_registry'],'provenance_root':'CURRENT_RUN17654/REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml','tests':['absolute_epoch_block']},
 'xjbf':{'state':'PROFILE_SPECIFIC_RULE_BODY_INVENTORY','enabled':True,'profiles':['NAMED_PROFILE_ONLY'],'dependencies':['rule_body_registry'],'provenance_root':'CURRENT_RUN17654/REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml','tests':['no_universal_operator_claim']},
 'feng_shui':{'state':'PROFILE_SPECIFIC_PARTIAL','enabled':True,'profiles':['XIEJI_24SHAN_V1'],'dependencies':['family_profile_registry'],'provenance_root':'CURRENT_RUN17654/REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml','tests':['zhaijing_conflict_preserved']},
}
def inventory(): return CAPABILITIES
def release_enabled(name): return CAPABILITIES.get(name,{}).get('enabled',False)
def public_record_valid(r): return all(k in r and r[k] not in (None,'') for k in ['state','enabled','profiles','dependencies','provenance_root','tests'])
def predictive_claim_allowed(empirical='NO_RELIABLE_BASIS_NO_REAL_DATASET'): return False if empirical!='PROSPECTIVE_VALIDATED' else True
