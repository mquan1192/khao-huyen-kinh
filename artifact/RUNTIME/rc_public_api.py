from pathlib import Path
import json,yaml
ROOT=Path(__file__).resolve().parents[1]
def manifest(): return json.loads((ROOT/'RELEASE_MANIFEST.json').read_text(encoding='utf-8'))
def capabilities(): return yaml.safe_load((ROOT/'CAPABILITY_MATRIX.yaml').read_text(encoding='utf-8'))
def known_issues(): return yaml.safe_load((ROOT/'KNOWN_ISSUES.yaml').read_text(encoding='utf-8'))
def health():
 m=manifest(); return {'status':'RC_READY','version':m['version'],'release_state':m['release_state'],'canonical_promotion':False,'predictive_claim':False,'engine_base':m['engine_base']}
def route(capability):
 c=capabilities()['capabilities'].get(capability)
 if c and c.get('usable') is True: return {'status':'RC_ROUTE_READY','capability':capability,'state':c['state'],'bounded':True}
 x=capabilities()['excluded_capabilities'].get(capability)
 if x: return {'status':'RC_ROUTE_BLOCKED','capability':capability,'reason':x}
 return {'status':'UNKNOWN_CAPABILITY_BLOCKED','capability':capability}
