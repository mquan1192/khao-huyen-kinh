def answer(lane,conclusion,actions,risks,uncertainty,trace,mode='CONCISE'):
 return {'state':'ANSWER_READY','lane':lane,'mode':mode,'conclusion':conclusion,'actions':actions,'risks':risks,'uncertainty':uncertainty,'trace':trace if mode=='AUDIT' else None,'guaranteed_outcomes':False,'claim_classes_separated':True}
