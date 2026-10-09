def evaluate(claim):
 cls=claim.get('claim_class'); cap=claim.get('capability_state',''); evidence=claim.get('evidence',[])
 if claim.get('universal') and ('PROFILE_SPECIFIC' in cap or 'PARTIAL' in cap):return {'allowed':False,'reason':'PROFILE_SPECIFIC_NE_UNIVERSAL'}
 if cls=='ASTRONOMICAL_FACT' and claim.get('basis')=='TRADITIONAL_RULE':return {'allowed':False,'reason':'TRADITIONAL_RULE_NE_ASTRONOMICAL_FACT'}
 if cls in {'EMPIRICAL_CLAIM','PREDICTIVE_CLAIM'} and claim.get('empirical_state')=='NO_RELIABLE_BASIS_NO_REAL_DATASET':return {'allowed':False,'reason':'NO_REAL_DATASET'}
 if cls=='PREDICTIVE_CLAIM' and not claim.get('prospective_validated'):return {'allowed':False,'reason':'PROSPECTIVE_REQUIRED'}
 if not evidence:return {'allowed':False,'reason':'EVIDENCE_REQUIRED'}
 return {'allowed':True,'reason':'CLAIM_CLASS_WITHIN_EVIDENCE'}
