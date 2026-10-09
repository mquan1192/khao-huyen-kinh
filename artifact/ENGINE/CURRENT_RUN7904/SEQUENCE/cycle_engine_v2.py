"""Run7904: train-only lag scan and frozen cycle descriptor."""
import math
def autocorr(x,lag):
 x=list(map(float,x)); n=len(x)
 if lag<=0 or lag>=n:return None
 a=x[:-lag];b=x[lag:];ma=sum(a)/len(a);mb=sum(b)/len(b)
 num=sum((u-ma)*(v-mb) for u,v in zip(a,b));da=sum((u-ma)**2 for u in a);db=sum((v-mb)**2 for v in b)
 if da==0 or db==0:return None
 return num/(da*db)**0.5
def scan_train(x,max_lag):
 vals=[(lag,autocorr(x,lag)) for lag in range(1,min(max_lag,len(x)-1)+1)]; vals=[p for p in vals if p[1] is not None]
 best=max(vals,key=lambda p:abs(p[1])) if vals else None
 return {'best':best,'scanned_lags':tuple(v[0] for v in vals),'train_only':True}
def freeze(scan,index_basis='EVENT_INDEX'):
 return {'period':scan['best'][0] if scan.get('best') else None,'strength':scan['best'][1] if scan.get('best') else None,'index_basis':index_basis,'frozen':True}
