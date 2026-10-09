def extraction_batch(*,checked_sources,eligible_pages):
    if not checked_sources: return {'state':'INVALID_UNCHECKED_EMPTY_BATCH','rows':None}
    if eligible_pages==0: return {'state':'VERIFIED_ZERO_ELIGIBLE_PAGES','rows':0}
    return {'state':'TRANSCRIPTION_REQUIRED','rows':None}
def can_call_full_year_ready(rows): return bool(rows and rows>0)
def synthetic_rows_allowed(): return False
