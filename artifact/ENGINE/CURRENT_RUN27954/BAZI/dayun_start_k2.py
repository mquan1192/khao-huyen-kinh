PROFILE='YUANHAI_DAYUN_START_K2'

def direction(year_polarity:str, sex:str):
    yp=year_polarity.upper(); sx=sex.upper()
    if yp not in {'YANG','YIN'} or sx not in {'MALE','FEMALE'}:
        return {'state':'INVALID_INPUT','profile':PROFILE}
    forward=(yp=='YANG' and sx=='MALE') or (yp=='YIN' and sx=='FEMALE')
    return {'state':'READY','direction':'FORWARD' if forward else 'REVERSE','profile':PROFILE}

def start_age(days_to_relevant_jie:float, year_polarity:str, sex:str):
    d=direction(year_polarity,sex)
    if d['state']!='READY': return d
    if days_to_relevant_jie is None or days_to_relevant_jie < 0:
        return {'state':'MISSING_OR_INVALID_JIE_DISTANCE','profile':PROFILE}
    # source profile: 3 days fold to 1 year; preserve fractional result rather than invent rounding.
    years=float(days_to_relevant_jie)/3.0
    return {**d,'start_age_years':years,'rounding_policy':'NONE_PRESERVE_FRACTION','calendar_dependency':'RELEVANT_JIE_TIMESTAMP_REQUIRED'}
