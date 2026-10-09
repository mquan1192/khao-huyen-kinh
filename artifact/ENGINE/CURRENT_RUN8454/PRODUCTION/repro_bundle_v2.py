import json,hashlib
REQUIRED=('dataset_hash','job_fingerprint','method_profile_hashes','code_manifest_hash','random_seed','split_spec','forecast_artifact_hash')
def canonical_bundle(**kw):
    missing=[k for k in REQUIRED if k not in kw]
    if missing:raise ValueError('missing:'+','.join(missing))
    if not isinstance(kw['method_profile_hashes'],dict) or not kw['method_profile_hashes']:raise ValueError('method profiles')
    if not isinstance(kw['random_seed'],int):raise TypeError('random_seed')
    if 'train_end' not in kw['split_spec'] or 'holdout_start' not in kw['split_spec']:raise ValueError('split_spec')
    obj={'schema_version':'2.0',**kw}
    raw=json.dumps(obj,sort_keys=True,separators=(',',':'),ensure_ascii=False)
    return obj,raw
def bundle_fingerprint(**kw):return hashlib.sha256(canonical_bundle(**kw)[1].encode()).hexdigest()
def verify_bundle(obj,expected_fp):
    x=dict(obj);x.pop('schema_version',None)
    return bundle_fingerprint(**x)==expected_fp
def freeze_bundle(**kw):
    obj,_=canonical_bundle(**kw);return {**obj,'bundle_fp':bundle_fingerprint(**kw),'frozen':True}
