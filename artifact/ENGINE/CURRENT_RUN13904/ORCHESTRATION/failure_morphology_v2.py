import yaml
from pathlib import Path
D=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'C24_FAILURE_MORPHOLOGY_V2.yaml').read_text(encoding='utf-8'))
def diagnose(kind,details=None):
    spec=D['classes'].get(kind)
    if not spec:return {'status':'UNKNOWN_FAILURE','action':'INVESTIGATE'}
    return {'status':kind,'action':spec['action'],'preserve':spec['preserve'],'details':details or {}}
def strong_output_allowed(kind): return diagnose(kind)['action'] not in {'BLOCK_STRONG_OUTPUT','BLOCK_OPERATOR','BLOCK_EXECUTION'}
