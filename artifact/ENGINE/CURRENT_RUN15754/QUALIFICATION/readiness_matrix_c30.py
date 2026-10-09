ALLOWED={'FULL','PROFILE_SPECIFIC','PARTIAL','BLOCKED_BY_SOURCE','BLOCKED_BY_TRANSCRIPTION','BLOCKED_BY_TABLE','BLOCKED_BY_OPERATOR','COMPUTATIONAL_ONLY','EMPIRICALLY_UNVALIDATED','PARTIAL_PROFILE_SPECIFIC','PROFILE_SPECIFIC_STAGE_COMPOSER_PARTIAL','PROFILE_SPECIFIC_PARTIAL','FULL_FOR_COMPOSITION_CONTRACT','READY_NO_REAL_DATASET'}
def validate(domains):return all(v.get('state') in ALLOWED and isinstance(v.get('strong_action'),bool) for v in domains.values())
def any_strong_action(domains):return any(v['strong_action'] for v in domains.values())
