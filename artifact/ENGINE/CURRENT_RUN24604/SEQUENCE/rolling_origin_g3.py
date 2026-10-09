def splits(n,min_train=20,horizon=1,step=1,gap=0):
 if min_train<1 or horizon<1 or step<1 or gap<0: raise ValueError('invalid split params')
 out=[];end=min_train
 while end+gap+horizon<=n:
  train=tuple(range(end));test=tuple(range(end+gap,end+gap+horizon));out.append((train,test));end+=step
 return out
def leakage_free(split):
 tr,te=split
 return bool(tr and te and max(tr)<min(te) and set(tr).isdisjoint(te))
