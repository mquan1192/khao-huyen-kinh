import hashlib,json
REQUIRED=('profile','inputs','source_refs','passage_hashes','operator_version','expected_output')
def canonical_payload(bundle):
 return json.dumps({k:bundle.get(k) for k in REQUIRED},ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def bundle_hash(bundle): return hashlib.sha256(canonical_payload(bundle)).hexdigest()
def qualify(bundle):
 missing=[k for k in REQUIRED if bundle.get(k) in (None,[],{})]
 return {'status':'REPRODUCIBLE_BUNDLE_READY' if not missing else 'INCOMPLETE_REPRO_BUNDLE','missing':missing,'hash':bundle_hash(bundle) if not missing else None}
def round_trip(bundle,encoded):
 return json.loads(encoded)==bundle
