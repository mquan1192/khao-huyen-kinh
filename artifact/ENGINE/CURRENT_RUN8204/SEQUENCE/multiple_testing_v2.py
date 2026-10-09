"""Run8204: Holm-Bonferroni control for exploratory method/pattern families."""
def holm(pvals,alpha=0.05):
 items=sorted(pvals.items(),key=lambda kv:kv[1]);rejected=[];stopped=False
 for i,(name,p) in enumerate(items):
  threshold=alpha/(len(items)-i)
  if stopped or p>threshold:stopped=True
  else:rejected.append(name)
 return {'rejected':tuple(rejected),'tested':len(items),'alpha':alpha,'ordered':tuple(items),'family_control':'HOLM_BONFERRONI'}
def raw_min(pvals):return min(pvals.values()) if pvals else None
