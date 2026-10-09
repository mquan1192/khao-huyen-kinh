from __future__ import annotations
BR=list('子丑寅卯辰巳午未申酉戌亥')
LIUHE={'子':'丑','丑':'子','寅':'亥','亥':'寅','卯':'戌','戌':'卯','辰':'酉','酉':'辰','巳':'申','申':'巳','午':'未','未':'午'}
CLASH={'子':'午','午':'子','丑':'未','未':'丑','寅':'申','申':'寅','卯':'酉','酉':'卯','辰':'戌','戌':'辰','巳':'亥','亥':'巳'}
TRINES=[set('申子辰'),set('亥卯未'),set('寅午戌'),set('巳酉丑')]
PUNISH_GROUPS=[set('寅巳申'),set('丑戌未'),set('子卯')]
SELF_PUNISH=set('辰午酉亥')
WINDOWS={'子':'23:00-00:59','丑':'01:00-02:59','寅':'03:00-04:59','卯':'05:00-06:59','辰':'07:00-08:59','巳':'09:00-10:59','午':'11:00-12:59','未':'13:00-14:59','申':'15:00-16:59','酉':'17:00-18:59','戌':'19:00-20:59','亥':'21:00-22:59'}
def relation(day,hour):
 if CLASH[day]==hour:return ('時破',-4,'TRADITIONAL_RULE')
 if (day==hour and day in SELF_PUNISH) or any(day in g and hour in g and day!=hour for g in PUNISH_GROUPS):return ('時刑',-2,'TRADITIONAL_RULE')
 if LIUHE[day]==hour:return ('六合',3,'TRADITIONAL_RULE')
 if any(day in g and hour in g and day!=hour for g in TRINES):return ('三合',2,'TRADITIONAL_RULE')
 if day==hour:return ('比和',1,'FORMAL_BOUNDED_RELATION')
 return ('NEUTRAL',0,'FORMAL_MODEL')
def suggest_hours(day_branch,top_n=4):
 if day_branch not in BR:raise ValueError('invalid day branch')
 rows=[]
 for h in BR:
  rel,score,claim=relation(day_branch,h);rows.append({'hour_branch':h,'local_window':WINDOWS[h],'relation':rel,'rank_score':score,'relation_claim':claim,'ranking_claim':'FORMAL_MODEL','full_hour_table_claim':False})
 allowed=[x for x in rows if x['relation'] not in {'時破','時刑'}]
 return {'profile':'XJBF_VOL34_BASIC_HOUR_RELATION_D3','day_branch':day_branch,'suggestions':sorted(allowed,key=lambda x:x['rank_score'],reverse=True)[:top_n],'rejected':[x for x in rows if x['relation'] in {'時破','時刑'}],'warning':'Bounded day-hour relation profile; not the complete 60-day hour table of 卷32.'}
