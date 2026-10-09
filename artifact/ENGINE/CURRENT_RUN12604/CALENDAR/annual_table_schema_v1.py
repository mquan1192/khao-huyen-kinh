REQUIRED_YEAR={'witness_id','year','jurisdiction','authority','source_locator','transcription_status'}
REQUIRED_MONTH={'month_number','leap_flag','month_size','month_start_ganzhi'}
def validate_year_record(rec):
    missing=REQUIRED_YEAR-set(rec)
    if missing: raise ValueError(f'missing year fields:{sorted(missing)}')
    months=rec.get('months')
    if rec['transcription_status']=='FULL_YEAR_TRANSCRIBED':
        if not isinstance(months,list) or len(months) not in (12,13): raise ValueError('full year requires 12/13 month rows')
        leaps=sum(bool(m.get('leap_flag')) for m in months)
        if leaps>1: raise ValueError('more than one leap month')
        for m in months:
            mm=REQUIRED_MONTH-set(m)
            if mm: raise ValueError(f'missing month fields:{sorted(mm)}')
            if not (1<=int(m['month_number'])<=12): raise ValueError('month_number')
            if int(m['month_size']) not in (29,30): raise ValueError('month_size')
            if not str(m['month_start_ganzhi']).strip(): raise ValueError('month_start_ganzhi')
    return True
