import hashlib,json
def freeze(dataset_hash,cutoff,candidates,model_ids,validation_ref):
 if not dataset_hash or cutoff is None or not candidates:return {'state':'BLOCKED_MISSING_FREEZE_INPUT'}
 payload={'dataset_hash':dataset_hash,'cutoff':cutoff,'candidates':candidates,'model_ids':model_ids,'validation_ref':validation_ref,'status':'FROZEN_BEFORE_OUTCOME'}
 b=json.dumps(payload,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode();payload['artifact_sha256']=hashlib.sha256(b).hexdigest();return payload
def verify(a):
 if a.get('status')!='FROZEN_BEFORE_OUTCOME':return False
 x={k:v for k,v in a.items() if k!='artifact_sha256'};b=json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode();return hashlib.sha256(b).hexdigest()==a.get('artifact_sha256')
