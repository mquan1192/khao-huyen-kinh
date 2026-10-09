from __future__ import annotations
from dlr_four_lessons import BRANCHES, STEM_LODGE, YANG_STEMS, DLRPlate
SELF=set('辰午酉亥')
PUNISH={'寅':'巳','巳':'申','申':'寅','丑':'戌','戌':'未','未':'丑','子':'卯','卯':'子','辰':'辰','午':'午','酉':'酉','亥':'亥'}
OPP={'子':'午','午':'子','丑':'未','未':'丑','寅':'申','申':'寅','卯':'酉','酉':'卯','辰':'戌','戌':'辰','巳':'亥','亥':'巳'}
FANYIN_NO_KE=set(['丁丑','己丑','辛丑','丁未','己未','辛未'])

def fuyin_no_ke(day_stem:str,day_branch:str):
    yang=day_stem in YANG_STEMS
    initial=STEM_LODGE[day_stem] if yang else day_branch
    if initial in SELF:
        middle=day_branch if yang else STEM_LODGE[day_stem]
    else:
        middle=PUNISH[initial]
    if middle in SELF:
        final=OPP[middle]
    else:
        nxt=PUNISH[middle]
        final=OPP[middle] if nxt==initial else nxt
    return {'status':'ROUTED_SPECIAL_TRANSMISSIONS','method':'FUYIN_NO_KE','profile':'LIUREN_DAQUAN_V7_FUYIN_V1',
            'three_transmissions':[initial,middle,final]}

def fanyin_no_ke(day_stem:str,day_branch:str,month_general:str,hour_branch:str):
    day=day_stem+day_branch
    if day not in FANYIN_NO_KE:
        return {'status':'BLOCKED_FANYIN_NO_KE_DAY_NOT_IN_PROFILE','day':day}
    p=DLRPlate(month_general,hour_branch)
    if p.plate_state!='FANYIN': return {'status':'BLOCKED_NOT_FANYIN'}
    initial=p.heaven_at(OPP[day_branch])
    middle=p.heaven_at(day_branch)
    final=p.heaven_at(STEM_LODGE[day_stem])
    return {'status':'ROUTED_SPECIAL_TRANSMISSIONS','method':'FANYIN_NO_KE','profile':'JINGYOU_FANYIN_NO_KE_PARTIAL_V1',
            'three_transmissions':[initial,middle,final],
            'warning':'丁未/己未 overlap 八專 and require profile adjudication.' if day in {'丁未','己未'} else None}

def bazhuan_yang_no_ke(day_stem:str,day_branch:str,month_general:str,hour_branch:str):
    if day_stem not in YANG_STEMS:
        return {'status':'BLOCKED_BAZHUAN_YIN_PROFILE_NOT_MATERIALIZED'}
    p=DLRPlate(month_general,hour_branch)
    upper=p.heaven_at(STEM_LODGE[day_stem])
    initial=BRANCHES[(BRANCHES.index(upper)+2)%12]
    return {'status':'ROUTED_SPECIAL_TRANSMISSIONS','method':'BAZHUAN_NO_KE','profile':'LIUREN_DAQUAN_V7_BAZHUAN_YANG_V1',
            'three_transmissions':[initial,upper,upper]}
