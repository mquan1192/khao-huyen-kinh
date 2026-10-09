"""Run7554: explicit Meihua computational profiles; authorship remains separate."""
PROFILES={
 'MEIHUA_TIME_NUMBER_DIGITAL_WITNESS_V1':{'year':True,'month':True,'day':True,'hour':True,'authorship':'UNESTABLISHED'},
 'MEIHUA_TIME_NUMBER_RESEARCH_NO_YEAR_V1':{'year':False,'month':True,'day':True,'hour':True,'authorship':'RESEARCH_TRANSFORM'},
}
def mod1(n,m):return ((int(n)-1)%m)+1
def compute(year,month,day,hour,profile):
 if profile not in PROFILES:return {'status':'BLOCKED_UNKNOWN_PROFILE'}
 p=PROFILES[profile];base=(year if p['year'] else 0)+month+day
 return {'status':'RESOLVED_PROFILE_SPECIFIC','upper':mod1(base,8),'lower':mod1(base+hour,8),'moving_line':mod1(base+hour,6),'profile':profile,'authorship_claim':False,'predictive_claim':False}
