CLASSES={'HISTORICAL_CLAIM','TRADITIONAL_RULE','SOURCE_WITNESS_CLAIM','COMPUTATIONAL_FACT','ASTRONOMICAL_FACT','FORMAL_MODEL','EMPIRICAL_CLAIM','PREDICTIVE_CLAIM','INTERPRETATION'}
def normalize(item):
 c=item.get('evidence_class')
 if c not in CLASSES:return {'state':'BLOCKED_UNKNOWN_EVIDENCE_CLASS','item':item}
 return {'state':'OK','evidence_class':c,'claim':item.get('claim'),'provenance':item.get('provenance')}
def can_upgrade(a,b):
 order={'SOURCE_WITNESS_CLAIM':1,'TRADITIONAL_RULE':2,'COMPUTATIONAL_FACT':2,'FORMAL_MODEL':2,'INTERPRETATION':2,'EMPIRICAL_CLAIM':3,'PREDICTIVE_CLAIM':4}
 return order.get(b,99)<=order.get(a,0)
