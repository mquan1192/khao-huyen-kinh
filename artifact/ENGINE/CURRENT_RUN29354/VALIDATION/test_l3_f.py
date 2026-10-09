from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'FENGSHUI_V2_CLOSURE_RUN29354.yaml').read_text())
def test_no_health_guarantee(): assert d['claims']['guaranteed_wealth_health_outcome'] is False
def test_luantou_obs(): assert d['capabilities']['LUAN_TOU_FORM_WATER']['advisory']=='OBSERVATION_ONLY'
def test_next(): assert d['next_long_run']=='LR-M' and d['next_run']==29355
def test_state_pending(): assert 'CLOSED_VERIFIED' in d['state']
def test_active(): assert d['active_line']=='V0.18.x-DEV'
