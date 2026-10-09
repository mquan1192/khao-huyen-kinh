def build(spatial_validation,diagnosis=None,form_observation=None,resident=None):
 if spatial_validation.get('state')!='READY':return {'state':'BLOCKED_SPATIAL_INPUT','findings':[]}
 findings=[]
 if diagnosis: findings.append({'family':'BAT_TRACH','data':diagnosis})
 if form_observation and form_observation.get('state')=='OBSERVATION_COMPLETE':findings.append({'family':'LUAN_TOU_FORM','data':form_observation})
 return {'state':'SPATIAL_EVIDENCE_READY','findings':findings,'resident':resident,'cross_family_merge':False}
