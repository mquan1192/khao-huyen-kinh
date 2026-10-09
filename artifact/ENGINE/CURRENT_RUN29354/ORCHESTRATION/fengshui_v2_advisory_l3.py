from pathlib import Path
import importlib.util,sys

def _load(name,path):
 s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
ROOT=Path(__file__).parents[2]
L1=_load('fs_l1_adapter',ROOT/'CURRENT_RUN28754'/'ORCHESTRATION'/'fengshui_v2_l1_adapter.py')
SH=_load('fs_l2_sanhe',ROOT/'CURRENT_RUN29054'/'FENGSHUI'/'sanhe_qingnang_profile_l2.py')
XK=_load('fs_l2_xk',ROOT/'CURRENT_RUN29054'/'FENGSHUI'/'xuan_kong_semantic_l2.py')
CF=_load('fs_l2_cf',ROOT/'CURRENT_RUN29054'/'ORCHESTRATION'/'fengshui_profile_conflict_l2.py')

def advise(request):
 family=request.get('family')
 if family=='BAT_TRACH':
  result=L1.evaluate(request.get('house_trigram'),request.get('zones'),request.get('water_observation'))
  actions=[]
  if result.get('state')=='BOUNDED_FENGSHUI_V2_L1':
   for z in result.get('zones',[]):
    a=z['assessment'];
    if a.get('class')=='AUSPICIOUS': actions.append({'type':'PREFER_USE','zone_type':z.get('zone_type'),'direction':z.get('direction'),'traditional_intent':a.get('star')})
    elif a.get('class')=='INAUSPICIOUS': actions.append({'type':'REVIEW_OR_RELOCATE_IF_PRACTICAL','zone_type':z.get('zone_type'),'direction':z.get('direction'),'traditional_reason':a.get('star')})
  return {'state':result.get('state'),'family':family,'result':result,'actions':actions,'claim_class':'TRADITIONAL_ADVISORY','guaranteed_outcome':False}
 if family=='SAN_HE':
  if request.get('use_case')=='SET_FACING_FROM_WATER':
   return {'state':'REVIEW_REQUIRED','family':family,'conflict':CF.assess('SAN_HE','SET_FACING_FROM_WATER'),'actions':[]}
  if request.get('stem') and request.get('branch'):
   return {'state':'INTERPRETIVE_ONLY','family':family,'result':SH.route(request['stem'],request['branch']),'actions':[]}
  return {'state':'BLOCKED_MISSING_PROFILE_INPUT','family':family,'actions':[]}
 if family in ('XUAN_KONG','FLYING_STAR'):
  if 'period' in request:
   return {'state':'SEMANTIC_ONLY','family':family,'result':XK.period_semantic(request['period']),'actions':[]}
  return {'state':'BLOCKED_BY_EPOCH_PROFILE','family':family,'actions':[]}
 if family=='LUAN_TOU':
  x=L1.evaluate(request.get('house_trigram','乾'),[],request.get('water_observation'))
  return {'state':'OBSERVATION_ONLY','family':family,'result':x.get('water'),'actions':[{'type':'FIELD_VERIFY_GEOMETRY'}] if x.get('water') else []}
 return {'state':'BLOCKED_UNSUPPORTED_FAMILY','family':family,'actions':[]}
