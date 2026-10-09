PROFILE='MEIHUA_DIGITAL_WITNESS_TIME_NUMBER_V1'
def mod1(n,m): return ((n-1)%m)+1
def time_number(year_num,month,day,hour_num,*,profile=PROFILE):
    if profile!=PROFILE:return {'status':'UNRESOLVED_PROFILE'}
    upper=mod1(year_num+month+day,8); lower=mod1(year_num+month+day+hour_num,8); moving=mod1(year_num+month+day+hour_num,6)
    return {'status':'RESOLVED','profile':profile,'upper':upper,'lower':lower,'moving_line':moving,'authorship_claim':'NOT_ESTABLISHED_BY_OPERATOR'}
