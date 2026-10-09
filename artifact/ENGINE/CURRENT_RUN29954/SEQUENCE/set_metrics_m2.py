def set_metrics(candidate,actual):
 c,a=set(candidate),set(actual);inter=len(c&a);union=len(c|a)
 return {'hits':inter,'precision':inter/len(c) if c else 0.0,'recall':inter/len(a) if a else 0.0,'jaccard':inter/union if union else 1.0}

def mean_metric(rows,key):
 return sum(r[key] for r in rows)/len(rows) if rows else None

def diversity(candidates):
 if len(candidates)<2:return 1.0
 vals=[]
 for i in range(len(candidates)):
  for j in range(i+1,len(candidates)):
   a,b=set(candidates[i]),set(candidates[j]);vals.append(1-len(a&b)/len(a|b) if a|b else 0.0)
 return sum(vals)/len(vals)
