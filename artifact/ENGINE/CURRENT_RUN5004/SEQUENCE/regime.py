def rolling_mean(xs,w):
 if w<1: raise ValueError
 return tuple(sum(xs[i-w+1:i+1])/w for i in range(w-1,len(xs)))
def simple_change_points(xs,w=3,threshold=1.0):
 if len(xs)<2*w:return ()
 out=[]
 for i in range(w,len(xs)-w+1):
  a=sum(xs[i-w:i])/w;b=sum(xs[i:i+w])/w
  if abs(b-a)>=threshold:out.append(i)
 return tuple(out)
def regime_labels(xs,points):
 cuts=(0,)+tuple(points)+(len(xs),);return tuple((cuts[i],cuts[i+1],i) for i in range(len(cuts)-1))
