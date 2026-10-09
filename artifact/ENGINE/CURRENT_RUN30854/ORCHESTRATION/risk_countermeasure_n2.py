def attach(actions,risks):
 out=[]
 for a in actions:
  item={**a}
  item['risks']=[r for r in risks if r.get('action_id') in (None,a.get('id'))]
  item['invalidation']=item.get('invalidation') or []
  item['fallback']=item.get('fallback')
  out.append(item)
 return out
def require_invalidation(action):
 return {'state':'READY' if action.get('invalidation') else 'REVIEW_REQUIRED_NO_INVALIDATION','action':action}
