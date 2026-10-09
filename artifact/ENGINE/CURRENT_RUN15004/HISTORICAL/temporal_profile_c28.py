REQUIRED=('profile_id','jurisdiction','valid_from','valid_to','work','witness','authority_class')
def validate(p):
 miss=[k for k in REQUIRED if k not in p or p[k] in (None,'') and k not in ('valid_from','valid_to')]
 if miss:return {'valid':False,'missing':miss}
 if p['valid_from'] is not None and p['valid_to'] is not None and p['valid_from']>p['valid_to']:return {'valid':False,'error':'inverted interval'}
 return {'valid':True,'missing':[]}
def applies(p,year,jurisdiction):
 if not validate(p)['valid'] or p['jurisdiction']!=jurisdiction:return False
 return (p['valid_from'] is None or year>=p['valid_from']) and (p['valid_to'] is None or year<=p['valid_to'])
def overlapping(profiles,year,jurisdiction): return [p['profile_id'] for p in profiles if applies(p,year,jurisdiction)]
