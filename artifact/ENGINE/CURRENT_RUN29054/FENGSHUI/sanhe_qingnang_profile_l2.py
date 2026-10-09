# Named interpretive profile recovered from 四庫提要 on 青囊序/青囊奧語.
# Not a universal San He engine and not retrojected as an unambiguous original operator.
TRINES={
 'WOOD':('亥','卯','未'),
 'FIRE':('寅','午','戌'),
 'METAL':('巳','酉','丑'),
 'WATER':('申','子','辰'),
}
STEM_POLARITY={c:'YANG' for c in '甲丙庚壬'}|{c:'YIN' for c in '乙丁辛癸'}
ROTATION={'YANG':'LEFT','YIN':'RIGHT'}

def branch_group(branch):
    for k,v in TRINES.items():
        if branch in v:return k
    raise ValueError('unknown branch')

def route(stem,branch):
    if stem not in STEM_POLARITY:return {'state':'BLOCKED_UNSUPPORTED_STEM','profile':'SIKU_QINGNANG_INTERPRETIVE_L2'}
    return {'state':'PROFILE_SPECIFIC_INTERPRETIVE','profile':'SIKU_QINGNANG_INTERPRETIVE_L2','group':branch_group(branch),'stem_polarity':STEM_POLARITY[stem],'rotation':ROTATION[STEM_POLARITY[stem]],'historical_identity_claim':False}
