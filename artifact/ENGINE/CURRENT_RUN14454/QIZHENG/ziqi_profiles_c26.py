\
PROFILES={'ZHANGGUO_29_DAY_PER_DEGREE','TUSHUBIAN_MING'}

def relative_displacement_deg(elapsed_days:float, profile:str)->float:
    if profile!='ZHANGGUO_29_DAY_PER_DEGREE':
        raise ValueError('numeric relative operator unavailable for requested profile')
    return (float(elapsed_days)/29.0)%360.0

def absolute_position(*,profile:str, historical_date=None, epoch=None):
    if profile not in PROFILES: raise ValueError('explicit supported profile required')
    if profile=='TUSHUBIAN_MING':
        return {'state':'BLOCKED_BY_EPOCH_CALENDAR_PROFILE','reference':'萬曆五年十二月朔日_紫氣張十四度'}
    if epoch is None:
        return {'state':'BLOCKED_BY_SOURCE','reason':'absolute epoch missing in recovered passage'}
    return {'state':'PROFILE_INPUT_REQUIRED','reason':'caller must supply an externally validated epoch mapping'}

def generic_ziqi(date):
    raise ValueError('generic 紫氣 operator prohibited: profile split preserved')
