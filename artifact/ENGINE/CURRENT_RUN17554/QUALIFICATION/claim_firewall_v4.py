def evaluate(c):
 cls=c.get('claim_class')
 if not c.get('evidence_chain_complete',False): return {'allowed':False,'reason':'EVIDENCE_CHAIN_INCOMPLETE'}
 if c.get('source_access_state')=='ACCESS_RESTRICTED' and c.get('claim_requires_direct_passage'): return {'allowed':False,'reason':'DIRECT_PASSAGE_NOT_RECOVERED'}
 if c.get('capability_state','').startswith('BLOCKED'): return {'allowed':False,'reason':'CAPABILITY_BLOCKED'}
 if c.get('universal') and ('PROFILE_SPECIFIC' in c.get('capability_state','') or c.get('profile_specific')): return {'allowed':False,'reason':'PROFILE_SPECIFIC_NE_UNIVERSAL'}
 if cls=='ASTRONOMICAL_FACT' and c.get('basis')=='TRADITIONAL_RULE': return {'allowed':False,'reason':'TRADITIONAL_RULE_NE_ASTRONOMICAL_FACT'}
 if cls in {'EMPIRICAL_CLAIM','PREDICTIVE_CLAIM'} and c.get('empirical_state')=='NO_RELIABLE_BASIS_NO_REAL_DATASET': return {'allowed':False,'reason':'NO_REAL_DATASET'}
 if cls=='PREDICTIVE_CLAIM' and not c.get('prospective_validated'): return {'allowed':False,'reason':'PROSPECTIVE_REQUIRED'}
 return {'allowed':True,'reason':'WITHIN_EVIDENCE_AND_CAPABILITY'}
