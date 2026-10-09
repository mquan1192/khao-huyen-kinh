ALLOWED={'ACQUIRED_TEXT_WITNESS','LOCATED_ACCESS_RESTRICTED','METADATA_ONLY','NOT_FOUND'}
def classify(status):
    if status not in ALLOWED: raise ValueError(status)
    return status
def may_formalize(*,status, passage=False, provenance=False):
    return status=='ACQUIRED_TEXT_WITNESS' and bool(passage) and bool(provenance)
def evidence_grade(status):
    return {'ACQUIRED_TEXT_WITNESS':'TEXT_WITNESS','LOCATED_ACCESS_RESTRICTED':'LOCATOR_ONLY','METADATA_ONLY':'METADATA_ONLY','NOT_FOUND':'NONE'}[classify(status)]
def empirical_promoted(): return False
