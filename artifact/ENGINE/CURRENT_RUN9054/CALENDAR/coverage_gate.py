def full_year_ready(months, leap_resolved, new_year_resolved, provenance_complete):
    return months in (12,13) and bool(leap_resolved and new_year_resolved and provenance_complete)
def span_implies_coverage(): return False
def can_convert(ready_count): return int(ready_count)>0
def missing_reason(ready_count): return None if can_convert(ready_count) else 'BLOCKED_ON_TABLE_EXTRACTION'
def next_pointer(p):
    if p!=9054: raise ValueError('unexpected pointer')
    return 9055
