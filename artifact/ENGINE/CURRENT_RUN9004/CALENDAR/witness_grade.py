ALLOWED={'WITNESS_ONLY','TABLE_EXTRACTION_REQUIRED','EXECUTABLE'}
def valid_status(x): return x in ALLOWED
def output_similarity_proves_identity(): return False
def contemporaneous_for_all_years(witness_type): return witness_type=='CONTEMPORANEOUS_ANNUAL'
def series_start_from_transition(year, lunar_month):
    if lunar_month!=12: raise ValueError('transition expected in lunar month 12')
    return year+1
def executable(status): return status=='EXECUTABLE'
def next_pointer(p):
    if p!=9004: raise ValueError('unexpected pointer')
    return 9005
