"""Release boundary contracts for source-blocked capabilities.

This module intentionally does not infer missing historical source material.
"""
ZIWEI_READY_PROFILES={'QUANSHU_WIKISOURCE','IZTRO_MAIN_OBSERVED_2026_09_12'}
ZIWEI_DOC_ONLY={'PRIOR_DOC_REVERSE_FROM_YIN'}
QIZHENG_RELATIVE={'ZHANGGUO_29_DAY_PER_DEGREE','TUSHUBIAN_MING'}
CALENDAR_WITNESSES={'R2200','A.1237','VHv.2814'}

def historical_calendar_gate(*,witness,page_bytes_sha256=None,table_rows=0,full_year_ready=False,raw_corrected_separated=False):
    if witness not in CALENDAR_WITNESSES:
        return {'state':'BLOCKED_UNKNOWN_WITNESS','enabled':False}
    if not page_bytes_sha256 or table_rows <= 0:
        return {'state':'DISABLED_BLOCKED_BY_TABLE','enabled':False,'witness':witness}
    if witness=='A.1237' and not raw_corrected_separated:
        return {'state':'BLOCKED_RAW_CORRECTED_LAYER_NOT_SEPARATED','enabled':False,'witness':witness}
    if not full_year_ready:
        return {'state':'EVIDENCE_PACKET_READY_NOT_FULL_YEAR','enabled':False,'witness':witness}
    return {'state':'FULL_YEAR_EVIDENCE_PACKET_READY_FOR_QA','enabled':False,'witness':witness,'auto_promote':False}

def ziwei_gate(profile,*,direct_jielan_page=False):
    if profile in ZIWEI_READY_PROFILES:
        return {'state':'PROFILE_SPECIFIC_READY','enabled':True,'profile':profile}
    if profile in ZIWEI_DOC_ONLY:
        return {'state':'DOCUMENTATION_ONLY_UNBOUND','enabled':False,'profile':profile}
    if profile=='JIELAN_1581':
        return {'state':'PRIMARY_PAGE_REQUIRED' if not direct_jielan_page else 'PRIMARY_PAGE_PRESENT_REQUIRES_RULE_EXTRACTION_QA','enabled':False,'profile':profile,'auto_promote':False}
    return {'state':'UNKNOWN_PROFILE_BLOCKED','enabled':False,'profile':profile}

def qizheng_gate(profile,*,mode='relative',epoch=None,calendar_profile=None,coordinate_frame=None,mansion_degree_profile=None):
    if profile not in QIZHENG_RELATIVE:
        return {'state':'UNKNOWN_PROFILE_BLOCKED','enabled':False}
    if mode=='relative':
        return {'state':'PROFILE_SPECIFIC_RELATIVE_READY','enabled':True,'profile':profile}
    if mode!='absolute':
        return {'state':'UNKNOWN_MODE_BLOCKED','enabled':False}
    missing=[k for k,v in {'epoch':epoch,'calendar_profile':calendar_profile,'coordinate_frame':coordinate_frame,'mansion_degree_profile':mansion_degree_profile}.items() if not v]
    if missing:
        return {'state':'ABSOLUTE_BLOCKED_BY_SOURCE_PROFILE','enabled':False,'missing':missing,'profile':profile}
    return {'state':'ABSOLUTE_INPUTS_PRESENT_REQUIRES_SOURCE_QA','enabled':False,'profile':profile,'auto_promote':False}

def release_boundary_summary():
    return {
        'historical_vietnam_calendar':'DISABLED_BLOCKED_BY_TABLE',
        'ziwei':'ENABLED_PARTIAL_PROFILE_SPECIFIC',
        'qizheng':'ENABLED_PARTIAL_PROFILE_SPECIFIC_RELATIVE_ONLY',
        'predictive_claim_allowed':False,
    }
