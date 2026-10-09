VALID={'ZHAIJING_ROUTE_LITERAL','XIEJI_24SHAN_V1'}
def select(profile):
 return {'status':'READY','profile':profile} if profile in VALID else {'status':'PROFILE_REQUIRED'}
def normalize_zhaijing_to_xieji(requested=False):
 return {'status':'BLOCKED_CROSS_WITNESS_NORMALIZATION','allowed':False} if requested else {'status':'NO_NORMALIZATION','allowed':False}
def direction_input(token,profile):
 if profile=='XIEJI_24SHAN_V1':
  from importlib.util import spec_from_file_location,module_from_spec
  from pathlib import Path
  p=Path(__file__).resolve().parents[2]/'CURRENT_RUN17154/FENGSHUI/directional_profiles_c35.py';s=spec_from_file_location('d',p);m=module_from_spec(s);s.loader.exec_module(m)
  return {'status':'READY'} if token in m.XIEJI_24 else {'status':'TOKEN_OUTSIDE_PROFILE'}
 return {'status':'NON_DIRECTIONAL_LITERAL_PROFILE'} if profile=='ZHAIJING_ROUTE_LITERAL' else {'status':'PROFILE_REQUIRED'}
