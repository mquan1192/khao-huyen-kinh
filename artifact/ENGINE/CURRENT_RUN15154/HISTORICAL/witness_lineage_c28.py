ALLOWED={'COPIED_FROM','CORRECTED_FROM','COMMENTARY_ON','MODERN_TRANSCRIPTION_OF'}
def add_edge(edges,child,parent,kind):
 if kind not in ALLOWED:raise ValueError('bad lineage edge')
 edges.append({'child':child,'parent':parent,'kind':kind});return edges
def ancestors(edges,node):
 out=set();stack=[node]
 while stack:
  x=stack.pop()
  for e in edges:
   if e['child']==x and e['parent'] not in out:out.add(e['parent']);stack.append(e['parent'])
 return out
def proves_earlier_identity(edges,later,earlier): return False
def preserve_correction(original,corrected): return {'original':original,'corrected':corrected,'relation':'CORRECTION_PRESERVED'}
