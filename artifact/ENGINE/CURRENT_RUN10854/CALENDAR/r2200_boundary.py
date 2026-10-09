
def classify_r2200(year:int):
 if year<1544 or year>1903: return 'OUTSIDE_REPORTED_SPAN'
 if year<1850: return 'RETROSPECTIVE_OR_HISTORICAL_TABLE'
 if year==1850: return 'TRANSITION_YEAR_WORDING_OVERLAP_REQUIRES_PAGE_CHECK'
 return 'PROJECTED_OR_PRECOMPUTED_TABLE'
def exact_1850_side(): return None
