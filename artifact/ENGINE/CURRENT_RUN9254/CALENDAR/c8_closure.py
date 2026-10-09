ALLOWED={'CLOSED_CANDIDATE_WITH_PRESERVED_EXTRACTION_GAPS','BLOCKED_ON_TABLE_EXTRACTION'}
def valid_state(s): return s in ALLOWED
def conversion_enabled(full_year_ready): return int(full_year_ready)>0
def cycle_closed(state, full_year_ready):
    return state=='CLOSED_CANDIDATE_WITH_PRESERVED_EXTRACTION_GAPS' and full_year_ready==0
def preserve_gap(x): return x in {'TABLE_EXTRACTION_REQUIRED','PROFILE_IDENTITY_NOT_ESTABLISHED','ANNUAL_WITNESS_IDENTIFIED_NOT_TRANSCRIBED'}
def next_cycle(pointer):
    if pointer!=9254: raise ValueError('unexpected pointer')
    return 9255
