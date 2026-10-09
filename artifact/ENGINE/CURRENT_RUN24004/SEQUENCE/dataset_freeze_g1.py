import hashlib,json
TYPES={'UNORDERED_NUMBER_SET','ORDERED_NUMBER_SEQUENCE','SCALAR_TIME_SERIES','MULTIVARIATE_TIME_SERIES'}
def freeze(rows,dataset_type,provenance):
 if dataset_type not in TYPES: raise ValueError('unsupported dataset type')
 if not provenance: raise ValueError('provenance required')
 blob=json.dumps({'type':dataset_type,'rows':rows,'provenance':provenance},ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
 return {'dataset_type':dataset_type,'rows':rows,'provenance':provenance,'sha256':hashlib.sha256(blob).hexdigest(),'immutable':True}
