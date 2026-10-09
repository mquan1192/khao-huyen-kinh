def route(intent, has_birth=False, has_question=False, time_strategy=False):
 i=str(intent).upper()
 if i in {'LIFE','DESTINY','NATAL','ANNUAL_TIMING'}:
  return {'lane':'NATAL_DESTINY','methods':['ZIWEI','BAZI'] if has_birth else [],'missing':[] if has_birth else ['birth_data']}
 if i in {'QUESTION','EVENT','DECISION'}:
  return {'lane':'QUESTION_DIVINATION','methods':['LIUYAO','MEIHUA'] if has_question else [],'missing':[] if has_question else ['question']}
 if i in {'TIMING','STRATEGY'} or time_strategy:
  return {'lane':'TIMING_STRATEGY','methods':['QIMEN','DLR','TAIYI'],'missing':[]}
 return {'lane':'UNRESOLVED','methods':[],'missing':['intent']}
