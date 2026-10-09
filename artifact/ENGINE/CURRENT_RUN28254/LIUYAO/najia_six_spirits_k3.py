PROFILE='ZENSHAN_BUYI_WIKISOURCE_AUGMENTED_NAJIA_K3'
NAJIA={
 '乾':{'inner_stem':'甲','outer_stem':'壬','inner_branches':['子','寅','辰'],'outer_branches':['午','申','戌']},
 '坤':{'inner_stem':'乙','outer_stem':'癸','inner_branches':['未','巳','卯'],'outer_branches':['丑','亥','酉']},
 '震':{'inner_stem':'庚','outer_stem':'庚','inner_branches':['子','寅','辰'],'outer_branches':['午','申','戌']},
 '巽':{'inner_stem':'辛','outer_stem':'辛','inner_branches':['丑','亥','酉'],'outer_branches':['未','巳','卯']},
 '坎':{'inner_stem':'戊','outer_stem':'戊','inner_branches':['寅','辰','午'],'outer_branches':['申','戌','子']},
 '離':{'inner_stem':'己','outer_stem':'己','inner_branches':['卯','丑','亥'],'outer_branches':['酉','未','巳']},
 '艮':{'inner_stem':'丙','outer_stem':'丙','inner_branches':['辰','午','申'],'outer_branches':['戌','子','寅']},
 '兌':{'inner_stem':'丁','outer_stem':'丁','inner_branches':['巳','卯','丑'],'outer_branches':['亥','酉','未']},
}
SPIRITS=['青龍','朱雀','勾陳','螣蛇','白虎','玄武']
START={'甲':0,'乙':0,'丙':1,'丁':1,'戊':2,'己':3,'庚':4,'辛':4,'壬':5,'癸':5}

def construct(lower:str, upper:str):
    if lower not in NAJIA or upper not in NAJIA: return {'state':'INVALID_TRIGRAM','profile':PROFILE}
    lo=NAJIA[lower]; up=NAJIA[upper]
    lines=[]
    for i,b in enumerate(lo['inner_branches'],1): lines.append({'line':i,'stem':lo['inner_stem'],'branch':b})
    for j,b in enumerate(up['outer_branches'],4): lines.append({'line':j,'stem':up['outer_stem'],'branch':b})
    return {'state':'READY','profile':PROFILE,'lines':lines,'witness_layer':'LATER_EDITORIAL_ADDITION'}

def six_spirits(day_stem:str):
    if day_stem not in START: return {'state':'INVALID_DAY_STEM','profile':PROFILE}
    i=START[day_stem]
    return {'state':'READY','profile':PROFILE,'spirits':[SPIRITS[(i+k)%6] for k in range(6)],'line_order':'BOTTOM_TO_TOP','witness_layer':'LATER_EDITORIAL_ADDITION'}
