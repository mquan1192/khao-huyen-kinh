from dataclasses import dataclass, asdict
import json,hashlib
API_SCHEMA='2.0'
ALLOWED_OPS={'dataset.validate','research.discover','research.walkforward','symbolic.calculate','forecast.generate','forecast.freeze','forecast.evaluate','audit.build'}
@dataclass(frozen=True)
class APIRequest:
    request_id:str; operation:str; payload:dict; schema_version:str=API_SCHEMA
    def validate(self):
        if self.schema_version!=API_SCHEMA: raise ValueError('unsupported api schema')
        if not self.request_id: raise ValueError('request_id required')
        if self.operation not in ALLOWED_OPS: raise ValueError('unsupported operation')
        if not isinstance(self.payload,dict): raise TypeError('payload must be object')
        return True
    def canonical(self):
        self.validate();return json.dumps(asdict(self),sort_keys=True,separators=(',',':'),ensure_ascii=False)
    def fingerprint(self):return hashlib.sha256(self.canonical().encode()).hexdigest()
def response(req,status,data=None,errors=()):
    req.validate()
    if status not in {'OK','PARTIAL','BLOCKED','ERROR'}: raise ValueError('status')
    if status=='OK' and errors: raise ValueError('OK cannot contain errors')
    return {'schema_version':API_SCHEMA,'request_id':req.request_id,'operation':req.operation,'status':status,'data':data,'errors':tuple(errors),'request_fp':req.fingerprint()}
def operation_capability(op,materialized):
    if op not in ALLOWED_OPS:return 'UNSUPPORTED'
    return 'AVAILABLE' if op in set(materialized) else 'BLOCKED_NOT_MATERIALIZED'
