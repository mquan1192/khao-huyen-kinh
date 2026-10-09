ORDER=['乾','坎','艮','震','巽','離','坤','兌']
# Each witness string lists the seven other palaces cyclically after the house palace.
SEQ={'乾':'六天五禍絕延生','坎':'五天生延絕禍六','艮':'六絕禍生延天五','震':'延生禍絕五天六','巽':'天五六禍生絕延','離':'六五絕延禍生天','坤':'天延絕生禍五六','兌':'生禍延絕六五天'}
FULL={'生':'生氣','天':'天醫','延':'延年','五':'五鬼','絕':'絕命','禍':'禍害','六':'六煞'}
CLASS={'生氣':'AUSPICIOUS','天醫':'AUSPICIOUS','延年':'AUSPICIOUS','伏位':'NEUTRAL_SUPPORT','絕命':'INAUSPICIOUS','五鬼':'INAUSPICIOUS','禍害':'INAUSPICIOUS','六煞':'INAUSPICIOUS'}
def matrix(house):
 if house not in ORDER: raise ValueError('unknown trigram')
 i=ORDER.index(house); others=ORDER[i+1:]+ORDER[:i]
 out={house:'伏位'}
 for d,c in zip(others,SEQ[house]):out[d]=FULL[c]
 return out
def sector(house,direction):
 star=matrix(house)[direction];return {'house':house,'direction':direction,'star':star,'class':CLASS[star]}
