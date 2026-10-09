ALLOWED_CHANGE={'P0_FIX','P1_ENABLED_SCOPE_FIX','DOC_TEST_PARITY_FIX','PACKAGING_INTEGRITY_FIX'}
def triage(defects):
 p0=[d for d in defects if d.get('severity')=='P0' and d.get('open',True)]
 p1=[d for d in defects if d.get('severity')=='P1' and d.get('enabled_scope',False) and d.get('open',True)]
 feature=[d for d in defects if d.get('change_class') not in ALLOWED_CHANGE]
 return {'P0_open':len(p0),'enabled_P1_open':len(p1),'feature_creep':len(feature),'release_blocked':bool(p0 or p1 or feature)}
def current_defects():return [{'id':'C40_FIXTURE_WORDING','severity':'P2','enabled_scope':False,'open':False,'change_class':'DOC_TEST_PARITY_FIX'}]
