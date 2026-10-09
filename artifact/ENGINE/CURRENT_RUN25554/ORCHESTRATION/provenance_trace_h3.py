def trace(items):
 out=[]
 for x in items:
  out.append({'method':x.get('method'),'profile':x.get('profile'),'source':x.get('source'),'evidence_class':x.get('evidence_class'),'operator':x.get('operator')})
 return {'state':'TRACE_READY','entries':out,'complete':all(e['method'] and e['profile'] and e['evidence_class'] for e in out)}
