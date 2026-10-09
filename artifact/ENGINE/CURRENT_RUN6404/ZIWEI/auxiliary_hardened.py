"""Run6404: auxiliary-star operators with partial-vs-ordered witness discipline."""
from dataclasses import dataclass
from typing import Tuple
BRANCHES=('子','丑','寅','卯','辰','巳','午','未','申','酉','戌','亥')
STEMS=tuple('甲乙丙丁戊己庚辛壬癸')

def _i(b):
    if b not in BRANCHES: raise ValueError('invalid branch')
    return BRANCHES.index(b)
def _shift(b,n): return BRANCHES[(_i(b)+n)%12]

@dataclass(frozen=True)
class AuxEvidenceResult:
    value:object
    profile_id:str
    status:str
    epistemic_class:str='TRADITIONAL_RULE'
    scan_verified:bool=False
    warnings:Tuple[str,...]=()

# Pair order intentionally not encoded here.
KUI_YUE_PAIRS={
'甲':('丑','未'),'戊':('丑','未'),'庚':('丑','未'),
'乙':('子','申'),'己':('子','申'),
'辛':('寅','午'),
'壬':('卯','巳'),'癸':('卯','巳'),
'丙':('亥','戌'),'丁':('亥','戌'),
}
FIRE_BELL_START={
'寅':('丑','卯'),'午':('丑','卯'),'戌':('丑','卯'),
'申':('寅','戌'),'子':('寅','戌'),'辰':('寅','戌'),
'巳':('卯','戌'),'酉':('卯','戌'),'丑':('卯','戌'),
'亥':('酉','戌'),'卯':('酉','戌'),'未':('酉','戌'),
}

def tianku_tianxu(year_branch:str)->AuxEvidenceResult:
    y=_i(year_branch)
    return AuxEvidenceResult({'天哭':_shift('午',-y),'天虛':_shift('午',y)},
        'QUANSHU_WIKISOURCE_TKTX_V1','EXECUTABLE_TRANSCRIPTION_CANDIDATE')

def tiankui_tianyue_pair(year_stem:str)->AuxEvidenceResult:
    if year_stem not in STEMS: raise ValueError('invalid stem')
    return AuxEvidenceResult({'unordered_pair':KUI_YUE_PAIRS[year_stem]},
        'QUANSHU_WIKISOURCE_KUIYUE_PAIR_V1','PARTIAL_PAIR_ONLY_PRIMARY',
        warnings=('primary verse gives paired locations; star-to-branch order is not promoted here',))

def tiankui_tianyue_ordered(year_stem:str, *, allow_secondary:bool=False)->AuxEvidenceResult:
    if not allow_secondary: raise RuntimeError('secondary ordered profile requires allow_secondary=True')
    pair=tiankui_tianyue_pair(year_stem).value['unordered_pair']
    return AuxEvidenceResult({'天魁':pair[0],'天鉞':pair[1]},
        'OLD_VERSE_ORDERED_PRACTITIONER_V1','BLOCKED_PROFILE_EXPLICITLY_ENABLED',
        warnings=('ordered mapping comes from a secondary practitioner explanation, not scan-collated primary text',))

def huoling_start_pair(year_branch:str)->AuxEvidenceResult:
    if year_branch not in BRANCHES: raise ValueError('invalid branch')
    return AuxEvidenceResult({'unordered_start_pair':FIRE_BELL_START[year_branch]},
        'QUANSHU_WIKISOURCE_HUOLING_START_PAIR_V1','PARTIAL_START_PAIR_PRIMARY',
        warnings=('primary transcription gives two starts but does not by itself formalize birth-hour advancement',))

def huoling_hour_advanced(year_branch:str,hour_branch:str, *, allow_secondary:bool=False)->AuxEvidenceResult:
    if not allow_secondary: raise RuntimeError('secondary hour-advanced profile requires allow_secondary=True')
    if hour_branch not in BRANCHES: raise ValueError('invalid hour branch')
    a,b=FIRE_BELL_START[year_branch]; h=_i(hour_branch)
    return AuxEvidenceResult({'火星':_shift(a,h),'鈴星':_shift(b,h)},
        'REINTERPRETED_HOUR_ADVANCE_SECONDARY_V1','BLOCKED_PROFILE_EXPLICITLY_ENABLED',
        warnings=('hour advancement is a modern/secondary interpretive profile',))
