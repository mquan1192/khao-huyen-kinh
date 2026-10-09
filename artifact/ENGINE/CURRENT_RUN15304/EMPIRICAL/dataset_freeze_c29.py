import hashlib,json
def canonical_bytes(rows): return json.dumps(rows,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def sha256_rows(rows): return hashlib.sha256(canonical_bytes(rows)).hexdigest()
def freeze(dataset_id,schema_version,provenance,observation_cutoff,rows):
 if not all([dataset_id,schema_version,provenance,observation_cutoff]):raise ValueError('freeze metadata incomplete')
 return {'dataset_id':dataset_id,'schema_version':schema_version,'provenance':provenance,'observation_cutoff':observation_cutoff,'content_sha256':sha256_rows(rows),'row_count':len(rows),'frozen':True}
def verify(manifest,rows): return manifest.get('frozen') is True and manifest.get('content_sha256')==sha256_rows(rows) and manifest.get('row_count')==len(rows)
