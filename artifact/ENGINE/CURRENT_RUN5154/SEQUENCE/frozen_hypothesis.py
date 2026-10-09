import json,hashlib
def freeze_hypothesis(rule,train_fingerprint):
 p={'rule':rule,'train_fingerprint':train_fingerprint};raw=json.dumps(p,sort_keys=True,separators=(',',':')).encode();return {**p,'sha256':hashlib.sha256(raw).hexdigest(),'status':'FROZEN'}
def evaluate_binary(hypothesis,rows):
 hits=sum(1 for r in rows if bool(hypothesis(r))==bool(r['outcome']));n=len(rows)
 return {'n':n,'accuracy':hits/n if n else None,'status':'HOLDOUT_ONLY'}
