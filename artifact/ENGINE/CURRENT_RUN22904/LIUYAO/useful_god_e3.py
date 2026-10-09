MAP={
 'PARENT':'父母','ELDER':'父母','DOCUMENT':'父母','HOUSE':'父母','VEHICLE':'父母',
 'CAREER':'官鬼','OFFICIAL':'官鬼','HUSBAND':'官鬼','THIEF':'官鬼',
 'SIBLING':'兄弟','PEER':'兄弟',
 'WEALTH':'妻財','WIFE':'妻財','SERVANT':'妻財','PROPERTY_VALUE':'妻財',
 'CHILD':'子孫','MEDICINE':'子孫','STUDENT':'子孫','ANIMAL':'子孫'}
def route(category):
 k=str(category).upper()
 return {'state':'ROUTED','useful_god':MAP[k]} if k in MAP else {'state':'REQUIRES_MANUAL_CATEGORY','useful_god':None}
