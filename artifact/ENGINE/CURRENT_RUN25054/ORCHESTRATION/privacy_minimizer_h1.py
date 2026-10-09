ALLOW={'PERSONAL_DESTINY':{'birth_datetime','timezone','birth_place_or_calendar_profile','sex_profile','focus'},'QUESTION_DIVINATION':{'question','question_time','timezone'},'FENGSHUI':{'sitting_bearing','facing_bearing','zones','site_observation','resident_profile'},'AUSPICIOUS_DATE':{'action_type','date_start','date_end','timezone','constraints','personal_filters'},'SEQUENCE_INTELLIGENCE':{'dataset_type','rows','provenance'}}
def minimize(lane,payload):
 allowed=ALLOW.get(lane,set());return {k:v for k,v in payload.items() if k in allowed}
def retention_policy():return {'persist_raw_personal_input':False,'persist_only_with_explicit_artifact_request':True}
