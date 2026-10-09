def verify(entry):
 req=('work','witness','profile','operator')
 missing=[k for k in req if not entry.get(k)]
 if missing:return {'state':'FAIL_CLOSED_PROVENANCE','missing':missing,'capability_allowed':False}
 if entry.get('checksum_expected') and entry.get('checksum_actual')!=entry.get('checksum_expected'):return {'state':'FAIL_CLOSED_CORRUPT_SOURCE','missing':[],'capability_allowed':False}
 return {'state':'PROVENANCE_OK','missing':[],'capability_allowed':True}
