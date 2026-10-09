#!/usr/bin/env python3
from pathlib import Path
import hashlib,json,re,sys
R=Path(__file__).resolve().parents[1]; A=R/'artifact'
def sha(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for c in iter(lambda:f.read(1024*1024),b''): h.update(c)
 return h.hexdigest()
def parse_sum(p):
 out={}
 for raw in p.read_text(encoding='utf-8-sig').splitlines():
  if not raw.strip(): continue
  m=re.match(r'^([0-9a-fA-F]{64})\s+\*?(.+)$',raw.strip())
  if not m: raise SystemExit('checksum parse failure: '+raw)
  out[m.group(2)]=m.group(1).lower()
 return out
exp=parse_sum(A/'CHECKSUMS_SHA256.txt')
actual={p.relative_to(A).as_posix() for p in A.rglob('*') if p.is_file() and p.name!='CHECKSUMS_SHA256.txt'}
missing=sorted(set(exp)-actual); extra=sorted(actual-set(exp)); bad=sorted(n for n,h in exp.items() if (A/n).is_file() and sha(A/n)!=h)
eng=parse_sum(A/'ENGINE/META/CHECKSUMS_FULL_RUN42854.sha256')
eng_missing=[]; eng_bad=[]
for n,h in eng.items():
 rel=n[2:] if n.startswith('./') else n
 p=A/'ENGINE'/rel
 if not p.is_file(): eng_missing.append(n)
 elif sha(p)!=h: eng_bad.append(n)
release=json.loads((A/'RELEASE_MANIFEST.json').read_text(encoding='utf-8'))
art=json.loads((A/'ENGINE/ARTIFACT_MANIFEST.json').read_text(encoding='utf-8'))
gates={
 'version': release.get('version')=='0.26.0-rc1',
 'canonical_promotion': release.get('canonical_promotion') is False,
 'stable_release': release.get('stable_release') is False,
 'predictive_claim': release.get('predictive_claim') is False,
 'current_run': art.get('current_run')==42854,
 'guardian': art.get('guardian')=='HANDOFF_VERIFIED',
 'active_line': art.get('active_line')=='V0.26.x-DEV',
 'empirical_state': art.get('empirical_state')=='NO_RELIABLE_BASIS_NO_REAL_DATASET',
 'engine_canonical_promotion': art.get('canonical_promotion') is False,
}
ok=not missing and not extra and not bad and not eng_missing and not eng_bad and all(gates.values())
print(json.dumps({'ok':ok,'wrapper_checked':len(exp),'wrapper_missing':missing,'wrapper_extra':extra,'wrapper_mismatch':bad,'engine_checked':len(eng),'engine_missing':eng_missing,'engine_mismatch':eng_bad,'gates':gates},ensure_ascii=False,indent=2))
raise SystemExit(0 if ok else 1)
