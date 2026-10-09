"""Run6954: source-profiled 斗君 construction from Quanshu transcription."""
from dataclasses import dataclass
BRANCHES=('子','丑','寅','卯','辰','巳','午','未','申','酉','戌','亥')
@dataclass(frozen=True)
class Doujun:
 branch:str; profile:str='QUANSHU_DOUJUN_V1'; status:str='EXECUTABLE_PROFILE_SPECIFIC'; predictive_claim:bool=False

def construct(taisui_branch:str,birth_month:int,birth_hour_index:int)->Doujun:
 if taisui_branch not in BRANCHES: raise ValueError('bad branch')
 if not 1<=birth_month<=12: raise ValueError('birth_month 1..12')
 if not 0<=birth_hour_index<12: raise ValueError('birth_hour_index 0..11')
 i=BRANCHES.index(taisui_branch)
 # 流年太歲宮起正月，逆至本生月；又從本生月起子順數至本生時
 target=(i-(birth_month-1)+birth_hour_index)%12
 return Doujun(BRANCHES[target])
