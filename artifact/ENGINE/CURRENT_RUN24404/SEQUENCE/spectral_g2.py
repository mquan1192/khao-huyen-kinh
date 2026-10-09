import math
def periodogram(xs):
 n=len(xs)
 if n<4:return []
 mu=sum(xs)/n;z=[x-mu for x in xs];out=[]
 for k in range(1,n//2+1):
  re=sum(z[t]*math.cos(2*math.pi*k*t/n) for t in range(n));im=-sum(z[t]*math.sin(2*math.pi*k*t/n) for t in range(n));power=(re*re+im*im)/n
  out.append({'k':k,'period':n/k,'power':power})
 return sorted(out,key=lambda a:a['power'],reverse=True)
def top_cycle(xs):
 p=periodogram(xs);return {'state':'NO_CANDIDATE'} if not p else {'state':'CYCLE_CANDIDATE','candidate':p[0],'claim':'DESCRIPTIVE_ONLY'}
