def assess_strength(state):
    allowed={'STRONG','WEAK','EXTREME_STRONG','EXTREME_WEAK','UNRESOLVED'}
    if state not in allowed: raise ValueError('invalid state')
    if state=='STRONG': return {'profile':'DITIANSUI_STRENGTH_V1','traditional_tendency':'宜洩宜傷','auto_prescription':False}
    if state=='WEAK': return {'profile':'DITIANSUI_STRENGTH_V1','traditional_tendency':'喜幫喜助','auto_prescription':False}
    if state.startswith('EXTREME'): return {'profile':'DITIANSUI_STRENGTH_V1','traditional_tendency':'極端不可按普通扶抑直接反推','auto_prescription':False,'review_required':True}
    return {'profile':'DITIANSUI_STRENGTH_V1','traditional_tendency':'UNRESOLVED','auto_prescription':False,'review_required':True}
