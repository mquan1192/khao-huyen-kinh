from pathlib import Path
import yaml,json
ROOT=Path(__file__).resolve().parents[1]
def capabilities(): return yaml.safe_load((ROOT/'RELEASE/CAPABILITY_MATRIX.yaml').read_text())
def health():
 m=json.loads((ROOT/'ARTIFACT_MANIFEST.json').read_text())
 return {'status':'OK','artifact':m.get('artifact'),'through_run':m.get('through_run'),'canonical_promotion':False,'predictive_claim':False}
def route(module,profile=None):
 c=capabilities().get(module)
 if not c:return {'status':'UNKNOWN_MODULE_BLOCKED'}
 if not c.get('enabled',False):return {'status':c['release_state']}
 if 'PROFILE_SPECIFIC' in c['release_state'] and not profile:return {'status':'PROFILE_REQUIRED'}
 return {'status':'RELEASE_ROUTE_READY','module':module,'profile':profile,'release_state':c['release_state']}
def supported_commands():return ('health','capabilities','route')
