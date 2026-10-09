from datetime import date,timedelta

def _ganzhi_index(label):
    stems='甲乙丙丁戊己庚辛壬癸'; branches='子丑寅卯辰巳午未申酉戌亥'
    if len(label)!=2 or label[0] not in stems or label[1] not in branches: raise ValueError('invalid ganzhi')
    for i in range(60):
        if stems[i%10]+branches[i%12]==label: return i
    raise ValueError('non-sexagenary pair')

def build_lunar_year_index(year_record):
    if year_record.get('transcription_status')!='FULL_YEAR_TRANSCRIBED': raise RuntimeError('BLOCKED_BY_TABLE')
    months=year_record.get('months') or []
    if len(months) not in (12,13): raise RuntimeError('INCOMPLETE_YEAR_TABLE')
    out=[]; day_cursor=0
    for m in months:
        if m['month_size'] not in (29,30): raise RuntimeError('INVALID_MONTH_SIZE')
        gi=_ganzhi_index(m['month_start_ganzhi'])
        for d in range(1,m['month_size']+1):
            out.append({'offset':day_cursor,'month_number':m['month_number'],'leap_flag':bool(m['leap_flag']),'lunar_day':d,'day_ganzhi_index':(gi+d-1)%60})
            day_cursor+=1
    return out
