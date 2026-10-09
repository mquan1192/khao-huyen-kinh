def flags(record):
 f=[]
 if record.get('claimed')=='FULL' and record.get('evidence_state') in {'PARTIAL','BLOCKED','PROFILE_SPECIFIC'}:f.append('FULL_FROM_PARTIAL')
 if record.get('claimed')=='UNIVERSAL' and record.get('profile_specific'):f.append('UNIVERSAL_FROM_PROFILE')
 if record.get('claimed_empirical') and record.get('basis')=='SOFTWARE_TESTS':f.append('EMPIRICAL_FROM_TESTS')
 if record.get('claimed_executable') and record.get('source_state')=='INDEX_ONLY':f.append('EXECUTABLE_FROM_INDEX_ONLY')
 if record.get('historical_identity') and record.get('basis')=='FORMAL_ISOMORPHISM':f.append('SOURCE_IDENTITY_FROM_ISOMORPHISM')
 return f
def safe_label(record):
 f=flags(record)
 return {'flags':f,'safe':not f,'label':record.get('evidence_state','UNVERIFIED') if f else record.get('claimed','UNVERIFIED'),'probability':None}
