PROFILE='YUANHAI_DAYUN_START_K2'
STEMS='甲乙丙丁戊己庚辛壬癸'
BRANCHES='子丑寅卯辰巳午未申酉戌亥'
CYCLE=[STEMS[i%10]+BRANCHES[i%12] for i in range(60)]

def progress(month_pillar:str, direction:str, count:int=8):
    if month_pillar not in CYCLE: return {'state':'INVALID_MONTH_PILLAR','profile':PROFILE}
    if direction not in {'FORWARD','REVERSE'}: return {'state':'INVALID_DIRECTION','profile':PROFILE}
    if count<1 or count>20: return {'state':'INVALID_COUNT','profile':PROFILE}
    idx=CYCLE.index(month_pillar); step=1 if direction=='FORWARD' else -1
    return {'state':'READY','profile':PROFILE,'month_pillar':month_pillar,'direction':direction,'pillars':[CYCLE[(idx+step*i)%60] for i in range(1,count+1)]}
