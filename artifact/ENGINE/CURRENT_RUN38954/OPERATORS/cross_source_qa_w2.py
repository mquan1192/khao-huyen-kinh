HIGH_AUTH={'DIRECT_REPOSITORY_BYTES':4,'DIRECT_FACSIMILE_OBJECT':4,'DERIVATIVE_PUBLISHED_FACSIMILE':3,'OCR_TRANSCRIPTION':2,'BIBLIOGRAPHIC_HOLDING_RECORD':2,'COMMUNITY_ACCESS_REPORT':1}
def compare(a,b):
    if a.get('claim')==b.get('claim'):
        return {'state':'AGREE','canonicalize':False,'requires_review':False}
    # disagreement is never resolved by rank alone for operator-bearing text
    op=bool(a.get('operator_bearing') or b.get('operator_bearing'))
    return {'state':'CONFLICT_PRESERVED','canonicalize':False,'requires_review':op or True}
def substitution_allowed(source_period,target_period):
    return source_period==target_period
def evidence_rank(kind): return HIGH_AUTH.get(kind,0)
def resolve_by_majority(items):
    return {'resolved':False,'reason':'MAJORITY_VOTE_FORBIDDEN_FOR_CONFLICTING_OR_DEPENDENT_TRADITIONS','item_count':len(items)}
def current_conflicts():
    return {
      'trach_nhat_glyph': 'UNRESOLVED_EXACT_PAGE_GLYPH',
      'jielan_imprint': 'UNRESOLVED_VARIANTS_PRESERVED',
      'san_he_profile': 'CONFLICT_PRESERVED',
      'xuan_kong_profile': 'NAMED_PROFILE_BOUNDARY_PRESERVED',
      'calendar_period': 'CROSS_PERIOD_SUBSTITUTION_FORBIDDEN',
    }
