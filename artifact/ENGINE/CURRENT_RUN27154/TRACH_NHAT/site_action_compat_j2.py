CLASH={'子':'午','午':'子','丑':'未','未':'丑','寅':'申','申':'寅','卯':'酉','酉':'卯','辰':'戌','戌':'辰','巳':'亥','亥':'巳'}
LIUHE={'子':'丑','丑':'子','寅':'亥','亥':'寅','卯':'戌','戌':'卯','辰':'酉','酉':'辰','巳':'申','申':'巳','午':'未','未':'午'}
TRINES=[set('申子辰'),set('亥卯未'),set('寅午戌'),set('巳酉丑')]
SITE_ACTIONS={'修造動土','興造動土','安牀','入宅','移徙'}
NO_ACTION_SPECIFIC={'嫁娶','開市','祭祀'}
def site_relation(site_branch,pillar_branch):
 if CLASH[site_branch]==pillar_branch:return {'relation':'衝山','polarity':'JI'}
 if any(site_branch in g and pillar_branch in g and site_branch!=pillar_branch for g in TRINES):return {'relation':'三合','polarity':'YI_RELATION'}
 if LIUHE[site_branch]==pillar_branch:return {'relation':'六合','polarity':'YI_RELATION'}
 return {'relation':'NEUTRAL','polarity':'NEUTRAL'}
def evaluate(action,site,pillars):
 if action in NO_ACTION_SPECIFIC:return {'state':'NO_ACTION_SPECIFIC_SITE_RULE_IN_J2','action':action,'site_required':False,'claim':'GENERIC_CALENDAR + OPTIONAL_GENERAL_PERSON_TIME_ONLY'}
 if action not in SITE_ACTIONS:return {'state':'UNSUPPORTED_ACTION','action':action}
 if not site or not site.get('sitting_branch'):return {'state':'MISSING_SITE_CONTEXT','action':action,'site_required':True}
 b=site['sitting_branch'];rows=[]
 for level,gz in pillars.items():
  if gz: rows.append({'level':level,'pillar_ganzhi':gz,**site_relation(b,gz[1])})
 return {'state':'READY_BOUNDED_SITE_RELATIONS','action':action,'site_required':True,'sitting_branch':b,'components':rows,'preference':'三合 before 六合 for 山向 in cited passage','unresolved':['真祿/真貴/真馬 flying-direction operator not generalized in J2'],'claim':'TRADITIONAL_SITE_COMPONENT_RELATIONS'}
