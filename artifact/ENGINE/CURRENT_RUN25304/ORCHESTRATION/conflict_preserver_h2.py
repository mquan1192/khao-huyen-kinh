def preserve(outputs):
 by_topic={}
 for o in outputs:by_topic.setdefault(o.get('topic','GENERAL'),[]).append(o)
 conflicts=[]
 for topic,items in by_topic.items():
  vals={str(x.get('finding')) for x in items}
  profiles={x.get('profile') for x in items}
  if len(vals)>1 and len(profiles)>1:conflicts.append({'topic':topic,'profiles':sorted(str(x) for x in profiles),'findings':sorted(vals),'resolution':'PROFILE_SPLIT'})
 return {'outputs':outputs,'conflicts':conflicts,'normalized':False}
