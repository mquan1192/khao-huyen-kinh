def release_state(full_year_ready=False,page_table_hashes=None):
 if not full_year_ready:return {'state':'DISABLED_BLOCKED_BY_TABLE','enabled':False,'reason':'FULL_YEAR_READY_0'}
 if not page_table_hashes:return {'state':'DISABLED_BLOCKED_BY_TABLE','enabled':False,'reason':'PAGE_TABLE_PROVENANCE_MISSING'}
 return {'state':'PROFILE_SPECIFIC_CANDIDATE','enabled':True}
def modern_fallback_allowed():return False
