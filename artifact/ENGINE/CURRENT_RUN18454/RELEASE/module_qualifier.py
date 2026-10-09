def feng_shui(profile,operation='route'):
 if profile=='XIEJI_24SHAN_V1':return {'status':'RELEASE_PATH_ALLOWED','state':'ENABLED_PROFILE_SPECIFIC'}
 if profile=='ZHAIJING_LITERAL_24_ROUTE':return {'status':'CONFLICT_PROFILE_NOT_EXECUTABLE','reason':'24_LABEL_VS_26_LITERAL_TOKENS'}
 return {'status':'PROFILE_NOT_AVAILABLE'}
def compose(items):
 keys=[]
 for x in items:
  k=(x.get('method'),x.get('profile'),x.get('evidence_root'))
  if k in keys:return {'status':'DEPENDENT_DOUBLE_VOTE_BLOCKED'}
  keys.append(k)
 profiles={(x.get('method'),x.get('profile')) for x in items}
 if any(p is None for _,p in profiles):return {'status':'PROFILE_REQUIRED'}
 return {'status':'COMPOSITION_ALLOWED','count':len(items)}
