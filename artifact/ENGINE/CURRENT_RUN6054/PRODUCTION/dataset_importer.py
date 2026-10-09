from datetime import datetime
import hashlib,json

def import_records(rows,*,timestamp_key='timestamp',values_key='values',unique_values=True):
 if not rows: raise ValueError('empty dataset')
 out=[]; last=None; ids=set()
 for i,r in enumerate(rows):
  rid=str(r.get('event_id',i))
  if rid in ids: raise ValueError('duplicate event_id')
  ids.add(rid)
  ts=r.get(timestamp_key); vals=tuple(r.get(values_key,()))
  dt=datetime.fromisoformat(ts)
  if dt.tzinfo is None or dt.utcoffset() is None: raise ValueError('timezone-aware timestamp required')
  if last is not None and dt<=last: raise ValueError('strict chronology required')
  last=dt
  if not vals: raise ValueError('empty values')
  if unique_values and len(set(vals))!=len(vals): raise ValueError('duplicate values')
  out.append({'event_id':rid,'timestamp':ts,'values':vals})
 return tuple(out)

def dataset_snapshot(records,source_ref):
 payload={'source_ref':source_ref,'records':[{'event_id':r['event_id'],'timestamp':r['timestamp'],'values':list(r['values'])} for r in records]}
 raw=json.dumps(payload,sort_keys=True,separators=(',',':')).encode();return {**payload,'sha256':hashlib.sha256(raw).hexdigest(),'status':'IMMUTABLE_SNAPSHOT'}
