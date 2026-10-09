STEPS={
 'PERSONAL_DESTINY':['INPUT','CALENDAR_PROFILE','ZIWEI_BAZI','SYNTHESIS'],
 'QUESTION_DIVINATION':['INPUT','QUESTION_PROFILE','LIUYAO_MEIHUA','SYNTHESIS'],
 'FENGSHUI':['INPUT','GEOMETRY','FAMILY_ROUTE','DIAGNOSIS','COUNTERMEASURE'],
 'AUSPICIOUS_DATE':['INPUT','MODERN_CALENDAR','FACTORS','ADJUDICATION','HOURS'],
 'SEQUENCE_INTELLIGENCE':['DATASET_FREEZE','DIAGNOSTICS','MODEL_SELECTION','NULLS','QUALIFICATION'],
 'TIMING_STRATEGY':['INPUT','DATE_WINDOW','OPTIONAL_DESTINY_CONTEXT','OPTIONAL_DATE_SELECTION','STRATEGY'],
}
def build(lanes):
 nodes=[];edges=[]
 for lane in lanes:
  prev=None
  for step in STEPS.get(lane,[]):
   node=f'{lane}:{step}'
   if node not in nodes:nodes.append(node)
   if prev:edges.append((prev,node))
   prev=node
 # synthesis after independent lanes, never vote aggregation
 nodes.append('GLOBAL:CLAIM_FIREWALL');nodes.append('GLOBAL:USER_ANSWER')
 for lane in lanes:
  if STEPS.get(lane):edges.append((f'{lane}:{STEPS[lane][-1]}','GLOBAL:CLAIM_FIREWALL'))
 edges.append(('GLOBAL:CLAIM_FIREWALL','GLOBAL:USER_ANSWER'))
 return {'state':'READY','nodes':nodes,'edges':edges,'majority_vote':False,'dependency_dedup_required':True}
