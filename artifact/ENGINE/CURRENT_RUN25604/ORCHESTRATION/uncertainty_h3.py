def label(data_quality,profile_resolution,evidence_completeness,empirical=False):
 vals={'HIGH':3,'MEDIUM':2,'LOW':1,'BLOCKED':0};score=min(vals.get(data_quality,0),vals.get(profile_resolution,0),vals.get(evidence_completeness,0))
 level={3:'HIGH_WITHIN_PROFILE',2:'MEDIUM_WITHIN_PROFILE',1:'LOW',0:'BLOCKED'}[score]
 return {'level':level,'empirical_validated':bool(empirical),'scope':'WITHIN_DECLARED_PROFILE','predictive_probability':False}
