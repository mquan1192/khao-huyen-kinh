\
REQUIRED=('work','witness','passage','predicate','prerequisites','output','profile')

def compile_rule(record:dict)->dict:
    missing=[k for k in REQUIRED if not record.get(k)]
    fixture=bool(record.get('fixture_passed',False))
    if missing:
        return {'executable':False,'state':'BLOCKED_BY_OPERATOR','missing':missing,'title':record.get('title')}
    if not fixture:
        return {'executable':False,'state':'FIXTURE_REQUIRED','missing':[],'title':record.get('title')}
    return {'executable':True,'state':'PROFILE_SPECIFIC','missing':[],'title':record.get('title'),'profile':record['profile']}

def coverage(records):
    out={'total':len(records),'title_indexed':0,'rule_body_transcribed':0,'predicate_formalized':0,'fixture_passed':0,'executable':0}
    for r in records:
        out['title_indexed']+=bool(r.get('title'))
        out['rule_body_transcribed']+=bool(r.get('passage'))
        out['predicate_formalized']+=bool(r.get('predicate'))
        out['fixture_passed']+=bool(r.get('fixture_passed'))
        out['executable']+=compile_rule(r)['executable']
    return out

def title_only(title,work='六壬大全'):
    return {'title':title,'work':work,'witness':'indexed title witness','passage':None,'predicate':None,'prerequisites':None,'output':None,'profile':None,'fixture_passed':False}
