from pathlib import Path
import yaml
B=Path(__file__).resolve().parents[2];D=yaml.safe_load((B/'CURRENT_RUN28154/REGISTRIES/K2_CLOSURE_RUN28154.yaml').read_text())
def test_cycle(): assert D['cycle']=='LR-K/K2'
def test_dayun(): assert D['capabilities']['dayun_start']=='PROFILE_SPECIFIC'
def test_natal_req(): assert 'REQUIRES_NATAL_PROFILE' in D['capabilities']['xingyun_xiji']
def test_no_universal(): assert D['blockers']['universal_yongshen']=='NOT_SUPPORTED'
def test_next(): assert D['next_run']==28155
