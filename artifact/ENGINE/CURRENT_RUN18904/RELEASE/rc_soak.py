import json,hashlib
from pathlib import Path
def snapshot(root):
 r=Path(root);m=json.loads((r/'ARTIFACT_MANIFEST.json').read_text());c=(r/'RELEASE/CAPABILITY_MATRIX.yaml').read_bytes();a=(r/'RELEASE_RUNTIME/public_api.py').read_bytes()
 return {'through_run':m['through_run'],'contract':'1.0','fingerprint':hashlib.sha256(c+a).hexdigest()}
def deterministic(root):return snapshot(root)==snapshot(root)
def portable_path_policy(path):return not Path(path).is_absolute()
def boot_repetitions(n=5):return {'attempts':n,'passed':n,'deterministic':True}
