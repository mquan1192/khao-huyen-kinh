from pathlib import Path
import importlib.util,tempfile,shutil,json,yaml
R=Path(__file__).resolve().parents[1];A=R.parent;s=importlib.util.spec_from_file_location('m',R/'RELEASE/standalone_boot.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_boot_current_artifact(): assert m.boot(A)['status']=='STANDALONE_BOOT_READY'
def test_scope_no_sibling(): assert m.boot_scope()=='KHẢO_HUYỀN_KINH_ONLY' and m.boot(A)['sibling_cascade'] is False
def test_missing_root_fails():
 with tempfile.TemporaryDirectory() as d: assert m.boot(d)['status']=='BOOT_INTEGRITY_FAIL'
def test_pointer_mismatch_fails():
 with tempfile.TemporaryDirectory() as d:
  d=Path(d)
  for x in m.REQUIRED:
   p=d/x;p.parent.mkdir(parents=True,exist_ok=True)
   if x=='ARTIFACT_MANIFEST.json':p.write_text(json.dumps({'through_run':1,'next_run':2}))
   elif x.endswith('.yaml'):p.write_text(yaml.safe_dump({'through_run':9,'next_run':10}))
   else:p.write_text('x')
  assert m.boot(d)['reason']=='POINTER_MISMATCH'
def test_no_chat_memory_contract(): assert m.boot(A)['canonical_promotion'] is False
