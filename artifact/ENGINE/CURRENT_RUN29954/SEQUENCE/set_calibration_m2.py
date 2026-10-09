def event_membership_brier(prob_by_item,actual,universe):
 actual=set(actual);vals=[]
 for x in universe:
  p=float(prob_by_item.get(x,0.0))
  if p<0 or p>1:raise ValueError('probability range')
  y=1.0 if x in actual else 0.0;vals.append((p-y)**2)
 return sum(vals)/len(vals) if vals else None

def expected_set_size(prob_by_item):return sum(float(v) for v in prob_by_item.values())

def rescale_to_expected_k(weights,k):
 if k<0:raise ValueError('k')
 z=sum(max(0,float(v)) for v in weights.values())
 if z<=0:return {x:0.0 for x in weights}
 raw={x:max(0,float(v))*k/z for x,v in weights.items()}
 # Cap at one; this is a formal calibration helper, not a probability model proof.
 for _ in range(10):
  over={x:v for x,v in raw.items() if v>1}
  if not over:break
  excess=sum(v-1 for v in over.values())
  for x in over:raw[x]=1.0
  free=[x for x,v in raw.items() if v<1]
  denom=sum(raw[x] for x in free)
  if not free or denom<=0:break
  for x in free:raw[x]+=excess*(raw[x]/denom)
 return {x:min(1.0,max(0.0,v)) for x,v in raw.items()}
