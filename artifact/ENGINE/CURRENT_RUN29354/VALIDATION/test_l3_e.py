from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'FENGSHUI_V2_CLOSURE_RUN29354.yaml').read_text())
def test_bt_state(): assert d['capabilities']['BAT_TRACH_DA_YOU_NIAN']['state']=='PROFILE_SPECIFIC_EXECUTABLE'
def test_sh_noauto(): assert d['capabilities']['SAN_HE']['auto_set_facing_from_water'] is False
def test_xk_block(): assert d['capabilities']['SAN_YUAN_XUAN_KONG']['epoch_router']=='BLOCKED_BY_EPOCH_PROFILE'
def test_fs_block(): assert d['capabilities']['FLYING_STAR']['state']=='BLOCKED_BY_EPOCH_AND_PROFILE'
def test_no_causal(): assert d['claims']['empirical_causal_effect'] is False
