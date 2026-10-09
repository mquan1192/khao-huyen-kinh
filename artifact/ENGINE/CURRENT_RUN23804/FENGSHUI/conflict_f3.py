def combine(findings):
 fams={f.get('family') for f in findings}
 return {'state':'PARALLEL_FINDINGS','findings':findings,'families':sorted(x for x in fams if x),'normalized':False,'conflict_review_required':len(fams)>1}
