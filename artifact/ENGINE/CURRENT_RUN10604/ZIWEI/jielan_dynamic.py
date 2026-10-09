
def fix(i): return i%12
def doujun(flow_year_branch_index:int,birth_month:int,birth_hour_index:int):
    if birth_month not in range(1,13): raise ValueError('birth_month 1..12')
    if birth_hour_index not in range(12): raise ValueError('birth_hour_index 0..11')
    return fix(flow_year_branch_index-(birth_month-1)+birth_hour_index)
def liuyue(doujun_index:int,month:int):
    if month not in range(1,13): raise ValueError('month 1..12')
    return fix(doujun_index+month-1)
def liuri(liuyue_index:int,day:int):
    if day<1: raise ValueError('day >=1')
    return fix(liuyue_index+day-1)
def liushi(liuri_index:int,hour_index:int):
    if hour_index not in range(12): raise ValueError('hour_index 0..11')
    return fix(liuri_index+hour_index)
