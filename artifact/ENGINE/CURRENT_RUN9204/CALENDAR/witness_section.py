def section_kind(year, boundary=1850):
    return 'HISTORICAL_OR_RETROSPECTIVE' if year < boundary else 'PROJECTED_OR_PRECOMPUTED'
def annual_identified_is_ready(transcription_state): return transcription_state=='FULL_YEAR_READY'
def boundary_exactly_established(): return False
def can_use_for_conversion(full_year_ready): return bool(full_year_ready)
def next_pointer(p):
    if p!=9204: raise ValueError('unexpected pointer')
    return 9205
