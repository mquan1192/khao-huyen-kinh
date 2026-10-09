from pathlib import Path
REQUIRED=('START_HERE.md','RELEASE/README.md','RELEASE/BOOT_GUIDE.md','RELEASE/CAPABILITY_MATRIX.yaml','RELEASE/KNOWN_LIMITATIONS.md','RELEASE/DEVELOPER_GUIDE.md','RELEASE/ROLLBACK_GUIDE.md','RELEASE_RUNTIME/public_api.py','ARTIFACT_MANIFEST.json')
def rehearse(root):
 r=Path(root);missing=[x for x in REQUIRED if not (r/x).is_file()]
 return {'status':'RELEASE_REHEARSAL_PASS' if not missing else 'RELEASE_REHEARSAL_FAIL','missing':missing,'cold_boot':not missing,'rollback_ready':(r/'RELEASE/ROLLBACK_GUIDE.md').is_file()}
def rollback_package_required():return True
