def jaccard(a,b):
 a=set(map(tuple,a));b=set(map(tuple,b));u=a|b;return len(a&b)/len(u) if u else 1.0
def stability(runs):
 if len(runs)<2:return {'pairwise':(),'mean':None}
 xs=[]
 for i in range(len(runs)):
  for j in range(i+1,len(runs)):xs.append(jaccard(runs[i],runs[j]))
 return {'pairwise':tuple(xs),'mean':sum(xs)/len(xs)}
def coverage(candidates,space_size): return len(set(map(tuple,candidates)))/space_size if space_size else None
