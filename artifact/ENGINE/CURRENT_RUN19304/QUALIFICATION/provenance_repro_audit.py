from pathlib import Path
import yaml,hashlib,json
ROOT=Path(__file__).resolve().parents[2]
def roots():return yaml.safe_load((ROOT/'RELEASE/PROVENANCE_ROOTS_V1.yaml').read_text())
def audit():
 missing=[k for k,p in roots().items() if not (ROOT/p).is_file()]
 return {'status':'PROVENANCE_REPRO_PASS' if not missing else 'PROVENANCE_REPRO_FAIL','missing':missing}
def release_identity_hash():
 parts=[]
 for p in ['RELEASE/CAPABILITY_MATRIX.yaml','RELEASE/PROVENANCE_ROOTS_V1.yaml','RELEASE/COMPATIBILITY.yaml']:
  parts.append((ROOT/p).read_bytes())
 return hashlib.sha256(b'\n'.join(parts)).hexdigest()
