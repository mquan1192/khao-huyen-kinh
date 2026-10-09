"""Run7004: leap-month and birth-hour boundary profiles without silent modern-time conversion."""
from dataclasses import dataclass
@dataclass(frozen=True)
class MonthResolution:
 month:int|None; status:str; profile:str; warning:str|None=None

def quanshu_leap_for_mingshen(month:int,is_leap:bool)->MonthResolution:
 if not 1<=month<=12: raise ValueError('month 1..12')
 if not is_leap: return MonthResolution(month,'RESOLVED','QUANSHU_LEAP_ADVANCE_MINGSHEN')
 if month==12: return MonthResolution(None,'BLOCKED','QUANSHU_LEAP_ADVANCE_MINGSHEN','source says advance leap month but no month 13 is specified')
 return MonthResolution(month+1,'RESOLVED','QUANSHU_LEAP_ADVANCE_MINGSHEN')
@dataclass(frozen=True)
class ZiBoundary:
 assigned_hour:str; status:str; profile:str; modern_clock_mapping:bool=False

def quanshu_zi_ten_ke(ke_index:int)->ZiBoundary:
 if not 1<=ke_index<=10: raise ValueError('ke_index 1..10')
 # 卷三 transcription: 子時十刻，上五刻屬昨夜亥時，下五刻屬今日子時
 return ZiBoundary('亥' if ke_index<=5 else '子','RESOLVED_BY_KE_PROFILE','QUANSHU_ZI_TEN_KE_SPLIT',False)
