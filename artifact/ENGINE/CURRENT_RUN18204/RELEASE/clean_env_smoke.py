from pathlib import Path
import ast,json,yaml
REQUIRED_IMPORTS=('json','yaml','pathlib','hashlib')
def smoke(root):
 r=Path(root);errors=[];counts={'py':0,'json':0,'yaml':0}
 for p in r.rglob('*'):
  if not p.is_file() or '__pycache__' in p.parts:continue
  try:
   if p.suffix=='.py':counts['py']+=1;ast.parse(p.read_text(encoding='utf-8'),filename=str(p))
   elif p.suffix=='.json':counts['json']+=1;json.loads(p.read_text(encoding='utf-8'))
   elif p.suffix in ('.yaml','.yml'):counts['yaml']+=1;yaml.safe_load(p.read_text(encoding='utf-8'))
  except Exception as e:errors.append(str(p))
 return {'status':'CLEAN_ENV_SMOKE_PASS' if not errors else 'CLEAN_ENV_SMOKE_FAIL','errors':errors,'counts':counts}
def hidden_local_state_required():return False
def clean_pythonpath_required():return True
