import json,hashlib
CONTRACT={'version':'1.0','commands':['boot','capabilities','compute_profile','explain_evidence','health'],'schemas':{'capability':'v1','profile':'v1','result':'v1','health':'v1'},'unknown_command':'BLOCKED','profile_required_for':['compute_profile'],'deprecation_policy':'EXPLICIT_VERSIONED_NO_SILENT_ALIAS'}
def contract():return CONTRACT
def supports(cmd):return cmd in CONTRACT['commands']
def response_envelope(capability_state,profile=None,payload=None):return {'contract':'1.0','capability_state':capability_state,'profile':profile,'payload':payload}
def contract_hash():return hashlib.sha256(json.dumps(CONTRACT,sort_keys=True).encode()).hexdigest()
def route(cmd,profile=None):
 if not supports(cmd):return {'status':'UNSUPPORTED_COMMAND'}
 if cmd in CONTRACT['profile_required_for'] and not profile:return {'status':'PROFILE_REQUIRED'}
 return {'status':'ROUTE_READY','profile':profile}
