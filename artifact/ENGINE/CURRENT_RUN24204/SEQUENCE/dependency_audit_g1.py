from statistics import mean
def pearson(a,b):
 if len(a)!=len(b) or len(a)<2:return None
 ma,mb=mean(a),mean(b);num=sum((x-ma)*(y-mb) for x,y in zip(a,b));da=sum((x-ma)**2 for x in a);db=sum((y-mb)**2 for y in b)
 return 0.0 if da==0 or db==0 else num/(da*db)**0.5
def audit(features,threshold=.9):
 out=[];keys=sorted(features)
 for i,k in enumerate(keys):
  for q in keys[i+1:]:
   c=pearson(features[k],features[q])
   if c is not None and abs(c)>=threshold:out.append({'a':k,'b':q,'correlation':c,'action':'DEPENDENCY_REVIEW'})
 return out
