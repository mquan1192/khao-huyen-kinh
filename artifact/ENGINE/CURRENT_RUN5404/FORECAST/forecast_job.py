import json,hashlib

def create_job(dataset_fp,model_fp,candidates,created_at):
 p={'dataset_fingerprint':dataset_fp,'model_fingerprint':model_fp,'candidates':[list(x) for x in candidates],'created_at':created_at,'status':'FROZEN_PRE_OUTCOME'}
 raw=json.dumps(p,sort_keys=True,separators=(',',':')).encode();p['forecast_id']=hashlib.sha256(raw).hexdigest();return p
def attach_outcome(job,outcome,observed_at):
 if job.get('status')!='FROZEN_PRE_OUTCOME':raise ValueError('forecast must be frozen')
 return {'forecast':dict(job),'outcome':list(outcome),'observed_at':observed_at,'status':'EVALUATED_POST_OUTCOME'}
