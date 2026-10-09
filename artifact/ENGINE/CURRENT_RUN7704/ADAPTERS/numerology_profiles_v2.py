"""Run7704: modern numerology profile separation and feature normalization."""
PROFILES={'MODERN_PYTHAGOREAN_DECOZ_V1':{'masters':(11,22,33),'reduce_components_separately':True},'RESEARCH_DIGIT_SUM_V1':{'masters':(), 'reduce_components_separately':False}}
def reduce_num(n,masters=()):
 n=abs(int(n))
 while n>9 and n not in masters:n=sum(map(int,str(n)))
 return n
def life_path(month,day,year,profile):
 if profile not in PROFILES:return {'status':'BLOCKED_UNKNOWN_PROFILE'}
 p=PROFILES[profile]
 if p['reduce_components_separately']:
  vals=[reduce_num(x,p['masters']) for x in (month,day,year)];v=reduce_num(sum(vals),p['masters'])
 else:v=reduce_num(int(f'{month}{day}{year}'),p['masters'])
 return {'status':'RESOLVED_MODERN_PROFILE','value':v,'profile':profile,'ancient_pythagorean_identity_claim':False,'predictive_claim':False}
