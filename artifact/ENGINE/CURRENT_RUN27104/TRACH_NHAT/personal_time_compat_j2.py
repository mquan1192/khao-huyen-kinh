STEMS='甲乙丙丁戊己庚辛壬癸'; BR='子丑寅卯辰巳午未申酉戌亥'
E={'甲':'WOOD','乙':'WOOD','丙':'FIRE','丁':'FIRE','戊':'EARTH','己':'EARTH','庚':'METAL','辛':'METAL','壬':'WATER','癸':'WATER'}
OVER={'WOOD':'EARTH','EARTH':'WATER','WATER':'FIRE','FIRE':'METAL','METAL':'WOOD'}
CLASH={'子':'午','午':'子','丑':'未','未':'丑','寅':'申','申':'寅','卯':'酉','酉':'卯','辰':'戌','戌':'辰','巳':'亥','亥':'巳'}
LIUHE={'子':'丑','丑':'子','寅':'亥','亥':'寅','卯':'戌','戌':'卯','辰':'酉','酉':'辰','巳':'申','申':'巳','午':'未','未':'午'}
TRINES=[set('申子辰'),set('亥卯未'),set('寅午戌'),set('巳酉丑')]
SEVERITY={'year':4,'month':3,'day':2,'hour':1}
def stem_overcomes(a,b): return OVER[E[a]]==E[b]
def relation(benming_gz,pillar_gz):
 bs,bb=benming_gz; ps,pb=pillar_gz
 if CLASH[bb]==pb:
  if ps==bs:return {'relation':'天比地衝','polarity':'JI','source_class':'TRADITIONAL_RULE'}
  if stem_overcomes(ps,bs):return {'relation':'天剋地衝','polarity':'JI','source_class':'TRADITIONAL_RULE'}
  return {'relation':'衝命','polarity':'JI','source_class':'TRADITIONAL_RULE'}
 if LIUHE[bb]==pb:return {'relation':'六合','polarity':'YI_RELATION','source_class':'TRADITIONAL_RULE'}
 if any(bb in g and pb in g and bb!=pb for g in TRINES):return {'relation':'三合','polarity':'YI_RELATION','source_class':'TRADITIONAL_RULE'}
 return {'relation':'NEUTRAL','polarity':'NEUTRAL','source_class':'NO_RULE_MATCH'}
def evaluate(benming_gz,pillars):
 if len(benming_gz)!=2: raise ValueError('benming_ganzhi required')
 rows=[]
 for level,gz in pillars.items():
  if level not in SEVERITY or not gz: continue
  x=relation(benming_gz,gz); x.update({'level':level,'pillar_ganzhi':gz,'traditional_severity_order':SEVERITY[level]}); rows.append(x)
 return {'profile':'XJBF_VOL33_PERSON_TIME_J2','benming_ganzhi':benming_gz,'components':rows,'hard_conflicts':[x for x in rows if x['polarity']=='JI'],'supportive_relations':[x for x in rows if x['polarity']=='YI_RELATION'],'claim':'TRADITIONAL_COMPONENT_RELATIONS_NOT_OUTCOME_PROBABILITY'}
