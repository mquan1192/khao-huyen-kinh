MAJOR={'MAIN_DOOR','KITCHEN','BEDROOM','BED'}
GOOD={'生氣','天醫','延年'}
def candidates(diagnosis):
 zones=diagnosis.get('zones',[]); good=[z for z in zones if z.get('star') in GOOD]; out=[]
 for z in zones:
  if z.get('zone_type') in MAJOR and z.get('class')=='BAD':
   out.append({'target':z['zone_type'],'finding':z['star'],'action':'RELOCATE_OR_REORIENT_MAJOR_USE','preferred_stars':['生氣','天醫','延年'],'evidence_class':'TRADITIONAL_PROFILE_RULE'})
  elif z.get('zone_type') in MAJOR and z.get('star') in GOOD:
   out.append({'target':z['zone_type'],'finding':z['star'],'action':'PRESERVE_OR_PRIORITIZE_USE','evidence_class':'TRADITIONAL_PROFILE_RULE'})
 return {'profile':'BAT_TRACH_DA_YOU_NIAN_F1_V1','candidates':out,'guaranteed_effect':False}
