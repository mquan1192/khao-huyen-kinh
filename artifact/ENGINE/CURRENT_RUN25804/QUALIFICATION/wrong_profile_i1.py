def inject(requested,allowed):
 if requested not in allowed:return {'state':'FAIL_CLOSED_PROFILE_MISMATCH','executed':False}
 return {'state':'PROFILE_ACCEPTED','executed':True}
def cross_domain(method,lane):
 valid={'ZIWEI':'PERSONAL_DESTINY','BAZI':'PERSONAL_DESTINY','LIUYAO':'QUESTION_DIVINATION','MEIHUA':'QUESTION_DIVINATION','FENGSHUI':'FENGSHUI','XJBF':'AUSPICIOUS_DATE','SEQUENCE':'SEQUENCE_INTELLIGENCE'}
 return {'state':'OK'} if valid.get(method)==lane else {'state':'FAIL_CLOSED_METHOD_LANE_MISMATCH'}
