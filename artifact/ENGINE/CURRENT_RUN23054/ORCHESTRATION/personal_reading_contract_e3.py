def envelope(lane,method_outputs):
 if not method_outputs:return {'state':'INSUFFICIENT_EVIDENCE','sections':[]}
 return {'state':'BOUNDED_READING','lane':lane,'sections':['strengths','risks','timing','traditional_countermeasures','uncertainty','provenance'],
         'method_outputs':method_outputs,'majority_vote':False,'guaranteed_outcomes':False,
         'claim_boundary':'TRADITIONAL_INTERPRETATION; NOT EMPIRICALLY VALIDATED FORECAST'}
