from __future__ import annotations
from pathlib import Path, PurePosixPath
import hashlib,json,yaml
ROOT=Path(__file__).resolve().parents[2]
REQUIRED=('00_READ_ME_FIRST.md','START_HERE.md','ARTIFACT_MANIFEST.json','DEVELOPMENT/CURRENT_DEV_POINTER.yaml','HANDOFF/HORIZON_STATE_RUN40155_42854.yaml')
EXCLUDED_PARTS={'__pycache__','.pytest_cache'}

def portable_relpath(s:str)->bool:
 p=PurePosixPath(s.replace('\\','/'))
 return not p.is_absolute() and '..' not in p.parts and str(p) not in ('','.','/')

def canonical_files(root:Path=ROOT):
 out=[]
 for p in root.rglob('*'):
  if not p.is_file(): continue
  rel=p.relative_to(root).as_posix()
  if any(x in p.parts for x in EXCLUDED_PARTS): continue
  if rel.startswith('META/CHECKSUMS_FULL_RUN'): continue
  out.append(rel)
 return sorted(out)

def content_manifest(root:Path=ROOT, files=None):
 files=canonical_files(root) if files is None else sorted(files)
 rows=[]
 for rel in files:
  if not portable_relpath(rel): raise ValueError('NON_PORTABLE_PATH')
  p=root/rel
  if not p.is_file(): raise FileNotFoundError(rel)
  rows.append((rel,hashlib.sha256(p.read_bytes()).hexdigest()))
 return rows

def fingerprint(root:Path=ROOT, files=None):
 rows=content_manifest(root,files)
 return hashlib.sha256(json.dumps(rows,separators=(',',':'),ensure_ascii=False).encode()).hexdigest()

def qualify(root:Path=ROOT):
 missing=[x for x in REQUIRED if not (root/x).is_file()]
 m=json.loads((root/'ARTIFACT_MANIFEST.json').read_text()) if not missing else {}
 d=yaml.safe_load((root/'DEVELOPMENT/CURRENT_DEV_POINTER.yaml').read_text()) if not missing else {}
 issues=[]
 if missing: issues.append('MISSING_REQUIRED_ROOT_FILES')
 if m and d and (m.get('through_run')!=d.get('current_run') or m.get('next_run')!=d.get('next_run')):issues.append('POINTER_MISMATCH')
 if m and m.get('release_action')!='NONE':issues.append('RELEASE_AUTHORITY_VIOLATION')
 if m and bool(m.get('canonical_promotion')):issues.append('CANONICAL_AUTHORITY_VIOLATION')
 files=canonical_files(root)
 if any(not portable_relpath(x) for x in files):issues.append('NON_PORTABLE_PATH')
 return {'state':'PORTABILITY_BLOCKED' if issues else 'PORTABILITY_READY','issues':sorted(set(issues)),'file_count':len(files),'fingerprint':fingerprint(root,files) if not issues else None,'release_action':'NONE','canonical_promotion':False}
