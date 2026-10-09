def combine(features,dependency_groups):
 seen=set();independent=[]
 for f in features:
  g=next((g for g,items in dependency_groups.items() if f in items),f)
  if g not in seen: independent.append(f);seen.add(g)
 return independent
def additive_vote_allowed(): return False
def empirical_weight_allowed(real_dataset,validated): return bool(real_dataset and validated)
