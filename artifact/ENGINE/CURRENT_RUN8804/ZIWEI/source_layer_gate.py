BRANCHES='子丑寅卯辰巳午未申酉戌亥'

def place(start_index:int, year_branch:str)->int:
    if year_branch not in BRANCHES: raise ValueError('bad branch')
    return (start_index + BRANCHES.index(year_branch)) % 12

def received_tiancai(soul_index:int, year_branch:str)->int:
    return place(soul_index,year_branch)

def received_tianshou(body_index:int, year_branch:str)->int:
    return place(body_index,year_branch)

def iztro_formula(base_index:int,year_branch:str)->int:
    return (base_index + BRANCHES.index(year_branch)) % 12

def equivalent_all_year_branches(base_index:int)->bool:
    return all(place(base_index,b)==iztro_formula(base_index,b) for b in BRANCHES)

def historical_promotion(evidence_class:str, provenance_to_instance:bool)->bool:
    return evidence_class in {'FACSIMILE_PAGE','PASSAGE_TRANSCRIPTION_WITH_PROVENANCE'} and provenance_to_instance

def classify_identity(jielan_body_observed:bool, later_formula_observed:bool)->str:
    if not jielan_body_observed: return 'BLOCKED'
    return 'COMPARABLE' if later_formula_observed else 'HISTORICAL_ONLY'
