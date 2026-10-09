from pathlib import PurePosixPath
FORBIDDEN_PARTS={'__pycache__','.pytest_cache'}
FORBIDDEN_SUFFIX={'.pyc','.pyo'}
def allowed_member(name):
 p=PurePosixPath(name)
 if any(x in FORBIDDEN_PARTS for x in p.parts):return False
 if p.suffix in FORBIDDEN_SUFFIX:return False
 if p.is_absolute() or '..' in p.parts:return False
 return True
def unsafe_runtime_construct(text):
 t=text.replace(' ','')
 return any(x in t for x in ('eval(', 'exec(', 'pickle.loads(', 'yaml.load('))
def release_archive_policy():return {'transient_cache':False,'path_traversal':False,'immutable_checksums':True}
