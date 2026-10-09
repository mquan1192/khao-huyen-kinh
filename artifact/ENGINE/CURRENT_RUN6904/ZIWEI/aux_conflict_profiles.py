"""Run6904: explicit profile adjudication for 台輔/封誥 without majority normalization."""
from dataclasses import dataclass
BRANCHES=('子','丑','寅','卯','辰','巳','午','未','申','酉','戌','亥')
PROFILES={
 'QUANSHU_WIKISOURCE_TAIFU':('午','FORWARD'),
 'QUANSHU_WIKISOURCE_FENGGAO':('寅','FORWARD'),
 'MODERN_IZTRO_FENGGAO':('寅','REVERSE'),
}
@dataclass(frozen=True)
class Placement:
 star:str; branch:str; profile:str; status:str='EXECUTABLE_PROFILE_SPECIFIC'; predictive_claim:bool=False

def place(star,hour_index,profile):
 if profile not in PROFILES: raise ValueError('unknown profile')
 if not 0<=hour_index<12: raise ValueError('hour_index 0..11')
 start,direction=PROFILES[profile]; i=BRANCHES.index(start); step=hour_index if direction=='FORWARD' else -hour_index
 return Placement(star,BRANCHES[(i+step)%12],profile)

def conflict(a,b):
 return PROFILES.get(a)!=PROFILES.get(b)
