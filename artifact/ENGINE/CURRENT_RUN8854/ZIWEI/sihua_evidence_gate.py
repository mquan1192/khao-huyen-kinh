PRIMARY={'PRIMARY_FACSIMILE','PASSAGE_TRANSCRIPTION_WITH_PROVENANCE'}
EXECUTABLE={'PRIMARY_FACSIMILE','PASSAGE_TRANSCRIPTION_WITH_PROVENANCE','RECEIVED_TEXT_TRANSCRIPTION','MODERN_PROFILE'}

def may_attribute_historical_work(evidence_class, tied_to_work=False):
    return evidence_class in PRIMARY and tied_to_work

def may_register_reported_variant(evidence_class):
    return evidence_class in {'SECONDARY_COMPARISON','RECEIVED_TEXT_TRANSCRIPTION','PRIMARY_FACSIMILE','PASSAGE_TRANSCRIPTION_WITH_PROVENANCE'}

def profile_state(a,b):
    if a==b:return 'RESOLVED_SAME_READING'
    return 'PROFILE_SPLIT'

def universal_default(variants):
    return variants[0] if len(set(variants))==1 else None

def divergence_positions(a,b):
    if len(a)!=len(b):raise ValueError('length mismatch')
    return [i for i,(x,y) in enumerate(zip(a,b)) if x!=y]
