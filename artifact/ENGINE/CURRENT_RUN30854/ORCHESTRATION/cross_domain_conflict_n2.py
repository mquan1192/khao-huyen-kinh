def preserve(findings):
 by_topic={};conflicts=[]
 for f in findings:
  t=f.get('topic','GENERAL');by_topic.setdefault(t,[]).append(f)
 for t,rows in by_topic.items():
  st={r.get('stance') for r in rows if r.get('stance') is not None}
  if len(st)>1:conflicts.append({'topic':t,'state':'CONFLICT_PRESERVED','findings':rows,'majority_vote':False})
 return {'state':'CONFLICTS_PRESENT' if conflicts else 'NO_MATERIAL_CONFLICT','conflicts':conflicts,'majority_vote':False}
def neutral_options(conflict):
 if conflict.get('state')!='CONFLICT_PRESERVED':return []
 return [{'action':'DEFER_IRREVERSIBLE_ACTION','evidence_class':'PRACTICAL_CONSTRAINT','risk':1,'cost':1,'reversible':True}, {'action':'COLLECT_MISSING_EVIDENCE','evidence_class':'PRACTICAL_CONSTRAINT','risk':1,'cost':2,'reversible':True}]
