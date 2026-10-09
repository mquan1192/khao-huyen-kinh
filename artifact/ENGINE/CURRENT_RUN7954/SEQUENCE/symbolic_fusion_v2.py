"""Run7954: fuse method feature envelopes while retaining provenance/dependency and missingness."""
def fuse(envelopes):
 feats={};blocked=[];partial=[];deps=set()
 for method,e in envelopes.items():
  st=e.get('status','MISSING')
  if st.startswith('BLOCKED') or st in ('SOURCE_LEADS','MISSING'):blocked.append(method);continue
  if st=='PARTIAL':partial.append(method)
  for k,v in e.get('features',{}).items():feats[f'{method}.{k}']=v
  deps.update(e.get('dependencies',()))
 return {'status':'PARTIAL' if blocked or partial else 'RESOLVED','features':feats,'blocked':tuple(sorted(blocked)),'partial':tuple(sorted(partial)),'dependencies':tuple(sorted(deps)),'independence_claim':False,'predictive_claim':False}
