import yaml
from pathlib import Path
D=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'FENGSHUI_FAMILY_PROFILES_C23_V2.yaml').read_text(encoding='utf-8'))
def execute(profile=None,formula=None):
    if not profile:return {'status':'BLOCKED_PROFILE_REQUIRED'}
    if profile not in D['profiles']:return {'status':'UNKNOWN_PROFILE'}
    if not formula:return {'status':'BLOCKED_FORMULA_REQUIRED'}
    return {'status':'PROFILE_SPECIFIC_EXECUTION_ELIGIBLE','profile':profile}
def generic_engine_allowed(): return False
