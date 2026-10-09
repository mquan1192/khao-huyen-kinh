from math import cos,pi
def scan_periods(values,periods):
 out=[]
 for p in periods:
  if p<=1:continue
  score=abs(sum(v*cos(2*pi*i/p) for i,v in enumerate(values)))/max(1,len(values))
  out.append((score,p))
 return tuple(sorted(out,reverse=True))
def freeze_cycle(train,periods):
 s=scan_periods(train,periods);return {'period':s[0][1] if s else None,'status':'FROZEN_TRAIN_ONLY'}
def phase_feature(index,period): return index%period if period else None
