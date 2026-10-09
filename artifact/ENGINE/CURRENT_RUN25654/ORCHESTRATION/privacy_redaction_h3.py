SENSITIVE={'exact_birth_datetime','exact_address','full_name','raw_floorplan','raw_dataset_rows'}
def redact(record,audit=False):
 out={}
 for k,v in record.items():
  if k in SENSITIVE:out[k]='[REDACTED]' if audit else None
  else:out[k]=v
 return {k:v for k,v in out.items() if audit or v is not None}
def persistence_contract():return {'raw_personal_data_default':'SESSION_ONLY','artifact_persistence':'EXPLICIT_REQUEST_ONLY'}
