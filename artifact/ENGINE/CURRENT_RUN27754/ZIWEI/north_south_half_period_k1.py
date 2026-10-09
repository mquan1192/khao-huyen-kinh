PROFILE='ZIWEI_QUANSHU_TIMING_K1'

def classify(year_polarity:str, sex:str, limit_kind='DA_XIAN'):
    yp=year_polarity.upper(); sx=sex.upper(); lk=limit_kind.upper()
    if yp not in {'YANG','YIN'} or sx not in {'MALE','FEMALE'}: return {'state':'INVALID_INPUT','profile':PROFILE}
    south=(yp=='YANG' and sx=='MALE') or (yp=='YIN' and sx=='FEMALE')
    governing='SOUTH_DOU' if south else 'NORTH_DOU'
    if lk=='DA_XIAN': favored_half='LATER_FIVE_YEARS' if south else 'EARLIER_FIVE_YEARS'
    elif lk=='XIAO_XIAN': favored_half='LATER_HALF_YEAR' if south else 'EARLIER_HALF_YEAR'
    else: return {'state':'UNSUPPORTED_LIMIT_KIND','profile':PROFILE}
    return {'state':'PROFILE_HINT','governing':governing,'favored_half':favored_half,'profile':PROFILE,'forecast':False}
