import json,hashlib

def freeze_declaration(*,forecast_id,issued_at,target_time,method_fp,candidates):
    if not forecast_id or issued_at>=target_time: raise ValueError('must be issued before target')
    p={'forecast_id':forecast_id,'issued_at':issued_at,'target_time':target_time,'method_fp':method_fp,'candidates':[list(x) for x in candidates],'status':'PROSPECTIVE_FROZEN'}
    p['declaration_sha256']=hashlib.sha256(json.dumps(p,sort_keys=True,separators=(',',':')).encode()).hexdigest();return p

def attach_once(declaration,outcome,observed_at):
    if declaration.get('status')!='PROSPECTIVE_FROZEN': raise ValueError('not frozen')
    if observed_at < declaration['target_time']: raise ValueError('outcome before target')
    return {'declaration':dict(declaration),'outcome':list(outcome),'observed_at':observed_at,'status':'PROSPECTIVE_EVALUATED'}
