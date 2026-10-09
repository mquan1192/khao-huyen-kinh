ELEM={1:'METAL',2:'METAL',3:'FIRE',4:'WOOD',5:'WOOD',6:'WATER',7:'EARTH',8:'EARTH'}
GEN={'WOOD':'FIRE','FIRE':'EARTH','EARTH':'METAL','METAL':'WATER','WATER':'WOOD'}
CTRL={'WOOD':'EARTH','EARTH':'WATER','WATER':'FIRE','FIRE':'METAL','METAL':'WOOD'}
def relation(body_trigram,use_trigram):
 b,u=ELEM[body_trigram],ELEM[use_trigram]
 if b==u:return {'relation':'比和','traditional_tendency':'SUPPORTED'}
 if GEN[u]==b:return {'relation':'用生體','traditional_tendency':'FAVORABLE'}
 if GEN[b]==u:return {'relation':'體生用','traditional_tendency':'COSTLY'}
 if CTRL[b]==u:return {'relation':'體克用','traditional_tendency':'CONTROLLING'}
 if CTRL[u]==b:return {'relation':'用克體','traditional_tendency':'UNFAVORABLE'}
 raise RuntimeError
