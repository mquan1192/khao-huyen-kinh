from statistics import mean
def autocorr(xs,lag=1):
 if lag<=0 or len(xs)<=lag:return 0.0
 mu=mean(xs);den=sum((x-mu)**2 for x in xs)
 return 0.0 if den==0 else sum((xs[i]-mu)*(xs[i-lag]-mu) for i in range(lag,len(xs)))/den
def runs_above_median(xs):
 if not xs:return {'runs':0,'n':0}
 s=sorted(xs);med=s[len(s)//2];bits=[x>=med for x in xs];runs=1+sum(bits[i]!=bits[i-1] for i in range(1,len(bits)))
 return {'runs':runs,'n':len(xs),'median':med}
def lag_pairs(xs,lag=1):return list(zip(xs[:-lag],xs[lag:])) if lag>0 else []
