PROFILE='DECOZ_MODERN_PRACTITIONER_V1'; MASTERS={11,22,33}
def reduce_num(n,keep_masters=True):
    n=abs(int(n))
    while n>9 and not (keep_masters and n in MASTERS): n=sum(map(int,str(n)))
    return n
def life_path(month,day,year,*,profile=PROFILE):
    if profile!=PROFILE:return {'status':'UNRESOLVED_PROFILE'}
    parts=[reduce_num(month),reduce_num(day),reduce_num(year)]
    return {'status':'RESOLVED','profile':profile,'parts':parts,'life_path':reduce_num(sum(parts)),'historical_status':'MODERN_PRACTITIONER_PROFILE'}
