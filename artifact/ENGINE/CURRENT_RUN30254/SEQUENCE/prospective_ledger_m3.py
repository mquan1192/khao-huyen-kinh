import hashlib,json
def freeze_record(dataset_hash,cutoff,created_at,model_id,candidates):
 if not dataset_hash or not candidates:return {'state':'BLOCKED_MISSING_INPUT'}
 p={'dataset_hash':dataset_hash,'cutoff':cutoff,'created_at':created_at,'model_id':model_id,'candidates':candidates,'state':'FROZEN_BEFORE_OUTCOME'}
 b=json.dumps(p,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode();p['record_sha256']=hashlib.sha256(b).hexdigest();return p
def verify_record(r):
 if r.get('state')!='FROZEN_BEFORE_OUTCOME':return False
 h=r.get('record_sha256');x={k:v for k,v in r.items() if k!='record_sha256'};b=json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode();return h==hashlib.sha256(b).hexdigest()
def score_record(r,outcome,outcome_time,dataset_hash):
 if not verify_record(r):return {'state':'BLOCKED_INVALID_FREEZE'}
 if dataset_hash!=r['dataset_hash']:return {'state':'BLOCKED_DATASET_HASH_MISMATCH'}
 if str(outcome_time)<=str(r['created_at']):return {'state':'BLOCKED_CHRONOLOGY'}
 a=set(outcome);scores=[]
 for c in r['candidates']:scores.append({'candidate':c,'hits':len(set(c)&a)})
 return {'state':'SCORED_PROSPECTIVE','scores':scores,'max_hits':max((x['hits'] for x in scores),default=0),'predictive_claim':False}
