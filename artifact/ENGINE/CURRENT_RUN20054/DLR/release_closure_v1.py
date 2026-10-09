"""Bounded DLR release-closure operators.

These are named predicates tied to the LIUREN_DAQUAN_SIKU_DIGITAL_V1 profile.
They do not derive a complete chart and do not imply complete 64-ke coverage.
"""
PROFILE='LIUREN_DAQUAN_SIKU_DIGITAL_V1'
EARTH_TRANSMISSION={'辰','戌','丑','未'}

def _r(name, matched, **extra):
    return {'name':name,'matched':bool(matched),'profile':PROFILE,'scope':'BOUNDED_CORE_PREDICATE',**extra}

def yuan_shou(upper_controls_lower):
    flags=tuple(bool(x) for x in upper_controls_lower)
    return _r('元首課',sum(flags)==1)

def guan_jue(*,horse_initial=False,seals_in_transmissions=False,seal_initial=False,horse_in_transmissions=False,relevant_to_subject=True):
    matched=relevant_to_subject and ((horse_initial and seals_in_transmissions) or (seal_initial and horse_in_transmissions))
    return _r('官爵課',matched)

def fu_gui(*,tianyi_initial=False,prosperous=False,touches_subject=False,transmissions_vital=False):
    return _r('富貴課',tianyi_initial and prosperous and touches_subject and transmissions_vital)

def xuan_gai(*,initial,transmissions):
    t=tuple(transmissions)
    return _r('軒蓋課',initial=='午' and '卯' in t and '子' in t)

def zhu_yin(*,upper='戌',lower='巳',is_middle_transmission=True):
    return _r('鑄印課',upper=='戌' and lower=='巳' and is_middle_transmission)

def zhuo_lun(*,upper='卯',lower=None,is_initial_use=True):
    return _r('斫輪課',upper=='卯' and lower in {'庚','辛','申','酉'} and is_initial_use)

def you_zi(*,transmissions,initial_has_xunding_or_tianma=False):
    t=tuple(transmissions)
    return _r('遊子課',len(t)==3 and all(x in EARTH_TRANSMISSION for x in t) and initial_has_xunding_or_tianma)

def yang_jiu(*,recursive_control=False,spirit_general_conflict=False,stem_branch_on_tomb=False):
    return _r('殃咎課',recursive_control or spirit_general_conflict or stem_branch_on_tomb)

def universal_64ke_ready():
    return False

def universal_100bifa_ready():
    return False
