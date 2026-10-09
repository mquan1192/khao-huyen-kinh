"""Run8254: deterministic synthetic null/injected-signal benchmark fixtures."""
def null_series(n):return tuple((i*37+11)%101 for i in range(n))
def injected_cycle(n,period=5,boost=10):return tuple(((i*37+11)%101)+(boost if i%period==0 else 0) for i in range(n))
def cycle_contrast(x,period):
 on=[v for i,v in enumerate(x) if i%period==0];off=[v for i,v in enumerate(x) if i%period!=0]
 return (sum(on)/len(on)-sum(off)/len(off)) if on and off else 0.0
def benchmark(n=200,period=5,boost=10):
 null=null_series(n);inj=injected_cycle(n,period,boost)
 return {'null_contrast':cycle_contrast(null,period),'injected_contrast':cycle_contrast(inj,period),'injection_detected':cycle_contrast(inj,period)>cycle_contrast(null,period)+boost*.5,'predictive_claim':False}
