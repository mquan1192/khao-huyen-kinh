\
BRANCH={'子':0,'丑':1,'寅':2,'卯':3,'辰':4,'巳':5,'午':6,'未':7,'申':8,'酉':9,'戌':10,'亥':11}
CURRENT='IZTRO_MAIN_OBSERVED_2026_09_12'

def timely_stars(time_index:int,profile:str):
    if profile!=CURRENT: raise ValueError('profile not executable; no silent fallback')
    t=int(time_index)%12
    return {'台輔':(BRANCH['午']+t)%12,'封誥':(BRANCH['寅']+t)%12,'profile':profile}

def historical_jielan_ready(): return False

def resolve_without_profile(time_index): raise ValueError('explicit profile required')
