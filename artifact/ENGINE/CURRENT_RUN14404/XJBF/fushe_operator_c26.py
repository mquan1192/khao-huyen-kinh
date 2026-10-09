\
"""Named-profile 伏社 operator. Day input is an arbitrary integer ordinal.
Sexagenary index convention: Jia-Zi=0; heavenly stem = index % 10.
This module encodes a transmitted profile, not an astronomical or empirical claim.
"""
GENG=6
WU=4
PROFILE='XJBF_FUSHE_NEAREST_WU_CORRECTED_LIQIU_GENG_V1'

def _stem(sexagenary_index:int)->int:
    if not isinstance(sexagenary_index,int): raise TypeError('sexagenary_index must be int')
    return sexagenary_index%10

def nth_stem_on_or_after(day_ordinal:int, sexagenary_index:int, target_stem:int, n:int=1)->int:
    if n<1: raise ValueError('n must be >=1')
    offset=(target_stem-_stem(sexagenary_index))%10 + 10*(n-1)
    return day_ordinal+offset

def sanfu_days(xiazhi_day:int,xiazhi_sex:int,liqiu_day:int,liqiu_sex:int,profile:str=PROFILE):
    if profile!=PROFILE: raise ValueError('unsupported profile')
    return {
        '初伏':nth_stem_on_or_after(xiazhi_day,xiazhi_sex,GENG,3),
        '中伏':nth_stem_on_or_after(xiazhi_day,xiazhi_sex,GENG,4),
        '末伏':nth_stem_on_or_after(liqiu_day,liqiu_sex,GENG,1),
    }

def nearest_stem_days(center_day:int,center_sex:int,target_stem:int=WU):
    # Search one stem cycle each side. A five-day tie is epistemically ambiguous.
    candidates=[]
    for delta in range(-9,10):
        if (center_sex+delta)%10==target_stem:
            candidates.append(center_day+delta)
    dist=min(abs(d-center_day) for d in candidates)
    return sorted(d for d in candidates if abs(d-center_day)==dist)

def ershe_days(chunfen_day:int,chunfen_sex:int,qiufen_day:int,qiufen_sex:int,profile:str=PROFILE):
    if profile!=PROFILE: raise ValueError('unsupported profile')
    return {'春社':nearest_stem_days(chunfen_day,chunfen_sex), '秋社':nearest_stem_days(qiufen_day,qiufen_sex)}

def fushe_days(*,xiazhi_day,xiazhi_sex,liqiu_day,liqiu_sex,chunfen_day,chunfen_sex,qiufen_day,qiufen_sex,profile:str):
    if not profile: raise ValueError('explicit profile required')
    sf=sanfu_days(xiazhi_day,xiazhi_sex,liqiu_day,liqiu_sex,profile)
    es=ershe_days(chunfen_day,chunfen_sex,qiufen_day,qiufen_sex,profile)
    days=set(sf.values())
    for vals in es.values(): days.update(vals)
    return {'profile':profile,'sanfu':sf,'ershe':es,'union':sorted(days),'claim_class':'TRADITIONAL_RULE'}
