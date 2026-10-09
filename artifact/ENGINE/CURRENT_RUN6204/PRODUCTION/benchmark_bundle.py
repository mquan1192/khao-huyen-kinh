import json,hashlib

def fixture_manifest(fixtures):
 rows=[]
 for name,payload in sorted(fixtures.items()):
  raw=json.dumps(payload,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode();rows.append({'name':name,'sha256':hashlib.sha256(raw).hexdigest()})
 return tuple(rows)
def bundle_fingerprint(fixtures,runner_version):
 p={'runner_version':runner_version,'fixtures':fixture_manifest(fixtures)};return hashlib.sha256(json.dumps(p,sort_keys=True,separators=(',',':')).encode()).hexdigest()
def validate_bundle(fixtures):
 required={'null_small','injected_small','chronology_guard'};missing=required-set(fixtures);return {'status':'VALID' if not missing else 'INVALID','missing':tuple(sorted(missing))}
