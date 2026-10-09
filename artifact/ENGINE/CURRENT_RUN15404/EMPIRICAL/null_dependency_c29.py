def dependency_groups(features):
 groups={}
 for f in features: groups.setdefault(f.get('dependency_group',f['id']),[]).append(f['id'])
 return groups
def uniform_probability(k,n):
 if n<=0 or k<0 or k>n:raise ValueError('invalid uniform baseline')
 return k/n
def ready_for_comparison(*,dependency_audited,null_baseline,metric): return bool(dependency_audited and null_baseline and metric)
def ranking_to_probability(score): raise ValueError('ranking score is not probability')
