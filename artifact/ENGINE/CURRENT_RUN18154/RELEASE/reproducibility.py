import json,hashlib
IMMUTABLE_KEYS=('artifact_version','through_run','contract_version','capability_manifest_hash')
def canonical_bytes(obj):return json.dumps(obj,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def digest(obj):return hashlib.sha256(canonical_bytes(obj)).hexdigest()
def checkpoint(meta,state):return {'meta':{k:meta[k] for k in IMMUTABLE_KEYS},'state':state,'digest':digest({'meta':{k:meta[k] for k in IMMUTABLE_KEYS},'state':state})}
def resume(bundle):
 body={'meta':bundle.get('meta'),'state':bundle.get('state')}
 return {'status':'RESUME_READY' if digest(body)==bundle.get('digest') else 'CHECKPOINT_CORRUPT','state':bundle.get('state')}
def reproducible(a,b):return digest(a)==digest(b)
