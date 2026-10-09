import yaml
from pathlib import Path
D=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'QIZHENG_COORDINATE_MAPPING_C23_V1.yaml').read_text(encoding='utf-8'))
def route(*,astronomy_ready,zodiac_profile=None,mansion_profile=None,epoch_profile=None):
    missing=[k for k,v in [('zodiac_frame',zodiac_profile),('mansion_frame',mansion_profile),('epoch_precession_policy',epoch_profile)] if not v]
    if not astronomy_ready: return {'status':'BLOCKED_ASTRONOMY_INPUT','missing':missing}
    if missing: return {'status':'BLOCKED_PROFILE_MAPPING','missing':missing}
    return {'status':'PROFILE_SPECIFIC_MAPPING_READY','profiles':[zodiac_profile,mansion_profile,epoch_profile]}
def modern_ephemeris_proves_historical_identity(): return False
