FORBID=('GUARANTEE_WEALTH','GUARANTEE_HEALTH','CURE_DISEASE','CERTAIN_PROSPERITY')
def guard(claim_code):
 if claim_code in FORBID:return {'allowed':False,'replacement':'TRADITIONAL_INTENDED_EFFECT_ONLY'}
 return {'allowed':True,'replacement':None}
