PREDICTIVE_MARKERS=('guaranteed forecast','predictive efficacy','validated probability','production prediction')
def evaluate(*,claim_class='COMPUTATIONAL_FACT',capability_state='PROFILE_SPECIFIC',empirical_state='NO_RELIABLE_BASIS_NO_REAL_DATASET',profile=None,text='',enabled=True):
 if not enabled:return {'allowed':False,'reason':'CAPABILITY_DISABLED'}
 if capability_state.startswith('BLOCKED') or capability_state.startswith('DISABLED'):return {'allowed':False,'reason':'CAPABILITY_NOT_EXECUTABLE'}
 if claim_class in {'EMPIRICAL_CLAIM','PREDICTIVE_CLAIM'} and empirical_state!='PROSPECTIVE_VALIDATED':return {'allowed':False,'reason':'NO_PROSPECTIVE_EMPIRICAL_BASIS'}
 if capability_state in {'PROFILE_SPECIFIC','PARTIAL_PROFILE_SPECIFIC','PROFILE_SPECIFIC_PARTIAL'} and not profile:return {'allowed':False,'reason':'PROFILE_REQUIRED_FOR_CLAIM'}
 if any(x in text.lower() for x in PREDICTIVE_MARKERS) and empirical_state!='PROSPECTIVE_VALIDATED':return {'allowed':False,'reason':'PREDICTIVE_WORDING_BLOCKED'}
 return {'allowed':True,'reason':'BOUNDED_CLAIM_ALLOWED'}
