"""Source QA gates for LR-S/S2. Conservative by construction."""

def resolve_heading(*, image_verified=False, exact_glyph=None, transcript_variants=()):
    variants=[x for x in transcript_variants if x]
    if not image_verified or not exact_glyph:
        return {"state":"UNRESOLVED_PAGE_QA_REQUIRED","resolved":False,"value":None,"variants":variants}
    return {"state":"FACSIMILE_VERIFIED","resolved":True,"value":exact_glyph,"variants":variants}

def full_table_gate(*, jihai_resolved=False, renzi_resolved=False, all_cells_page_verified=False):
    ready=bool(jihai_resolved and renzi_resolved and all_cells_page_verified)
    return {"state":"FULL_TABLE_READY" if ready else "SOURCE_QA_INCOMPLETE","ready":ready,"interpolate":False}

def historical_calendar_gate(*, target_boundary_table=False, late_witness_routes=True):
    return {"state":"TARGET_TABLE_READY" if target_boundary_table else "TARGET_BOUNDARY_BLOCKED","late_witness_routes":late_witness_routes,"cross_period_substitution":False,"usable":bool(target_boundary_table)}

def s2_result():
    return {"state":"SOURCE_REDUNDANCY_IMPROVED_NO_DEBT_RESOLVED","resolved_debt_count":0,"release":False,"canonical_promotion":False}
