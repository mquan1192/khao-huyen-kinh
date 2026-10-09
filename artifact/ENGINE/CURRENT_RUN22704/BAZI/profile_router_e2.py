PROFILES={'YUANHAI_TENGOD_V1','ZIPING_MONTH_COMMAND_V1','DITIANSUI_STRENGTH_V1','DITIANSUI_TONGGUAN_V1'}
def route(requested_profile, payload):
    if requested_profile in (None,'AUTO','UNIVERSAL'): return {'state':'PROFILE_REQUIRED','outputs':[],'warning':'NO_UNIVERSAL_USEFUL_GOD'}
    if requested_profile not in PROFILES: return {'state':'UNSUPPORTED_PROFILE','outputs':[]}
    return {'state':'ROUTED','profile':requested_profile,'payload':payload,'claim_class':'TRADITIONAL_PROFILE_OUTPUT'}
def compose(profile_outputs):
    names=[x.get('profile') for x in profile_outputs]
    return {'state':'MULTI_PROFILE_READING','profiles':names,'merged_rule':False,'conflict_preserved':len(set(names))>1}
