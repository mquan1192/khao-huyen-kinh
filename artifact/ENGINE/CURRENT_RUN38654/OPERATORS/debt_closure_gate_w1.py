REQUIRED = {
 'TRACH_NHAT_FULL_60_DAY_HOUR_TABLE': ('direct_primary_bytes','exact_operator_bearing_page','independent_witness','no_unresolved_glyph_conflict'),
 'CALENDAR_TABLE_BYTES': ('direct_period_table_bytes','boundary_identity','repository_provenance','reproducible_parser'),
 'JIELAN_1581_DIRECT_PRIMARY': ('direct_repository_bytes','imprint_identity','operator_bearing_pages','profile_reconciliation'),
 'SAN_HE_EXECUTABLE_PROFILE': ('named_profile','operator_body','conflict_boundary','site_advisory_scope'),
 'XUAN_KONG_EPOCH_FLYING_STAR': ('epoch_anchor','year_router','flying_star_grid','named_profile'),
 'REAL_IMMUTABLE_SEQUENCE_DATASET': ('immutable_dataset','pre_outcome_freeze','dataset_hash','prospective_protocol'),
}

def evaluate(debt_id, evidence):
    req=REQUIRED[debt_id]
    missing=[k for k in req if not evidence.get(k,False)]
    full=not missing
    return {'debt_id':debt_id,'required':list(req),'missing':missing,'full_closure':full,'state':'RESOLVED_EXECUTABLE' if full else 'BLOCKED_OR_PARTIAL'}

def current_evidence():
    return {
      'TRACH_NHAT_FULL_60_DAY_HOUR_TABLE': {'direct_primary_bytes':True,'exact_operator_bearing_page':False,'independent_witness':True,'no_unresolved_glyph_conflict':False},
      'CALENDAR_TABLE_BYTES': {'direct_period_table_bytes':False,'boundary_identity':False,'repository_provenance':True,'reproducible_parser':False},
      'JIELAN_1581_DIRECT_PRIMARY': {'direct_repository_bytes':False,'imprint_identity':False,'operator_bearing_pages':False,'profile_reconciliation':False},
      'SAN_HE_EXECUTABLE_PROFILE': {'named_profile':True,'operator_body':True,'conflict_boundary':True,'site_advisory_scope':False},
      'XUAN_KONG_EPOCH_FLYING_STAR': {'epoch_anchor':False,'year_router':False,'flying_star_grid':False,'named_profile':True},
      'REAL_IMMUTABLE_SEQUENCE_DATASET': {'immutable_dataset':False,'pre_outcome_freeze':True,'dataset_hash':False,'prospective_protocol':True},
    }

def summary():
    results={k:evaluate(k,v) for k,v in current_evidence().items()}
    return {'results':results,'resolved_debt_count':sum(x['full_closure'] for x in results.values()),'unresolved_debt_count':sum(not x['full_closure'] for x in results.values())}
