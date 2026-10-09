REQUIRED = ('work','witness_id','page_id','page_bytes_sha256','transcription','rule_heading')

def gate(record):
    missing=[k for k in REQUIRED if not record.get(k)]
    if missing:
        return {'status':'BLOCKED_PRIMARY_PASSAGE','missing':missing,'operator_promotion':False}
    if record.get('work')!='新刻纂集紫微斗數捷覽':
        return {'status':'PROFILE_MISMATCH','missing':[],'operator_promotion':False}
    return {'status':'PRIMARY_PASSAGE_ELIGIBLE_FOR_COLLATION','missing':[],'operator_promotion':True}

def current_jielan_state():
    return 'SOURCE_LOCATED_ACCESS_RESTRICTED'
