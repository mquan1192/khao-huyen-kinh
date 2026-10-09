def fuse(outputs):
 accepted=[];seen_roots=set();duplicates=[]
 for o in outputs:
  roots=frozenset(o.get('dependency_roots',[]))
  if roots and roots<=seen_roots:
   duplicates.append(o);continue
  accepted.append(o);seen_roots|=roots
 return {'accepted':accepted,'duplicates':duplicates,'vote_count':None,'majority_vote':False}
