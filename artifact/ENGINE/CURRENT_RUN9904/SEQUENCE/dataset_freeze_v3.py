import hashlib,json
REQUIRED_META=('dataset_id','provenance','chronology','target_definition','data_class')
def freeze(meta,rows):
 if not rows:return {'status':'BLOCKED_NO_DATASET_ROWS'}
 missing=[k for k in REQUIRED_META if not meta.get(k)]
 if missing:return {'status':'BLOCKED_MISSING_FREEZE_METADATA','missing':missing}
 if meta['data_class'] not in {'REAL','SYNTHETIC'}:return {'status':'BLOCKED_INVALID_DATA_CLASS'}
 payload=json.dumps({'meta':meta,'rows':rows},sort_keys=True,ensure_ascii=False,separators=(',',':')).encode();return {'status':'FROZEN','sha256':hashlib.sha256(payload).hexdigest(),'n':len(rows),'data_class':meta['data_class']}
def empirical_ready(f): return f.get('status')=='FROZEN' and f.get('data_class')=='REAL'
