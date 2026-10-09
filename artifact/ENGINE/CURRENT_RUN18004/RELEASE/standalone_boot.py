from pathlib import Path
import json,yaml
REQUIRED=('00_READ_ME_FIRST.md','ARTIFACT_MANIFEST.json','HANDOFF/CONTEXT_GUARDIAN_PROTOCOL.md','HANDOFF/PROGRESS_REPORTING_PROTOCOL.md','HANDOFF/HORIZON_STATE_RUN17655_19454.yaml')
REQUIRED_BASE=REQUIRED[:-1]
def boot(root):
 r=Path(root)
 missing=[x for x in REQUIRED_BASE if not (r/x).is_file()]
 if missing:return {'status':'BOOT_INTEGRITY_FAIL','missing':missing}
 try:
  m=json.loads((r/'ARTIFACT_MANIFEST.json').read_text())
  hp=m.get('active_horizon_state','HANDOFF/HORIZON_STATE_RUN17655_19454.yaml')
  if not (r/hp).is_file(): return {'status':'BOOT_INTEGRITY_FAIL','missing':[hp]}
  h=yaml.safe_load((r/hp).read_text())
 except Exception as e:return {'status':'BOOT_INTEGRITY_FAIL','reason':'PARSE_FAILURE'}
 if int(m.get('through_run',-1))!=int(h.get('through_run',-2)):return {'status':'BOOT_INTEGRITY_FAIL','reason':'POINTER_MISMATCH'}
 return {'status':'STANDALONE_BOOT_READY','through_run':m['through_run'],'next_run':m['next_run'],'canonical_promotion':False,'sibling_cascade':False}
def boot_scope():return 'KHẢO_HUYỀN_KINH_ONLY'
