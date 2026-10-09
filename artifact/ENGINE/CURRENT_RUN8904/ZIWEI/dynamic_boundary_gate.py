
def rule_eligible(evidence_role:str)->bool:
    return evidence_role in {'CONSTRUCTION_PASSAGE','MODERN_DOCUMENTATION','MODERN_IMPLEMENTATION'}

def historical_rule_eligible(evidence_role:str, tied_primary:bool)->bool:
    return evidence_role in {'PRIMARY_FACSIMILE_RULE','PROVENANCE_TIED_TRANSCRIPTION'} and tied_primary

def child_layer_from_parent_heading(parent_heading_only:bool)->str:
    return 'BLOCKED' if parent_heading_only else 'REQUIRES_RULE'

def boundary_profile(leap_policy:str, late_zi_policy:str):
    return (leap_policy,late_zi_policy)

def same_boundary_profile(a,b)->bool:return tuple(a)==tuple(b)

def flow_index(start:int, offset:int)->int:return (start+offset)%12

def liuri(month_palace:int, lunar_day:int)->int:
    if not 1<=lunar_day<=30:raise ValueError('bad day')
    return flow_index(month_palace,lunar_day-1)

def liushi(day_palace:int,time_index:int)->int:
    if not 0<=time_index<=11:raise ValueError('bad time')
    return flow_index(day_palace,time_index)
