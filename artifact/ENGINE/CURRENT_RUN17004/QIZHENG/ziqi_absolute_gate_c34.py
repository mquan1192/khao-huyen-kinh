REQUIRED=('epoch_date','calendar_profile','coordinate_frame','mansion_degree_profile','source_passage','source_locator')

def qualify_absolute(config):
    missing=[x for x in REQUIRED if not config.get(x)]
    if missing: return {'status':'BLOCKED_BY_EPOCH_CALENDAR_PROFILE','missing':missing,'absolute_operator':False}
    if config.get('calendar_profile_status')!='EXECUTABLE_VERIFIED':
        return {'status':'BLOCKED_BY_CALENDAR_PROFILE','missing':[],'absolute_operator':False}
    return {'status':'ELIGIBLE_FOR_PROFILE_IMPLEMENTATION','missing':[],'absolute_operator':True}

def current_state(): return 'BLOCKED_BY_EPOCH_CALENDAR_PROFILE'
