def _o(d): return d.get('outcomes',d)
def calendar_promotable(d):
 o=_o(d); return o.get('historical_vietnam_calendar')!='BLOCKED_BY_TABLE' and d.get('full_year_ready')==1
def fail_closed(d):
 o=_o(d); return o.get('historical_vietnam_calendar')=='BLOCKED_BY_TABLE' and d.get('full_year_ready')==0
