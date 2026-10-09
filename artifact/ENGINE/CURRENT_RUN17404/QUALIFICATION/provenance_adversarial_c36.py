def evaluate(case):
 t=case.get('type')
 if t=='SOURCE_REMOVED': return {'status':'BLOCKED_BY_SOURCE'}
 if t=='TRANSCRIPTION_CORRUPTED': return {'status':'BLOCKED_SOURCE_INTEGRITY'}
 if t=='PASSAGE_HASH_MISMATCH': return {'status':'HANDOFF_INTEGRITY_FAIL'}
 if t=='WRONG_PROFILE': return {'status':'BLOCKED_BY_PROFILE'}
 if t=='INDEX_ONLY_EXECUTABLE_CLAIM': return {'status':'BLOCKED_OPERATOR_EVIDENCE_GAP'}
 return {'status':'UNKNOWN_CASE_BLOCKED'}
