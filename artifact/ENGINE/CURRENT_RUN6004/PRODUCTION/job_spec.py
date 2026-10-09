from dataclasses import dataclass,asdict
import json,hashlib
SUPPORTED_JOB_SCHEMA={'1.0'}
@dataclass(frozen=True)
class ResearchJobSpec:
 schema_version:str; job_id:str; dataset_ref:str; method_profiles:tuple; objective:str; top_k:int; issued_at:str
 def validate(self):
  if self.schema_version not in SUPPORTED_JOB_SCHEMA: raise ValueError('unsupported schema')
  if not self.job_id or not self.dataset_ref or not self.objective: raise ValueError('required')
  if self.top_k<1: raise ValueError('top_k')
  if not self.method_profiles: raise ValueError('method_profiles')
  return True
 def canonical(self):
  self.validate(); return json.dumps(asdict(self),sort_keys=True,separators=(',',':'),ensure_ascii=False)
 def fingerprint(self): return hashlib.sha256(self.canonical().encode()).hexdigest()
def upgrade_job(raw):
 if raw.get('schema_version')=='1.0': return dict(raw)
 raise ValueError('no migration path')
