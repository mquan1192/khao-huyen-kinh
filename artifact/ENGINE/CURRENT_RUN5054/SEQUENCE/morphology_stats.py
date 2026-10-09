from math import sqrt
def prior_window_zscore(values,index,window):
 if index<1 or window<1:raise ValueError
 prior=values[max(0,index-window):index]
 if not prior:return None
 m=sum(prior)/len(prior);v=sum((x-m)**2 for x in prior)/len(prior)
 if v==0:return None
 return (values[index]-m)/sqrt(v)
def recurrence_intervals(labels,target):
 idx=[i for i,x in enumerate(labels) if x==target];return tuple(b-a for a,b in zip(idx,idx[1:]))
