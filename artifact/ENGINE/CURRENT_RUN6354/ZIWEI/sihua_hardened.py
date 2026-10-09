"""Run6354: explicit-profile Sihua resolver; no universal default."""
from dataclasses import dataclass
from typing import Tuple
STEMS=tuple('甲乙丙丁戊己庚辛壬癸')
FULL={
'甲':('廉貞','破軍','武曲','太陽'),'乙':('天機','天梁','紫微','太陰'),'丙':('天同','天機','文昌','廉貞'),'丁':('太陰','天同','天機','巨門'),
'戊':('貪狼','太陰','右弼','天機'),'己':('武曲','貪狼','天梁','文曲'),'庚':('太陽','武曲','太陰','天同'),'辛':('巨門','太陽','文曲','文昌'),
'壬':('天梁','紫微','天府','武曲'),'癸':('破軍','巨門','太陰','貪狼')}
PROFILES={
'QUANSHU_WIKISOURCE_TRANSCRIPTION_V2':{'status':'EXECUTABLE_TRANSCRIPTION_CANDIDATE','rows':FULL,'raw':{'庚':'庚日武陰同'},'scan_verified':False},
'WENGUANGTANG_FACSIMILE_PUBLISHER_CLAIM_V1':{'status':'BLOCKED_UNLESS_EXPLICIT','rows':{'庚':('太陽','武曲','天同','太陰')},'raw':{'庚':'庚日武同陰'},'scan_verified':False},
'SHIDIAN_DIGITAL_SUSPECT_V1':{'status':'BLOCKED_UNLESS_EXPLICIT','rows':{'庚':('太陽','武曲','天同','天相')},'raw':{'庚':'庚日武同相'},'scan_verified':False},
}
CONFLICT_ID='ZIWEI_SIHUA_GENG_3WAY'

@dataclass(frozen=True)
class SihuaResult:
    value:dict
    profile_id:str
    status:str
    epistemic_class:str='TRADITIONAL_RULE'
    scan_verified:bool=False
    conflicts:Tuple[str,...]=()

def profile_row(stem:str, *, profile:str, allow_blocked:bool=False)->SihuaResult:
    if stem not in STEMS: raise ValueError('invalid stem')
    if profile not in PROFILES: raise ValueError('unknown profile')
    p=PROFILES[profile]
    if p['status']=='BLOCKED_UNLESS_EXPLICIT' and not allow_blocked:
        raise RuntimeError('profile is blocked unless allow_blocked=True')
    if stem not in p['rows']:
        raise RuntimeError('row unavailable in this witness profile; no fallback inheritance allowed')
    row=p['rows'][stem]
    value=dict(zip(('化祿','化權','化科','化忌'),row))
    conflicts=(CONFLICT_ID,) if stem=='庚' else ()
    return SihuaResult(value,profile,p['status'],scan_verified=p['scan_verified'],conflicts=conflicts)

def compare_geng()->dict:
    return {pid:p['rows']['庚'] for pid,p in PROFILES.items() if '庚' in p['rows']}

def universal_default()->None:
    return None
