from pathlib import Path
import json,os,tempfile,hashlib

def atomic_write_json(path,obj):
 p=Path(path);p.parent.mkdir(parents=True,exist_ok=True)
 fd,tmp=tempfile.mkstemp(dir=str(p.parent),prefix=p.name+'.',suffix='.tmp')
 try:
  with os.fdopen(fd,'w',encoding='utf-8') as f: json.dump(obj,f,sort_keys=True,separators=(',',':'),ensure_ascii=False);f.flush();os.fsync(f.fileno())
  os.replace(tmp,p)
 finally:
  if os.path.exists(tmp):os.unlink(tmp)
 return p

def read_json(path): return json.loads(Path(path).read_text(encoding='utf-8'))
def file_sha256(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()
MIGRATIONS={('1.0','1.1'):lambda x:{**x,'schema_version':'1.1','migration_note':'1.0→1.1'}}
def migrate(obj,target):
 cur=obj.get('schema_version')
 if cur==target:return dict(obj)
 key=(cur,target)
 if key not in MIGRATIONS: raise ValueError('unsupported migration')
 return MIGRATIONS[key](dict(obj))
