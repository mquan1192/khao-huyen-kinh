from datetime import date
BR=set('子丑寅卯辰巳午未申酉戌亥')
def evaluate_date(iso,constraints=None):
 c=constraints or {};d=date.fromisoformat(iso); reasons=[]
 if iso in set(c.get('forbidden_dates',[])): reasons.append('USER_FORBIDDEN_DATE')
 allowed=c.get('allowed_weekdays')
 if allowed is not None and d.weekday() not in set(allowed): reasons.append('WEEKDAY_NOT_ALLOWED')
 return {'eligible':not reasons,'reasons':reasons,'epistemic_class':'FORMAL_MODEL'}
def order_hours(hour_rows,constraints=None):
 c=constraints or {};pref=[x for x in c.get('preferred_hour_branches',[]) if x in BR]
 if not pref:return hour_rows
 rank={b:i for i,b in enumerate(pref)}
 return sorted(hour_rows,key=lambda x:(0 if x.get('hour_branch') in rank else 1,rank.get(x.get('hour_branch'),99)))
