REQ={
 'PERSONAL_DESTINY':('birth_datetime','timezone','birth_place_or_calendar_profile'),
 'QUESTION_DIVINATION':('question',),
 'FENGSHUI':('sitting_bearing','facing_bearing'),
 'AUSPICIOUS_DATE':('action_type','date_start','date_end','timezone'),
 'SEQUENCE_INTELLIGENCE':('dataset_type','rows','provenance')}
def validate(lane,payload):
 if lane not in REQ:return {'state':'UNSUPPORTED_LANE','missing':[]}
 missing=[k for k in REQ[lane] if payload.get(k) in (None,'')]
 return {'state':'READY' if not missing else 'MISSING_INPUT','missing':missing,'required':REQ[lane]}
